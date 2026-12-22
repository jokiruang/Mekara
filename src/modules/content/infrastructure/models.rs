use laravel::{model::model, time::Timestamp};

#[model(table = "contents")]
pub struct ContentRow {
    pub id: u64,
    pub title: String,
    pub kind: String,
    pub mode: Option<String>,
    pub status: String,
    pub is_trial_only: bool,
    pub current_version_id: Option<u64>,
    pub created_by: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
#[model(table = "content_versions")]
pub struct ContentVersionRow {
    pub id: u64,
    pub content_id: u64,
    pub version_no: i32,
    pub frozen_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
}

#[model(table = "content_sections")]
pub struct ContentSectionRow {
    pub id: u64,
    pub version_id: u64,
    pub subtest_type: String,
    pub position: i32,
    pub duration_minutes: i32,
}

#[model(table = "questions")]
pub struct QuestionRow {
    pub id: u64,
    pub section_id: u64,
    pub position: i32,
    pub kind: String,
    pub body: String,
    pub explanation: String,
    pub quick_trick: Option<String>,
    pub image_path: Option<String>,
    pub numeric_answer: Option<f64>,
    pub numeric_tolerance: f64,
}

#[model(table = "question_options")]
pub struct QuestionOptionRow {
    pub id: u64,
    pub question_id: u64,
    pub label: String,
    pub body: String,
    pub is_correct: bool,
}

#[model(table = "question_statements")]
pub struct QuestionStatementRow {
    pub id: u64,
    pub question_id: u64,
    pub position: i32,
    pub body: String,
    pub correct_value: Option<bool>,
}
