use std::sync::{Arc, Mutex};

use serialport::SerialPort;

pub type SharedPort = Arc<Mutex<Option<Box<dyn SerialPort>>>>;
