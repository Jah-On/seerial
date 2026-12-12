use std::io::Error;

use eframe::egui::{self, ComboBox};
use egui::Color32;
use serialport::SerialPort;

const PRESENT_MODE: &'static [&'static str] = &["Plain Text", "Escaped", "Hexidecimal"];

pub struct RxData {
    recieved_messages: Vec<String>,
    present_mode_index: usize,
    buffer: [u8; 128],
}

impl RxData {
    pub fn new() -> RxData {
        return RxData {
            recieved_messages: Vec::from([String::new()]),
            present_mode_index: 0,
            buffer: [0; 128],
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

                ui.label("Presentation Mode:");
                ComboBox::from_id_salt(38398349).show_index(
                    ui,
                    &mut self.present_mode_index,
                    PRESENT_MODE.len(),
                    |i| PRESENT_MODE[i],
                );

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
        let result = serial.read(&mut self.buffer[96..]);

        let bytes_read = match result {
            Ok(bytes_read) => bytes_read,
            Err(err) => return Err(err),
        };

        match bytes_read {
            0 => return Ok(false),
            _ => {}
        }

        let Some(history) = self.recieved_messages.last_mut() else {
            panic!("Recieved messages should never be empty!")
        };

        match self.present_mode_index {
            0 => Self::move_to_front(&mut self.buffer),
            1 => Self::convert_to_escaped(&mut self.buffer),
            _ => Self::convert_to_hex(&mut self.buffer),
        }

        history.push_str(str::from_utf8(&self.buffer).unwrap());

        self.buffer.fill(0);

        return Ok(true);
    }

    fn move_to_front(buffer: &mut [u8]) {
        let (front, back) = buffer.split_at_mut(96);
        front[..32].swap_with_slice(back);
    }

    fn convert_to_escaped(buffer: &mut [u8]) {
        let mut write: usize = 0;
        let mut append: Vec<u8> = Vec::new();
        append.reserve(2);

        let (front, back) = buffer.split_at_mut(96);

        for read in 0..32 {
            if back[read] == 0 {
                break;
            }

            append = match back[read] as char {
                '\n' => ['\\' as u8, 'n' as u8].to_vec(),
                _ => [].to_vec(),
            };

            front[write..write + append.len()].copy_from_slice(&append);

            write += append.len();

            front[write] = back[read];
            write += 1;
        }

        back.fill(0);
    }

    fn convert_to_hex(buffer: &mut [u8]) {
        let mut write: usize = 0;

        let (front, back) = buffer.split_at_mut(96);

        for read in 0..32 {
            if back[read] == 0 {
                break;
            }

            front[write..write + 2].copy_from_slice(format!("{:02X}", back[read]).as_bytes());

            write += 2;

            front[write] = match back[read] {
                0x0A => 0x0A,
                _ => 0x20,
            };

            write += 1;
        }

        back.fill(0);
    }
}
