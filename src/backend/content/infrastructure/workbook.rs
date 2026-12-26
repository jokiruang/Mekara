use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use rust_xlsxwriter::{Format, Workbook, XlsxError};

use crate::backend::content::application::{HEADERS, IMAGE, MAX_ROWS, OPTIONAL_COLUMNS, QuestionSheet};
use crate::shared::AppError;

const MAX_CELL_CHARS: usize = 20_000;

const REQUIRED_COLUMNS: usize = HEADERS.len() - OPTIONAL_COLUMNS;

/// Excel dikenali dari isinya, bukan dari nama file. Selain itu dibaca sebagai CSV.
pub fn read_sheet(bytes: Vec<u8>) -> Result<QuestionSheet, AppError> {
    if bytes.starts_with(b"PK") {
        read_xlsx(bytes)
    } else {
        read_csv(&bytes)
    }
}

fn read_xlsx(bytes: Vec<u8>) -> Result<QuestionSheet, AppError> {
    let unreadable = || AppError::invalid("File tidak bisa dibaca. Pakai template dari Mekara.");
    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| unreadable())?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(unreadable)?
        .map_err(|_| unreadable())?;
    let first = range.start().map_or(0, |(row, _)| row);
    let mut lines = range.rows().map(|cells| cells.iter().map(text).collect::<Vec<_>>());
    check_headers(&lines.next().ok_or_else(unreadable)?)?;
    collect((first + 2..).zip(lines))
}

fn read_csv(bytes: &[u8]) -> Result<QuestionSheet, AppError> {
    let content = std::str::from_utf8(bytes)
        .map_err(|_| AppError::invalid("File tidak bisa dibaca. Simpan sebagai XLSX atau \"CSV UTF-8\"."))?
        .trim_start_matches('\u{feff}');
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter(content))
        .from_reader(content.as_bytes());
    let mut lines = Vec::new();
    // Template lama punya kolom lebih sedikit, jadi batasnya mengikuti judul di file itu sendiri.
    let mut width = HEADERS.len();
    for (row, record) in (1u32..).zip(reader.records()) {
        let record = record.map_err(|_| AppError::invalid(format!("Baris {row} tidak bisa dibaca.")))?;
        if row == 1 {
            let titles = (1..).zip(record.iter()).filter(|(_, cell)| !cell.trim().is_empty());
            width = width.min(titles.map(|(column, _)| column).last().unwrap_or(0));
        }
        // Pemisah di dalam teks tanpa tanda kutip menggeser semua kolom setelahnya.
        if record.iter().skip(width).any(|cell| !cell.trim().is_empty()) {
            return Err(AppError::invalid(format!(
                "Baris {row} punya kolom berlebih. Teks yang mengandung koma atau titik koma harus diapit tanda kutip (\")."
            )));
        }
        lines.push(record.iter().map(clean).collect::<Vec<_>>());
    }
    let mut lines = lines.into_iter();
    check_headers(&lines.next().unwrap_or_default())?;
    collect((2..).zip(lines))
}

/// Excel berbahasa Indonesia menyimpan CSV dengan titik koma, yang lain dengan koma.
fn delimiter(content: &str) -> u8 {
    let header = content.lines().next().unwrap_or_default();
    (*b";\t,")
        .into_iter()
        .max_by_key(|mark| header.bytes().filter(|byte| byte == mark).count())
        .unwrap_or(b',')
}

fn check_headers(headers: &[String]) -> Result<(), AppError> {
    if headers.len() < REQUIRED_COLUMNS
        || HEADERS
            .iter()
            .zip(headers)
            .any(|(want, got)| *want != got.to_lowercase())
    {
        return Err(AppError::invalid(
            "Judul kolom tidak sesuai template. Unduh template terbaru.",
        ));
    }
    Ok(())
}

fn collect(lines: impl Iterator<Item = (u32, Vec<String>)>) -> Result<QuestionSheet, AppError> {
    let rows: Vec<(u32, Vec<String>)> = lines
        .map(|(row, mut cells)| {
            cells.truncate(HEADERS.len());
            (row, cells)
        })
        .filter(|(_, cells)| cells.iter().any(|cell| !cell.is_empty()))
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
    clean(&cell.to_string())
}

fn clean(cell: &str) -> String {
    cell.trim().chars().take(MAX_CELL_CHARS).collect()
}

const EXAMPLES: [[&str; 17]; 5] = [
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
        "",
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
        "",
        "",
    ],
    [
        "pu",
        "benar_salah",
        "Bilangan",
        "sulit",
        "Perhatikan tiga bilangan berikut.\n| Nama | Nilai |\n| P | 2 |\n| Q | 3 |\n| R | 4 |",
        "Tentukan benar atau salah.",
        "P genap",
        "Q genap",
        "R genap",
        "",
        "",
        "B,S,B",
        "",
        "Q bernilai 3, jadi ganjil",
        "",
        "",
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
        "",
        "",
    ],
    [
        "lip",
        "pg",
        "Biologi",
        "sedang",
        "Tumbuhan di tempat gelap tumbuh lebih tinggi, tetapi batangnya pucat dan lemah.",
        "Apa yang paling mungkin menyebabkan batangnya pucat?",
        "Kekurangan klorofil",
        "Kelebihan air",
        "Suhu terlalu rendah",
        "Tanah terlalu subur",
        "Akar terlalu panjang",
        "A",
        "",
        "Klorofil butuh cahaya untuk terbentuk",
        "",
        "",
        "saintek",
    ],
];

pub fn template() -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let bold = Format::new().set_bold();
    let sheet = workbook.add_worksheet().set_name("Soal")?;
    for (column, header) in HEADERS.iter().enumerate() {
        sheet.write_string_with_format(0, column as u16, *header, &bold)?;
        sheet.set_column_width(column as u16, if column == 5 || column == 13 { 40 } else { 16 })?;
    }
    for (row, cells) in EXAMPLES.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            sheet.write_string(row as u32 + 1, column as u16, *cell)?;
        }
    }
    workbook.save_to_buffer()
}

/// Titik koma dipilih supaya langsung rapi di Excel berbahasa Indonesia; BOM membuatnya terbaca sebagai UTF-8.
pub fn template_csv() -> Result<Vec<u8>, csv::Error> {
    template_with_image("")
}

/// `image` mengisi kolom gambar di contoh pertama.
pub(super) fn template_with_image(image: &str) -> Result<Vec<u8>, csv::Error> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer("\u{feff}".as_bytes().to_vec());
    writer.write_record(HEADERS)?;
    let mut examples = EXAMPLES;
    examples[0][IMAGE] = image;
    for cells in examples {
        writer.write_record(cells)?;
    }
    writer.into_inner().map_err(|error| error.into_error().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::content::application::{ImportFile, ImportPreview, parse_rows};
    use crate::backend::content::domain::SubtestType;

    fn preview(sheet: QuestionSheet, allowed: &[SubtestType]) -> ImportPreview {
        let images = Default::default();
        parse_rows(&ImportFile { sheet, images }, allowed).0
    }

    #[test]
    fn template_bisa_diimport_lagi() {
        let sheet = read_sheet(template().unwrap()).unwrap();
        let preview = preview(sheet, &[SubtestType::Pu, SubtestType::Pk, SubtestType::Lip]);
        assert_eq!((preview.valid, preview.invalid), (5, 0));
        assert_eq!(preview.rows[0].row, 2);
    }

    #[test]
    fn template_csv_sama_dengan_excel() {
        let (csv, xlsx) = (
            read_sheet(template_csv().unwrap()).unwrap(),
            read_sheet(template().unwrap()).unwrap(),
        );
        assert_eq!(csv.rows, xlsx.rows);
        assert!(csv.rows[2].1[4].contains("\n| P | 2 |"));
    }

    #[test]
    fn stimulus_csv_boleh_berisi_koma_dan_baris_baru() {
        let file = format!(
            "{}\r\npu,pg,,,\"Ani, Budi, dan Citra.\r\nMereka \"\"teman\"\".\",Siapa?,Ani,Budi,,,,A,,Jelas,\r\n",
            HEADERS[..15].join(",")
        );
        let sheet = read_sheet(file.into_bytes()).unwrap();
        assert_eq!(sheet.rows[0].0, 2);
        assert_eq!(sheet.rows[0].1[4], "Ani, Budi, dan Citra.\r\nMereka \"teman\".");
        assert_eq!(preview(sheet, &[SubtestType::Pu]).valid, 1);
    }

    #[test]
    fn file_dari_template_lama_tetap_terbaca() {
        for columns in [15, 16] {
            let row = "pu,pg,,,,Siapa?,Ani,Budi,,,,A,,Jelas,";
            let file = format!("{}\n{row}", HEADERS[..columns].join(","));
            let sheet = read_sheet(file.into_bytes()).unwrap();
            assert_eq!(preview(sheet, &[SubtestType::Pu]).valid, 1);
        }
    }

    #[test]
    fn koma_tanpa_kutip_dilaporkan() {
        let file = format!(
            "{}\npu,pg,,,Ani, Budi, dan Citra,Siapa?,Ani,Budi,,,,A,,Jelas,trik",
            HEADERS[..15].join(",")
        );
        let Err(AppError::Invalid(problems)) = read_sheet(file.into_bytes()) else {
            panic!("harusnya ditolak");
        };
        assert!(problems[0].starts_with("Baris 2"));
    }

    #[test]
    fn file_lain_ditolak() {
        assert!(read_sheet(b"bukan excel".to_vec()).is_err());
        assert!(read_sheet(b"PK rusak".to_vec()).is_err());
        assert!(read_sheet(vec![0xd0, 0xcf, 0x11, 0xe0]).is_err());
        assert!(read_sheet(vec![]).is_err());
    }
}
