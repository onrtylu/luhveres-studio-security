//! Gemini anahtarlarının macOS Anahtar Zinciri'nde saklanması (BYOK: her kullanıcı kendi anahtarını getirir).
//!
//! Arayüz anahtarı yalnız EKLERKEN bir kez buraya verir; geri hiç almaz (listede yalnız ad + maske durur).
//! Okuma yalnız Rust içinde, sürücü/doğrulama süreci başlatılırken yapılır.
//! macOS'un `security` aracı kullanılır: ek kütüphane yok; anahtar komut satırında değil stdin'den gider
//! (süreç listesinde görünmez).

use std::io::Write;
use std::process::{Command, Stdio};

use crate::ayarlar::m;

pub const SERVIS: &str = "studio.luhveres.arayuz.gemini";

fn gecerli_kimlik(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(m("Geçersiz hesap kimliği.", "Invalid account id."));
    }
    Ok(())
}

/// Google anahtarları harf, rakam ve - _ . karakterlerinden oluşur ("AIza…", yeni türde "AQ.…").
/// Ön eke bakılmaz (kullanıcı kararı: Google anahtar türünü değiştirdi); geçerliliği Google söyler.
pub fn gecerli_anahtar(anahtar: &str) -> Result<(), String> {
    if anahtar.len() < 20 || anahtar.len() > 256 {
        return Err(m("Anahtar uzunluğu beklenenden farklı.", "The key length is not what was expected."));
    }
    if !anahtar.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') {
        return Err(m("Anahtarda beklenmeyen karakter var.", "The key contains an unexpected character."));
    }
    Ok(())
}

pub fn kaydet_servis(servis: &str, id: &str, anahtar: &str) -> Result<(), String> {
    kaydet_servis_etiket(servis, id, anahtar, "LUHVERES_STUDIO_Gemini")
}

/// Etiket: Anahtar Zinciri Erişimi'nde görünen ad (Gemini / Lisans / Cihaz kayıtları ayırt edilsin).
pub fn kaydet_servis_etiket(servis: &str, id: &str, anahtar: &str, etiket: &str) -> Result<(), String> {
    gecerli_kimlik(id)?;
    gecerli_kimlik(etiket)?;
    gecerli_anahtar(anahtar)?;
    // security -i: komutu stdin'den okur. -U: varsa günceller.
    let mut c = Command::new("/usr/bin/security")
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| m(&format!("Anahtar Zinciri açılamadı: {e}"), &format!("Could not open Keychain: {e}")))?;
    {
        let mut girdi = c.stdin.take().ok_or("stdin yok")?;
        writeln!(girdi, "add-generic-password -U -a {id} -s {servis} -l {etiket} -w {anahtar}")
            .map_err(|e| e.to_string())?;
    }
    c.wait().map_err(|e| e.to_string())?;
    // `security -i` hata olsa da 0 dönebilir: yazılanı geri okuyup karşılaştır.
    match oku_servis(servis, id) {
        Some(k) if k == anahtar => Ok(()),
        _ => Err(m("Anahtar, Anahtar Zinciri'ne yazılamadı.", "The key could not be written to Keychain.")),
    }
}

pub fn oku_servis(servis: &str, id: &str) -> Option<String> {
    oku_servis_ayrintili(servis, id).ok()
}

/// `security` "bulunamadı" çıkış kodu (errSecItemNotFound). Başka kod = kayıt var ama okunamadı (Anahtar Zinciri kilitli,
/// izin penceresi reddedildi ya da zaman aşımı).
pub const BULUNAMADI: i32 = 44;

/// Okuma sonucu. Hata: `security`'nin çıkış kodu + kendi hata satırı (anahtarın kendisi DEĞİL; günlüğe yazılabilir).
/// 6 Ara 2026: Studio'da kayıt dururken iki kez "bulunamadı" geldi, aynı komut kabuktan okuyordu → başarısız okuma
/// kısa aralıkla iki kez daha denenir ve nedeni çağırana döner.
pub fn oku_servis_ayrintili(servis: &str, id: &str) -> Result<String, (Option<i32>, String)> {
    gecerli_kimlik(id).map_err(|e| (None, e))?;
    let mut son = (None, String::new());
    for deneme in 0..3 {
        if deneme > 0 {
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        match Command::new("/usr/bin/security")
            .args(["find-generic-password", "-a", id, "-s", servis, "-w"])
            .stdin(Stdio::null())
            .output()
        {
            Err(e) => son = (None, format!("security başlatılamadı: {e}")),
            Ok(c) if c.status.success() => {
                let k = String::from_utf8_lossy(&c.stdout).trim().to_string();
                if !k.is_empty() {
                    return Ok(k);
                }
                son = (Some(0), "boş değer".into());
            }
            Ok(c) => {
                // -w başarısızken stdout boştur; stderr yalnız security'nin hata satırı (değer içermez)
                let hata = String::from_utf8_lossy(&c.stderr).trim().chars().take(300).collect::<String>();
                son = (c.status.code(), hata);
                if c.status.code() == Some(BULUNAMADI) {
                    break; // kayıt yok: yeniden denemek boşuna
                }
            }
        }
    }
    Err(son)
}

pub fn sil_servis(servis: &str, id: &str) -> Result<(), String> {
    gecerli_kimlik(id)?;
    let _ = Command::new("/usr/bin/security")
        .args(["delete-generic-password", "-a", id, "-s", servis])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if oku_servis(servis, id).is_some() {
        return Err(m("Anahtar silinemedi.", "The key could not be deleted."));
    }
    Ok(())
}

pub fn kaydet(id: &str, anahtar: &str) -> Result<(), String> {
    kaydet_servis(SERVIS, id, anahtar)
}
pub fn oku(id: &str) -> Option<String> {
    oku_servis(SERVIS, id)
}
pub fn oku_ayrintili(id: &str) -> Result<String, (Option<i32>, String)> {
    oku_servis_ayrintili(SERVIS, id)
}
pub fn sil(id: &str) -> Result<(), String> {
    sil_servis(SERVIS, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denetimler() {
        assert!(gecerli_kimlik("h1abc").is_ok());
        assert!(gecerli_kimlik("a; rm").is_err());
        assert!(gecerli_kimlik("").is_err());
        assert!(gecerli_anahtar("AIzaSyA_ornek-0123456789abc").is_ok());
        assert!(gecerli_anahtar("AQ.Ab8RN6ornek0123456789").is_ok());
        assert!(gecerli_anahtar("kisa").is_err());
        assert!(gecerli_anahtar("AIzaSyA ornek 0123456789abc").is_err(), "boşluk");
        assert!(gecerli_anahtar("AIzaSyA\"; delete-keychain x").is_err(), "komut sızdırma");
    }

    /// Gerçek Anahtar Zinciri'ne AYRI bir servis adıyla sahte değer yazar, okur, siler (kullanıcının kayıtlarına dokunmaz).
    #[test]
    fn anahtar_zinciri_yaz_oku_sil() {
        let servis = "studio.luhveres.arayuz.TEST";
        let id = format!("test{}", std::process::id());
        let sahte = "SAHTE_DENEME_ANAHTARI_0123456789";
        kaydet_servis(servis, &id, sahte).unwrap();
        assert_eq!(oku_servis(servis, &id).as_deref(), Some(sahte));
        kaydet_servis(servis, &id, "SAHTE_IKINCI_DEGER_0123456789").unwrap(); // -U: günceller
        assert_eq!(oku_servis(servis, &id).as_deref(), Some("SAHTE_IKINCI_DEGER_0123456789"));
        sil_servis(servis, &id).unwrap();
        assert_eq!(oku_servis(servis, &id), None);
    }
}
