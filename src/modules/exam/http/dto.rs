use serde::Serialize;
use serde_json::Value;

use crate::modules::content::application::Question;
use crate::modules::content::infrastructure::signed_url;
use crate::modules::exam::application::SavedAnswer;

const IMAGE_MINUTES: i64 = 240;

#[derive(Serialize)]
pub struct ChoiceDto {
    pub label: String,
    pub body: String,
}

/// Soal untuk ruang ujian. Tidak punya kolom kunci, jadi kunci tidak mungkin ikut terkirim.
#[derive(Serialize)]
pub struct ExamQuestionDto {
    pub id: u64,
    pub kind: &'static str,
    pub stimulus: String,
    pub body: String,
    pub image_url: Option<String>,
    pub options: Vec<ChoiceDto>,
    pub statements: Vec<String>,
}

/// Soal untuk review setelah ujian selesai.
#[derive(Serialize)]
pub struct ReviewQuestionDto {
    #[serde(flatten)]
    pub question: ExamQuestionDto,
    pub key: String,
    pub correct_options: Vec<String>,
    pub correct_statements: Vec<Option<bool>>,
    pub explanation: String,
    pub quick_trick: Option<String>,
    pub excluded: bool,
    pub answer: Option<Value>,
    pub is_correct: Option<bool>,
    pub favorite: bool,
}

impl ExamQuestionDto {
    pub async fn new(question: &Question) -> Self {
        Self {
            id: question.id.unwrap_or_default(),
            kind: question.kind.as_str(),
            stimulus: question.stimulus.clone(),
            body: question.body.clone(),
            image_url: signed_url(question.image_path.as_deref(), IMAGE_MINUTES).await,
            options: question
                .options
                .iter()
                .map(|option| ChoiceDto {
                    label: option.label.clone(),
                    body: option.body.clone(),
                })
                .collect(),
            statements: question.statements.iter().map(|s| s.body.clone()).collect(),
        }
    }
}

impl ReviewQuestionDto {
    pub async fn new(question: &Question, saved: Option<&SavedAnswer>, excluded: bool, favorite: bool) -> Self {
        Self {
            question: ExamQuestionDto::new(question).await,
            key: question.key_text(),
            correct_options: question
                .options
                .iter()
                .filter(|option| option.is_correct)
                .map(|option| option.label.clone())
                .collect(),
            correct_statements: question.statements.iter().map(|s| s.correct).collect(),
            explanation: question.explanation.clone(),
            quick_trick: question.quick_trick.clone(),
            excluded,
            answer: saved.and_then(|saved| saved.answer.clone()),
            is_correct: saved.and_then(|saved| saved.is_correct),
            favorite,
        }
    }
}
