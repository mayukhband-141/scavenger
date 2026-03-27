use sqlx::{Pool, Sqlite};

pub async fn infer_policy(pool: &Pool<Sqlite>, game_id: i64) -> String {
    let successful_codes: Vec<(String,)> = sqlx::query_as(
        "SELECT raw_code FROM codes c JOIN attempts a ON c.id = a.code_id WHERE c.game_id = ? AND a.outcome = 'PASS' LIMIT 10"
    ).bind(game_id).fetch_all(pool).await.unwrap_or_default();

    if successful_codes.is_empty() {
        // Check if we have many fails with UPPER_ONLY
        let fails: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM attempts a JOIN codes c ON a.code_id = c.id WHERE c.game_id = ? AND a.outcome = 'FAIL'"
        ).bind(game_id).fetch_one(pool).await.unwrap_or((0,));

        if fails.0 > 5 {
            // Too many fails, maybe try PRESERVE?
            // For now, keep UPPER_ONLY until we see a SUCCESS.
            return "UPPER_ONLY".to_string();
        }
        return "UPPER_ONLY".to_string();
    }

    let mut detected_preserve = false;
    for (raw,) in successful_codes {
        // If a successful code contains lowercase letters, it's highly likely case-sensitive or preferred as-is
        if raw.chars().any(|c| c.is_lowercase()) {
            detected_preserve = true;
            break;
        }

        // If it contains separators that usually get stripped but it worked...
        // that's harder to tell if they were REQUIRED.
    }

    if detected_preserve {
        "PRESERVE".to_string()
    } else {
        "UPPER_ONLY".to_string()
    }
}

pub async fn update_game_policy(pool: &Pool<Sqlite>, game_id: i64) -> Result<String, String> {
    let new_policy = infer_policy(pool, game_id).await;

    sqlx::query("UPDATE games SET normalization_policy = ? WHERE id = ?")
        .bind(&new_policy)
        .bind(game_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(new_policy)
}
