use std::{io::ErrorKind::BrokenPipe, str::Bytes, sync::Mutex};

use eframe::egui::{Key::Enter, Response, frame};
use jiff::{Unit, ZonedDateTime};

use crate::{egui, seerial::SharedPort};

use egui::Color32;

const ESCAPE_TABLE: [&'static str; 256] = [
    "\\0", "\\x01", "\\x02", "\\x03", "\\x04", "\\x05", "\\x06", "\\x07", "\\x08", "\\t", "\\n",
    "\\x0B", "\\x0C", "\\x0D", "\\x0E", "\\x0F", "\\x10", "\\x11", "\\x12", "\\x13", "\\x14",
    "\\x15", "\\x16", "\\x17", "\\x18", "\\x19", "\\x1A", "\\x1B", "\\x1C", "\\x1D", "\\x1E",
    "\\x1F", " ", "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", "0",
    "1", "2", "3", "4", "5", "6", "7", "8", "9", ":", ";", "<", "=", ">", "?", "@", "A", "B", "C",
    "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V",
    "W", "X", "Y", "Z", "[", "\\", "]", "^", "_", "`", "a", "b", "c", "d", "e", "f", "g", "h", "i",
    "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "{", "|",
    "}", "~", "\\x7F", "\\x80", "\\x81", "\\x82", "\\x83", "\\x84", "\\x85", "\\x86", "\\x87",
    "\\x88", "\\x89", "\\x8A", "\\x8B", "\\x8C", "\\x8D", "\\x8E", "\\x8F", "\\x90", "\\x91",
    "\\x92", "\\x93", "\\x94", "\\x95", "\\x96", "\\x97", "\\x98", "\\x99", "\\x9A", "\\x9B",
    "\\x9C", "\\x9D", "\\x9E", "\\x9F", "\\xA0", "\\xA1", "\\xA2", "\\xA3", "\\xA4", "\\xA5",
    "\\xA6", "\\xA7", "\\xA8", "\\xA9", "\\xAA", "\\xAB", "\\xAC", "\\xAD", "\\xAE", "\\xAF",
    "\\xB0", "\\xB1", "\\xB2", "\\xB3", "\\xB4", "\\xB5", "\\xB6", "\\xB7", "\\xB8", "\\xB9",
    "\\xBA", "\\xBB", "\\xBC", "\\xBD", "\\xBE", "\\xBF", "\\xC0", "\\xC1", "\\xC2", "\\xC3",
    "\\xC4", "\\xC5", "\\xC6", "\\xC7", "\\xC8", "\\xC9", "\\xCA", "\\xCB", "\\xCC", "\\xCD",
    "\\xCE", "\\xCF", "\\xD0", "\\xD1", "\\xD2", "\\xD3", "\\xD4", "\\xD5", "\\xD6", "\\xD7",
    "\\xD8", "\\xD9", "\\xDA", "\\xDB", "\\xDC", "\\xDD", "\\xDE", "\\xDF", "\\xE0", "\\xE1",
    "\\xE2", "\\xE3", "\\xE4", "\\xE5", "\\xE6", "\\xE7", "\\xE8", "\\xE9", "\\xEA", "\\xEB",
    "\\xEC", "\\xED", "\\xEE", "\\xEF", "\\xF0", "\\xF1", "\\xF2", "\\xF3", "\\xF4", "\\xF5",
    "\\xF6", "\\xF7", "\\xF8", "\\xF9", "\\xFA", "\\xFB", "\\xFC", "\\xFD", "\\xFE", "\\xFF",
];

const FORMAT: &'static [&'static str] = &["Escaped", "Hexidecimal"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Escaped = 0,
    Hexidecimal = 1,
}

struct PendingMessage {
    format: Format,
    data: String,
}

struct SentMessage {
    timestamp: ZonedDateTime,
    data: String,
    sent: bool,
}

impl SentMessage {
    fn sent(data: &str) -> SentMessage {
        return SentMessage {
            timestamp: ZonedDateTime::now().round(Unit::Millisecond).unwrap(),
            data: data.to_string(),
            sent: true,
        };
    }

    fn failed(data: &str) -> SentMessage {
        return SentMessage {
            timestamp: ZonedDateTime::now().round(Unit::Millisecond).unwrap(),
            data: data.to_string(),
            sent: false,
        };
    }

    fn draw(&self, ui: &mut egui::Ui) {
        let bg = frame::Frame::new().fill(Color32::BLACK);

        let timestamp_string = self.timestamp.time().to_string();
        let header = egui::containers::CollapsingHeader::new(timestamp_string).default_open(true);

        let mut history_element = egui::RichText::new(&self.data);

        if !self.sent {
            history_element = history_element.color(Color32::RED);
        }

        bg.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            header.show(ui, |ui| ui.label(history_element));
        });
    }
}

pub struct TxData {
    port: SharedPort,
    ui_message: String,
    ui_message_append: String,
    message_format: Format,
    previous_format: Format,
    sent_messages: Vec<SentMessage>,
    should_refocus: bool,
    pending_messages: Vec<PendingMessage>,
}

impl Default for TxData {
    fn default() -> Self {
        return Self {
            port: SharedPort::new(Mutex::new(None)),
            ui_message: String::new(),
            ui_message_append: "\\n".to_string(),
            message_format: Format::Escaped,
            previous_format: Format::Escaped,
            sent_messages: Vec::new(),
            should_refocus: false,
            pending_messages: Vec::new(),
        };
    }
}

impl TxData {
    pub fn new(shared_port: SharedPort) -> TxData {
        return TxData {
            port: shared_port,
            ..Default::default()
        };
    }

    pub fn add_to_pending(&mut self) {
        let pending_message = PendingMessage {
            format: self.message_format,
            data: self.ui_message.clone() + self.ui_message_append.as_str(),
        };
        self.pending_messages.push(pending_message);

        self.ui_message.clear();
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let has_port = match self.port.lock() {
            Ok(locked) => locked.is_some(),
            Err(_) => false,
        };

        ui.add_enabled_ui(has_port, |ui| self.draw_widgets(ui));
    }

    fn draw_widgets(&mut self, ui: &mut egui::Ui) {
        let enter_pressed = ui.input(|input| input.key_pressed(Enter));

        let message_input_response = ui.horizontal(|ui| self.draw_message_sending(ui)).inner;

        if self.should_refocus {
            message_input_response.request_focus();

            self.should_refocus = false;
        }

        if message_input_response.lost_focus() && enter_pressed {
            self.add_to_pending();

            self.should_refocus = true;
        }

        let messages: &mut Vec<SentMessage> = &mut self.sent_messages;

        let scroll_region = egui::scroll_area::ScrollArea::both();
        scroll_region.show(ui, |ui| {
            for message in messages.iter().rev() {
                message.draw(ui);
            }
        });
    }

    fn draw_message_sending(&mut self, ui: &mut egui::Ui) -> Response {
        let mut index: usize = match self.message_format {
            Format::Hexidecimal => 1,
            _ => 0,
        };

        egui::ComboBox::from_id_salt(123435)
            .show_index(ui, &mut index, FORMAT.len(), |index| FORMAT[index])
            .on_hover_text("Message Format");

        self.message_format = match index {
            1 => Format::Hexidecimal,
            _ => Format::Escaped,
        };

        if self.message_format != self.previous_format {
            self.ui_message = TxData::route_append_change(self.previous_format, &self.ui_message);
            self.ui_message_append =
                TxData::route_append_change(self.previous_format, &self.ui_message_append);
            self.previous_format = self.message_format;
        }

        let usable_width = ui.available_width();

        let message_input = egui::TextEdit::singleline(&mut self.ui_message)
            .hint_text("Message to send...")
            .desired_width(usable_width * 0.6);

        let message_input_response = ui.add(message_input);

        let append_hint = match self.message_format {
            Format::Escaped => "Append (Escaped)",
            Format::Hexidecimal => "Append (Hex)",
        };

        let append_input =
            egui::TextEdit::singleline(&mut self.ui_message_append).hint_text(append_hint);

        ui.add(append_input).on_hover_text(append_hint);

        message_input_response
    }

    pub fn send_messages(&mut self) {
        let Ok(mut locked) = self.port.lock() else {
            return;
        };

        let Some(port) = locked.as_mut() else {
            return;
        };

        let mut pipe_broken = false;

        for message in &self.pending_messages {
            let data = message.data.to_owned();

            let result = match message.format {
                Format::Escaped => port.write(&TxData::from_escaped(&data)),
                Format::Hexidecimal => port.write(&TxData::from_hex(&data)),
            };
            let successful = result.is_ok();

            if successful {
                self.sent_messages.push(SentMessage::sent(&data));
            } else {
                self.sent_messages.push(SentMessage::failed(&data));

                if result.err().unwrap().kind() == BrokenPipe {
                    pipe_broken |= true;
                }
            }
        }

        self.pending_messages.clear();

        if pipe_broken {
            *locked = None;
        }
    }

    fn from_escaped(string: &str) -> Vec<u8> {
        let mut result: Vec<u8> = Vec::with_capacity(string.len());
        let mut bytes = string.bytes();

        while let Some(byte) = bytes.next() {
            if byte != b'\\' {
                result.push(byte);
                continue;
            }

            match bytes.next() {
                Some(b'\\') => result.push(b'\\'),
                Some(b'n') => result.push(b'\n'),
                Some(b't') => result.push(b'\t'),
                Some(b'r') => result.push(b'\r'),
                Some(b'0') => result.push(b'\0'),
                Some(b'x') => TxData::process_escaped_hex(&mut bytes, &mut result),
                Some(unknown) => result.extend([b'\\', unknown]),
                None => result.push(b'\\'),
            }
        }

        return result;
    }

    fn from_hex(string: &str) -> Vec<u8> {
        let mut result: Vec<u8> = Vec::with_capacity(string.len());
        let mut bytes = string.bytes();

        while let Some(byte) = bytes.next() {
            let a_binary = match byte {
                val @ b'0'..=b'9' => val - 0x30,
                val @ b'A'..=b'F' => val - 0x37,
                val @ b'a'..=b'f' => val - 0x57,
                _ => continue,
            };

            let b_binary = match bytes.next() {
                Some(val @ b'0'..=b'9') => val - 0x30,
                Some(val @ b'A'..=b'F') => val - 0x37,
                Some(val @ b'a'..=b'f') => val - 0x57,
                _ => {
                    result.push(a_binary);
                    continue;
                }
            };

            result.push(a_binary << 4 | b_binary);
        }

        return result;
    }

    fn process_escaped_hex(bytes: &mut Bytes, result: &mut Vec<u8>) {
        let Some(a) = bytes.next() else {
            result.extend([b'\\', b'x']);
            return;
        };

        let a_binary = match a {
            val @ b'0'..=b'9' => val - 0x30,
            val @ b'A'..=b'F' => val - 0x37,
            val @ b'a'..=b'f' => val - 0x57,
            val => {
                result.extend([b'\\', b'x', val]);
                return;
            }
        };

        let Some(b) = bytes.next() else {
            result.push(a_binary);
            return;
        };

        let b_binary = match b {
            val @ b'0'..=b'9' => val - 0x30,
            val @ b'A'..=b'F' => val - 0x37,
            val @ b'a'..=b'f' => val - 0x57,
            val => {
                result.extend([b'\\', b'x', a, val]);
                return;
            }
        };

        result.push(a_binary << 4 | b_binary);
    }

    fn route_append_change(old_format: Format, data: &str) -> String {
        match old_format {
            Format::Escaped => TxData::swich_escaped_to_hex(data),
            _ => TxData::swich_hex_to_escaped(data),
        }
    }

    fn swich_hex_to_escaped(data: &str) -> String {
        let mut result: Vec<u8> = Vec::with_capacity(data.len());
        let mut bytes = data.bytes();

        while let Some(byte) = bytes.next() {
            let a = match byte {
                val @ b'0'..=b'9' => val - 0x30,
                val @ b'A'..=b'F' => val - 0x37,
                val @ b'a'..=b'f' => val - 0x57,
                _ => continue,
            };

            let b = match bytes.next() {
                Some(val @ b'0'..=b'9') => val - 0x30,
                Some(val @ b'A'..=b'F') => val - 0x37,
                Some(val @ b'a'..=b'f') => val - 0x57,
                _ => {
                    result.extend(ESCAPE_TABLE[a as usize].as_bytes());
                    continue;
                }
            };

            result.extend(ESCAPE_TABLE[(a << 4 | b) as usize].as_bytes());
        }

        String::from_utf8(result).unwrap_or(String::new())
    }

    fn swich_escaped_to_hex(data: &str) -> String {
        let mut result: Vec<u8> = Vec::with_capacity(data.len() << 2);
        let mut bytes = data.bytes();

        while let Some(byte) = bytes.next() {
            if byte != b'\\' {
                result.extend(format!("{:02X} ", byte).as_bytes());
                continue;
            }

            match bytes.next() {
                Some(b'\\') => result.extend([b'5', b'C', b' ']),
                Some(b'n') => result.extend([b'0', b'A', b' ']),
                Some(b't') => result.extend([b'0', b'9', b' ']),
                Some(b'r') => result.extend([b'0', b'D', b' ']),
                Some(b'0') => result.extend([b'0', b'0', b' ']),
                Some(b'x') => TxData::extend_with_escaped_hex(&mut bytes, &mut result),
                Some(_) => continue,
                None => continue,
            }
        }

        String::from_utf8(result).unwrap_or(String::new())
    }

    fn extend_with_escaped_hex(bytes: &mut Bytes, result: &mut Vec<u8>) {
        let a = match bytes.next() {
            Some(val @ b'0'..=b'9') => val,
            Some(val @ b'A'..=b'F') => val,
            Some(val @ b'a'..=b'f') => val,
            _ => return,
        };

        let b = match bytes.next() {
            Some(val @ b'0'..=b'9') => val,
            Some(val @ b'A'..=b'F') => val,
            Some(val @ b'a'..=b'f') => val,
            _ => {
                result.extend([b'0', a, b' ']);
                return;
            }
        };

        result.extend([a, b, b' ']);
    }
}
