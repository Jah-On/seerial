use crate::format::{raw::RAW_TO_HEX, shared::alpha_numeric};

use super::shared::alpha_numeric_to_raw;
use std::slice::Iter;

pub fn escaped_to_raw(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    while let Some(byte) = src.next() {
        if *byte != b'\\' {
            dst.push(*byte);
            continue;
        }

        match src.next() {
            Some(b'\\') => dst.push(b'\\'),
            Some(b'n') => dst.push(b'\n'),
            Some(b't') => dst.push(b'\t'),
            Some(b'r') => dst.push(b'\r'),
            Some(b'0') => dst.push(b'\0'),
            Some(b'x') => escaped_hex_to_raw(src, dst),
            Some(unknown) => dst.extend([b'\\', *unknown]),
            None => dst.push(b'\\'),
        }
    }
}

fn escaped_hex_to_raw(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    let Some(a) = src.next() else {
        return;
    };

    let Some(a_binary) = alpha_numeric_to_raw(Some(a)) else {
        return;
    };

    let Some(b) = src.next() else {
        dst.push(a_binary);
        return;
    };

    let Some(b_binary) = alpha_numeric_to_raw(Some(b)) else {
        dst.push(a_binary);
        return;
    };

    dst.push(a_binary << 4 | b_binary);
}

pub fn escaped_to_hex(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    while let Some(byte) = src.next() {
        if *byte != b'\\' {
            dst.extend(RAW_TO_HEX[*byte as usize]);
            continue;
        }

        match src.next() {
            Some(b'\\') => dst.extend([b'5', b'C', b' ']),
            Some(b'n') => dst.extend([b'0', b'A', b' ']),
            Some(b't') => dst.extend([b'0', b'9', b' ']),
            Some(b'r') => dst.extend([b'0', b'D', b' ']),
            Some(b'0') => dst.extend([b'0', b'0', b' ']),
            Some(b'x') => escaped_hex_to_hex(src, dst),
            Some(_) => continue,
            None => continue,
        }
    }
}

fn escaped_hex_to_hex(src: &mut Iter<u8>, dst: &mut Vec<u8>) {
    let Some(a) = alpha_numeric(src.next()) else {
        return;
    };

    let Some(b) = alpha_numeric(src.next()) else {
        dst.extend([b'0', a, b' ']);
        return;
    };

    dst.extend([a, b, b' ']);
}
