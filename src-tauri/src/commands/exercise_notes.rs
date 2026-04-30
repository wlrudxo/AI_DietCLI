use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::common::DeleteResult;
use crate::commands::utils::{parse_date, to_date_string, to_datetime_string};
use crate::db::models::exercise_note;
use crate::services::diet;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseNoteUpsert {
    pub note_date: String,
    pub title: Option<String>,
    pub content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseNoteResponse {
    pub id: i32,
    pub note_date: String,
    pub title: Option<String>,
    pub content: String,
    pub overwrote_previous: bool,
    pub previous_title: Option<String>,
    pub previous_content: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<exercise_note::Model> for ExerciseNoteResponse {
    fn from(note: exercise_note::Model) -> Self {
        Self {
            id: note.id,
            note_date: to_date_string(&note.note_date),
            title: note.title,
            content: note.content,
            overwrote_previous: false,
            previous_title: None,
            previous_content: None,
            created_at: to_datetime_string(&note.created_at),
            updated_at: to_datetime_string(&note.updated_at),
        }
    }
}

#[tauri::command]
pub async fn get_exercise_note_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<Option<ExerciseNoteResponse>, String> {
    let note = diet::get_exercise_note_by_date(&db, parse_date(&date)?).await?;

    Ok(note.map(ExerciseNoteResponse::from))
}

#[tauri::command(rename_all = "camelCase")]
pub async fn create_exercise_note(
    note: ExerciseNoteUpsert,
    db: State<'_, DatabaseConnection>,
) -> Result<ExerciseNoteResponse, String> {
    let target_date = parse_date(&note.note_date)?;
    let saved = diet::upsert_exercise_note(&db, target_date, note.title, note.content).await?;

    Ok(ExerciseNoteResponse {
        overwrote_previous: saved.overwrote_previous,
        previous_title: saved.previous_title,
        previous_content: saved.previous_content,
        ..ExerciseNoteResponse::from(saved.note)
    })
}

#[tauri::command]
pub async fn delete_exercise_note_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    let target_date = parse_date(&date)?;
    if !diet::delete_exercise_note_by_date(&db, target_date).await? {
        return Err(format!("No exercise note found for {}", date));
    }

    Ok(DeleteResult {
        message: format!("Exercise note for {} deleted successfully", date),
    })
}
