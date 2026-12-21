use std::{
    fs::exists,
    time::{SystemTime, UNIX_EPOCH},
};

use serialport::SerialPortType;

const BAUD_RATES: &'static [u32] = &[
    4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600,
];

pub struct Open {
    available_ports: Vec<String>,
    last_ports_check: SystemTime,
    selected_port: usize,
    selected_baud_rate: usize,
}

impl Default for Open {
    fn default() -> Self {
        return Self {
            available_ports: Vec::new(),
            last_ports_check: UNIX_EPOCH,
            selected_port: 0,
            selected_baud_rate: 0,
        };
    }
}

impl Open {
    pub const fn get_supported_rates() -> &'static [u32] {
        return BAUD_RATES;
    }

    #[allow(dead_code)]
    pub fn new() -> Open {
        return Open {
            ..Default::default()
        };
    }

    pub fn get_port_index(&mut self) -> usize {
        return self.selected_port;
    }

    pub fn set_port_index(&mut self, index: usize) {
        self.selected_port = index;
    }

    pub fn get_available_ports(&self) -> &Vec<String> {
        return &self.available_ports;
    }

    pub fn is_selected_port_available(&self) -> bool {
        return self.available_ports.get(self.selected_port).is_some();
    }

    pub fn get_port_name(&self) -> Option<String> {
        let desired = self.available_ports.get(self.selected_port);

        match desired {
            Some(port_name) => return Some(port_name.clone()),
            None => return None,
        };
    }

    pub fn get_baud_selection(&mut self) -> &mut usize {
        return &mut self.selected_baud_rate;
    }

    pub fn get_baud_rate(&self) -> u32 {
        return BAUD_RATES[self.selected_baud_rate];
    }

    pub fn check_available_validity(&mut self) {
        let now = SystemTime::now();

        let mut needs_refresh = false;

        for port in &self.available_ports {
            needs_refresh |= !exists(port).unwrap();
        }

        let Ok(time_delta) = now.duration_since(self.last_ports_check) else {
            return;
        };

        needs_refresh |= time_delta.as_millis() > 1000;

        if needs_refresh {
            self.refresh_ports();

            self.last_ports_check = now;
        }
    }

    pub fn refresh_ports(&mut self) {
        let ports = serialport::available_ports().expect("Could not get available ports!");

        self.available_ports = ports
            .iter()
            .filter(|port| port.port_type != SerialPortType::Unknown)
            .map(|port| port.port_name.clone())
            .collect();
    }
}
