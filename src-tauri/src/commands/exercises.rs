use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::common::DeleteResult;
use crate::commands::utils::{effective_today, parse_date, to_date_string, to_datetime_string};
use crate::db::models::exercise;
use crate::services::diet::{self, ExerciseCreateInput, ExercisePatch};

// ==================== Request/Response Models ====================

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseCreate {
    pub exercise_date: String, // YYYY-MM-DD
    pub exercise_name: String,
    pub duration: i32, // minutes
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseUpdate {
    pub exercise_date: String,
    pub exercise_name: String,
    pub duration: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseResponse {
    pub id: i32,
    pub exercise_date: String,
    pub exercise_name: String,
    pub duration: i32,
    pub created_at: String,
}

impl From<exercise::Model> for ExerciseResponse {
    fn from(exercise: exercise::Model) -> Self {
        Self {
            id: exercise.id,
            exercise_date: to_date_string(&exercise.exercise_date),
            exercise_name: exercise.exercise_name,
            duration: exercise.duration,
            created_at: to_datetime_string(&exercise.created_at),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseStats {
    pub date: String,
    pub total_duration: i32,
    pub exercise_count: usize,
}

// ==================== Tauri Commands ====================

/// Get all exercises or exercises for a specific date
#[tauri::command(rename_all = "camelCase")]
pub async fn get_exercises(
    exercise_date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<Vec<ExerciseResponse>, String> {
    let target_date = match exercise_date {
        Some(date_str) => Some(parse_date(&date_str)?),
        None => None,
    };
    let exercises = diet::list_exercises(&db, target_date).await?;

    Ok(exercises.into_iter().map(ExerciseResponse::from).collect())
}

/// Get a specific exercise by ID
#[tauri::command]
pub async fn get_exercise_by_id(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<ExerciseResponse, String> {
    diet::get_exercise_by_id(&db, id)
        .await
        .map(ExerciseResponse::from)
}

/// Get all exercises for a specific date
#[tauri::command]
pub async fn get_exercises_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<Vec<ExerciseResponse>, String> {
    let target_date = parse_date(&date)?;
    let exercises = diet::get_exercises_by_date(&db, target_date).await?;

    Ok(exercises.into_iter().map(ExerciseResponse::from).collect())
}

/// Get exercise statistics for a specific date
#[tauri::command]
pub async fn get_exercise_stats(
    date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<ExerciseStats, String> {
    let target_date = if let Some(date_str) = date {
        parse_date(&date_str)?
    } else {
        effective_today()
    };
    let exercises = diet::get_exercises_by_date(&db, target_date).await?;

    let total_duration: i32 = exercises.iter().map(|e| e.duration).sum();
    Ok(ExerciseStats {
        date: target_date.to_string(),
        total_duration,
        exercise_count: exercises.len(),
    })
}

/// Create a new exercise record
#[tauri::command]
pub async fn create_exercise(
    exercise: ExerciseCreate,
    db: State<'_, DatabaseConnection>,
) -> Result<ExerciseResponse, String> {
    let result = diet::create_exercise(
        &db,
        ExerciseCreateInput {
            exercise_date: parse_date(&exercise.exercise_date)?,
            exercise_name: exercise.exercise_name,
            duration: exercise.duration,
        },
    )
    .await?;

    Ok(ExerciseResponse::from(result))
}

/// Update an existing exercise record
#[tauri::command]
pub async fn update_exercise(
    id: i32,
    exercise: ExerciseUpdate,
    db: State<'_, DatabaseConnection>,
) -> Result<ExerciseResponse, String> {
    let result = diet::update_exercise(
        &db,
        id,
        ExercisePatch {
            exercise_date: Some(parse_date(&exercise.exercise_date)?),
            exercise_name: Some(exercise.exercise_name),
            duration: Some(exercise.duration),
        },
    )
    .await?;

    Ok(ExerciseResponse::from(result))
}

/// Delete an exercise record by ID
#[tauri::command]
pub async fn delete_exercise(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    if !diet::delete_exercise_by_id(&db, id).await? {
        return Err("Exercise record not found".to_string());
    }

    Ok(DeleteResult {
        message: "Exercise record deleted successfully".to_string(),
    })
}

/// Delete all exercises for a specific date
#[tauri::command]
pub async fn delete_exercises_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    let target_date = parse_date(&date)?;
    let exercises = diet::get_exercises_by_date(&db, target_date).await?;
    if exercises.is_empty() {
        return Err(format!("No exercise records found for {}", date));
    }

    let count = exercises.len();
    diet::delete_exercises_by_date(&db, target_date).await?;

    Ok(DeleteResult {
        message: format!("{} exercise record(s) deleted for {}", count, date),
    })
}
