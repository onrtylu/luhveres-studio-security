# Excerpt from LUHVERES STUDIO 0.1.2 — core/ai_agent/gemini_client.py, lines 366-376, 434-439, 449-456 (unchanged; "..." = omitted).
# Alıntı: core/ai_agent/gemini_client.py, satır 366-376, 434-439, 449-456 (değiştirilmedi).
#
# `key` = the user's own Gemini API key (read from the GEMINI_API_KEY_1..N environment variables that the app sets
# only for this process, see code/rust/surucu_excerpt.rs). It is passed only to Google's official SDK (google-genai).
# `proxy_video_path` = a 360p low-resolution copy of the video made on the Mac; `prompt` = instructions + transcript.

    for idx, key in enumerate(keys):
        client = None
        uploaded = None
        gecici_yol = None
        try:
            client = genai.Client(api_key=key)
            yuklenecek_yol, gecici_yol = _ascii_guvenli_kopya(proxy_video_path)
            if gecici_yol is not None:
                print(f"   🔤 Dosya adı ASCII değil, geçici güvenli isimle yükleniyor: {yuklenecek_yol.name}")
            uploaded = client.files.upload(file=str(yuklenecek_yol))

            # ...
            # cleanup uploaded file
            try:
                client.files.delete(name=uploaded.name)
            except Exception:
                logger.exception("Yakalanan hata (logger.exception ile loglandı)")
                pass
        # ...
            continue
        finally:
            # best-effort cleanup
            try:
                if uploaded is not None and client is not None:
                    client.files.delete(name=uploaded.name)
            except Exception:
                logger.exception("Yakalanan hata (logger.exception ile loglandı)")
