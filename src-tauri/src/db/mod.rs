use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::fs;
// use std::path::PathBuf;
use tauri::Manager;

pub mod schema;

pub struct DbState {
    pub pool: Pool<Sqlite>,
}

pub async fn init_db(app_handle: &tauri::AppHandle) -> Result<Pool<Sqlite>, String> {
    let app_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    if !app_dir.exists() {
        fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    }

    let db_path = app_dir.join("scavenger.db");
    let db_url = format!("sqlite://{}", db_path.to_string_lossy());

    // Create the database file if it doesn't exist
    if !db_path.exists() {
        fs::File::create(&db_path).map_err(|e| e.to_string())?;
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .map_err(|e| e.to_string())?;

    schema::run_migrations(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(pool)
}
