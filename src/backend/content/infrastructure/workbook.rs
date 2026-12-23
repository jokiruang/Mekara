use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use rust_xlsxwriter::{Format, Workbook, XlsxError};

use crate::backend::content::application::{HEADERS, MAX_ROWS, QuestionSheet};
use crate::shared::AppError;

const MAX_CELL_CHARS: usize = 20_000;

pub fn read_sheet(bytes: Vec<u8>) -> Result<QuestionSheet, AppError> {
    let unreadable = || AppError::invalid("File tidak bisa dibaca. Pakai template XLSX dari Mekara.");
    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| unreadable())?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(unreadable)?
        .map_err(|_| unreadable())?;
    let first = range.start().map_or(0, |(row, _)| row);
    let mut lines = range.rows();
    let headers: Vec<String> = lines
        .next()
        .ok_or_else(unreadable)?
        .iter()
        .map(|cell| text(cell).to_lowercase())
        .collect();
    if headers.len() < HEADERS.len() || HEADERS.iter().zip(&headers).any(|(want, got)| want != got) {
        return Err(AppError::invalid(
            "Judul kolom tidak sesuai template. Unduh template terbaru.",
        ));
    }
    let rows: Vec<(u32, Vec<String>)> = lines
        .enumerate()
        .map(|(index, cells)| {
            let cells = cells.iter().take(HEADERS.len()).map(text).collect();
            (first + index as u32 + 2, cells)
        })
        .filter(|(_, cells): &(u32, Vec<String>)| cells.iter().any(|cell| !cell.is_empty()))
        .collect();
    if rows.is_empty() {
        return Err(AppError::invalid("File tidak berisi soal."));
    }
    if rows.len() > MAX_ROWS {
        return Err(AppError::invalid(format!("Maksimal {MAX_ROWS} soal per file.")));
    }
    Ok(QuestionSheet { rows })
}

fn text(cell: &Data) -> String {
    cell.to_string().trim().chars().take(MAX_CELL_CHARS).collect()
}

pub fn template() -> Result<Vec<u8>, XlsxError> {
    let examples: [[&str; 15]; 4] = [
        [
            "pu",
            "pg",
            "Penalaran Logis",
            "sedang",
            "",
            "Berapa 1 + 1?",
            "1",
            "2",
            "3",
            "4",
            "5",
            "B",
            "",
            "1 + 1 = 2",
            "",
        ],
        [
            "pu",
            "majemuk",
            "Bilangan",
            "mudah",
            "",
            "Mana yang genap?",
            "2",
            "3",
            "4",
            "5",
            "7",
            "A,C",
            "",
            "2 dan 4 habis dibagi 2",
            "",
        ],
        [
            "pu",
            "benar_salah",
            "Bilangan",
            "sulit",
            "",
            "Tentukan benar atau salah.",
            "2 genap",
            "3 genap",
            "4 genap",
            "",
            "",
            "B,S,B",
            "",
            "3 ganjil",
            "",
        ],
        [
            "pk",
            "isian_angka",
            "Pecahan",
            "sedang",
            "",
            "Berapa 5 / 2?",
            "",
            "",
            "",
            "",
            "",
            "2,5",
            "0,01",
            "5 / 2 = 2,5",
            "",
        ],
    ];
    let mut workbook = Workbook::new();
    let bold = Format::new().set_bold();
    let sheet = workbook.add_worksheet().set_name("Soal")?;
    for (column, header) in HEADERS.iter().enumerate() {
        sheet.write_string_with_format(0, column as u16, *header, &bold)?;
        sheet.set_column_width(column as u16, if column == 5 || column == 13 { 40 } else { 16 })?;
    }
    for (row, cells) in examples.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            sheet.write_string(row as u32 + 1, column as u16, *cell)?;
        }
    }
    workbook.save_to_buffer()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::content::application::parse_rows;
    use crate::backend::content::domain::SubtestType;

    #[test]
    fn template_bisa_diimport_lagi() {
        let sheet = read_sheet(template().unwrap()).unwrap();
        let (preview, _) = parse_rows(sheet, &[SubtestType::Pu, SubtestType::Pk]);
        assert_eq!((preview.valid, preview.invalid), (4, 0));
        assert_eq!(preview.rows[0].row, 2);
    }

    #[test]
    fn bukan_xlsx_ditolak() {
        assert!(read_sheet(b"bukan excel".to_vec()).is_err());
    }
}
