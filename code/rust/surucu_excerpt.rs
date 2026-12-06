// Excerpt from LUHVERES STUDIO 0.2.0 — ui/src-tauri/src/surucu.rs, lines 1-9 and 182-201 (unchanged; "..." = omitted).
// Alıntı: ui/src-tauri/src/surucu.rs, satır 1-9 ve 182-201 (değiştirilmedi).

//! Python sürücüsünü (ui/surucu.py) çalıştıran köprü.
//!
//! - Süreci başlatır: çalışma klasörü = işlem hattının BASE_DIR'i, PYTHONPATH = kod kökü.
//! - stdout'taki her JSON satırını arayüze olay olarak iletir (ui/src/model.ts → Olay).
//! - Arayüzün cevabını (devam / vazgec / tekrar / sonraki_hesap / durdur) stdin'e yazar.
//! - Durdur: süreç grubunun tamamını (ffmpeg, Whisper dahil) kapatır.
//! - stderr ayrıntılı günlüğe yazılır (_loglar/arayuz_surucu.log); son satırlar süreç beklenmedik biterse arayüze verilir.
//!
//! Anahtarlar yalnız alt sürecin ortamına GEMINI_API_KEY_1..N olarak verilir; hiçbir olaya, günlüğe ya da arayüze dönmez.

// ...

        python_ortami(&mut komut, yollar);
        komut
            .arg(self::betik(&yollar.kod, betik))
            .current_dir(&yollar.calisma)
            .env("PYTHONUNBUFFERED", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0); // Durdur'da ffmpeg/Whisper dahil bütün grup kapanır
        // Kabuktan miras kalan anahtarlar sızmasın; yalnız arayüzün verdiği hesaplar geçer.
        // (GOOGLE_API_KEY de: Google'ın SDK'sı ikisi birden varsa onu öne alabiliyor.)
        for (ad, _) in std::env::vars_os() {
            let a = ad.to_string_lossy();
            if a.starts_with("GEMINI_API_KEY") || a.starts_with("GOOGLE_API_KEY") {
                komut.env_remove(ad);
            }
        }
        for (i, a) in anahtarlar.iter().enumerate() {
            komut.env(format!("GEMINI_API_KEY_{}", i + 1), a);
        }
