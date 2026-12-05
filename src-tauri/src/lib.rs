//! Spotiform backend. Owns auth, tokens, network and the database.
//! The UI can only reach functions registered in `invoke_handler` and allowed in
//! `capabilities/default.json`. See guardrails/03_Backend_And_Database.md.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("failed to start Spotiform");
}
