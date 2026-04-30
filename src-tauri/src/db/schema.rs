// Database schema initialization
// Creates all tables if they don't exist

use sea_orm::{ConnectionTrait, DatabaseConnection, DbErr, Statement};

fn should_log_db_init() -> bool {
    std::env::var("AI_DIET_SILENT_DB_INIT")
        .map(|value| value != "1")
        .unwrap_or(true)
}

/// Initialize database schema
/// Creates all tables if they don't exist
pub async fn init_schema(db: &DatabaseConnection) -> Result<(), DbErr> {
    let backend = db.get_database_backend();

    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS weights (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            measured_date TEXT NOT NULL UNIQUE,
            weight REAL NOT NULL,
            skeletal_muscle_mass REAL,
            body_fat_percentage REAL,
            body_fat_mass REAL,
            bmi REAL,
            note TEXT,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#
        .to_string(),
    ))
    .await?;

    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE weights ADD COLUMN skeletal_muscle_mass REAL".to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE weights ADD COLUMN body_fat_percentage REAL".to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE weights ADD COLUMN body_fat_mass REAL".to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE weights ADD COLUMN bmi REAL".to_string(),
        ))
        .await;

    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS meals (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            meal_date TEXT NOT NULL,
            meal_type TEXT NOT NULL,
            food_name TEXT NOT NULL,
            calories INTEGER,
            protein REAL,
            carbs REAL,
            fat REAL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#
        .to_string(),
    ))
    .await?;

    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS exercises (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exercise_date TEXT NOT NULL,
            exercise_name TEXT NOT NULL,
            duration INTEGER NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#
        .to_string(),
    ))
    .await?;

    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE exercises DROP COLUMN calories".to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE exercises DROP COLUMN category".to_string(),
        ))
        .await;

    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS daily_notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            note_date TEXT NOT NULL UNIQUE,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#
        .to_string(),
    ))
    .await?;

    db.execute(Statement::from_string(
        backend,
        r#"
        CREATE TABLE IF NOT EXISTS exercise_notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            note_date TEXT NOT NULL UNIQUE,
            title TEXT,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#
        .to_string(),
    ))
    .await?;

    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE daily_notes ADD COLUMN updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP"
                .to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE exercise_notes ADD COLUMN updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP"
                .to_string(),
        ))
        .await;
    let _ = db
        .execute(Statement::from_string(
            backend,
            "ALTER TABLE exercise_notes ADD COLUMN title TEXT".to_string(),
        ))
        .await;

    if should_log_db_init() {
        println!("✅ Database schema initialized successfully");
    }

    Ok(())
}
