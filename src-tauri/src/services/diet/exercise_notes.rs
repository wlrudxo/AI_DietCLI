use chrono::{NaiveDate, Utc};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};

use crate::db::models::exercise_note;

fn is_missing_exercise_notes_table(err: &sea_orm::DbErr) -> bool {
    err.to_string().contains("no such table: exercise_notes")
}

#[derive(Debug, Clone)]
pub struct ExerciseNoteUpsertResult {
    pub note: exercise_note::Model,
    pub overwrote_previous: bool,
    pub previous_title: Option<String>,
    pub previous_content: Option<String>,
}

pub async fn get_exercise_note_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<Option<exercise_note::Model>, String> {
    exercise_note::Entity::find()
        .filter(exercise_note::Column::NoteDate.eq(date))
        .one(db)
        .await
        .or_else(|err| {
            if is_missing_exercise_notes_table(&err) {
                Ok(None)
            } else {
                Err(err)
            }
        })
        .map_err(|err| err.to_string())
}

pub async fn upsert_exercise_note(
    db: &DatabaseConnection,
    date: NaiveDate,
    title: Option<String>,
    content: String,
) -> Result<ExerciseNoteUpsertResult, String> {
    let title = title
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let content = content.trim().to_string();
    if content.is_empty() {
        return Err("Exercise note content cannot be empty".to_string());
    }

    let now = Utc::now().naive_utc();
    let existing = get_exercise_note_by_date(db, date).await?;

    let (note, overwrote_previous, previous_title, previous_content) = if let Some(existing) = existing {
        let previous_title = existing.title.clone();
        let previous_content = Some(existing.content.clone());
        let mut active: exercise_note::ActiveModel = existing.into();
        active.title = Set(title);
        active.content = Set(content);
        active.updated_at = Set(now);
        (
            active.update(db).await.map_err(|err| err.to_string())?,
            true,
            previous_title,
            previous_content,
        )
    } else {
        (
            exercise_note::ActiveModel {
                note_date: Set(date),
                title: Set(title),
                content: Set(content),
                created_at: Set(now),
                updated_at: Set(now),
                ..Default::default()
            }
            .insert(db)
            .await
            .map_err(|err| err.to_string())?,
            false,
            None,
            None,
        )
    };

    Ok(ExerciseNoteUpsertResult {
        note,
        overwrote_previous,
        previous_title,
        previous_content,
    })
}

pub async fn delete_exercise_note_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<bool, String> {
    let result = exercise_note::Entity::delete_many()
        .filter(exercise_note::Column::NoteDate.eq(date))
        .exec(db)
        .await
        .map_err(|err| err.to_string())?;

    Ok(result.rows_affected > 0)
}
