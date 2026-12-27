use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ReadingGoal {
    pub id: u64,
    pub user_id: u64,
    pub year: i16,
    pub target: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
