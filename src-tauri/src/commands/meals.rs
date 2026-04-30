use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::common::DeleteResult;
use crate::commands::utils::{effective_today, parse_date, to_date_string, to_datetime_string};
use crate::db::models::meal;
use crate::services::diet::{self, MealCreateInput, MealPatch};

// ==================== Request/Response Models ====================

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MealCreate {
    pub meal_date: String, // YYYY-MM-DD
    pub meal_type: String,
    pub food_name: String,
    pub calories: Option<i32>,
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MealUpdate {
    pub meal_date: String,
    pub meal_type: String,
    pub food_name: String,
    pub calories: Option<i32>,
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealResponse {
    pub id: i32,
    pub meal_date: String,
    pub meal_type: String,
    pub food_name: String,
    pub calories: Option<i32>,
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
    pub created_at: String,
}

impl From<meal::Model> for MealResponse {
    fn from(meal: meal::Model) -> Self {
        Self {
            id: meal.id,
            meal_date: to_date_string(&meal.meal_date),
            meal_type: meal.meal_type,
            food_name: meal.food_name,
            calories: meal.calories,
            protein: meal.protein,
            carbs: meal.carbs,
            fat: meal.fat,
            created_at: to_datetime_string(&meal.created_at),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealStats {
    pub date: String,
    pub total_calories: i32,
    pub total_protein: f64,
    pub total_carbs: f64,
    pub total_fat: f64,
    pub meal_count: usize,
}

// ==================== Tauri Commands ====================

/// Get all meals or meals for a specific date
#[tauri::command(rename_all = "camelCase")]
pub async fn get_meals(
    meal_date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<Vec<MealResponse>, String> {
    let target_date = match meal_date {
        Some(date_str) => Some(parse_date(&date_str)?),
        None => None,
    };
    let meals = diet::list_meals(&db, target_date).await?;

    Ok(meals.into_iter().map(MealResponse::from).collect())
}

/// Get a specific meal by ID
#[tauri::command]
pub async fn get_meal_by_id(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<MealResponse, String> {
    diet::get_meal_by_id(&db, id).await.map(MealResponse::from)
}

/// Get all meals for a specific date
#[tauri::command]
pub async fn get_meals_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<Vec<MealResponse>, String> {
    let target_date = parse_date(&date)?;
    let meals = diet::get_meals_by_date(&db, target_date).await?;

    Ok(meals.into_iter().map(MealResponse::from).collect())
}

/// Get meal statistics for a specific date
#[tauri::command(rename_all = "camelCase")]
pub async fn get_meal_stats(
    target_date: Option<String>,
    db: State<'_, DatabaseConnection>,
) -> Result<MealStats, String> {
    let target_date = if let Some(date_str) = target_date {
        parse_date(&date_str)?
    } else {
        effective_today()
    };
    let meals = diet::get_meals_by_date(&db, target_date).await?;

    let total_calories: i32 = meals.iter().map(|m| m.calories.unwrap_or(0)).sum();
    let total_protein: f64 = meals.iter().map(|m| m.protein.unwrap_or(0.0)).sum();
    let total_carbs: f64 = meals.iter().map(|m| m.carbs.unwrap_or(0.0)).sum();
    let total_fat: f64 = meals.iter().map(|m| m.fat.unwrap_or(0.0)).sum();

    Ok(MealStats {
        date: target_date.to_string(),
        total_calories,
        total_protein: (total_protein * 10.0).round() / 10.0,
        total_carbs: (total_carbs * 10.0).round() / 10.0,
        total_fat: (total_fat * 10.0).round() / 10.0,
        meal_count: meals.len(),
    })
}

/// Create a new meal record
#[tauri::command]
pub async fn create_meal(
    meal: MealCreate,
    db: State<'_, DatabaseConnection>,
) -> Result<MealResponse, String> {
    let result = diet::create_meal(
        &db,
        MealCreateInput {
            meal_date: parse_date(&meal.meal_date)?,
            meal_type: meal.meal_type,
            food_name: meal.food_name,
            calories: meal.calories,
            protein: meal.protein,
            carbs: meal.carbs,
            fat: meal.fat,
        },
    )
    .await?;

    Ok(MealResponse::from(result))
}

/// Update an existing meal record
#[tauri::command]
pub async fn update_meal(
    id: i32,
    meal: MealUpdate,
    db: State<'_, DatabaseConnection>,
) -> Result<MealResponse, String> {
    let result = diet::update_meal(
        &db,
        id,
        MealPatch {
            meal_date: Some(parse_date(&meal.meal_date)?),
            meal_type: Some(meal.meal_type),
            food_name: Some(meal.food_name),
            calories: Some(meal.calories),
            protein: Some(meal.protein),
            carbs: Some(meal.carbs),
            fat: Some(meal.fat),
        },
    )
    .await?;

    Ok(MealResponse::from(result))
}

/// Delete a meal record by ID
#[tauri::command]
pub async fn delete_meal(
    id: i32,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    if !diet::delete_meal_by_id(&db, id).await? {
        return Err("Meal record not found".to_string());
    }

    Ok(DeleteResult {
        message: "Meal record deleted successfully".to_string(),
    })
}

/// Delete all meals for a specific date
#[tauri::command]
pub async fn delete_meals_by_date(
    date: String,
    db: State<'_, DatabaseConnection>,
) -> Result<DeleteResult, String> {
    let target_date = parse_date(&date)?;
    let meals = diet::get_meals_by_date(&db, target_date).await?;
    if meals.is_empty() {
        return Err(format!("No meal records found for {}", date));
    }

    let count = meals.len();
    diet::delete_meals_by_date(&db, target_date).await?;

    Ok(DeleteResult {
        message: format!("{} meal record(s) deleted for {}", count, date),
    })
}
