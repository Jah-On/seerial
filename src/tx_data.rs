use eframe::egui::Key::Enter;

use crate::egui;

pub struct TxData {
    queued_message: String,
    ui_message_append: String,
    sent_messages: Vec<String>,
}

impl TxData {
    pub fn new() -> TxData {
        return TxData {
            queued_message: String::new(),
            ui_message_append: String::new(),
            sent_messages: Vec::new(),
        };
    }

    pub fn send_queued_message(&mut self) {
        self.sent_messages.push(self.queued_message.clone());

        self.queued_message.clear();
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let append_input = egui::TextEdit::singleline(&mut self.ui_message_append)
            .hint_text("Append (escape characters)...");

        let message_input =
            egui::TextEdit::singleline(&mut self.queued_message).hint_text("Message to send...");

        ui.horizontal(|ui| ui.add(append_input));

        let enter_pressed = ui.input(|input| input.key_pressed(Enter));

        let message_input_response = ui.add(message_input);

        if message_input_response.lost_focus() && enter_pressed {
            println!("Sending message!");
            self.send_queued_message();
        }
    }
}
