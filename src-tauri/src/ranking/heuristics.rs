use sqlx::{Pool, Sqlite};

pub async fn get_best_code(
    pool: &Pool<Sqlite>,
    game_id: i64,
) -> Result<Option<(i64, String)>, String> {
    // Phase 3: Rule-Based Ranking Query
    // We want codes for this game, ordered by a calculated heuristic.
    // For now, we'll use a SQL-level calculation for efficiency.

    // Formula: (Successes / Total) * 0.7 + (1.0 / (AgeInDays + 1)) * 0.3
    // Handling Total=0 with a COALESCE/NULLIF

    let query = r#"
        SELECT 
            c.id, 
            c.raw_code,
            (
                COALESCE(
                    CAST(SUM(CASE WHEN a.outcome = 'PASS' THEN 1 ELSE 0 END) AS FLOAT) / 
                    NULLIF(COUNT(a.id), 0), 
                    0.5
                ) * 0.7 +
                (1.0 / (JULIANDAY('now') - JULIANDAY(c.created_at) + 1.0)) * 0.3
            ) as heuristic_score
        FROM codes c
        LEFT JOIN attempts a ON c.id = a.code_id
        WHERE c.game_id = ?
        GROUP BY c.id
        ORDER BY heuristic_score DESC
        LIMIT 1
    "#;

    let result: Option<(i64, String)> = sqlx::query_as(query)
        .bind(game_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(result)
}
