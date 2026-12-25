mod timeline;

pub use timeline::{Mode, SectionStatus, TimedSection, Timeline};

pub const MAX_ATTEMPTS: i64 = 5;
/// Kelonggaran untuk jawaban yang masih di perjalanan saat waktu habis.
pub const GRACE_SECS: i64 = 3;

/// Akurasi dalam persen. `None` kalau tidak ada soal yang dinilai.
pub fn accuracy(correct: i64, valid: i64) -> Option<f64> {
    (valid > 0).then_some(correct as f64 / valid as f64 * 100.0)
}

/// Jawaban hanya boleh kosong, teks pendek, atau daftar pendek.
pub fn is_answer(value: &serde_json::Value) -> bool {
    use serde_json::Value;
    match value {
        Value::Null => true,
        Value::String(text) => text.len() <= 40,
        Value::Array(items) => {
            items.len() <= 10
                && items.iter().all(|item| match item {
                    Value::Null | Value::Bool(_) => true,
                    Value::String(text) => text.len() <= 2,
                    _ => false,
                })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn akurasi_tanpa_soal_adalah_na() {
        assert_eq!(accuracy(0, 0), None);
        assert_eq!(accuracy(3, 4), Some(75.0));
    }

    #[test]
    fn bentuk_jawaban_dibatasi() {
        assert!(is_answer(&json!("A")) && is_answer(&json!(["A", "C"])) && is_answer(&json!([true, null])));
        assert!(!is_answer(&json!({ "a": 1 })) && !is_answer(&json!("x".repeat(41))));
    }
}
