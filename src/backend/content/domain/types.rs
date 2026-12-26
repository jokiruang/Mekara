use super::error::ContentError;

macro_rules! str_enum  {
    ($name:ident {$($variant:ident => $text:literal), + $(,)?}) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            pub fn parse(value: &str) -> Result<Self, ContentError> {
                match value {
                    $($text => Ok(Self::$variant),)+
                    other => Err(ContentError::InvalidValue(stringify!($name), other.to_string())),
                }
            }
        }
    };
}

str_enum!(ContentKind { Tryout => "tryout", Subtest => "subtest" });
str_enum!(ContentMode { Latihan => "latihan", Simulasi => "simulasi" });
str_enum!(ContentStatus { Draft => "draft", Ready => "ready", Archived => "archived" });
str_enum!(SubtestType {
    Pu => "pu", Ppu => "ppu", Pbm => "pbm", Pk => "pk", Lbi => "lbi", Lip => "lip", Lbe => "lbe",
    Pm => "pm",
});
str_enum!(Domain { Saintek => "saintek", Soshum => "soshum" });
str_enum!(QuestionKind {
    Pg => "pg", Majemuk => "majemuk", BenarSalah => "benar_salah", IsianAngka => "isian_angka",
});

str_enum!(Difficulty { Mudah => "mudah", Sedang => "sedang", Sulit => "sulit" });

impl SubtestType {
    /// LBI sudah diganti LIP sejak SNBT 2027. Hanya konten dan nilai lama yang masih memakainya.
    pub fn is_retired(self) -> bool {
        self == Self::Lbi
    }

    /// Hanya soal LIP yang digolongkan ke Saintek atau Soshum.
    pub fn has_domain(self) -> bool {
        self == Self::Lip
    }
}

/// Kategori yang dilihat Admin. Di tabel disimpan sebagai pasangan `kind` dan `mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Latihan,
    Simulasi,
    Subtes,
}

impl Category {
    pub fn parse(value: &str) -> Result<Self, ContentError> {
        match value {
            "latihan" => Ok(Self::Latihan),
            "simulasi" => Ok(Self::Simulasi),
            "subtes" => Ok(Self::Subtes),
            other => Err(ContentError::InvalidValue("kategori", other.to_string())),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Latihan => "latihan",
            Self::Simulasi => "simulasi",
            Self::Subtes => "subtes",
        }
    }

    pub fn from_columns(kind: ContentKind, mode: Option<ContentMode>) -> Self {
        match (kind, mode) {
            (ContentKind::Subtest, _) => Self::Subtes,
            (ContentKind::Tryout, Some(ContentMode::Simulasi)) => Self::Simulasi,
            (ContentKind::Tryout, _) => Self::Latihan,
        }
    }

    pub fn to_columns(self) -> (ContentKind, Option<ContentMode>) {
        match self {
            Self::Latihan => (ContentKind::Tryout, Some(ContentMode::Latihan)),
            Self::Simulasi => (ContentKind::Tryout, Some(ContentMode::Simulasi)),
            Self::Subtes => (ContentKind::Subtest, None),
        }
    }
}

/// Koma dan titik desimal disamakan: "3,5" dan "3.5" sama-sama 3.5.
pub fn parse_number(input: &str) -> Option<f64> {
    input
        .trim()
        .replace(',', ".")
        .parse()
        .ok()
        .filter(|number: &f64| number.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_bolak_balik_string() {
        assert_eq!(QuestionKind::parse("benar_salah").unwrap().as_str(), "benar_salah");
        assert!(SubtestType::parse("xyz").is_err());
    }

    #[test]
    fn koma_dan_titik_disamakan() {
        assert_eq!(parse_number("3,5"), Some(3.5));
        assert_eq!(parse_number(" 3.5 "), Some(3.5));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("inf"), None);
    }
}
