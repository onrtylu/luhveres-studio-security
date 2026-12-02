# Excerpt from LUHVERES STUDIO 0.1.2 — ui/surucu.py, lines 521-549 (unchanged; "..." = omitted).
# Alıntı: ui/surucu.py, satır 521-549 (değiştirilmedi).

# Kullanıcı kararı (2026-11-18): bitince dosyalar videonun yanındaki "<video>_LUHVERES/" klasörüne çıkar.
# Ara dosyalar (ses, harita, önizleme, plan, günlük) çalışma klasöründe kalır.
# bizim: bu koşuda teslime yazılan dosyalar; geri: teslim yolu → (önbellek yolu, kimlik): yarıda kalırsa geri taşınır
_TESLIM: Dict[str, Any] = {"klasor": None, "yeni": False, "bizim": [], "geri": {}}
_YAKALANAN: Dict[str, Any] = {"ham_plan": None, "depo_ozet": None}


def teslim_klasoru(video: Path) -> Path:
    """<video klasörü>/<ad>_LUHVERES; doluysa _2, _3… (eski sonuçların üzerine yazılmaz).
    Video klasörüne yazılamıyorsa (salt okunur disk, kamera kartı) ~/Movies/LUHVERES/ altına."""
    def ilk_bos(kok: Path) -> Path:
        aday, n = kok / ("%s_LUHVERES" % video.stem), 2
        while aday.exists() and any(aday.iterdir()):
            aday, n = kok / ("%s_LUHVERES_%d" % (video.stem, n)), n + 1
        return aday

    for kok in (video.parent, Path.home() / "Movies" / "LUHVERES"):
        aday = ilk_bos(kok)
        try:
            yeni = not aday.exists()
            aday.mkdir(parents=True, exist_ok=True)
            deneme = aday / ".yazma_denemesi"
            deneme.write_text("", encoding="utf-8")
            deneme.unlink()
            _TESLIM.update(klasor=aday, yeni=yeni, bizim=[], geri={})
            return aday
        except OSError:
            continue
    raise Basarisiz("hazirlik", _m("Sonuçların yazılacağı bir klasör açılamadı.", "Couldn't create a folder for the results."))
