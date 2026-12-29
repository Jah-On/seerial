mod rx_data;
mod settings;
mod shared;
mod tx_data;

mod format;

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use eframe::egui::{self, FontData, FontDefinitions, Rangef};
use rx_data::RxData;
use tx_data::TxData;

use shared::SharedPort;

const FPS_30: f32 = 1.0 / 30.0;

const FONT: &'static [u8] = include_bytes!("../assets/OpenMono-Black.ttf");

#[derive(Default)]
struct Seerial {
    port: SharedPort,
    open_settings: settings::Open,
    ui_settings: settings::Ui,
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

        let shared_port = SharedPort::new(Mutex::new(None));

        return Seerial {
            port: shared_port.clone(),
            rx_data: rx_data::RxData::new(shared_port.clone()),
            tx_data: tx_data::TxData::new(shared_port.to_owned()),
            ..Default::default()
        };
    }

    fn draw_components(&mut self, ui: &mut egui::Ui) {
        let frame = ui.ctx().cumulative_frame_nr();

        if frame == 0 {
            return;
        }

        egui::containers::panel::Panel::top("connection_controls").show_inside(ui, |ui| {
            ui.horizontal(|ui| self.draw_connection_controls(ui))
        });

        let t = &mut self.tx_data;
        let r = &mut self.rx_data;

        let avail_width = ui.available_width();

        egui::containers::panel::Panel::right("rx_panel")
            .size_range(Rangef::new(avail_width * 0.25, avail_width * 0.75))
            .default_size(avail_width * 0.5)
            .show_inside(ui, |ui| r.draw(ui));

        egui::containers::panel::CentralPanel::default().show_inside(ui, |ui| t.draw(ui));
    }

    fn draw_connection_controls(&mut self, ui: &mut egui::Ui) {
        const SUPPORTED_RATES: &'static [u32] = settings::Open::get_supported_rates();

        let Ok(mut locked) = self.port.lock() else {
            return;
        };

        let port_open = locked.is_some();
        let button_enabled = port_open || self.open_settings.is_selected_port_available();

        let button = match port_open {
            true => egui::Button::new("Close"),
            false => egui::Button::new("Open"),
        };

        let button_response = ui.add_enabled(button_enabled, button);

        if button_response.clicked() {
            if port_open {
                *locked = None;
            } else {
                let path = self.open_settings.get_port_name().unwrap();
                let baud_rate: u32 = self.open_settings.get_baud_rate();
                *locked = Some(
                    serialport::new(path, baud_rate)
                        .timeout(Duration::from_millis(100))
                        .open()
                        .unwrap(),
                );
            }
        }

        ui.add_enabled_ui(locked.is_none(), |ui| {
            const EMPTY_STRING: &String = &String::new();

            let mut selected_index = self.open_settings.get_port_index();
            let avaiable_ports = self.open_settings.get_available_ports();
            let port_count = avaiable_ports.len();

            ui.add(egui::Label::new("Port:"));
            egui::ComboBox::from_id_salt(56526).show_index(
                ui,
                &mut selected_index,
                port_count,
                |index| match avaiable_ports.get(index) {
                    Some(value) => value,
                    None => EMPTY_STRING,
                },
            );

            self.open_settings.set_port_index(selected_index);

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
        self.open_settings.check_available_validity();

        self.tx_data.send_messages();

        match self.rx_data.retrieve_data() {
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
