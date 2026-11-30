mod settings;

use eframe::egui::{self, Color32, Margin, Widget};
use serialport::{SerialPort, SerialPortInfo, SerialPortType};

#[derive(Default)]
struct Seerial {
    port: Option<Box<dyn SerialPort>>,
    open_settings: settings::Open,
    ui_settings: settings::Ui,
    available_ports: Vec<String>,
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

        return Seerial {
            port: None,
            ui_settings: settings::Ui::new(),
            available_ports: available.iter().map(|v| v.port_name.to_owned()).collect(),
            ..Default::default()
        };
    }

    fn draw_components(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| self.draw_connection_controls(ui));

        let serial_rx_frame = egui::frame::Frame::NONE
            .fill(Color32::BLACK)
            .inner_margin(Margin::symmetric(1, 1));

        serial_rx_frame
            .show(ui, |ui| ui.add(egui::Label::new("lol").selectable(true)))
            .response; // self.sent_history.as_str()

        let out_input = ui.add(egui::TextEdit::singleline(&mut self.message_out));

        if out_input.lost_focus() {
            self.sent_history += &self.message_out;
            self.sent_history += "\n";
        }
    }

    fn draw_connection_controls(&mut self, ui: &mut egui::Ui) {
        const SUPPORTED_RATES: &'static [u32] = settings::Open::get_supported_rates();

        ui.add(egui::Button::new("Open"));
        let selected_port = self.open_settings.get_port_name();

        ui.add(egui::Label::new("Port:"));
        egui::ComboBox::from_id_salt(56526)
            .selected_text(selected_port.as_str())
            .show_ui(ui, |ui| {
                for port in &self.available_ports {
                    let selected = port == selected_port;
                    if ui.selectable_label(selected, port).clicked() {
                        selected_port.clear();
                        selected_port.push_str(port);
                    }
                }
            });

        let refresh_button = ui
            .add(egui::Button::new("⟳"))
            .on_hover_text("Refresh available ports...");

        if refresh_button.clicked() {
            let ports = serialport::available_ports().expect("Could not get available ports!");
            let available: Vec<&SerialPortInfo> = ports
                .iter()
                .filter(|port| port.port_type != SerialPortType::Unknown)
                .collect();
            self.available_ports = available.iter().map(|v| v.port_name.to_owned()).collect()
        }

        ui.add(egui::Label::new("Baud rate:"));
        egui::ComboBox::from_id_salt(565246).show_index(
            ui,
            self.open_settings.get_baud_selection(),
            SUPPORTED_RATES.len(),
            |i| SUPPORTED_RATES[i].to_string(),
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
    }
}

impl eframe::App for Seerial {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.set_pixels_per_point(self.ui_settings.get_scale());

        let root = egui::CentralPanel::default();
        root.show_inside(ui, |ui| self.draw_components(ui));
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
