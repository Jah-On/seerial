use crate::format::{raw::RAW_TO_HEX, shared::alpha_numeric};

use super::shared::alpha_numeric_to_raw;

pub fn escaped_to_raw(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();
    while let Some(byte) = src_iter.next() {
        if *byte != b'\\' {
            dst.push(*byte);
            continue;
        }

        match src_iter.next() {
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

fn escaped_hex_to_raw(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();

    let Some(a) = src_iter.next() else {
        return;
    };

    let Some(a_binary) = alpha_numeric_to_raw(a) else {
        return;
    };

    let Some(b) = src_iter.next() else {
        dst.push(a_binary);
        return;
    };

    let Some(b_binary) = alpha_numeric_to_raw(b) else {
        dst.push(a_binary);
        return;
    };

    dst.push(a_binary << 4 | b_binary);
}

pub fn escaped_to_hex(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();
    while let Some(byte) = src_iter.next() {
        if *byte != b'\\' {
            dst.extend(RAW_TO_HEX[*byte as usize]);
            continue;
        }

        match src_iter.next() {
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

fn escaped_hex_to_hex(src: &[u8], dst: &mut Vec<u8>) {
    let mut src_iter = src.iter();

    let Some(a) = alpha_numeric(src_iter.next()) else {
        return;
    };

    let Some(b) = alpha_numeric(src_iter.next()) else {
        dst.extend([b'0', a, b' ']);
        return;
    };

    dst.extend([a, b, b' ']);
}
