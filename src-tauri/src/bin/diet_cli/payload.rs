use std::path::PathBuf;
use std::process::ExitCode;

use ai_diet_lib::commands::utils::{to_date_string, to_datetime_string};
use ai_diet_lib::db::models::{daily_note, exercise, exercise_note, meal, weight};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliPayload<T>
where
    T: Serialize,
{
    status: &'static str,
    action: String,
    message: String,
    db_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseRow {
    pub id: i32,
    pub exercise_date: String,
    pub exercise_name: String,
    pub duration: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseListData {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_note_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_note: Option<String>,
    pub rows: Vec<ExerciseRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseListDayData {
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_note_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercise_note: Option<String>,
    pub total_duration: i32,
    pub rows: Vec<ExerciseRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseListRangeData {
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub daily_data: Vec<ExerciseListDayData>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealRow {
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealListData {
    pub rows: Vec<MealRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealListDayData {
    pub date: String,
    pub total_calories: i32,
    pub rows: Vec<MealRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealListRangeData {
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub daily_data: Vec<MealListDayData>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseStatsData {
    pub date: String,
    pub total_duration: i32,
    pub exercise_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdData {
    pub id: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDateData {
    pub rows: u64,
    pub date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InfoShowData {
    pub db_path: String,
    pub config_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightRow {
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightListData {
    pub rows: Vec<WeightRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightListDayData {
    pub date: String,
    pub row: Option<WeightRow>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightListRangeData {
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub daily_data: Vec<WeightListDayData>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeightDeleteDateData {
    pub date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealStatsData {
    pub date: String,
    pub total_calories: i32,
    pub total_protein: f64,
    pub total_carbs: f64,
    pub total_fat: f64,
    pub meal_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealDeleteByNameData {
    pub id: i32,
    pub date: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyNoteRow {
    pub id: i32,
    pub note_date: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyNoteCreateData {
    pub id: Option<i32>,
    pub note_date: String,
    pub overwrote_previous: bool,
    pub previous_content: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyNoteDeleteData {
    pub note_date: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseNoteRow {
    pub id: i32,
    pub note_date: String,
    pub title: Option<String>,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseNoteCreateData {
    pub id: Option<i32>,
    pub note_date: String,
    pub title: Option<String>,
    pub overwrote_previous: bool,
    pub previous_title: Option<String>,
    pub previous_content: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseNoteDeleteData {
    pub note_date: String,
}

pub fn map_exercise_row(record: exercise::Model) -> ExerciseRow {
    ExerciseRow {
        id: record.id,
        exercise_date: to_date_string(&record.exercise_date),
        exercise_name: record.exercise_name,
        duration: record.duration,
        created_at: to_datetime_string(&record.created_at),
    }
}

pub fn map_meal_row(record: meal::Model) -> MealRow {
    MealRow {
        id: record.id,
        meal_date: to_date_string(&record.meal_date),
        meal_type: record.meal_type,
        food_name: record.food_name,
        calories: record.calories,
        protein: record.protein,
        carbs: record.carbs,
        fat: record.fat,
        created_at: to_datetime_string(&record.created_at),
    }
}

pub fn map_weight_row(record: weight::Model) -> WeightRow {
    WeightRow {
        id: record.id,
        measured_date: to_date_string(&record.measured_date),
        weight: record.weight,
        skeletal_muscle_mass: record.skeletal_muscle_mass,
        body_fat_percentage: record.body_fat_percentage,
        body_fat_mass: record.body_fat_mass,
        bmi: record.bmi,
        note: record.note,
        created_at: to_datetime_string(&record.created_at),
    }
}

pub fn map_daily_note_row(record: daily_note::Model) -> DailyNoteRow {
    DailyNoteRow {
        id: record.id,
        note_date: to_date_string(&record.note_date),
        content: record.content,
        created_at: to_datetime_string(&record.created_at),
        updated_at: to_datetime_string(&record.updated_at),
    }
}

pub fn map_exercise_note_row(record: exercise_note::Model) -> ExerciseNoteRow {
    ExerciseNoteRow {
        id: record.id,
        note_date: to_date_string(&record.note_date),
        title: record.title,
        content: record.content,
        created_at: to_datetime_string(&record.created_at),
        updated_at: to_datetime_string(&record.updated_at),
    }
}

pub fn print_success<T: Serialize>(
    db_path: &PathBuf,
    action: &str,
    message: String,
    data: T,
) -> ExitCode {
    let payload = CliPayload {
        status: "success",
        action: action.to_string(),
        message,
        db_path: db_path.display().to_string(),
        data: Some(data),
    };
    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    ExitCode::SUCCESS
}

pub fn print_success_no_data(db_path: &PathBuf, action: &str, message: String) -> ExitCode {
    let payload: CliPayload<serde_json::Value> = CliPayload {
        status: "success",
        action: action.to_string(),
        message,
        db_path: db_path.display().to_string(),
        data: None,
    };
    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    ExitCode::SUCCESS
}

pub fn print_error(db_path: &PathBuf, action: &str, message: String) -> ExitCode {
    let payload: CliPayload<serde_json::Value> = CliPayload {
        status: "error",
        action: action.to_string(),
        message,
        db_path: db_path.display().to_string(),
        data: None,
    };
    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    ExitCode::from(1)
}
