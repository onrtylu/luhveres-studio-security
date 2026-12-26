# LUHVERES STUDIO: Where your key and your videos go

**English** · [Türkçe](BENIOKU.md)

The editing engine of LUHVERES STUDIO is closed source. The code that touches your Gemini API key and your videos is published here so that anyone can read it. The files come **unchanged** from the source code of version 0.5.0. Code comments are in Turkish.

## In short

- **Your Gemini API key** stays in your Mac's own password vault (Keychain). It goes only to Google, **never to us**.
- **Your videos** stay on your Mac. For the edit plan, only a **low-resolution (360p) copy** of the video and the transcript go to Google Gemini, **with your own key**.
- **We** (LUHVERES) receive only your **license key** and a **random device id**.
- There are **no** ads, analytics or usage tracking (telemetry).

## Table: what, where, who sees it

| What | Where it stays / where it goes | Does LUHVERES see it? | Code | How to check it yourself |
|---|---|---|---|---|
| **Your Gemini API key** | In your Mac's Keychain (label `LUHVERES_STUDIO_Gemini`). During an edit, only that job's process receives it, and passes it to Google's official library. It is never written to a file or log; the app only ever shows it masked. | **No** | [`anahtar.rs`](code/rust/anahtar.rs), [`surucu_excerpt.rs`](code/rust/surucu_excerpt.rs), [`gemini_client_excerpt.py`](code/python/gemini_client_excerpt.py) | Open the "Keychain Access" app and search for `LUHVERES`. |
| **Your original video** | On your Mac, where you put it. It is never uploaded. | **No** | — | A network monitor shows no large upload of it (see below). |
| **360p copy of the video + transcript** | Goes to Google Gemini **with your key** for the edit plan (set protection also sends short clips cut from this copy). It is deleted from Google once the answer arrives; if deletion fails, Google deletes it automatically within 48 hours. | **No** | [`gemini_client_excerpt.py`](code/python/gemini_client_excerpt.py) | Check your own usage in Google AI Studio. |
| **Audio cleanup, transcription (Whisper), cutting, video output** | Runs entirely on your Mac. | **No** | — | — |
| **Results** (Premiere XML, DaVinci `.otio`, Final Cut `.fcpxml`, video, subtitles) | A `<video name>_LUHVERES` folder next to your video, or inside the folder you pick in Settings → Output folder (from 0.2.0). Toolbox tools add their name (for example `_LUHVERES_transcript`). If the chosen folder can't be reached, the folder next to the video is used; if that can't be written either, `Movies/LUHVERES`. Existing results are never overwritten. | **No** | [`surucu_excerpt.py`](code/python/surucu_excerpt.py) | Open the folder in Finder. |
| **Intermediate files and logs** | `~/Library/Application Support/studio.luhveres.arayuz/calisma` (you can move it to another drive in Settings → Cache). | **No** | [`ayarlar_excerpt.rs`](code/rust/ayarlar_excerpt.rs) | In Finder: Go → Go to Folder… and paste the path. |
| **License key + device id** | Checked with the LUHVERES license server when the app opens. The device id is generated **at random** on first launch. It is **not** your serial number, user name, computer name or any hardware id. | **Yes**, only these two | [`lisans_excerpt.rs`](code/rust/lisans_excerpt.rs) | See the `LUHVERES_STUDIO_Cihaz` entry in Keychain Access. |
| **Update check** | On launch the app reads `luhveres.com/latest.json`. No data is sent. | Only standard request data (such as the IP address any website sees) | [`guncelleme.rs`](code/rust/guncelleme.rs) | — |
| **In-app update** (from 0.1.1) | Only if you choose "Update now": the new version is downloaded from `indir.luhveres.com`. The app installs it only if it carries LUHVERES's signature (the public half of the key is built into the app); otherwise it refuses. Your keys, license, settings and models stay where they are. | Only standard request data | [`guncelleme.rs`](code/rust/guncelleme.rs) (`kur`) | The download page lists each file's SHA-256. |
| **DaVinci Resolve color script** (from 0.1.2) | Only if you press "Install DaVinci script" on the Results screen: one file, `LUHVERES.lua`, is copied into DaVinci's own scripts folder (`~/Library/Application Support/Blackmagic Design/DaVinci Resolve/Fusion/Scripts/Utility/`). No other DaVinci file is touched. The script runs only when you pick it in DaVinci (Workspace → Scripts); it only reads the markers of the open timeline and sets clip colors. It opens no files and makes no network connections. | **No** | [`davinci.rs`](code/rust/davinci.rs), [`LUHVERES.lua`](code/davinci/LUHVERES.lua) | Open that folder in Finder; the script is plain text. |
| **AI models** (Whisper, audio cleanup) | Downloaded from Hugging Face on first use. This is only a file download; none of your data is sent. The models for telling speakers apart and for Quick cleanup come inside the app and are not downloaded. | **No** | — | — |
| **"Report a problem" email** | Sent only if you send it, from your own mail app. It contains the version, interface language, processor and memory. No key, file path or video name. | Only if you send it | [`destek_excerpt.ts`](code/ui/destek_excerpt.ts) | You see the email's content before sending it. |

## An honest note about Google's terms

What goes to Gemini goes **through your Google account** and is covered by Google's terms. Google says it may use content sent through the **free** Gemini API to improve its products; it does not do so for paid use. This is outside our control. If your videos are sensitive, read Google's current terms: [ai.google.dev/gemini-api/terms](https://ai.google.dev/gemini-api/terms).

## Is this the code of the app I downloaded?

The app is distributed compiled, so this code alone cannot prove that it matches the file you downloaded. We say that openly. But you can check what we claim yourself:

1. **Where is your key?** Open Keychain Access and search for `LUHVERES`. Your Gemini key, your license and your device id appear there as separate entries.
2. **Where does the app connect?** Install a free network monitor such as [LuLu](https://objective-see.org/products/lulu.html). You will see that the app connects only to:
   - Google (`generativelanguage.googleapis.com`)
   - LUHVERES (`luhveres.com` and the license server `giwftyfogfyegqlqnhks.supabase.co`)
   - Hugging Face (only while downloading models)

If you see anything that doesn't match, write to us: hello@luhveres.com

## What's not here

The editing engine, editing rules and AI instructions (prompts) are closed source and are not in this repository.

---

© 2026 LUHVERES. Published for review only; all rights reserved.
