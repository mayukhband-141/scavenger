use sqlx::{Pool, Sqlite};

pub async fn run_migrations(pool: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
    // 1. Create tables if they don't exist
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS games (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            slug TEXT UNIQUE NOT NULL,
            icon_path TEXT,
            normalization_policy TEXT DEFAULT 'UPPER_ONLY'
        );

        CREATE TABLE IF NOT EXISTS codes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            game_id INTEGER NOT NULL,
            raw_code TEXT NOT NULL,
            normalized_code TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            source TEXT DEFAULT 'manual',
            heuristic_score REAL DEFAULT 0.0,
            FOREIGN KEY(game_id) REFERENCES games(id)
        );

        CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            game_id INTEGER NOT NULL,
            started_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            ended_at DATETIME,
            FOREIGN KEY(game_id) REFERENCES games(id)
        );

        CREATE TABLE IF NOT EXISTS attempts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER,
            code_id INTEGER NOT NULL,
            outcome TEXT NOT NULL, -- 'PASS', 'FAIL', 'SKIPPED'
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
            response_time_ms INTEGER,
            FOREIGN KEY(session_id) REFERENCES sessions(id),
            FOREIGN KEY(code_id) REFERENCES codes(id)
        );
        "#,
    )
    .execute(pool)
    .await?;

    // 2. Migration: Add normalization_policy to games if it doesn't exist
    let cols = sqlx::query("PRAGMA table_info(games)")
        .fetch_all(pool)
        .await?;
    let has_policy = cols.iter().any(|c| {
        use sqlx::Row;
        let name: String = c.get("name");
        name == "normalization_policy"
    });

    if !has_policy {
        sqlx::query("ALTER TABLE games ADD COLUMN normalization_policy TEXT DEFAULT 'UPPER_ONLY'")
            .execute(pool)
            .await?;
    }

    Ok(())
}
