const BAUD_RATES: &'static [u32] = &[
    4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600,
];

#[derive(Default)]
pub struct Open {
    selected_port_name: String,
    selected_baud_rate: usize,
}

impl Open {
    pub const fn get_supported_rates() -> &'static [u32] {
        return BAUD_RATES;
    }

    #[allow(dead_code)]
    pub fn new() -> Open {
        return Open {
            selected_port_name: String::new(),
            selected_baud_rate: 0,
        };
    }

    pub fn get_port_name(&self) -> String {
        return self.selected_port_name.clone();
    }

    pub fn get_assignable_port_name(&mut self) -> &mut String {
        return &mut self.selected_port_name;
    }

    pub fn get_baud_selection(&mut self) -> &mut usize {
        return &mut self.selected_baud_rate;
    }

    pub fn get_baud_rate(&self) -> u32 {
        return BAUD_RATES[self.selected_baud_rate];
    }
}
