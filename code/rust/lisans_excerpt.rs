// Excerpt from LUHVERES STUDIO 0.1.1 — ui/src-tauri/src/lisans.rs, lines 1-19, 31-32, 162-181, 221-253 (unchanged; "..." = omitted).
// Alıntı: lisans.rs, satır 1-19, 31-32, 162-181, 221-253 (değiştirilmedi).
// Shows exactly what the app sends to the LUHVERES license server: the license key and a random device id.
// The license decision logic is not published.

//! Lisans (beta): luhveres.com/panel'den alınan `LUHV-XXXX-XXXX-XXXX-XXXX` anahtarı.
//!
//! Sözleşme (web sitesi ajanı, devir notu §2a): Supabase RPC
//!   ilk kurulum  POST {SUNUCU}/license_activate   gövde {"p_key": "...", "p_device": "<8–200 karakter>"}
//!   her açılış   POST {SUNUCU}/license_check      aynı gövde
//!   dönüş        {"ok":true,"plan":"beta"} | {"ok":false,"reason":"invalid|revoked|used|not_activated"}
//!   başlık       apikey: <herkese açık publishable key> (gizli değil)
//!
//! Gizlilik sözü (sitenin gizlilik politikası): uygulama LUHVERES'e YALNIZ lisans anahtarını ve cihaz kimliğini gönderir;
//! cihaz kimliği bilgisayarın içeriğini içermez → ilk açılışta üretilen RASTGELE UUID, Anahtar Zinciri'nde saklanır
//! (seri numarası, kullanıcı/bilgisayar adı, donanım kimliği KULLANILMAZ).
//!
//! Çevrimdışı (kullanıcı kararı 22 Kasım 2026): son başarılı denetimden sonra 7 gün çalışır. Sunucuya ulaşılamaması
//! kilitlemez; yalnız sunucunun açık reddi (revoked/used/invalid/expired) kilitler.
//!
//! Beta bitişi (kullanıcı kararı 22 Kasım: herkese AYNI tarih, sunucuda tutulur, istenince uzatılır): sunucu cevabında
//! `expires_at` (ISO 8601, UTC; yoksa/null = süresiz) ve süre geçince `reason: "expired"`. Uygulama tarihi kaydeder;
//! çevrimdışıyken de o tarihe uyar. Sunucu tarihi değiştirirse sonraki açılışta öğrenilir (güncelleme gerekmez).
//! HTTP için macOS'un kendi /usr/bin/curl'ü (ek kütüphane yok); gövde stdin'den gider (anahtar süreç listesinde görünmez).

// ...

const SUNUCU: &str = "https://giwftyfogfyegqlqnhks.supabase.co/rest/v1/rpc";
/// Supabase "publishable" anahtarı: herkese açık (sitenin her ziyaretçisine de gider; gizli DEĞİL). Web sitesi ajanı

// ...

/// Rastgele UUID v4 (macOS çekirdeğinin rastgele sayı kaynağı). Donanım/kişi bilgisi içermez.
fn rastgele_uuid() -> Result<String, String> {
    use std::io::Read;
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).map_err(|e| e.to_string())?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]))
}

/// Bu Mac'in lisans kimliği: Anahtar Zinciri'nde varsa o, yoksa yeni rastgele UUID üretilip saklanır.
pub fn cihaz_kimligi() -> Result<String, String> {
    if let Some(k) = anahtar::oku_servis(SERVIS_CIHAZ, HESAP) {
        return Ok(k);
    }
    let yeni = rastgele_uuid()?;
    anahtar::kaydet_servis_etiket(SERVIS_CIHAZ, HESAP, &yeni, "LUHVERES_STUDIO_Cihaz")?;
    Ok(yeni)
}
// ...

/// Lisans sunucusuna tek istek. Gövde ve başlıklar curl'e stdin'den (-K -) verilir.
fn cagir(islem: &str, anahtar_: &str, cihaz: &str) -> Result<Cevap, AgHatasi> {
    let ak = acik_anahtar();
    if ak.is_empty() {
        return Err(AgHatasi::Yapilandirma);
    }
    let govde = serde_json::json!({ "p_key": anahtar_, "p_device": cihaz }).to_string();
    // curl yapılandırması stdin'den: URL, başlıklar ve gövde komut satırında görünmez.
    let yapilandirma = format!(
        "url = \"{}/{}\"\nrequest = \"POST\"\nheader = \"apikey: {}\"\nheader = \"Content-Type: application/json\"\n\
         data-binary = \"{}\"\nmax-time = 12\nconnect-timeout = 6\nsilent\nshow-error\nwrite-out = \"\\n%{{http_code}}\"\n",
        sunucu(),
        islem,
        ak,
        govde.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let mut c = Command::new("/usr/bin/curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| AgHatasi::Ag)?;
    {
        let mut g = c.stdin.take().ok_or(AgHatasi::Ag)?;
        g.write_all(yapilandirma.as_bytes()).map_err(|_| AgHatasi::Ag)?;
    }
    let cikti = c.wait_with_output().map_err(|_| AgHatasi::Ag)?;
    if !cikti.status.success() {
        return Err(AgHatasi::Ag); // curl: bağlantı yok, DNS, zaman aşımı
    }
    cevabi_coz(&String::from_utf8_lossy(&cikti.stdout))
}
