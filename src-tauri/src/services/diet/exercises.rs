use chrono::NaiveDate;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};

use crate::db::models::exercise;

#[derive(Debug, Clone)]
pub struct ExerciseCreateInput {
    pub exercise_date: NaiveDate,
    pub exercise_name: String,
    pub duration: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ExercisePatch {
    pub exercise_date: Option<NaiveDate>,
    pub exercise_name: Option<String>,
    pub duration: Option<i32>,
}

pub async fn list_exercises(
    db: &DatabaseConnection,
    exercise_date: Option<NaiveDate>,
) -> Result<Vec<exercise::Model>, String> {
    let mut query = exercise::Entity::find();

    if let Some(date) = exercise_date {
        query = query.filter(exercise::Column::ExerciseDate.eq(date));
    }

    query
        .order_by_desc(exercise::Column::ExerciseDate)
        .order_by_desc(exercise::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_exercise_by_id(
    db: &DatabaseConnection,
    id: i32,
) -> Result<exercise::Model, String> {
    exercise::Entity::find_by_id(id)
        .one(db)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Exercise record not found".to_string())
}

pub async fn get_exercises_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<Vec<exercise::Model>, String> {
    exercise::Entity::find()
        .filter(exercise::Column::ExerciseDate.eq(date))
        .order_by_asc(exercise::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_exercises_by_date_range(
    db: &DatabaseConnection,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<Vec<exercise::Model>, String> {
    exercise::Entity::find()
        .filter(exercise::Column::ExerciseDate.gte(start_date))
        .filter(exercise::Column::ExerciseDate.lte(end_date))
        .order_by_asc(exercise::Column::ExerciseDate)
        .order_by_asc(exercise::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_exercise(
    db: &DatabaseConnection,
    input: ExerciseCreateInput,
) -> Result<exercise::Model, String> {
    let new_exercise = exercise::ActiveModel {
        exercise_date: Set(input.exercise_date),
        exercise_name: Set(input.exercise_name),
        duration: Set(input.duration),
        ..Default::default()
    };

    new_exercise.insert(db).await.map_err(|e| e.to_string())
}

pub async fn update_exercise(
    db: &DatabaseConnection,
    id: i32,
    patch: ExercisePatch,
) -> Result<exercise::Model, String> {
    let existing = get_exercise_by_id(db, id).await?;
    let mut active: exercise::ActiveModel = existing.into();

    if let Some(value) = patch.exercise_date {
        active.exercise_date = Set(value);
    }
    if let Some(value) = patch.exercise_name {
        active.exercise_name = Set(value);
    }
    if let Some(value) = patch.duration {
        active.duration = Set(value);
    }

    active.update(db).await.map_err(|e| e.to_string())
}

pub async fn delete_exercise_by_id(db: &DatabaseConnection, id: i32) -> Result<bool, String> {
    let result = exercise::Entity::delete_by_id(id)
        .exec(db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected > 0)
}

pub async fn delete_exercises_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<u64, String> {
    exercise::Entity::delete_many()
        .filter(exercise::Column::ExerciseDate.eq(date))
        .exec(db)
        .await
        .map(|result| result.rows_affected)
        .map_err(|e| e.to_string())
}
