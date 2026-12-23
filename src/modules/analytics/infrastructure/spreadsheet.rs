use rust_xlsxwriter::{Format, Workbook};

use crate::shared::AppError;

#[derive(Debug, Clone)]
pub enum Cell {
    Text(String),
    Number(i64),
    Empty,
}

impl From<&str> for Cell {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<i64> for Cell {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<Option<&str>> for Cell {
    fn from(value: Option<&str>) -> Self {
        value.map_or(Self::Empty, Self::from)
    }
}

impl From<Option<i64>> for Cell {
    fn from(value: Option<i64>) -> Self {
        value.map_or(Self::Empty, Self::from)
    }
}

/// Teks yang diawali tanda rumus diberi kutip, supaya nama siswa tidak dijalankan Excel sebagai rumus.
fn escape(text: &str) -> String {
    let safe = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_string()
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

pub fn to_csv(headers: &[&str], rows: &[Vec<Cell>]) -> Vec<u8> {
    // BOM membuat Excel membaca berkas sebagai UTF-8.
    let mut out = String::from("\u{feff}");
    out.push_str(&headers.iter().map(|h| escape(h)).collect::<Vec<_>>().join(","));
    for row in rows {
        out.push_str("\r\n");
        let line: Vec<String> = row
            .iter()
            .map(|cell| match cell {
                Cell::Text(text) => escape(text),
                Cell::Number(number) => number.to_string(),
                Cell::Empty => String::new(),
            })
            .collect();
        out.push_str(&line.join(","));
    }
    out.into_bytes()
}

pub fn to_xlsx(headers: &[&str], rows: &[Vec<Cell>]) -> Result<Vec<u8>, AppError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let bold = Format::new().set_bold();
    for (column, header) in headers.iter().enumerate() {
        sheet
            .write_string_with_format(0, column as u16, *header, &bold)
            .map_err(AppError::system)?;
    }
    for (index, row) in rows.iter().enumerate() {
        for (column, cell) in row.iter().enumerate() {
            let (row, column) = (index as u32 + 1, column as u16);
            match cell {
                Cell::Text(text) => sheet.write_string(row, column, text).map_err(AppError::system)?,
                Cell::Number(number) => sheet
                    .write_number(row, column, *number as f64)
                    .map_err(AppError::system)?,
                Cell::Empty => continue,
            };
        }
    }
    workbook.save_to_buffer().map_err(AppError::system)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rumus_dinetralkan_dan_kutip_digandakan() {
        let csv = to_csv(
            &["Nama", "Nilai"],
            &[vec!["=1+1".into(), 5.into()], vec!["A \"B\"".into(), Cell::Empty]],
        );
        let text = String::from_utf8(csv).unwrap();
        assert!(text.contains("\"'=1+1\",5"));
        assert!(text.contains("\"A \"\"B\"\"\","));
    }

    #[test]
    fn xlsx_terbentuk() {
        let bytes = to_xlsx(&["Nama"], &[vec!["Zaid".into()]]).unwrap();
        assert!(bytes.starts_with(b"PK"));
    }
}
