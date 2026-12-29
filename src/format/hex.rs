use crate::format::raw::RAW_TO_ESCAPE;

use super::shared::alpha_numeric_to_raw;
use std::slice::Iter;

pub fn hex_to_raw(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    while let Some(byte) = src.next() {
        let Some(a_binary) = alpha_numeric_to_raw(Some(byte)) else {
            continue;
        };

        let Some(b_binary) = alpha_numeric_to_raw(src.next()) else {
            dst.push(a_binary);
            continue;
        };

        dst.push(a_binary << 4 | b_binary);
    }
}

pub fn hex_to_escaped(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    while let Some(byte) = src.next() {
        let Some(a) = alpha_numeric_to_raw(Some(byte)) else {
            continue;
        };

        let Some(b) = alpha_numeric_to_raw(src.next()) else {
            dst.extend(RAW_TO_ESCAPE[a as usize]);
            continue;
        };

        dst.extend(RAW_TO_ESCAPE[(a << 4 | b) as usize]);
    }
}
