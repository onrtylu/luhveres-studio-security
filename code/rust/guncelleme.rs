//! Sürüm denetimi: açılışta https://luhveres.com/latest.json okunur (kullanıcı isteği 22 Kasım 2026; gizlilik
//! politikası §9'a "güncelleme denetimi" maddesi web sitesi ajanınca eklendi). İstekte VERİ GÖNDERİLMEZ (GET; yalnız
//! standart istek bilgisi). Biçim (web sitesi ajanıyla anlaşıldı):
//!   {"version":"0.2.0","min_supported":"0.1.0","url_mac":"https://…","notes_url":"https://…","published":"2026-…",
//!    "highlights":{"tr":["…","…"],"en":["…","…"]}}
//! - highlights (isteğe bağlı, 0.2.0'dan beri; kullanıcı isteği 6 Ara 2026): "Yeni sürüm hazır" penceresinde madde madde
//!   "Bu sürümde yeni" listesi. Düz metin (HTML yorumlanmaz), dil başına en çok YENILIK_EN_FAZLA madde, madde başına en çok
//!   YENILIK_EN_UZUN karakter. Bozuk ya da yanlış türdeyse yok sayılır; sürüm denetimi yine çalışır.
//! - version bu sürümden yeniyse → "yeni" (uygulama açılır, "Yeni sürüm var" penceresi)
//! - bu sürüm min_supported'dan eskiyse → "desteklenmiyor" (uygulama açılmaz, indirme bağlantısı gösterilir;
//!   beta bitince eski sürümleri durdurmanın yolu)
//! - 404, ağ hatası, bozuk JSON → "bilinmiyor": SESSİZCE geçilir, kullanıcı ASLA kilitlenmez.
//! Bağlantılar yalnız https ve luhveres.com (ya da alt alan adı) ise kullanılır.
//!
//! Program içinden güncelleme (kullanıcı kararı 25 Kasım 2026; `kur`): aynı latest.json'a Tauri güncelleyicisinin
//! alanları eklenir: `"platforms": {"darwin-aarch64": {"url": "https://indir.luhveres.com/…app.tar.gz",
//! "signature": "<.sig içeriği>"}}` (bilinmeyen alanları iki taraf da yok sayar). Arşiv, paketlemede depo DIŞINDAKİ
//! gizli anahtarla imzalanır (`paketle.sh`); uygulama yalnız herkese açık yarısını taşır (tauri.conf.json
//! plugins.updater.pubkey) ve imzası tutmayan arşivi KURMAZ. İndirme yalnız https + luhveres.com. Kurulum eski
//! uygulamanın yerine geçer (gerekirse macOS yönetici parolası sorar), sonra uygulama yeniden açılır. İsteğe veri
//! eklenmez. Lisans, anahtarlar, ayarlar ve modeller uygulamanın dışında durur: güncellemede yerinde kalır.

use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

const ADRES: &str = "https://luhveres.com/latest.json";

/// Güncelleme denetiminin adresi. Sanal makine denemesi için LUHVERES_GUNCELLEME_ADRESI ile değiştirilebilir (yalnız
/// https); kurulacak arşivin imzası yine paketteki herkese açık anahtarla denetlenir, adres değişse de imzasız kod kurulmaz.
fn guncelleme_adresi() -> (String, bool) {
    match std::env::var("LUHVERES_GUNCELLEME_ADRESI") {
        Ok(v) if v.starts_with("https://") => (v, true),
        _ => (ADRES.to_string(), false),
    }
}

#[derive(Serialize, Clone)]
pub struct Ilerleme {
    pub indirilen: u64,
    pub toplam: Option<u64>,
}

/// İndirir, imzayı denetler, kurar. Döner: kurulan sürüm; yeni sürüm yoksa None. Sonrası: `app.restart()`.
pub async fn kur(app: &tauri::AppHandle, bildir: impl Fn(Ilerleme)) -> Result<Option<String>, String> {
    use tauri_plugin_updater::UpdaterExt;

    let (adres, deneme) = guncelleme_adresi();
    let url = tauri::Url::parse(&adres).map_err(|e| e.to_string())?;
    let guncelleyici = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| e.to_string())?
        .configure_client(|c| c.connect_timeout(std::time::Duration::from_secs(15)))
        .build()
        .map_err(|e| e.to_string())?;
    let Some(g) = guncelleyici.check().await.map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    if !deneme && guvenli_adres(Some(g.download_url.to_string())).is_none() {
        return Err(format!("indirme adresi kabul edilmedi: {}", g.download_url));
    }
    let surum = g.version.clone();
    let mut indirilen: u64 = 0;
    let mut son_bildirim = std::time::Instant::now();
    g.download_and_install(
        |parca, toplam| {
            indirilen += parca as u64;
            if son_bildirim.elapsed().as_millis() >= 250 || toplam == Some(indirilen) {
                son_bildirim = std::time::Instant::now();
                bildir(Ilerleme { indirilen, toplam });
            }
        },
        || {},
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(Some(surum))
}
pub const BU_SURUM: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Surum {
    /// "guncel" | "yeni" | "desteklenmiyor" | "bilinmiyor"
    pub durum: &'static str,
    pub bu: String,
    pub son: Option<String>,
    pub indir: Option<String>,
    pub notlar: Option<String>,
    /// latest.json "highlights": pencerede gösterilen yenilikler (dil başına liste; yoksa boş)
    pub yenilikler: Yenilikler,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Yenilikler {
    pub tr: Vec<String>,
    pub en: Vec<String>,
}

pub const YENILIK_EN_FAZLA: usize = 6;
pub const YENILIK_EN_UZUN: usize = 160;

/// "highlights" alanını gevşek okur: yanlış tür, boş madde, denetim karakteri elenir; uzun madde kısaltılır.
fn yenilikleri_oku(v: Option<&serde_json::Value>) -> Yenilikler {
    let dil = |ad: &str| -> Vec<String> {
        let Some(liste) = v.and_then(|v| v.get(ad)).and_then(|x| x.as_array()) else { return Vec::new() };
        liste
            .iter()
            .filter_map(|m| m.as_str())
            .map(|m| m.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>())
            .map(|m| m.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|m| !m.is_empty())
            .map(|m| {
                if m.chars().count() > YENILIK_EN_UZUN {
                    m.chars().take(YENILIK_EN_UZUN - 1).collect::<String>().trim_end().to_string() + "…"
                } else {
                    m
                }
            })
            .take(YENILIK_EN_FAZLA)
            .collect()
    };
    Yenilikler { tr: dil("tr"), en: dil("en") }
}

#[derive(Deserialize)]
struct Son {
    version: String,
    #[serde(default)]
    min_supported: Option<String>,
    #[serde(default)]
    url_mac: Option<String>,
    #[serde(default)]
    notes_url: Option<String>,
    /// Bilerek serde_json::Value: yanlış biçimli "highlights" bütün latest.json'u bozmasın
    #[serde(default)]
    highlights: Option<serde_json::Value>,
}

/// "1.2.3" (ön ek "v" ve "-beta.1" gibi ek serbest) → (1,2,3)
pub fn surum_sayilari(s: &str) -> Option<(u64, u64, u64)> {
    let ana = s.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next()?;
    let mut p = ana.split('.');
    let a = p.next()?.parse().ok()?;
    let b = p.next().unwrap_or("0").parse().ok()?;
    let c = p.next().unwrap_or("0").parse().ok()?;
    Some((a, b, c))
}

fn guvenli_adres(u: Option<String>) -> Option<String> {
    let u = u?.trim().to_string();
    let ev = u.strip_prefix("https://")?;
    let host = ev.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    (host == "luhveres.com" || host.ends_with(".luhveres.com")).then_some(u)
}

fn bilinmiyor(bu: &str) -> Surum {
    Surum { durum: "bilinmiyor", bu: bu.into(), son: None, indir: None, notlar: None, yenilikler: Yenilikler::default() }
}

/// latest.json içeriğinden karar (saf fonksiyon: testlenir).
pub fn hesapla(bu: &str, json: &str) -> Surum {
    let Ok(s) = serde_json::from_str::<Son>(json) else { return bilinmiyor(bu) };
    let (Some(b), Some(son)) = (surum_sayilari(bu), surum_sayilari(&s.version)) else { return bilinmiyor(bu) };
    let en_dusuk = s.min_supported.as_deref().and_then(surum_sayilari);
    let durum = if en_dusuk.is_some_and(|m| b < m) {
        "desteklenmiyor"
    } else if son > b {
        "yeni"
    } else {
        "guncel"
    };
    Surum {
        durum,
        bu: bu.into(),
        son: Some(s.version.trim().to_string()),
        indir: guvenli_adres(s.url_mac),
        notlar: guvenli_adres(s.notes_url),
        yenilikler: yenilikleri_oku(s.highlights.as_ref()),
    }
}

fn adres() -> String {
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("LUHVERES_SURUM_ADRESI") {
        return v;
    }
    ADRES.to_string()
}

/// Açılışta bir kez. En çok ≈ 6 sn; her hatada "bilinmiyor".
pub fn denetle() -> Surum {
    let c = Command::new("/usr/bin/curl")
        .args(["-sS", "-L", "--max-time", "6", "--connect-timeout", "4", "--max-filesize", "65536"])
        .args(["-A", &format!("LUHVERES-STUDIO/{BU_SURUM}"), "-w", "\n%{http_code}"])
        .arg(adres())
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let Ok(c) = c else { return bilinmiyor(BU_SURUM) };
    if !c.status.success() {
        return bilinmiyor(BU_SURUM);
    }
    let cikti = String::from_utf8_lossy(&c.stdout);
    let (govde, kod) = cikti.trim_end().rsplit_once('\n').unwrap_or(("", ""));
    if kod.trim() != "200" {
        return bilinmiyor(BU_SURUM);
    }
    hesapla(BU_SURUM, govde)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surum_karsilastirma() {
        assert_eq!(surum_sayilari("0.1.0"), Some((0, 1, 0)));
        assert_eq!(surum_sayilari("v1.2"), Some((1, 2, 0)));
        assert_eq!(surum_sayilari("0.2.0-beta.1"), Some((0, 2, 0)));
        assert_eq!(surum_sayilari("bozuk"), None);
        assert!(surum_sayilari("0.10.0") > surum_sayilari("0.9.9"), "sayısal, yazı değil");
    }

    #[test]
    fn kararlar() {
        let j = |v: &str, m: &str| {
            format!("{{\"version\":\"{v}\",\"min_supported\":\"{m}\",\"url_mac\":\"https://luhveres.com/download/mac\",\"notes_url\":\"https://luhveres.com/changelog/\",\"published\":\"2026-12-01\"}}")
        };
        assert_eq!(hesapla("0.1.0", &j("0.1.0", "0.1.0")).durum, "guncel");
        let y = hesapla("0.1.0", &j("0.2.0", "0.1.0"));
        assert_eq!((y.durum, y.son.as_deref(), y.indir.as_deref()), ("yeni", Some("0.2.0"), Some("https://luhveres.com/download/mac")));
        assert_eq!(hesapla("0.1.0", &j("0.3.0", "0.2.0")).durum, "desteklenmiyor");
        assert_eq!(hesapla("0.2.0", &j("0.1.0", "0.1.0")).durum, "guncel", "geliştirici sürümü yayındakinden yeni");
        // min_supported yoksa yalnız "yeni"
        assert_eq!(hesapla("0.1.0", "{\"version\":\"0.2.0\"}").durum, "yeni");
        // bozuk / beklenmeyen → bilinmiyor (kilitlemez)
        assert_eq!(hesapla("0.1.0", "<html>404</html>").durum, "bilinmiyor");
        assert_eq!(hesapla("0.1.0", "{\"version\":\"x\"}").durum, "bilinmiyor");
        assert_eq!(hesapla("0.1.0", "{}").durum, "bilinmiyor");
    }

    #[test]
    fn yalniz_luhveres_baglantilari() {
        let s = |u: &str| hesapla("0.1.0", &format!("{{\"version\":\"0.2.0\",\"url_mac\":\"{u}\"}}")).indir;
        assert_eq!(s("https://indir.luhveres.com/LUHVERES-STUDIO-0.2.0-arm64.dmg").as_deref(), Some("https://indir.luhveres.com/LUHVERES-STUDIO-0.2.0-arm64.dmg"));
        assert_eq!(s("http://luhveres.com/x"), None, "https değil");
        assert_eq!(s("https://luhveres.com.kotu.site/x"), None, "benzer ad");
        assert_eq!(s("https://kotuluhveres.com/x"), None, "sonek hilesi");
        assert_eq!(s("https://evil.com/?luhveres.com"), None);
    }

    #[test]
    fn yenilikler() {
        let j = |h: &str| hesapla("0.1.2", &format!("{{\"version\":\"0.2.0\",\"highlights\":{h}}}"));
        // normal: iki dil, düz metin
        let s = j(r#"{"tr":["Toolbox: 4 araç","Bölüm listesi"],"en":["Toolbox: 4 tools"]}"#);
        assert_eq!(s.durum, "yeni");
        assert_eq!(s.yenilikler.tr, vec!["Toolbox: 4 araç", "Bölüm listesi"]);
        assert_eq!(s.yenilikler.en, vec!["Toolbox: 4 tools"]);
        // yanlış tür: yok sayılır, sürüm denetimi BOZULMAZ
        for kotu in [r#""metin""#, "[1,2]", "null", r#"{"tr":"tek metin","en":[1,{"a":2}]}"#] {
            let s = j(kotu);
            assert_eq!(s.durum, "yeni", "{kotu}");
            assert_eq!(s.yenilikler, Yenilikler::default(), "{kotu}");
        }
        // alan yok: boş
        assert_eq!(hesapla("0.1.2", r#"{"version":"0.2.0"}"#).yenilikler, Yenilikler::default());
        // boş/denetim karakterli madde temizlenir, sayı ve uzunluk sınırı
        let uzun = "a".repeat(400);
        let s = j(&format!(r#"{{"tr":["  ","satır\nsonu\t ve  boşluk","{uzun}","3","4","5","6","7"]}}"#));
        assert_eq!(s.yenilikler.tr.len(), YENILIK_EN_FAZLA);
        assert_eq!(s.yenilikler.tr[0], "satır sonu ve boşluk");
        assert_eq!(s.yenilikler.tr[1].chars().count(), YENILIK_EN_UZUN);
        assert!(s.yenilikler.tr[1].ends_with('…'));
    }
}
