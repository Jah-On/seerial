use std::{io::ErrorKind::BrokenPipe, sync::Mutex};

use eframe::egui::{Key::Enter, frame};
use jiff::{Unit, ZonedDateTime};

use crate::{egui, seerial::SharedPort};

use egui::Color32;

struct Message {
    timestamp: ZonedDateTime,
    data: String,
    sent: bool,
}

impl Message {
    fn sent(data: &String) -> Message {
        return Message {
            timestamp: ZonedDateTime::now().round(Unit::Millisecond).unwrap(),
            data: data.clone(),
            sent: true,
        };
    }

    fn failed(data: &String) -> Message {
        return Message {
            timestamp: ZonedDateTime::now().round(Unit::Millisecond).unwrap(),
            data: data.clone(),
            sent: false,
        };
    }

    fn draw(&self, ui: &mut egui::Ui) {
        let bg = frame::Frame::new().fill(Color32::BLACK);

        let mut read_only_message = self.data.as_str();

        let timestamp_string = self.timestamp.time().to_string();
        let header = egui::containers::CollapsingHeader::new(timestamp_string).default_open(true);

        let mut history_element = egui::widgets::TextEdit::singleline(&mut read_only_message);

        if !self.sent {
            history_element = history_element.text_color(Color32::RED);
        }

        bg.show(ui, |ui| header.show(ui, |ui| ui.add(history_element)));
    }
}

pub struct TxData {
    port: SharedPort,
    ui_message: String,
    ui_message_append: String,
    sent_messages: Vec<Message>,
    should_refocus: bool,
    pending_messages: Vec<String>,
}

impl Default for TxData {
    fn default() -> Self {
        return Self {
            port: SharedPort::new(Mutex::new(None)),
            ui_message: String::new(),
            ui_message_append: "\\n".to_string(),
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
        let mut append = self.ui_message_append.clone();
        append = append.replace("\\n", "\n");

        self.pending_messages
            .push(self.ui_message.clone() + append.as_str());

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
        let append_input = egui::TextEdit::singleline(&mut self.ui_message_append)
            .hint_text("Append (escape characters; default \\n)...");

        ui.add(append_input).on_hover_text("Append (escaped)");

        let messages: &mut Vec<Message> = &mut self.sent_messages;

        for message in messages {
            message.draw(ui);
        }

        let message_input =
            egui::TextEdit::singleline(&mut self.ui_message).hint_text("Message to send...");

        let enter_pressed = ui.input(|input| input.key_pressed(Enter));

        let message_input_response = ui.add(message_input);

        if self.should_refocus {
            message_input_response.request_focus();

            self.should_refocus = false;
        }

        if message_input_response.lost_focus() && enter_pressed {
            self.add_to_pending();

            self.should_refocus = true;
        }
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
            let result = port.write(message.as_bytes());
            let successful = result.is_ok();

            if successful {
                self.sent_messages.push(Message::sent(message));
            } else {
                self.sent_messages.push(Message::failed(message));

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
}
