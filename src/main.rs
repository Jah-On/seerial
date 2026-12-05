mod rx_data;
mod settings;
mod tx_data;

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, Rangef};
use rx_data::RxData;
use tx_data::TxData;

use serialport::{SerialPort, SerialPortInfo, SerialPortType};

const FPS_30: f32 = 1.0 / 30.0;

const FONT: &'static [u8] = include_bytes!("../assets/OpenMono-Black.ttf");

struct Seerial {
    port: Option<Box<dyn SerialPort>>,
    open_settings: settings::Open,
    ui_settings: settings::Ui,
    available_ports: Vec<String>,
    tx_data: TxData,
    rx_data: RxData,
}

impl Seerial {
    fn new(ctx: &eframe::CreationContext<'_>) -> Seerial {
        let mut font_defs = FontDefinitions::default();

        font_defs
            .font_data
            .insert("OpenMono".to_owned(), Arc::new(FontData::from_static(FONT)));

        font_defs
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "OpenMono".to_owned());
        font_defs
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "OpenMono".to_owned());

        ctx.egui_ctx.set_fonts(font_defs);

        let ports = serialport::available_ports().expect("Could not get available ports!");
        let available: Vec<&SerialPortInfo> = ports
            .iter()
            .filter(|port| port.port_type != SerialPortType::Unknown)
            .collect();

        return Seerial {
            port: None,
            open_settings: settings::Open::new(),
            ui_settings: settings::Ui::new(),
            available_ports: available.iter().map(|v| v.port_name.to_owned()).collect(),
            rx_data: rx_data::RxData::new(),
            tx_data: tx_data::TxData::new(),
        };
    }

    fn draw_components(&mut self, ui: &mut egui::Ui) {
        //         egui::containers::panel::Panel::top("connection_controls").show_inside(ui, |ui| {
        //             ui.horizontal(|ui| self.draw_connection_controls(ui))
        //         });
        //
        //         egui::containers::panel::Panel::left("tx_panel")
        //             .max_size(f32::INFINITY)
        //             .show_inside(ui, |ui| self.draw_tx_panel(ui));
        //
        //         egui::containers::panel::Panel::right("rx_panel")
        //             .max_size(f32::INFINITY)
        //             .show_inside(ui, |ui| self.draw_rx_panel(ui));
        ui.horizontal(|ui| self.draw_connection_controls(ui));

        // let mut sides = egui::containers::Sides::new();
        // sides = sides.spacing(0.0);
        // sides = sides.extend();
        // sides.show(ui, |ui| t.draw(ui), |ui| r.draw(ui));

        egui::containers::Panel::left("tx_panel")
            .size_range(Rangef::new(100.0, 600.0))
            .show_inside(ui, |ui| self.tx_data.draw(ui));

        // egui::containers::panel::Panel::right("rx_panel")
        //     .default_size(1500.0)
        //     .max_size(1500.0)
        //     .show_inside(ui, |ui| self.rx_data.draw(ui));

        egui::containers::panel::CentralPanel::default()
            .show_inside(ui, |ui| self.rx_data.draw(ui));
    }

    fn draw_connection_controls(&mut self, ui: &mut egui::Ui) {
        const SUPPORTED_RATES: &'static [u32] = settings::Open::get_supported_rates();

        let port_selected = !self.open_settings.get_port_name().is_empty();

        let button = match self.port {
            Some(_) => egui::Button::new("Close"),
            None => egui::Button::new("Open"),
        };

        let button_response = ui.add_enabled(port_selected, button);

        if button_response.clicked() {
            if self.port.is_none() {
                let path = self.open_settings.get_port_name();
                let baud_rate: u32 = self.open_settings.get_baud_rate();
                self.port = Some(serialport::new(path, baud_rate).open().unwrap());
            } else {
                self.port = None;
            }
        }

        ui.add_enabled_ui(self.port.is_none(), |ui| {
            let selected_port = self.open_settings.get_assignable_port_name();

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
        });
    }
}

impl eframe::App for Seerial {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.set_pixels_per_point(self.ui_settings.get_scale());

        self.draw_components(ui);
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let read_result = match &mut self.port {
            Some(port) => self.rx_data.retrieve_data(port),
            None => return,
        };

        let has_new_data = match read_result {
            Ok(has_new_data) => has_new_data,
            Err(_) => false,
        };

        match has_new_data {
            true => ctx.request_repaint(),
            false => ctx.request_repaint_after_secs(FPS_30),
        }
    }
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
