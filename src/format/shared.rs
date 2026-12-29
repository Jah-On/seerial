pub fn alpha_numeric_to_raw(byte: Option<&u8>) -> Option<u8> {
    match byte {
        Some(val @ b'0'..=b'9') => Some(val - 0x30),
        Some(val @ b'A'..=b'F') => Some(val - 0x37),
        Some(val @ b'a'..=b'f') => Some(val - 0x57),
        _ => None,
    }
}

pub fn alpha_numeric(byte: Option<&u8>) -> Option<u8> {
    match byte {
        Some(val @ b'0'..=b'9') => Some(*val),
        Some(val @ b'A'..=b'F') => Some(*val),
        Some(val @ b'a'..=b'f') => Some(*val),
        _ => None,
    }
}
