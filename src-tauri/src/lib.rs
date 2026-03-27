use std::str::FromStr;
use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod commands;
mod core_logic;
mod db;
mod ranking;
mod shortcuts;
mod state;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(shortcuts::handle_shortcut)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let handle = app.handle().clone();
            handle.manage(state::AppState::new());

            tauri::async_runtime::block_on(async move {
                // 1. Init DB
                let pool = db::init_db(&handle).await.expect("failed to init db");
                handle.manage(db::DbState { pool });

                // 2. Load Settings & Register Shortcuts
                use tauri_plugin_store::StoreBuilder;
                let store = StoreBuilder::new(&handle, "settings.json")
                    .build()
                    .expect("failed to build store");
                let mut hotkeys = std::collections::HashMap::new();

                if let Some(saved) = store.get("hotkeys") {
                    // Try to parse saved keys
                    if let Ok(map) =
                        serde_json::from_value::<std::collections::HashMap<String, String>>(saved)
                    {
                        let state = handle.state::<state::AppState>();
                        let mut hmap = state.hotkey_map.lock().unwrap();
                        hmap.clear();

                        if let Some(key) = map.get("pass") {
                            hmap.insert(key.clone(), state::Action::Pass);
                            hotkeys.insert(key.clone(), "pass");
                        }
                        if let Some(key) = map.get("fail") {
                            hmap.insert(key.clone(), state::Action::Fail);
                            hotkeys.insert(key.clone(), "fail");
                        }
                        if let Some(key) = map.get("skip") {
                            hmap.insert(key.clone(), state::Action::Skip);
                            hotkeys.insert(key.clone(), "skip");
                        }
                        if let Some(key) = map.get("reset") {
                            hmap.insert(key.clone(), state::Action::Reset);
                            hotkeys.insert(key.clone(), "reset");
                        }
                    }
                }

                if hotkeys.is_empty() {
                    let _ = handle.global_shortcut().register("Ctrl+Shift+Up");
                    let _ = handle.global_shortcut().register("Ctrl+Shift+Down");
                    let _ = handle.global_shortcut().register("Ctrl+Shift+Left");
                    let _ = handle.global_shortcut().register("Ctrl+Shift+Right");
                } else {
                    for (key, _) in hotkeys {
                        if let Ok(s) = Shortcut::from_str(&key) {
                            let _ = handle.global_shortcut().register(s);
                        }
                    }
                }
            });
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_games,
            commands::seed_games,
            commands::start_session,
            commands::get_current_code,
            commands::get_session_stats,
            commands::get_attempt_history
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
