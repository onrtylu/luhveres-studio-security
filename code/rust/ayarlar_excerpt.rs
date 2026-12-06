// Excerpt from LUHVERES STUDIO 0.2.0 — ui/src-tauri/src/ayarlar.rs, lines 42-45 and 65-67 (unchanged; "..." = omitted).
// Alıntı: ui/src-tauri/src/ayarlar.rs, satır 42-45 ve 65-67 (değiştirilmedi).

pub fn uygulama_klasoru() -> PathBuf {
    let ev = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"));
    ev.join("Library/Application Support/studio.luhveres.arayuz")
}

// ...

pub fn varsayilan_onbellek() -> PathBuf {
    uygulama_klasoru().join("calisma")
}
