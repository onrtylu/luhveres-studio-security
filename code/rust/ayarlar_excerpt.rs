// Excerpt from LUHVERES STUDIO 0.1.2 — ui/src-tauri/src/ayarlar.rs, lines 36-39 and 59-61 (unchanged; "..." = omitted).
// Alıntı: ui/src-tauri/src/ayarlar.rs, satır 36-39 ve 59-61 (değiştirilmedi).

pub fn uygulama_klasoru() -> PathBuf {
    let ev = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"));
    ev.join("Library/Application Support/studio.luhveres.arayuz")
}

// ...

pub fn varsayilan_onbellek() -> PathBuf {
    uygulama_klasoru().join("calisma")
}
