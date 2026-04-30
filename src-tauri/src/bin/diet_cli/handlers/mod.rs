use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sea_orm::DatabaseConnection;

use crate::types::ResourceCommand;

mod daily_note;
mod dashboard;
mod exercise;
mod exercise_note;
mod info;
mod meal;
mod weight;

pub async fn run(
    resource: ResourceCommand,
    db_conn: &DatabaseConnection,
    db_path: &PathBuf,
    config_path: &PathBuf,
) -> Result<ExitCode, (String, String)> {
    match resource {
        ResourceCommand::Help { .. } => Ok(ExitCode::SUCCESS),
        ResourceCommand::Meal(operation) => meal::handle(operation, db_conn, db_path).await,
        ResourceCommand::Exercise(operation) => exercise::handle(operation, db_conn, db_path).await,
        ResourceCommand::ExerciseNote(operation) => {
            exercise_note::handle(operation, db_conn, db_path).await
        }
        ResourceCommand::Weight(operation) => {
            weight::handle(operation, db_conn, db_path, config_path).await
        }
        ResourceCommand::DailyNote(operation) => {
            daily_note::handle(operation, db_conn, db_path).await
        }
        ResourceCommand::Dashboard(operation) => {
            dashboard::handle(operation, db_conn, db_path).await
        }
        ResourceCommand::Info(operation) => info::handle(operation, db_path, config_path).await,
    }
}

pub fn load_height_cm(config_path: &PathBuf) -> Option<f64> {
    let text = fs::read_to_string(config_path).ok()?;
    let payload: serde_json::Value = serde_json::from_str(&text).ok()?;
    payload
        .get("heightCm")
        .or_else(|| payload.get("height_cm"))
        .and_then(|value| value.as_f64())
}
