pub trait AlphaNumeric {
    fn alpha_numeric_to_raw(self) -> Option<u8>;
    fn alpha_numeric(self) -> Option<u8>;
}

impl AlphaNumeric for &u8 {
    fn alpha_numeric_to_raw(self) -> Option<u8> {
        match self {
            val @ b'0'..=b'9' => Some(val - 0x30),
            val @ b'A'..=b'F' => Some(val - 0x37),
            val @ b'a'..=b'f' => Some(val - 0x57),
            _ => None,
        }
    }

    fn alpha_numeric(self) -> Option<u8> {
        match self {
            val @ b'0'..=b'9' => Some(*val),
            val @ b'A'..=b'F' => Some(*val),
            val @ b'a'..=b'f' => Some(*val),
            _ => None,
        }
    }
}

impl AlphaNumeric for Option<&u8> {
    fn alpha_numeric_to_raw(self) -> Option<u8> {
        match self {
            Some(val @ b'0'..=b'9') => Some(val - 0x30),
            Some(val @ b'A'..=b'F') => Some(val - 0x37),
            Some(val @ b'a'..=b'f') => Some(val - 0x57),
            _ => None,
        }
    }

    fn alpha_numeric(self) -> Option<u8> {
        match self {
            Some(val @ b'0'..=b'9') => Some(*val),
            Some(val @ b'A'..=b'F') => Some(*val),
            Some(val @ b'a'..=b'f') => Some(*val),
            _ => None,
        }
    }
}

pub fn alpha_numeric_to_raw<T: AlphaNumeric>(value: T) -> Option<u8> {
    value.alpha_numeric_to_raw()
}

pub fn alpha_numeric<T: AlphaNumeric>(value: T) -> Option<u8> {
    value.alpha_numeric()
}
