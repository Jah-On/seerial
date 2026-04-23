use eframe::egui;
use serialport::{SerialPort, SerialPortInfo, SerialPortType};

#[derive(Default)]
struct Seerial {
    port: Option<Box<dyn SerialPort>>,
    selected_port_name: String,
    available_ports: Vec<String>,
}

impl Seerial {
    fn new(_ctx: &eframe::CreationContext<'_>) -> Seerial {
        let ports = serialport::available_ports().expect("Could not get available ports!");
        let available: Vec<&SerialPortInfo> = ports
            .iter()
            .filter(|port| port.port_type != SerialPortType::PciPort)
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
        ui.set_pixels_per_point(4.0);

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

                if ui.add(egui::Button::new("⟳")).clicked() {
                    println!("Refresh requested!");
                }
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
