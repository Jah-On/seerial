use eframe::egui;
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
            });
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
