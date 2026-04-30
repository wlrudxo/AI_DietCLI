use chrono::{Duration, NaiveDate};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};

use crate::commands::utils::{calculate_bmi, calculate_body_fat_mass, effective_today};
use crate::db::models::weight;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateWeightStrategy {
    Reject,
    UpdateExisting,
}

#[derive(Debug, Clone)]
pub struct WeightCreateInput {
    pub measured_date: NaiveDate,
    pub weight: f64,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
    pub bmi: Option<f64>,
    pub note: Option<String>,
    pub height_cm: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct WeightPatch {
    pub measured_date: Option<NaiveDate>,
    pub weight: Option<f64>,
    pub skeletal_muscle_mass: Option<Option<f64>>,
    pub body_fat_percentage: Option<Option<f64>>,
    pub body_fat_mass: Option<Option<f64>>,
    pub bmi: Option<Option<f64>>,
    pub note: Option<Option<String>>,
    pub height_cm: Option<f64>,
}

pub async fn list_recent_weights(
    db: &DatabaseConnection,
    days: i64,
) -> Result<Vec<weight::Model>, String> {
    let start_date = effective_today() - Duration::days(days);
    weight::Entity::find()
        .filter(weight::Column::MeasuredDate.gte(start_date))
        .order_by_desc(weight::Column::MeasuredDate)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn list_weights_by_date_range(
    db: &DatabaseConnection,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<Vec<weight::Model>, String> {
    weight::Entity::find()
        .filter(weight::Column::MeasuredDate.gte(start_date))
        .filter(weight::Column::MeasuredDate.lte(end_date))
        .order_by_asc(weight::Column::MeasuredDate)
        .order_by_asc(weight::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_weight_by_id(db: &DatabaseConnection, id: i32) -> Result<weight::Model, String> {
    weight::Entity::find_by_id(id)
        .one(db)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Weight record not found".to_string())
}

pub async fn get_weight_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<weight::Model, String> {
    weight::Entity::find()
        .filter(weight::Column::MeasuredDate.eq(date))
        .one(db)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("No weight record found for {}", date))
}

pub async fn create_weight(
    db: &DatabaseConnection,
    input: WeightCreateInput,
    duplicate_strategy: DuplicateWeightStrategy,
) -> Result<weight::Model, String> {
    let existing = weight::Entity::find()
        .filter(weight::Column::MeasuredDate.eq(input.measured_date))
        .one(db)
        .await
        .map_err(|e| e.to_string())?;

    if let Some(existing) = existing {
        if duplicate_strategy == DuplicateWeightStrategy::Reject {
            return Err(format!(
                "Weight record for {} already exists",
                input.measured_date
            ));
        }

        return apply_weight_update(
            existing,
            input.measured_date,
            WeightPatch {
                measured_date: Some(input.measured_date),
                weight: Some(input.weight),
                skeletal_muscle_mass: Some(input.skeletal_muscle_mass),
                body_fat_percentage: Some(input.body_fat_percentage),
                body_fat_mass: Some(input.body_fat_mass),
                bmi: Some(input.bmi),
                note: Some(input.note),
                height_cm: input.height_cm,
            },
            db,
        )
        .await;
    }

    let new_weight = weight::ActiveModel {
        measured_date: Set(input.measured_date),
        weight: Set(input.weight),
        skeletal_muscle_mass: Set(input.skeletal_muscle_mass),
        body_fat_percentage: Set(input.body_fat_percentage),
        body_fat_mass: Set(derive_body_fat_mass(
            input.body_fat_mass,
            input.weight,
            input.body_fat_percentage,
        )),
        bmi: Set(derive_bmi(input.bmi, input.weight, input.height_cm)),
        note: Set(input.note),
        ..Default::default()
    };

    new_weight.insert(db).await.map_err(|e| e.to_string())
}

pub async fn update_weight_by_id(
    db: &DatabaseConnection,
    id: i32,
    patch: WeightPatch,
) -> Result<weight::Model, String> {
    let existing = get_weight_by_id(db, id).await?;
    let new_date = patch.measured_date.unwrap_or(existing.measured_date);
    ensure_unique_weight_date(db, new_date, existing.measured_date).await?;
    apply_weight_update(existing, new_date, patch, db).await
}

pub async fn update_weight_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
    patch: WeightPatch,
) -> Result<weight::Model, String> {
    let existing = get_weight_by_date(db, date).await?;
    let new_date = patch.measured_date.unwrap_or(date);
    ensure_unique_weight_date(db, new_date, date).await?;
    apply_weight_update(existing, new_date, patch, db).await
}

pub async fn delete_weight_by_id(db: &DatabaseConnection, id: i32) -> Result<bool, String> {
    let result = weight::Entity::delete_by_id(id)
        .exec(db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected > 0)
}

pub async fn delete_weight_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<bool, String> {
    let result = weight::Entity::delete_many()
        .filter(weight::Column::MeasuredDate.eq(date))
        .exec(db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected > 0)
}

async fn ensure_unique_weight_date(
    db: &DatabaseConnection,
    new_date: NaiveDate,
    current_date: NaiveDate,
) -> Result<(), String> {
    if new_date == current_date {
        return Ok(());
    }

    let duplicate = weight::Entity::find()
        .filter(weight::Column::MeasuredDate.eq(new_date))
        .one(db)
        .await
        .map_err(|e| e.to_string())?;

    if duplicate.is_some() {
        return Err(format!("Weight record for {} already exists", new_date));
    }

    Ok(())
}

async fn apply_weight_update(
    existing: weight::Model,
    new_date: NaiveDate,
    patch: WeightPatch,
    db: &DatabaseConnection,
) -> Result<weight::Model, String> {
    let mut active: weight::ActiveModel = existing.clone().into();
    active.measured_date = Set(new_date);

    let next_weight = patch.weight.unwrap_or(existing.weight);
    if let Some(value) = patch.weight {
        active.weight = Set(value);
    }

    if let Some(value) = patch.skeletal_muscle_mass {
        active.skeletal_muscle_mass = Set(value);
    }

    let next_body_fat_percentage = match patch.body_fat_percentage {
        Some(value) => value,
        None => existing.body_fat_percentage,
    };
    if let Some(value) = patch.body_fat_percentage {
        active.body_fat_percentage = Set(value);
    }

    if let Some(value) = patch.body_fat_mass {
        active.body_fat_mass = Set(value);
    } else if patch.weight.is_some()
        || patch.body_fat_percentage.is_some()
        || existing.body_fat_mass.is_none()
    {
        if let Some(percentage) = next_body_fat_percentage {
            active.body_fat_mass = Set(Some(calculate_body_fat_mass(next_weight, percentage)));
        } else if patch.body_fat_percentage.is_some() {
            active.body_fat_mass = Set(None);
        }
    }

    if let Some(value) = patch.bmi {
        active.bmi = Set(value);
    } else if patch.weight.is_some() || existing.bmi.is_none() {
        if let Some(calculated_bmi) = patch
            .height_cm
            .and_then(|height| calculate_bmi(next_weight, height))
        {
            active.bmi = Set(Some(calculated_bmi));
        }
    }

    if let Some(note) = patch.note {
        active.note = Set(note);
    }

    active.update(db).await.map_err(|e| e.to_string())
}

fn derive_body_fat_mass(
    explicit_value: Option<f64>,
    weight_value: f64,
    body_fat_percentage: Option<f64>,
) -> Option<f64> {
    explicit_value
        .or_else(|| body_fat_percentage.map(|value| calculate_body_fat_mass(weight_value, value)))
}

fn derive_bmi(
    explicit_value: Option<f64>,
    weight_value: f64,
    height_cm: Option<f64>,
) -> Option<f64> {
    explicit_value.or_else(|| height_cm.and_then(|value| calculate_bmi(weight_value, value)))
}
