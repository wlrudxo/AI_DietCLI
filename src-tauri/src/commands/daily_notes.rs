use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::common::DeleteResult;
use crate::commands::utils::{parse_date, to_date_string, to_datetime_string};
use crate::db::models::daily_note;
use crate::services::diet;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyNoteUpsert {
    pub note_date: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyNoteResponse {
    pub id: i32,
    pub note_date: String,
    pub content: String,
    pub overwrote_previous: bool,
    pub previous_content: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<daily_note::Model> for DailyNoteResponse {
    fn from(note: daily_note::Model) -> Self {
        Self {
            id: note.id,
            note_date: to_date_string(&note.note_date),
            content: note.content,
            overwrote_previous: false,
            previous_content: None,
            created_at: to_datetime_string(&note.created_at),
            updated_at: to_datetime_string(&note.updated_at),
        }
    }
}

#[tauri::command]
pub async fn get_daily_note_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<Option<DailyNoteResponse>, String> {
    let note = diet::get_daily_note_by_date(&db, parse_date(&date)?).await?;

    Ok(note.map(DailyNoteResponse::from))
}

#[tauri::command(rename_all = "camelCase")]
pub async fn create_daily_note(
    note: DailyNoteUpsert,
    db: State<'_, DatabaseConnection>,
) -> Result<DailyNoteResponse, String> {
    let target_date = parse_date(&note.note_date)?;
    let saved = diet::upsert_daily_note(&db, target_date, note.content).await?;

    Ok(DailyNoteResponse {
        overwrote_previous: saved.overwrote_previous,
        previous_content: saved.previous_content,
        ..DailyNoteResponse::from(saved.note)
    })
}

#[tauri::command]
pub async fn delete_daily_note_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    let target_date = parse_date(&date)?;
    if !diet::delete_daily_note_by_date(&db, target_date).await? {
        return Err(format!("No daily note found for {}", date));
    }

    Ok(DeleteResult {
        message: format!("Daily note for {} deleted successfully", date),
    })
}
