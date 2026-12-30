use crate::format::raw::RAW_TO_ESCAPE;

use super::shared::alpha_numeric_to_raw;

pub fn hex_to_raw(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();
    while let Some(byte) = src_iter.next() {
        let Some(a_binary) = alpha_numeric_to_raw(byte) else {
            continue;
        };

        let Some(b_binary) = alpha_numeric_to_raw(src_iter.next()) else {
            dst.push(a_binary);
            continue;
        };

        dst.push(a_binary << 4 | b_binary);
    }
}

pub fn hex_to_escaped(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();
    while let Some(byte) = src_iter.next() {
        let Some(a) = alpha_numeric_to_raw(byte) else {
            continue;
        };

        let Some(b) = alpha_numeric_to_raw(src_iter.next()) else {
            dst.extend(RAW_TO_ESCAPE[a as usize]);
            continue;
        };

        dst.extend(RAW_TO_ESCAPE[(a << 4 | b) as usize]);
    }
}
