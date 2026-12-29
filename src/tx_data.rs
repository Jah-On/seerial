use std::{io::ErrorKind::BrokenPipe, sync::Mutex};

use eframe::egui::{Key::Enter, Response, frame};
use jiff::{Unit, ZonedDateTime};

use crate::format::{escaped_to_hex, escaped_to_raw, hex_to_escaped, hex_to_raw};

use super::{egui, format::Format, shared::SharedPort};

use egui::Color32;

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
            format: self.message_format.clone(),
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
        let mut index = self.message_format.as_index() - 1;

        egui::ComboBox::from_id_salt(123435)
            .show_index(ui, &mut index, Format::as_str_array().len() - 1, |index| {
                Format::as_str_array()[index + 1]
            })
            .on_hover_text("Message Format");

        self.message_format = Format::from_index(index + 1);

        if self.message_format != self.previous_format {
            self.ui_message = TxData::route_append_change(&self.previous_format, &self.ui_message);
            self.ui_message_append =
                TxData::route_append_change(&self.previous_format, &self.ui_message_append);
            self.previous_format = self.message_format.to_owned();
        }

        let usable_width = ui.available_width();

        let message_input = egui::TextEdit::singleline(&mut self.ui_message)
            .hint_text("Message to send...")
            .desired_width(usable_width * 0.6);

        let message_input_response = ui.add(message_input);

        let append_hint = match self.message_format {
            Format::Escaped => "Append (Escaped)",
            _ => "Append (Hex)",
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
            let data = &message.data;
            let mut out_data: Vec<u8> = Vec::with_capacity(data.len() * 3);

            match message.format {
                Format::Escaped => escaped_to_raw(&mut data.as_bytes().iter(), &mut out_data),
                _ => hex_to_raw(&mut data.as_bytes().iter(), &mut out_data),
            };

            let result = port.write(&out_data);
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

    fn route_append_change(old_format: &Format, data: &str) -> String {
        let mut res: Vec<u8> = Vec::with_capacity(data.len() * 2);

        match old_format {
            Format::Escaped => escaped_to_hex(&mut data.as_bytes().iter(), &mut res),
            _ => hex_to_escaped(&mut data.as_bytes().iter(), &mut res),
        }

        String::from_utf8_lossy_owned(res)
    }
}
