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
    Pu => "pu", Ppu => "ppu", Pbm => "pbm", Pk => "pk", Lbi => "lbi", Lbe => "lbe", Pm => "pm",
});
str_enum!(QuestionKind {
    Pg => "pg", Majemuk => "majemuk", BenarSalah => "benar_salah", IsianAngka => "isian_angka",
});

/// Koma dan titik desimal disamakan: "3,5" dan "3.5" sama-sama 3.5.
pub fn parse_number(input: &str) -> Option<f64> {
    input.trim().replace(',', ".").parse().ok()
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
    }
}
