use chrono::{Datelike, Duration, NaiveDate};
use sea_orm::*;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

use crate::commands::utils::{effective_today, to_date_string, to_datetime_string};
use crate::db::models::{daily_note, exercise, meal, weight};

use super::exercise_notes::get_exercise_note_by_date;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMealEntry {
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardExerciseEntry {
    pub id: i32,
    pub exercise_date: String,
    pub exercise_name: String,
    pub duration: i32,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWeightData {
    pub measured_date: String,
    pub weight: f64,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
    pub bmi: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMealsData {
    pub total_calories: i32,
    pub total_protein: f64,
    pub total_carbs: f64,
    pub total_fat: f64,
    pub meal_count: usize,
    pub meals: Vec<DashboardMealEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardExercisesData {
    pub total_duration: i32,
    pub exercise_count: usize,
    pub exercises: Vec<DashboardExerciseEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTodayResponse {
    pub date: String,
    pub daily_note: Option<String>,
    pub exercise_note_title: Option<String>,
    pub exercise_note: Option<String>,
    pub weight: Option<DashboardWeightData>,
    pub meals: DashboardMealsData,
    pub exercises: DashboardExercisesData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWeekMealsData {
    pub items: Vec<String>,
    pub total_calories: i32,
    pub by_type: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWeekExercisesData {
    pub items: Vec<String>,
    pub total_duration: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardDayData {
    pub date: String,
    pub daily_note: Option<String>,
    pub exercise_note_title: Option<String>,
    pub exercise_note: Option<String>,
    pub weight: Option<f64>,
    pub meals: DashboardWeekMealsData,
    pub exercises: DashboardWeekExercisesData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardWeekResponse {
    pub start_date: String,
    pub end_date: String,
    pub days: i32,
    pub daily_data: Vec<DashboardDayData>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMonthlyBodyMetrics {
    pub measured_date: String,
    pub weight: f64,
    pub skeletal_muscle_mass: Option<f64>,
    pub body_fat_percentage: Option<f64>,
    pub body_fat_mass: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMonthlySummaryRow {
    pub month: String,
    pub meal_days: usize,
    pub avg_intake_calories: Option<f64>,
    pub exercise_days: usize,
    pub total_exercise_duration: i32,
    pub weight_slope: Option<f64>,
    pub skeletal_muscle_slope: Option<f64>,
    pub body_fat_percentage_slope: Option<f64>,
    pub body_fat_mass_slope: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_body_metrics: Option<DashboardMonthlyBodyMetrics>,
    pub latest_body_metrics: Option<DashboardMonthlyBodyMetrics>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMonthlySummaryTotal {
    pub meal_days: usize,
    pub avg_intake_calories: Option<f64>,
    pub exercise_days: usize,
    pub total_exercise_duration: i32,
    pub weight_slope: Option<f64>,
    pub skeletal_muscle_slope: Option<f64>,
    pub body_fat_percentage_slope: Option<f64>,
    pub body_fat_mass_slope: Option<f64>,
    pub initial_body_metrics: Option<DashboardMonthlyBodyMetrics>,
    pub latest_body_metrics: Option<DashboardMonthlyBodyMetrics>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardMonthlySummaryResponse {
    pub first_date: Option<String>,
    pub last_date: Option<String>,
    pub month_count: usize,
    pub total_summary: DashboardMonthlySummaryTotal,
    pub months: Vec<DashboardMonthlySummaryRow>,
}

fn map_weight(record: weight::Model) -> DashboardWeightData {
    DashboardWeightData {
        measured_date: to_date_string(&record.measured_date),
        weight: record.weight,
        skeletal_muscle_mass: record.skeletal_muscle_mass,
        body_fat_percentage: record.body_fat_percentage,
        body_fat_mass: record.body_fat_mass,
        bmi: record.bmi,
        note: record.note,
    }
}

fn map_meal(record: meal::Model) -> DashboardMealEntry {
    DashboardMealEntry {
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

fn map_exercise(record: exercise::Model) -> DashboardExerciseEntry {
    DashboardExerciseEntry {
        id: record.id,
        exercise_date: to_date_string(&record.exercise_date),
        exercise_name: record.exercise_name,
        duration: record.duration,
        created_at: to_datetime_string(&record.created_at),
    }
}

fn calculate_slope(points: &[(f64, f64)]) -> Option<f64> {
    if points.len() < 3 {
        return None;
    }

    let n = points.len() as f64;
    let sum_x: f64 = points.iter().map(|(x, _)| *x).sum();
    let sum_y: f64 = points.iter().map(|(_, y)| *y).sum();
    let mean_x = sum_x / n;
    let mean_y = sum_y / n;
    let numerator: f64 = points
        .iter()
        .map(|(x, y)| (*x - mean_x) * (*y - mean_y))
        .sum();
    let denominator: f64 = points.iter().map(|(x, _)| (*x - mean_x).powi(2)).sum();

    if denominator == 0.0 {
        None
    } else {
        Some(numerator / denominator)
    }
}

fn round_to(value: f64, digits: u32) -> f64 {
    let factor = 10_f64.powi(digits as i32);
    (value * factor).round() / factor
}

fn round_option(value: Option<f64>, digits: u32) -> Option<f64> {
    value.map(|v| round_to(v, digits))
}

fn monthly_body_metrics(record: &weight::Model) -> DashboardMonthlyBodyMetrics {
    DashboardMonthlyBodyMetrics {
        measured_date: record.measured_date.to_string(),
        weight: round_to(record.weight, 1),
        skeletal_muscle_mass: round_option(record.skeletal_muscle_mass, 1),
        body_fat_percentage: round_option(record.body_fat_percentage, 1),
        body_fat_mass: round_option(record.body_fat_mass, 2),
    }
}

pub async fn build_dashboard_today(
    db: &DatabaseConnection,
    target_date: NaiveDate,
) -> Result<DashboardTodayResponse, String> {
    let weight_record = weight::Entity::find()
        .filter(weight::Column::MeasuredDate.lte(target_date))
        .order_by_desc(weight::Column::MeasuredDate)
        .one(db)
        .await
        .map_err(|e| e.to_string())?;

    let daily_note = daily_note::Entity::find()
        .filter(daily_note::Column::NoteDate.eq(target_date))
        .one(db)
        .await
        .map_err(|e| e.to_string())?
        .map(|note| note.content);

    let exercise_note = get_exercise_note_by_date(db, target_date).await?;
    let exercise_note_title = exercise_note
        .as_ref()
        .and_then(|note| note.title.clone());
    let exercise_note = exercise_note.map(|note| note.content);

    let meals = meal::Entity::find()
        .filter(meal::Column::MealDate.eq(target_date))
        .all(db)
        .await
        .map_err(|e| e.to_string())?;
    let total_calories: i32 = meals.iter().map(|m| m.calories.unwrap_or(0)).sum();
    let total_protein: f64 = meals.iter().map(|m| m.protein.unwrap_or(0.0)).sum();
    let total_carbs: f64 = meals.iter().map(|m| m.carbs.unwrap_or(0.0)).sum();
    let total_fat: f64 = meals.iter().map(|m| m.fat.unwrap_or(0.0)).sum();

    let exercises = exercise::Entity::find()
        .filter(exercise::Column::ExerciseDate.eq(target_date))
        .all(db)
        .await
        .map_err(|e| e.to_string())?;
    let total_duration: i32 = exercises.iter().map(|e| e.duration).sum();

    Ok(DashboardTodayResponse {
        date: target_date.to_string(),
        daily_note,
        exercise_note_title,
        exercise_note,
        weight: weight_record.map(map_weight),
        meals: DashboardMealsData {
            total_calories,
            total_protein,
            total_carbs,
            total_fat,
            meal_count: meals.len(),
            meals: meals.into_iter().map(map_meal).collect(),
        },
        exercises: DashboardExercisesData {
            total_duration,
            exercise_count: exercises.len(),
            exercises: exercises.into_iter().map(map_exercise).collect(),
        },
    })
}

pub async fn build_dashboard_range(
    db: &DatabaseConnection,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<DashboardWeekResponse, String> {
    if start_date > end_date {
        return Err("startDate must be <= endDate".to_string());
    }

    let days = ((end_date - start_date).num_days() + 1) as i32;
    let mut daily_data = Vec::new();

    for i in 0..days {
        let current_date = start_date + Duration::days(i as i64);

        let weight_value = weight::Entity::find()
            .filter(weight::Column::MeasuredDate.eq(current_date))
            .one(db)
            .await
            .map_err(|e| e.to_string())?
            .map(|record| record.weight);

        let daily_note = daily_note::Entity::find()
            .filter(daily_note::Column::NoteDate.eq(current_date))
            .one(db)
            .await
            .map_err(|e| e.to_string())?
            .map(|note| note.content);

        let exercise_note = get_exercise_note_by_date(db, current_date).await?;
        let exercise_note_title = exercise_note
            .as_ref()
            .and_then(|note| note.title.clone());
        let exercise_note = exercise_note.map(|note| note.content);

        let meals = meal::Entity::find()
            .filter(meal::Column::MealDate.eq(current_date))
            .all(db)
            .await
            .map_err(|e| e.to_string())?;
        let meal_items: Vec<String> = meals.iter().map(|m| m.food_name.clone()).collect();
        let meal_total_calories: i32 = meals.iter().map(|m| m.calories.unwrap_or(0)).sum();
        let mut meal_by_type: HashMap<String, Vec<String>> = HashMap::new();
        for meal in &meals {
            meal_by_type
                .entry(meal.meal_type.clone())
                .or_default()
                .push(meal.food_name.clone());
        }

        let exercises = exercise::Entity::find()
            .filter(exercise::Column::ExerciseDate.eq(current_date))
            .all(db)
            .await
            .map_err(|e| e.to_string())?;
        let exercise_items: Vec<String> =
            exercises.iter().map(|e| e.exercise_name.clone()).collect();
        let exercise_total_duration: i32 = exercises.iter().map(|e| e.duration).sum();

        daily_data.push(DashboardDayData {
            date: current_date.to_string(),
            daily_note,
            exercise_note_title,
            exercise_note,
            weight: weight_value,
            meals: DashboardWeekMealsData {
                items: meal_items,
                total_calories: meal_total_calories,
                by_type: meal_by_type,
            },
            exercises: DashboardWeekExercisesData {
                items: exercise_items,
                total_duration: exercise_total_duration,
            },
        });
    }

    Ok(DashboardWeekResponse {
        start_date: start_date.to_string(),
        end_date: end_date.to_string(),
        days,
        daily_data,
    })
}

pub async fn build_dashboard_week(
    db: &DatabaseConnection,
    days: i32,
) -> Result<DashboardWeekResponse, String> {
    let end_date = effective_today();
    let start_date = end_date - Duration::days((days - 1) as i64);
    build_dashboard_range(db, start_date, end_date).await
}

pub async fn build_dashboard_monthly_summary(
    db: &DatabaseConnection,
) -> Result<DashboardMonthlySummaryResponse, String> {
    let today = effective_today();
    let meals = meal::Entity::find()
        .order_by_asc(meal::Column::MealDate)
        .order_by_asc(meal::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())?;
    let exercises = exercise::Entity::find()
        .order_by_asc(exercise::Column::ExerciseDate)
        .order_by_asc(exercise::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())?;
    let weights = weight::Entity::find()
        .order_by_asc(weight::Column::MeasuredDate)
        .order_by_asc(weight::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())?;

    let mut first_candidates = Vec::new();
    for meal in &meals {
        first_candidates.push(meal.meal_date.to_string());
    }
    for exercise in &exercises {
        first_candidates.push(exercise.exercise_date.to_string());
    }
    for weight in &weights {
        first_candidates.push(weight.measured_date.to_string());
    }
    let first_date = first_candidates.iter().min().cloned();
    let last_date = first_candidates.iter().max().cloned();

    let mut months = BTreeSet::new();
    let mut monthly_meal_totals: HashMap<String, HashMap<String, i32>> = HashMap::new();
    let mut monthly_exercise_days: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut monthly_exercise_duration: HashMap<String, i32> = HashMap::new();
    let mut monthly_weight_samples: HashMap<String, Vec<(f64, weight::Model)>> = HashMap::new();

    for item in meals {
        if item.meal_date == today {
            continue;
        }
        let month = format!("{:04}-{:02}", item.meal_date.year(), item.meal_date.month());
        months.insert(month.clone());
        *monthly_meal_totals
            .entry(month)
            .or_default()
            .entry(item.meal_date.to_string())
            .or_default() += item.calories.unwrap_or(0);
    }

    for item in exercises {
        if item.exercise_date == today {
            continue;
        }
        let month = format!(
            "{:04}-{:02}",
            item.exercise_date.year(),
            item.exercise_date.month()
        );
        months.insert(month.clone());
        monthly_exercise_days
            .entry(month.clone())
            .or_default()
            .insert(item.exercise_date.to_string());
        *monthly_exercise_duration.entry(month).or_default() += item.duration;
    }

    for item in weights {
        if item.measured_date == today {
            continue;
        }
        let month = format!("{:04}-{:02}", item.measured_date.year(), item.measured_date.month());
        months.insert(month.clone());
        monthly_weight_samples
            .entry(month)
            .or_default()
            .push((item.measured_date.day0() as f64, item));
    }

    let mut total_weight_points = Vec::new();
    let mut total_smm_points = Vec::new();
    let mut total_body_fat_pct_points = Vec::new();
    let mut total_body_fat_mass_points = Vec::new();
    let mut initial_overall = None;
    let mut latest_overall = None;
    let mut month_rows = Vec::new();

    for month in months {
        let meal_days = monthly_meal_totals.get(&month).cloned().unwrap_or_default();
        let meal_day_count = meal_days.len();
        let avg_intake_calories = if meal_day_count > 0 {
            Some(meal_days.values().sum::<i32>() as f64 / meal_day_count as f64)
        } else {
            None
        };
        let exercise_days = monthly_exercise_days
            .get(&month)
            .map(|days| days.len())
            .unwrap_or(0);
        let total_exercise_duration = monthly_exercise_duration.get(&month).copied().unwrap_or(0);

        let weight_samples = monthly_weight_samples.get(&month).cloned().unwrap_or_default();
        let weight_points: Vec<(f64, f64)> =
            weight_samples.iter().map(|(x, w)| (*x, w.weight)).collect();
        let smm_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.skeletal_muscle_mass.map(|v| (*x, v)))
            .collect();
        let body_fat_pct_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.body_fat_percentage.map(|v| (*x, v)))
            .collect();
        let body_fat_mass_points: Vec<(f64, f64)> = weight_samples
            .iter()
            .filter_map(|(x, w)| w.body_fat_mass.map(|v| (*x, v)))
            .collect();

        total_weight_points.extend(weight_points.iter().copied());
        total_smm_points.extend(smm_points.iter().copied());
        total_body_fat_pct_points.extend(body_fat_pct_points.iter().copied());
        total_body_fat_mass_points.extend(body_fat_mass_points.iter().copied());

        let initial_body_metrics = weight_samples
            .first()
            .map(|(_, record)| monthly_body_metrics(record));
        let latest_body_metrics = weight_samples
            .last()
            .map(|(_, record)| monthly_body_metrics(record));
        if initial_overall.is_none() && initial_body_metrics.is_some() {
            initial_overall = initial_body_metrics.clone();
        }
        if latest_body_metrics.is_some() {
            latest_overall = latest_body_metrics.clone();
        }

        let is_first_month = month_rows.is_empty();

        month_rows.push(DashboardMonthlySummaryRow {
            month,
            meal_days: meal_day_count,
            avg_intake_calories: avg_intake_calories.map(|v| (v * 10.0).round() / 10.0),
            exercise_days,
            total_exercise_duration,
            weight_slope: round_option(calculate_slope(&weight_points), 2),
            skeletal_muscle_slope: round_option(calculate_slope(&smm_points), 2),
            body_fat_percentage_slope: round_option(calculate_slope(&body_fat_pct_points), 2),
            body_fat_mass_slope: round_option(calculate_slope(&body_fat_mass_points), 2),
            initial_body_metrics: if is_first_month {
                initial_body_metrics
            } else {
                None
            },
            latest_body_metrics,
        });
    }

    let total_meal_days = monthly_meal_totals.values().map(|days| days.len()).sum::<usize>();
    let total_meal_calories = monthly_meal_totals
        .values()
        .flat_map(|days| days.values())
        .sum::<i32>();
    let total_avg_intake_calories = if total_meal_days > 0 {
        Some((total_meal_calories as f64 / total_meal_days as f64 * 10.0).round() / 10.0)
    } else {
        None
    };
    let total_exercise_days = monthly_exercise_days.values().map(|days| days.len()).sum::<usize>();
    let total_exercise_duration = monthly_exercise_duration.values().sum::<i32>();

    Ok(DashboardMonthlySummaryResponse {
        first_date,
        last_date,
        month_count: month_rows.len(),
        total_summary: DashboardMonthlySummaryTotal {
            meal_days: total_meal_days,
            avg_intake_calories: total_avg_intake_calories,
            exercise_days: total_exercise_days,
            total_exercise_duration,
            weight_slope: round_option(calculate_slope(&total_weight_points), 2),
            skeletal_muscle_slope: round_option(calculate_slope(&total_smm_points), 2),
            body_fat_percentage_slope: round_option(calculate_slope(&total_body_fat_pct_points), 2),
            body_fat_mass_slope: round_option(calculate_slope(&total_body_fat_mass_points), 2),
            initial_body_metrics: initial_overall,
            latest_body_metrics: latest_overall,
        },
        months: month_rows,
    })
}
