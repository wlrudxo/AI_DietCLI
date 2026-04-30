use sea_orm::{Database, DatabaseConnection, DbErr};
use std::fs;
use std::path::PathBuf;

pub mod models;
pub mod schema;
pub mod sync;

const APP_DIR_NAME: &str = "ai_diet";

/// Get the application data directory path
/// Returns: %APPDATA%/ai_diet on Windows, ~/.local/share/ai_diet on Linux, ~/Library/Application Support/ai_diet on macOS
pub fn get_app_data_dir() -> Result<PathBuf, String> {
    let data_dir = dirs::data_dir().ok_or("Failed to get system data directory")?;

    let app_dir = data_dir.join(APP_DIR_NAME);

    Ok(app_dir)
}

fn get_legacy_app_data_dir() -> Result<PathBuf, String> {
    let data_dir = dirs::data_dir().ok_or("Failed to get system data directory")?;
    Ok(data_dir.join(format!("{}_v2", APP_DIR_NAME)))
}

fn get_legacy_db_path() -> Result<PathBuf, String> {
    let app_dir = get_legacy_app_data_dir()?;
    Ok(app_dir.join("ai_diet.db"))
}

fn get_legacy_config_path() -> Result<PathBuf, String> {
    let app_dir = get_legacy_app_data_dir()?;
    Ok(app_dir.join("config.json"))
}

/// Get the database file path in AppData
/// Returns: %APPDATA%/ai_diet/ai_diet.db
pub fn get_db_path() -> Result<PathBuf, String> {
    let app_dir = get_app_data_dir()?;
    Ok(app_dir.join("ai_diet.db"))
}

/// Get the config file path in AppData
pub fn get_config_path() -> Result<PathBuf, String> {
    let app_dir = get_app_data_dir()?;
    Ok(app_dir.join("config.json"))
}

/// Get the old database path (project root)
/// This is used for migration from old location to AppData
fn get_old_db_path() -> PathBuf {
    // Tauri dev mode runs from src-tauri directory
    // Go up one level to project root
    let mut path = std::env::current_dir().expect("Failed to get current directory");
    path.push(".."); // Go to project root
    path.join("ai_diet.db")
}

fn migrate_legacy_app_data_dir() -> Result<bool, String> {
    let legacy_dir = get_legacy_app_data_dir()?;
    let new_dir = get_app_data_dir()?;

    if !legacy_dir.exists() || new_dir.exists() {
        return Ok(false);
    }

    fs::rename(&legacy_dir, &new_dir).map_err(|e| {
        format!(
            "Failed to migrate app data directory from {} to {}: {}",
            legacy_dir.display(),
            new_dir.display(),
            e
        )
    })?;

    println!(
        "✅ Migrated app data directory from {} to {}",
        legacy_dir.display(),
        new_dir.display()
    );

    Ok(true)
}

fn migrate_legacy_runtime_files() -> Result<bool, String> {
    let legacy_dir = get_legacy_app_data_dir()?;
    if !legacy_dir.exists() {
        return Ok(false);
    }

    let new_dir = get_app_data_dir()?;
    if !new_dir.exists() {
        return Ok(false);
    }

    let legacy_db_path = get_legacy_db_path()?;
    let new_db_path = get_db_path()?;
    let legacy_config_path = get_legacy_config_path()?;
    let new_config_path = get_config_path()?;

    let mut migrated = false;

    if legacy_db_path.exists() && !new_db_path.exists() {
        fs::copy(&legacy_db_path, &new_db_path).map_err(|e| {
            format!(
                "Failed to migrate database from {} to {}: {}",
                legacy_db_path.display(),
                new_db_path.display(),
                e
            )
        })?;
        println!(
            "✅ Migrated database from {} to {}",
            legacy_db_path.display(),
            new_db_path.display()
        );
        migrated = true;
    }

    if legacy_config_path.exists() && !new_config_path.exists() {
        fs::copy(&legacy_config_path, &new_config_path).map_err(|e| {
            format!(
                "Failed to migrate config from {} to {}: {}",
                legacy_config_path.display(),
                new_config_path.display(),
                e
            )
        })?;
        println!(
            "✅ Migrated config from {} to {}",
            legacy_config_path.display(),
            new_config_path.display()
        );
        migrated = true;
    }

    Ok(migrated)
}

/// Migrate old database from project root to AppData
/// If old DB exists and new DB doesn't, copy it
fn migrate_old_db() -> Result<bool, String> {
    let old_db_path = get_old_db_path();
    let new_db_path = get_db_path()?;
    let legacy_db_path = get_legacy_db_path()?;

    // Only fall back to the project-root database when neither AppData database exists.
    if old_db_path.exists() && !new_db_path.exists() && !legacy_db_path.exists() {
        println!(
            "🔄 Migrating database from {} to {}",
            old_db_path.display(),
            new_db_path.display()
        );

        fs::copy(&old_db_path, &new_db_path)
            .map_err(|e| format!("Failed to migrate database: {}", e))?;

        println!("✅ Database migrated successfully");
        return Ok(true);
    }

    Ok(false)
}

/// Initialize database connection
///
/// Connects to SQLite database at AppData/ai_diet/ai_diet.db
/// Creates the file if it doesn't exist (mode=rwc)
/// Migrates old database from project root if it exists
pub async fn init_db() -> Result<DatabaseConnection, DbErr> {
    // Debug: Print current working directory
    let current_dir = std::env::current_dir().expect("Failed to get current directory");
    println!("🔍 Current working directory: {}", current_dir.display());

    migrate_legacy_app_data_dir()
        .map_err(|e| DbErr::Custom(format!("Failed to migrate legacy app data: {}", e)))?;

    // Get AppData directory path
    let app_dir = get_app_data_dir()
        .map_err(|e| DbErr::Custom(format!("Failed to get app data directory: {}", e)))?;

    println!("🔍 Application data directory: {}", app_dir.display());

    // Ensure AppData directory exists
    if !app_dir.exists() {
        fs::create_dir_all(&app_dir)
            .map_err(|e| DbErr::Custom(format!("Failed to create app data directory: {}", e)))?;
        println!("📁 Created app data directory: {}", app_dir.display());
    }

    migrate_legacy_runtime_files()
        .map_err(|e| DbErr::Custom(format!("Failed to migrate legacy runtime files: {}", e)))?;

    // Get database file path
    let db_path =
        get_db_path().map_err(|e| DbErr::Custom(format!("Failed to get database path: {}", e)))?;

    println!("🔍 Database path: {}", db_path.display());

    // Migrate old database if it exists
    migrate_old_db()
        .map_err(|e| DbErr::Custom(format!("Failed to migrate old database: {}", e)))?;

    // Ensure DB file is writable (Windows can mark copied files as read-only)
    if db_path.exists() {
        if let Ok(metadata) = fs::metadata(&db_path) {
            let mut perms = metadata.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                if let Err(err) = fs::set_permissions(&db_path, perms) {
                    println!("⚠️ Failed to clear read-only flag: {}", err);
                } else {
                    println!("✅ Cleared read-only flag on database file");
                }
            }
        }
    }

    // Build SQLite connection URL
    // Use absolute path with mode=rwc (read-write-create)
    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
    println!("🔍 Database URL: {}", db_url);

    // Connect to database
    let db = Database::connect(&db_url).await?;

    println!("✅ Database connected successfully");

    // Initialize database schema (create tables if they don't exist)
    schema::init_schema(&db).await?;

    Ok(db)
}

/// Initialize database connection at an explicit path or the default AppData path.
/// This is used by non-Tauri entry points such as the Rust CLI.
pub async fn init_db_at_path(db_path_override: Option<PathBuf>) -> Result<DatabaseConnection, DbErr> {
    let db_path = match db_path_override {
        Some(path) => path,
        None => get_db_path()
            .map_err(|e| DbErr::Custom(format!("Failed to get database path: {}", e)))?,
    };

    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            DbErr::Custom(format!(
                "Failed to create database directory {}: {}",
                parent.display(),
                e
            ))
        })?;
    }

    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
    let db = Database::connect(&db_url).await?;
    schema::init_schema(&db).await?;

    Ok(db)
}

/// Connect to an existing database without creating or mutating it.
/// Read-only CLI commands use this so reads do not update the DB mtime.
pub async fn connect_db_read_only_at_path(
    db_path_override: Option<PathBuf>,
) -> Result<DatabaseConnection, DbErr> {
    let db_path = match db_path_override {
        Some(path) => path,
        None => get_db_path()
            .map_err(|e| DbErr::Custom(format!("Failed to get database path: {}", e)))?,
    };

    if !db_path.exists() {
        return Err(DbErr::Custom(format!(
            "Database does not exist: {}",
            db_path.display()
        )));
    }

    let db_url = format!("sqlite://{}?mode=ro", db_path.display());
    Database::connect(&db_url).await
}
