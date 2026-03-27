use crate::db::DbState;
use crate::state::AppState;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{Shortcut, ShortcutEvent, ShortcutState};

#[derive(Clone, serde::Serialize)]
struct CodeUpdate {
    code: String,
}

pub fn handle_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        let shortcut_str = shortcut.to_string();

        // Match string representation for now, or use ID if registered carefully
        // Standardize: "Ctrl+Shift+Up", "Ctrl+Shift+Down"

        // We need to spawn async to do DB work
        let app_handle = app.clone();

        tauri::async_runtime::spawn(async move {
            let state = app_handle.state::<AppState>();
            let db_state = app_handle.state::<DbState>();

            let active_game = *state.active_game_id.lock().unwrap();
            let current_code = *state.current_code_id.lock().unwrap();

            if let (Some(game_id), Some(code_id)) = (active_game, current_code) {
                let policy = state.current_policy.lock().unwrap().clone();
                // Look up action from dynamic map
                let action = state.hotkey_map.lock().unwrap().get(&shortcut_str).cloned();

                if let Some(action) = action {
                    match action {
                        crate::state::Action::Reset => {
                            // RESET/RE-COPY
                            let code: Option<(String,)> =
                                sqlx::query_as("SELECT raw_code FROM codes WHERE id = ?")
                                    .bind(code_id)
                                    .fetch_optional(&db_state.pool)
                                    .await
                                    .unwrap_or(None);
                            if let Some((raw,)) = code {
                                let normalized =
                                    crate::core_logic::normalization::normalize_code(&raw, &policy);
                                let _ = app_handle.clipboard().write_text(normalized.clone());
                                let _ = app_handle
                                    .emit("code-updated", CodeUpdate { code: normalized });
                            }
                        }
                        _ => {
                            let outcome = match action {
                                crate::state::Action::Pass => "PASS",
                                crate::state::Action::Fail => "FAIL",
                                crate::state::Action::Skip => "SKIPPED",
                                _ => unreachable!(),
                            };

                            // 1. Record Result
                            let _ = sqlx::query(
                                "INSERT INTO attempts (code_id, outcome) VALUES (?, ?)",
                            )
                            .bind(code_id)
                            .bind(outcome)
                            .execute(&db_state.pool)
                            .await;

                            // 2. Learning: If PASS, evaluate if we should change policy
                            if outcome == "PASS" {
                                if let Ok(new_policy) =
                                    crate::ranking::learning::update_game_policy(
                                        &db_state.pool,
                                        game_id,
                                    )
                                    .await
                                {
                                    *state.current_policy.lock().unwrap() = new_policy;
                                }
                            }

                            // 3. Fetch Next Code
                            let next_code =
                                crate::ranking::heuristics::get_best_code(&db_state.pool, game_id)
                                    .await
                                    .unwrap_or(None);

                            if let Some((new_id, new_raw)) = next_code {
                                *state.current_code_id.lock().unwrap() = Some(new_id);
                                let normalized = crate::core_logic::normalization::normalize_code(
                                    &new_raw, &policy,
                                );
                                let _ = app_handle.clipboard().write_text(normalized.clone());
                                let _ = app_handle
                                    .emit("code-updated", CodeUpdate { code: normalized });
                            }
                        }
                    }
                }
            } else {
                println!("No active session or code.");
            }
        });
    }
}
