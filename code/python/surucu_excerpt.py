# Excerpt from LUHVERES STUDIO 0.5.0 — ui/surucu_istek.py, lines 36-51, and ui/surucu_teslim.py, lines 19-23 and 34-70 (unchanged; "..." = omitted).
# Alıntı: ui/surucu_istek.py, satır 36-51 ve ui/surucu_teslim.py, satır 19-23 ve 34-70 (değiştirilmedi).

# Araçların teslim klasörü adı: <video>_LUHVERES_<araç> (kullanıcı isteği 6 Ara: aynı videoya birkaç araç
# çalışınca klasörler karışmasın). Ek arayüz dilinde (kullanıcı isteği 6 Ara: "arayüz hangi dildeyse ona göre");
# Türkçede araçların ekrandaki adları. Dosya adları (_clips.xml, .srt…) dilden bağımsız kalır. Studio'nunki
# <video>_LUHVERES kalır.
ARAC_KLASOR_EKI = {
    "tr": {"sessizlik": "_sessizlik_kesici", "altyazi": "_yazıya_dökme", "kare": "_kare_hızı", "ses": "_ses_temizleme",
           "podcast": "_podcast"},
    "en": {"sessizlik": "_silence_cut", "altyazi": "_transcript", "kare": "_frame_rate", "ses": "_clean_audio",
           "podcast": "_podcast"},
}


def arac_klasor_eki(arac: str, dil: Optional[str] = None) -> str:
    """Toolbox aracının teslim klasörü eki, arayüz dilinde (dil verilmezse isteğin dili; bilinmiyorsa Türkçe)."""
    d = dil or _DIL["dil"]
    return ARAC_KLASOR_EKI["en" if d == "en" else "tr"][arac]

# ...

# Kullanıcı kararı (2026-11-18): bitince dosyalar videonun yanındaki "<video>_LUHVERES/" klasörüne çıkar.
# Ara dosyalar (ses, harita, önizleme, plan, günlük) çalışma klasöründe kalır.
# bizim: bu koşuda teslime yazılan dosyalar; geri: teslim yolu → (önbellek yolu, kimlik): yarıda kalırsa geri taşınır
_TESLIM: Dict[str, Any] = {"klasor": None, "yeni": False, "bizim": [], "geri": {}}
_YAKALANAN: Dict[str, Any] = {"ham_plan": None, "depo_ozet": None}

# ...

def teslim_klasoru(video: Path, cikti: Optional[Path] = None, ek: str = "") -> Path:
    """<kök>/<ad>_LUHVERES<ek>; doluysa _2, _3… (eski sonuçların üzerine yazılmaz). ek: Toolbox aracının adı
    (ARAC_KLASOR_EKI, ör. "_transcript"); Studio'da boş. Kök: kullanıcının seçtiği çıktı
    klasörü (Ayarlar → Çıktı klasörü, 0.2.0 F1), yoksa videonun klasörü. Seçilen klasöre ulaşılamıyorsa (disk takılı
    değil, yazılamıyor) uyarı olayı + videonun yanı; oraya da yazılamıyorsa (salt okunur disk, kamera kartı)
    ~/Movies/LUHVERES/ altına."""
    ad = emojisiz_ad("%s_LUHVERES%s" % (video.stem, ek))

    def ilk_bos(kok: Path) -> Path:
        aday, n = kok / ad, 2
        while aday.exists() and any(aday.iterdir()):
            aday, n = kok / ("%s_%d" % (ad, n)), n + 1
        return aday

    kokler = ([cikti] if cikti else []) + [video.parent, Path.home() / "Movies" / "LUHVERES"]
    for kok in kokler:
        # Seçilen klasör AÇILMAZ: takılı olmayan diskin yolu (/Volumes/SSD/...) başka yerde sahte klasör olmasın
        if kok is cikti and not cikti.is_dir():
            continue
        aday = ilk_bos(kok)
        try:
            yeni = not aday.exists()
            aday.mkdir(parents=kok is not cikti, exist_ok=True)
            deneme = aday / ".yazma_denemesi"
            deneme.write_text("", encoding="utf-8")
            deneme.unlink()
        except OSError:
            continue
        _TESLIM.update(klasor=aday, yeni=yeni, bizim=[], geri={})
        if cikti and kok is not cikti:
            print("çıktı klasörüne ulaşılamadı: %s → %s" % (cikti, aday), file=sys.stderr, flush=True)
            olay(tur="uyari", adim="hazirlik", mesaj=_m(
                "Seçtiğiniz çıktı klasörüne ulaşılamadı (%s; disk takılı mı?). Sonuçlar şuraya yazılıyor: %s",
                "Your chosen output folder isn't reachable (%s; is the drive connected?). Results are going to: %s",
            ) % (cikti, aday))
        return aday
    raise Basarisiz("hazirlik", _m("Sonuçların yazılacağı bir klasör açılamadı.", "Couldn't create a folder for the results."))
