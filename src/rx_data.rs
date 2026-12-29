use std::sync::Mutex;

use eframe::egui::{self, ComboBox, frame};
use egui::Color32;

use crate::format;

use super::shared::SharedPort;

use super::format::Format;

pub struct RxData {
    port: SharedPort,
    recieved_messages: Vec<String>,
    presentation_format: Format,
    buffer: Vec<u8>,
    formatted: Vec<u8>,
}

impl Default for RxData {
    fn default() -> Self {
        return Self {
            port: SharedPort::new(Mutex::new(None)),
            recieved_messages: Vec::from([String::new()]),
            presentation_format: Format::Raw,
            buffer: Vec::with_capacity(32),
            formatted: Vec::with_capacity(96),
        };
    }
}

impl RxData {
    pub fn new(shared_port: SharedPort) -> RxData {
        return RxData {
            port: shared_port,
            ..Default::default()
        };
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let has_port = match self.port.lock() {
            Ok(locked) => locked.is_some(),
            Err(_) => false,
        };

        ui.add_enabled_ui(has_port, |ui| self.draw_widgets(ui));
    }

    fn draw_widgets(&mut self, ui: &mut egui::Ui) {
        let latest_message = match self.recieved_messages.last_mut() {
            Some(message) => message,
            None => return,
        };

        let scroll_end_button = egui::Button::new("↓");
        let clear_button = egui::Button::new("⌫");

        let (mut scroll_end_response, mut clear_response) = ui
            .horizontal(|ui| {
                let scroll_end = ui.add(scroll_end_button);
                let clear = ui.add(clear_button);

                let mut index = self.presentation_format.as_index();

                ui.label("Presentation Mode:");
                ComboBox::from_id_salt(38398349).show_index(
                    ui,
                    &mut index,
                    Format::as_str_array().len(),
                    |i| Format::as_str_array()[i],
                );

                self.presentation_format = Format::from_index(index);

                (scroll_end, clear)
            })
            .inner;

        scroll_end_response = scroll_end_response.on_hover_text("Scroll to most recent...");
        clear_response = clear_response.on_hover_text("Clear history...");

        let scroll_region = egui::scroll_area::ScrollArea::both().stick_to_bottom(true);

        let mut read_only_history = latest_message.as_str();

        let bg = frame::Frame::new().fill(Color32::BLACK);

        let history_element = egui::widgets::TextEdit::multiline(&mut read_only_history)
            .code_editor()
            .frame(bg);

        let mut scroll_region_response =
            scroll_region.show(ui, |ui| ui.add_sized(ui.available_size(), history_element));

        let content_height = scroll_region_response.content_size.y;
        let scroll_height = scroll_region_response.inner_rect.height();
        let max_offset = (content_height - scroll_height).max(0.0);

        if scroll_end_response.clicked() {
            scroll_region_response.state.offset.y = max_offset;
            scroll_region_response
                .state
                .store(ui.ctx(), scroll_region_response.id);
        }

        if clear_response.clicked() {
            latest_message.clear();
        }
    }

    pub fn retrieve_data(&mut self) -> bool {
        let Ok(mut locked) = self.port.lock() else {
            return true;
        };

        let Some(port) = locked.as_mut() else {
            return false;
        };

        let Ok(mut available) = port.bytes_to_read() else {
            *locked = None;
            return false;
        };
        available = available.min(32);

        if available == 0 {
            return false;
        }

        let _ = port.read(&mut self.buffer);

        let Some(history) = self.recieved_messages.last_mut() else {
            panic!("Recieved messages should never be empty!")
        };

        self.buffer.resize(available as usize, 0);
        self.formatted.clear();

        match self.presentation_format {
            Format::Raw => self.formatted.extend(&self.buffer),
            Format::Escaped => format::raw_to_escaped(&mut self.buffer.iter(), &mut self.formatted),
            _ => format::raw_to_hex(&mut self.buffer.iter(), &mut self.formatted),
        }

        history.push_str(str::from_utf8(&self.formatted).unwrap());

        self.buffer.clear();
        self.buffer.resize(32, 0);

        return true;
    }
}
