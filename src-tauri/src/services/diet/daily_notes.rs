use chrono::{NaiveDate, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};

use crate::db::models::daily_note;

#[derive(Debug, Clone)]
pub struct DailyNoteUpsertResult {
    pub note: daily_note::Model,
    pub overwrote_previous: bool,
    pub previous_content: Option<String>,
}

pub async fn get_daily_note_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<Option<daily_note::Model>, String> {
    daily_note::Entity::find()
        .filter(daily_note::Column::NoteDate.eq(date))
        .one(db)
        .await
        .map_err(|err| err.to_string())
}

pub async fn upsert_daily_note(
    db: &DatabaseConnection,
    date: NaiveDate,
    content: String,
) -> Result<DailyNoteUpsertResult, String> {
    let content = content.trim().to_string();
    if content.is_empty() {
        return Err("Note content cannot be empty".to_string());
    }

    let now = Utc::now().naive_utc();
    let existing = get_daily_note_by_date(db, date).await?;

    let (note, overwrote_previous, previous_content) = if let Some(existing) = existing {
        let previous_content = Some(existing.content.clone());
        let mut active: daily_note::ActiveModel = existing.into();
        active.content = Set(content);
        active.updated_at = Set(now);
        (
            active.update(db).await.map_err(|err| err.to_string())?,
            true,
            previous_content,
        )
    } else {
        (
            daily_note::ActiveModel {
                note_date: Set(date),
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
        )
    };

    Ok(DailyNoteUpsertResult {
        note,
        overwrote_previous,
        previous_content,
    })
}

pub async fn delete_daily_note_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<bool, String> {
    let result = daily_note::Entity::delete_many()
        .filter(daily_note::Column::NoteDate.eq(date))
        .exec(db)
        .await
        .map_err(|err| err.to_string())?;

    Ok(result.rows_affected > 0)
}
