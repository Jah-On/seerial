use std::string;

use eframe::egui::{self, Widget};
use serialport::{SerialPort, SerialPortInfo, SerialPortType};

const BAUD_RATES: [&str; 9] = [
    "4800", "9600", "19200", "38400", "57600", "115200", "230400", "460800", "921600",
];

#[derive(Default)]
struct Seerial {
    port: Option<Box<dyn SerialPort>>,
    selected_port_name: String,
    selected_baud_rate: usize,
    available_ports: Vec<String>,
    baud_rate: u32,
    ui_append_chars: String,
    append_chars: String,
    sent_history: String,
    message_out: String,
}

impl Seerial {
    fn new(_ctx: &eframe::CreationContext<'_>) -> Seerial {
        let ports = serialport::available_ports().expect("Could not get available ports!");
        let available: Vec<&SerialPortInfo> = ports
            .iter()
            .filter(|port| port.port_type != SerialPortType::Unknown)
            .collect();

        // egui::TextBuffer::

        return Seerial {
            port: None,
            available_ports: available.iter().map(|v| v.port_name.to_owned()).collect(),
            ..Default::default()
        };
    }
}

impl eframe::App for Seerial {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        ui.set_pixels_per_point(2.0);

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                let comm_state_button = ui.add(egui::Button::new("Open"));

                ui.add(egui::Label::new("Port:"));
                egui::ComboBox::from_id_salt(56526)
                    .selected_text(&self.selected_port_name)
                    .show_ui(ui, |ui| {
                        for port in &self.available_ports {
                            let selected = port == &self.selected_port_name;
                            if ui.selectable_label(selected, port).clicked() {
                                self.selected_port_name = port.to_owned();
                            }
                        }
                    });

                let refresh_button = ui
                    .add(egui::Button::new("⟳"))
                    .on_hover_text("Refresh available ports...");

                if refresh_button.clicked() {
                    let ports =
                        serialport::available_ports().expect("Could not get available ports!");
                    let available: Vec<&SerialPortInfo> = ports
                        .iter()
                        .filter(|port| port.port_type != SerialPortType::Unknown)
                        .collect();
                    self.available_ports =
                        available.iter().map(|v| v.port_name.to_owned()).collect()
                }

                // ui.add(
                //     egui::Slider::new(&mut self.baud_rate, 1..=10000000)
                //         .show_value(true)
                //         .text("Baud Rate"),
                // )
                ui.add(egui::Label::new("Baud rate:"));
                egui::ComboBox::from_id_salt(565246).show_index(
                    ui,
                    &mut self.selected_baud_rate,
                    BAUD_RATES.len(),
                    |i| BAUD_RATES[i].to_owned(),
                );

                ui.add(egui::Label::new("Append:"));
                let append = egui::TextEdit::singleline(&mut self.ui_append_chars).ui(ui);
                if append.lost_focus() {
                    println!("Append chars is: `{}`", self.ui_append_chars.as_str());
                    self.append_chars = self
                        .ui_append_chars
                        .replace("\\r", "\r")
                        .replace("\\n", "\n")
                        .replace("\\t", "\t")
                        .replace("\\0", "\0")
                }
            });

            ui.add(
                // egui::TextEdit::multiline(&mut self.sent_history)
                //     .interactive(false)
                //     .read_only(true)
                //     .desired_width(10000000.0),
                egui::Label::new(&self.sent_history).selectable(true),
            );

            let out_input = ui.add(egui::TextEdit::singleline(&mut self.message_out));

            if out_input.lost_focus() {
                self.sent_history += &self.message_out;
                self.sent_history += "\n";
            }
        });

        // egui::CentralPanel::default().show_inside(ui, |ui| ui.add(egui::Button::new("⟳")));
    }

    // fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {}
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "Seerial",
        native_options,
        Box::new(|cc| Ok(Box::new(Seerial::new(cc)))),
    )
}
