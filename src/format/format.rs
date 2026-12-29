#[derive(Clone, PartialEq)]
pub enum Format {
    Raw,
    Escaped,
    Hex,
}

impl Format {
    pub const fn as_str_array() -> &'static [&'static str] {
        return &["Raw", "Escaped", "Hexidecimal"];
    }

    pub fn as_index(&self) -> usize {
        match self {
            Format::Escaped => 1,
            Format::Hex => 2,
            _ => 0,
        }
    }

    pub fn from_index(index: usize) -> Format {
        match index {
            1 => Self::Escaped,
            2 => Self::Hex,
            _ => Self::Raw,
        }
    }
}
