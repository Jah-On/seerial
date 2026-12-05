use std::io::Error;

use eframe::egui;
use egui::Color32;
use serialport::SerialPort;

pub struct RxData {
    recieved_messages: Vec<String>,
    buffer: [u8; 32],
}

impl RxData {
    pub fn new() -> RxData {
        return RxData {
            recieved_messages: Vec::from([String::new()]),
            buffer: [0; 32],
        };
    }
    pub fn draw(&mut self, ui: &mut egui::Ui) {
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

                (scroll_end, clear)
            })
            .inner;

        scroll_end_response = scroll_end_response.on_hover_text("Scroll to most recent...");
        clear_response = clear_response.on_hover_text("Clear history...");

        let scroll_region = egui::scroll_area::ScrollArea::both().stick_to_bottom(true);

        let mut read_only_history = latest_message.as_str();

        let history_element = egui::widgets::TextEdit::multiline(&mut read_only_history)
            .code_editor()
            .background_color(Color32::BLACK);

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

    pub fn retrieve_data(&mut self, serial: &mut Box<dyn SerialPort>) -> Result<bool, Error> {
        let result = serial.read(&mut self.buffer);

        let bytes_read = match result {
            Ok(bytes_read) => bytes_read,
            Err(err) => return Err(err),
        };

        match bytes_read {
            0 => return Ok(false),
            _ => {}
        }

        match self.recieved_messages.last_mut() {
            Some(message) => message.extend(str::from_utf8(&self.buffer)),
            None => panic!("Recieved messages should never be empty!"),
        }

        self.buffer.fill(0);

        return Ok(true);
    }
}
