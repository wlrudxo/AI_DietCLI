use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::common::DeleteResult;
use crate::commands::settings::load_settings;
use crate::commands::utils::{parse_date, to_date_string, to_datetime_string};
use crate::db::models::weight;
use crate::services::diet::{self, DuplicateWeightStrategy, WeightCreateInput, WeightPatch};

// ==================== Request/Response Models ====================

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightCreate {
    pub measured_date: String, // YYYY-MM-DD
    pub weight: f64,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
    pub bmi: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightUpdate {
    pub measured_date: Option<String>,
    pub weight: Option<f64>,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
    pub bmi: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightResponse {
    pub id: i32,
    pub measured_date: String,
    pub weight: f64,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
    pub bmi: Option<f64>,
    pub note: Option<String>,
    pub created_at: String,
}

impl From<weight::Model> for WeightResponse {
    fn from(weight: weight::Model) -> Self {
        Self {
            id: weight.id,
            measured_date: to_date_string(&weight.measured_date),
            weight: weight.weight,
            skeletal_muscle_mass: weight.skeletal_muscle_mass,
            body_fat_percentage: weight.body_fat_percentage,
            body_fat_mass: weight.body_fat_mass,
            bmi: weight.bmi,
            note: weight.note,
            created_at: to_datetime_string(&weight.created_at),
        }
    }
}

fn load_height_cm() -> Option<f64> {
    load_settings().ok().and_then(|settings| settings.height_cm)
}

fn build_weight_patch(weight_data: WeightUpdate, height_cm: Option<f64>) -> Result<WeightPatch, String> {
    Ok(WeightPatch {
        measured_date: match weight_data.measured_date.as_deref() {
            Some(date) => Some(parse_date(date)?),
            None => None,
        },
        weight: weight_data.weight,
        skeletal_muscle_mass: weight_data.skeletal_muscle_mass.map(Some),
        body_fat_percentage: weight_data.body_fat_percentage.map(Some),
        body_fat_mass: weight_data.body_fat_mass.map(Some),
        bmi: weight_data.bmi.map(Some),
        note: weight_data.note.map(Some),
        height_cm,
    })
}

// ==================== Tauri Commands ====================

/// Get weight records for the last N days
#[tauri::command]
pub async fn get_weights(
    days: Option<i64>,
    db: State<'_, DatabaseConnection>,
) -> Result<Vec<WeightResponse>, String> {
    let weights = diet::list_recent_weights(&db, days.unwrap_or(7)).await?;

    Ok(weights.into_iter().map(WeightResponse::from).collect())
}

/// Get a specific weight record by ID
#[tauri::command]
pub async fn get_weight_by_id(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<WeightResponse, String> {
    diet::get_weight_by_id(&db, id)
        .await
        .map(WeightResponse::from)
}

/// Get weight record for a specific date
#[tauri::command]
pub async fn get_weight_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<WeightResponse, String> {
    diet::get_weight_by_date(&db, parse_date(&date)?)
        .await
        .map(WeightResponse::from)
}

/// Create a new weight record
#[tauri::command(rename_all = "camelCase")]
pub async fn create_weight(
    weight_data: WeightCreate,
    db: State<'_, DatabaseConnection>,
) -> Result<WeightResponse, String> {
    let height_cm = load_height_cm();
    let result = diet::create_weight(
        &db,
        WeightCreateInput {
            measured_date: parse_date(&weight_data.measured_date)?,
            weight: weight_data.weight,
            skeletal_muscle_mass: weight_data.skeletal_muscle_mass,
            body_fat_percentage: weight_data.body_fat_percentage,
            body_fat_mass: weight_data.body_fat_mass,
            bmi: weight_data.bmi,
            note: weight_data.note,
            height_cm,
        },
        DuplicateWeightStrategy::Reject,
    )
    .await?;

    Ok(WeightResponse::from(result))
}

/// Update an existing weight record by ID
#[tauri::command(rename_all = "camelCase")]
pub async fn update_weight(
    id: i32,
    weight_data: WeightUpdate,
    db: State<'_, DatabaseConnection>,
) -> Result<WeightResponse, String> {
    let height_cm = load_height_cm();
    let patch = build_weight_patch(weight_data, height_cm)?;
    let result = diet::update_weight_by_id(&db, id, patch).await?;

    Ok(WeightResponse::from(result))
}

/// Update weight record for a specific date
#[tauri::command(rename_all = "camelCase")]
pub async fn update_weight_by_date(
    date: String,
    weight_data: WeightUpdate,
    db: State<'_, DatabaseConnection>,
) -> Result<WeightResponse, String> {
    let height_cm = load_height_cm();
    let patch = build_weight_patch(weight_data, height_cm)?;
    let result = diet::update_weight_by_date(&db, parse_date(&date)?, patch).await?;

    Ok(WeightResponse::from(result))
}

/// Delete a weight record by ID
#[tauri::command]
pub async fn delete_weight(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    if !diet::delete_weight_by_id(&db, id).await? {
        return Err("Weight record not found".to_string());
    }

    Ok(DeleteResult {
        message: "Weight record deleted successfully".to_string(),
    })
}

/// Delete weight record for a specific date
#[tauri::command]
pub async fn delete_weight_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    if !diet::delete_weight_by_date(&db, parse_date(&date)?).await? {
        return Err(format!("No weight record found for {}", date));
    }

    Ok(DeleteResult {
        message: format!("Weight record for {} deleted successfully", date),
    })
}
