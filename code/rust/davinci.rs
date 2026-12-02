//! DaVinci Resolve desteği (kullanıcı kararı 1 Aralık 2026; test ajanı denemesi master docs/DEVIR_NOTU.md §32).
//!
//! DaVinci depo XML'inden klip rengini ve klip notunu okumuyor. Bu yüzden DaVinci seçilince sürücü ayrıca
//! `<ad>_clips.otio` yazar (iz adları + renkli işaret + not). Parçaları işaret rengine göre boyayan küçük Lua betiği
//! (`LUHVERES.lua`) uygulamayla gelir. Ücretsiz DaVinci betiği yalnız kendi Scripts klasöründen çalıştırır, o yüzden
//! betik kullanıcının İZNİYLE (Sonuç ekranındaki düğme) oraya kopyalanır:
//! `~/Library/Application Support/Blackmagic Design/DaVinci Resolve/Fusion/Scripts/Utility/LUHVERES.lua`
//! DaVinci'de: Workspace → Scripts → LUHVERES. Uygulama başka hiçbir DaVinci dosyasına dokunmaz.
//!
//! Betiğin kaynağı: paketli uygulamada `Contents/Resources/davinci/LUHVERES.lua` (paketleme/paketle.sh koyar),
//! geliştirmede `ui/src-tauri/davinci/LUHVERES.lua`.
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ayarlar::m;

pub const BETIK_ADI: &str = "LUHVERES.lua";
const DESTEK: &str = "Library/Application Support/Blackmagic Design/DaVinci Resolve";
const SCRIPTS: &str = "Fusion/Scripts/Utility";
const UYGULAMA: &str = "/Applications/DaVinci Resolve/DaVinci Resolve.app";

#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Durum {
    /// DaVinci bu Mac'te yok (ne uygulama ne destek klasörü).
    DavinciYok,
    /// DaVinci var, betik kurulu değil.
    KuruluDegil,
    /// Kurulu betik uygulamadakinden farklı (eski sürüm ya da kullanıcı değiştirmiş).
    Farkli,
    /// Kurulu betik uygulamadakiyle birebir aynı.
    Guncel,
}

/// Uygulamanın içindeki betik. Yoksa (geliştirmede dosya henüz yok, ya da paket bozuk) None.
pub fn kaynak(resource_dir: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(r) = resource_dir {
        let p = r.join("davinci").join(BETIK_ADI);
        if p.is_file() {
            return Some(p);
        }
    }
    // Geliştirici yolu yalnız debug yapısına girer (dağıtılan uygulamada /Users/… yolu olmasın).
    #[cfg(debug_assertions)]
    {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("davinci").join(BETIK_ADI);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn hedef(ev: &Path) -> PathBuf {
    ev.join(DESTEK).join(SCRIPTS).join(BETIK_ADI)
}

fn davinci_var(ev: &Path, uygulama: &Path) -> bool {
    uygulama.exists() || ev.join(DESTEK).is_dir()
}

pub fn durum(betik: &[u8], ev: &Path, uygulama: &Path) -> Durum {
    if !davinci_var(ev, uygulama) {
        return Durum::DavinciYok;
    }
    match std::fs::read(hedef(ev)) {
        Ok(v) if v == betik => Durum::Guncel,
        Ok(_) => Durum::Farkli,
        Err(_) => Durum::KuruluDegil,
    }
}

/// Betiği DaVinci'nin Scripts/Utility klasörüne yazar (geçici dosya + yeniden adlandırma). Klasör yoksa açar.
/// DaVinci yoksa hiçbir şey yazmaz.
pub fn kur(betik: &[u8], ev: &Path, uygulama: &Path) -> Result<Durum, String> {
    if !davinci_var(ev, uygulama) {
        return Err(m(
            "DaVinci Resolve bu Mac'te bulunamadı. Önce DaVinci'yi kurup bir kez açın.",
            "DaVinci Resolve wasn't found on this Mac. Install it and open it once first.",
        ));
    }
    let h = hedef(ev);
    let klasor = h.parent().expect("hedefin üst klasörü var");
    let yaz = || -> std::io::Result<()> {
        std::fs::create_dir_all(klasor)?;
        let gecici = klasor.join(format!(".{BETIK_ADI}.luhveres-gecici"));
        std::fs::write(&gecici, betik)?;
        std::fs::rename(&gecici, &h)
    };
    yaz().map_err(|e| {
        m(
            &format!("DaVinci betiği kurulamadı: {e}"),
            &format!("Couldn't install the DaVinci script: {e}"),
        )
    })?;
    Ok(durum(betik, ev, uygulama))
}

fn ev() -> Result<PathBuf, String> {
    std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| "HOME".to_string())
}

fn betigi_oku(resource_dir: Option<PathBuf>) -> Result<Vec<u8>, String> {
    let yol = kaynak(resource_dir).ok_or_else(|| {
        m("DaVinci betiği uygulamanın içinde bulunamadı.", "The DaVinci script is missing from the app.")
    })?;
    std::fs::read(yol).map_err(|e| e.to_string())
}

pub fn komut_durum(resource_dir: Option<PathBuf>) -> Result<Durum, String> {
    let betik = betigi_oku(resource_dir)?;
    Ok(durum(&betik, &ev()?, Path::new(UYGULAMA)))
}

pub fn komut_kur(resource_dir: Option<PathBuf>) -> Result<Durum, String> {
    let betik = betigi_oku(resource_dir)?;
    kur(&betik, &ev()?, Path::new(UYGULAMA))
}

/// DaVinci'nin Scripts/Utility klasörünü Finder'da gösterir (betik kuruluysa onu seçili).
pub fn klasor_yolu() -> Result<PathBuf, String> {
    let h = hedef(&ev()?);
    if h.is_file() {
        return Ok(h);
    }
    let k = h.parent().map(Path::to_path_buf).unwrap_or_default();
    if k.is_dir() {
        Ok(k)
    } else {
        Err(m("DaVinci'nin betik klasörü yok.", "DaVinci's scripts folder doesn't exist."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("luhveres_davinci_{ad}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn davinci_yoksa_hicbir_sey_yazmaz() {
        let ev = gecici("yok");
        let uyg = ev.join("YokResolve.app");
        assert_eq!(durum(b"x", &ev, &uyg), Durum::DavinciYok);
        assert!(kur(b"x", &ev, &uyg).is_err());
        assert!(!ev.join("Library").exists());
        std::fs::remove_dir_all(&ev).unwrap();
    }

    #[test]
    fn kurar_gunceller_ve_durumu_soyler() {
        let ev = gecici("kur");
        let uyg = ev.join("YokResolve.app");
        std::fs::create_dir_all(ev.join(DESTEK)).unwrap(); // DaVinci bir kez açılmış: destek klasörü var, Scripts yok
        assert_eq!(durum(b"v1", &ev, &uyg), Durum::KuruluDegil);
        assert_eq!(kur(b"v1", &ev, &uyg).unwrap(), Durum::Guncel);
        let h = ev.join(DESTEK).join("Fusion/Scripts/Utility/LUHVERES.lua");
        assert_eq!(std::fs::read(&h).unwrap(), b"v1");
        assert_eq!(durum(b"v2", &ev, &uyg), Durum::Farkli);
        assert_eq!(kur(b"v2", &ev, &uyg).unwrap(), Durum::Guncel);
        assert_eq!(std::fs::read(&h).unwrap(), b"v2");
        // geçici dosya kalmaz, klasörde yalnız betik var
        let adlar: Vec<_> = std::fs::read_dir(h.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(adlar, vec![std::ffi::OsString::from("LUHVERES.lua")]);
        std::fs::remove_dir_all(&ev).unwrap();
    }

    #[test]
    fn uygulama_varsa_destek_klasoru_olmasa_da_kurar() {
        let ev = gecici("uyg");
        let uyg = ev.join("DaVinci Resolve.app");
        std::fs::create_dir_all(&uyg).unwrap();
        assert_eq!(kur(b"v1", &ev, &uyg).unwrap(), Durum::Guncel);
        std::fs::remove_dir_all(&ev).unwrap();
    }
}
