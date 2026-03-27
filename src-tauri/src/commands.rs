use crate::db::DbState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Game {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub icon_path: Option<String>,
    pub normalization_policy: String,
}

#[tauri::command]
pub async fn get_games(state: State<'_, DbState>) -> Result<Vec<Game>, String> {
    let games = sqlx::query_as::<_, Game>(
        "SELECT id, name, slug, icon_path, normalization_policy FROM games ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(games)
}

use crate::core_logic::normalization::normalize_code;
use crate::state::AppState;
use tauri_plugin_clipboard_manager::ClipboardExt;

#[tauri::command]
pub async fn start_session(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    db: State<'_, DbState>,
    game_id: i64,
) -> Result<(), String> {
    // Fetch game policy
    let game: (String,) = sqlx::query_as("SELECT normalization_policy FROM games WHERE id = ?")
        .bind(game_id)
        .fetch_one(&db.pool)
        .await
        .map_err(|e| e.to_string())?;

    *state.current_policy.lock().unwrap() = game.0.clone();
    *state.active_game_id.lock().unwrap() = Some(game_id);

    // Auto-copy first code
    let next_code = crate::ranking::heuristics::get_best_code(&db.pool, game_id)
        .await
        .map_err(|e| e.to_string())?;

    if let Some((id, raw)) = next_code {
        *state.current_code_id.lock().unwrap() = Some(id);
        let normalized = normalize_code(&raw, &game.0);
        app.clipboard()
            .write_text(normalized)
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[derive(Serialize)]
pub struct SessionStats {
    pub pass: i64,
    pub fail: i64,
    pub skip: i64,
}

#[tauri::command]
pub async fn get_current_code(
    state: State<'_, AppState>,
    db: State<'_, DbState>,
) -> Result<Option<String>, String> {
    let current_id = *state.current_code_id.lock().unwrap();
    let policy = state.current_policy.lock().unwrap().clone();

    if let Some(id) = current_id {
        let code: Option<(String,)> = sqlx::query_as("SELECT raw_code FROM codes WHERE id = ?")
            .bind(id)
            .fetch_optional(&db.pool)
            .await
            .map_err(|e| e.to_string())?;

        Ok(code.map(|c| normalize_code(&c.0, &policy)))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub async fn get_session_stats(
    state: State<'_, AppState>,
    db: State<'_, DbState>,
) -> Result<SessionStats, String> {
    let game_id = *state.active_game_id.lock().unwrap();
    if let Some(gid) = game_id {
        // Count for all codes of this game
        let pass: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM attempts a JOIN codes c ON a.code_id = c.id WHERE c.game_id = ? AND outcome = 'PASS'")
            .bind(gid)
            .fetch_one(&db.pool).await.map_err(|e| e.to_string())?;
        let fail: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM attempts a JOIN codes c ON a.code_id = c.id WHERE c.game_id = ? AND outcome = 'FAIL'")
            .bind(gid)
            .fetch_one(&db.pool).await.map_err(|e| e.to_string())?;
        let skip: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM attempts a JOIN codes c ON a.code_id = c.id WHERE c.game_id = ? AND outcome = 'SKIPPED'")
            .bind(gid)
            .fetch_one(&db.pool).await.map_err(|e| e.to_string())?;

        Ok(SessionStats {
            pass: pass.0,
            fail: fail.0,
            skip: skip.0,
        })
    } else {
        Ok(SessionStats {
            pass: 0,
            fail: 0,
            skip: 0,
        })
    }
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AttemptHistory {
    pub id: i64,
    pub game_name: String,
    pub raw_code: String,
    pub outcome: String,
    pub timestamp: String,
}

#[tauri::command]
pub async fn get_attempt_history(db: State<'_, DbState>) -> Result<Vec<AttemptHistory>, String> {
    let history = sqlx::query_as::<_, AttemptHistory>(
        r#"
        SELECT 
            a.id, 
            g.name as game_name, 
            c.raw_code, 
            a.outcome, 
            a.timestamp
        FROM attempts a
        JOIN codes c ON a.code_id = c.id
        JOIN games g ON c.game_id = g.id
        ORDER BY a.timestamp DESC
        LIMIT 50
        "#,
    )
    .fetch_all(&db.pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(history)
}

#[tauri::command]
pub async fn seed_games(state: State<'_, DbState>) -> Result<(), String> {
    // Basic seed for development
    let games = vec![
        ("Genshin Impact", "genshin-impact", "UPPER_ONLY"),
        ("Honkai: Star Rail", "honkai-star-rail", "UPPER_ONLY"),
        ("Zenless Zone Zero", "zenless-zone-zero", "UPPER_ONLY"),
        ("Wuthering Waves", "wuthering-waves", "PRESERVE"),
        ("Tower of Fantasy", "tower-of-fantasy", "UPPER_ONLY"),
    ];

    for (name, slug, policy) in games {
        let _result = sqlx::query("INSERT INTO games (name, slug, normalization_policy) VALUES (?, ?, ?) ON CONFLICT(slug) DO NOTHING RETURNING id")
            .bind(name)
            .bind(slug)
            .bind(policy)
            .fetch_optional(&state.pool)
            .await
            .map_err(|e| e.to_string())?;
    }

    // Force seed some codes for testing
    let test_codes = vec![
        (1, "GENSHIN 2025"),
        (1, "FREE_PRIMOS"),
        (1, "STARRAIL-GIFT"),
    ];

    for (game_id, raw) in test_codes {
        let norm = normalize_code(raw, "UPPER_ONLY");
        let _ = sqlx::query("INSERT INTO codes (game_id, raw_code, normalized_code) VALUES (?, ?, ?) ON CONFLICT DO NOTHING")
            .bind(game_id)
            .bind(raw)
            .bind(norm)
            .execute(&state.pool)
            .await;
    }

    Ok(())
}
