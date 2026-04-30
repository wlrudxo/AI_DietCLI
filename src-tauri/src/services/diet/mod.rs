// Diet domain service
// Handles meals, exercises, weights, and dashboard

pub mod actions;
pub mod dashboard;
pub mod daily_notes;
pub mod exercise_notes;
pub mod exercises;
pub mod meals;
pub mod reads;
pub mod weights;

pub use actions::{execute_cud_action, execute_read_action, get_action_noun, is_diet_action};
pub use dashboard::{
    build_dashboard_monthly_summary, build_dashboard_range, build_dashboard_today,
    build_dashboard_week, DashboardMonthlyBodyMetrics, DashboardMonthlySummaryResponse,
    DashboardTodayResponse, DashboardWeekResponse,
};
pub use daily_notes::{
    delete_daily_note_by_date, get_daily_note_by_date, upsert_daily_note, DailyNoteUpsertResult,
};
pub use exercise_notes::{
    delete_exercise_note_by_date, get_exercise_note_by_date, upsert_exercise_note,
    ExerciseNoteUpsertResult,
};
pub use exercises::{
    create_exercise, delete_exercise_by_id, delete_exercises_by_date, get_exercise_by_id,
    get_exercises_by_date, get_exercises_by_date_range, list_exercises, update_exercise,
    ExerciseCreateInput, ExercisePatch,
};
pub use meals::{
    create_meal, delete_meal_by_id, delete_meals_by_date, find_meals_by_date_and_name,
    get_meal_by_id, get_meals_by_date, get_meals_by_date_range, list_meals, update_meal,
    MealCreateInput, MealPatch,
};
pub use weights::{
    create_weight, delete_weight_by_date, delete_weight_by_id, get_weight_by_date,
    get_weight_by_id, list_recent_weights, list_weights_by_date_range, update_weight_by_date,
    update_weight_by_id, DuplicateWeightStrategy, WeightCreateInput, WeightPatch,
};

// Meal type mapping (Korean -> English)
pub const MEAL_TYPE_MAP: &[(&str, &str)] = &[
    ("아침", "breakfast"),
    ("점심", "lunch"),
    ("저녁", "dinner"),
    ("간식", "snack"),
    ("보충제", "supplement"),
    ("breakfast", "breakfast"),
    ("lunch", "lunch"),
    ("dinner", "dinner"),
    ("snack", "snack"),
    ("supplement", "supplement"),
];

pub fn normalize_meal_type(meal_type: &str) -> Result<String, String> {
    let meal_type = meal_type.trim();
    if meal_type.is_empty() {
        return Err("meal_type is required".to_string());
    }

    for (key, value) in MEAL_TYPE_MAP {
        if key.eq_ignore_ascii_case(meal_type) {
            return Ok(String::from(*value));
        }
    }

    Err(format!("Unknown meal_type: {}", meal_type))
}

pub fn map_meal_type(input: Option<&String>) -> Result<String, String> {
    let meal_type = input
        .map(|s| s.as_str())
        .ok_or_else(|| "meal_type is required".to_string())?;
    normalize_meal_type(meal_type)
}
