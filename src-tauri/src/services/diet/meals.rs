use chrono::NaiveDate;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
};

use crate::db::models::meal;

use super::normalize_meal_type;

#[derive(Debug, Clone)]
pub struct MealCreateInput {
    pub meal_date: NaiveDate,
    pub meal_type: String,
    pub food_name: String,
    pub calories: Option<i32>,
    pub protein: Option<f64>,
    pub carbs: Option<f64>,
    pub fat: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct MealPatch {
    pub meal_date: Option<NaiveDate>,
    pub meal_type: Option<String>,
    pub food_name: Option<String>,
    pub calories: Option<Option<i32>>,
    pub protein: Option<Option<f64>>,
    pub carbs: Option<Option<f64>>,
    pub fat: Option<Option<f64>>,
}

pub async fn list_meals(
    db: &DatabaseConnection,
    meal_date: Option<NaiveDate>,
) -> Result<Vec<meal::Model>, String> {
    let mut query = meal::Entity::find();

    if let Some(date) = meal_date {
        query = query.filter(meal::Column::MealDate.eq(date));
    }

    query
        .order_by_desc(meal::Column::MealDate)
        .order_by_desc(meal::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_meal_by_id(db: &DatabaseConnection, id: i32) -> Result<meal::Model, String> {
    meal::Entity::find_by_id(id)
        .one(db)
        .await
        .map_err(|e| e.to_string())?
        .ok_or("Meal record not found".to_string())
}

pub async fn get_meals_by_date(
    db: &DatabaseConnection,
    date: NaiveDate,
) -> Result<Vec<meal::Model>, String> {
    meal::Entity::find()
        .filter(meal::Column::MealDate.eq(date))
        .order_by_asc(meal::Column::MealType)
        .order_by_asc(meal::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_meals_by_date_range(
    db: &DatabaseConnection,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<Vec<meal::Model>, String> {
    meal::Entity::find()
        .filter(meal::Column::MealDate.gte(start_date))
        .filter(meal::Column::MealDate.lte(end_date))
        .order_by_asc(meal::Column::MealDate)
        .order_by_asc(meal::Column::MealType)
        .order_by_asc(meal::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn find_meals_by_date_and_name(
    db: &DatabaseConnection,
    date: NaiveDate,
    name: &str,
) -> Result<Vec<meal::Model>, String> {
    meal::Entity::find()
        .filter(meal::Column::MealDate.eq(date))
        .filter(meal::Column::FoodName.eq(name))
        .all(db)
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_meal(
    db: &DatabaseConnection,
    input: MealCreateInput,
) -> Result<meal::Model, String> {
    let meal_type = normalize_meal_type(&input.meal_type)?;
    let new_meal = meal::ActiveModel {
        meal_date: Set(input.meal_date),
        meal_type: Set(meal_type),
        food_name: Set(input.food_name),
        calories: Set(input.calories),
        protein: Set(input.protein),
        carbs: Set(input.carbs),
        fat: Set(input.fat),
        ..Default::default()
    };

    new_meal.insert(db).await.map_err(|e| e.to_string())
}

pub async fn update_meal(
    db: &DatabaseConnection,
    id: i32,
    patch: MealPatch,
) -> Result<meal::Model, String> {
    let existing = get_meal_by_id(db, id).await?;
    let mut active: meal::ActiveModel = existing.into();

    if let Some(value) = patch.meal_date {
        active.meal_date = Set(value);
    }
    if let Some(value) = patch.meal_type {
        active.meal_type = Set(normalize_meal_type(&value)?);
    }
    if let Some(value) = patch.food_name {
        active.food_name = Set(value);
    }
    if let Some(value) = patch.calories {
        active.calories = Set(value);
    }
    if let Some(value) = patch.protein {
        active.protein = Set(value);
    }
    if let Some(value) = patch.carbs {
        active.carbs = Set(value);
    }
    if let Some(value) = patch.fat {
        active.fat = Set(value);
    }

    active.update(db).await.map_err(|e| e.to_string())
}

pub async fn delete_meal_by_id(db: &DatabaseConnection, id: i32) -> Result<bool, String> {
    let result = meal::Entity::delete_by_id(id)
        .exec(db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected > 0)
}

pub async fn delete_meals_by_date(db: &DatabaseConnection, date: NaiveDate) -> Result<u64, String> {
    meal::Entity::delete_many()
        .filter(meal::Column::MealDate.eq(date))
        .exec(db)
        .await
        .map(|result| result.rows_affected)
        .map_err(|e| e.to_string())
}
