// Re-export all entity modules
pub mod daily_note;
pub mod exercise;
pub mod exercise_note;
pub mod meal;
pub mod weight;

// Prelude for easy imports
pub mod prelude {
    pub use super::daily_note::Entity as DailyNote;
    pub use super::exercise::Entity as Exercise;
    pub use super::exercise_note::Entity as ExerciseNote;
    pub use super::meal::Entity as Meal;
    pub use super::weight::Entity as Weight;
}
