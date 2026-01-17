use crate::cw::CwElement;
use anyhow::{Context, Result};
use serialport::SerialPort;
use std::{thread, time::Duration};

pub struct Serial {
    port: Box<dyn SerialPort>,
    wpm: u64,
}

impl Serial {
    pub fn new(port_path: &str) -> Result<Self> {
        let mut port = serialport::new(port_path, 9_600)
            .timeout(Duration::from_millis(10))
            .open()
            .context("opening serial devcie")?;
        port.write_data_terminal_ready(false)?;
        Ok(Self { port, wpm: 20 })
    }
    pub fn handle_element(&mut self, elt: CwElement) -> Result<()> {
        let unit_ms = 1200 / self.wpm;

        let delay = match elt {
            CwElement::Dit => Some((true, Duration::from_millis(unit_ms))),
            CwElement::Dah => Some((true, Duration::from_millis(unit_ms * 3))),
            CwElement::InterElementSpace => Some((false, Duration::from_millis(unit_ms))),
            CwElement::CharacterSpace => Some((false, Duration::from_millis(unit_ms * 3))),
            CwElement::WordSpace => Some((false, Duration::from_millis(unit_ms * 7))),
            CwElement::SetWpm(wpm) => {
                self.wpm = wpm;
                None
            }
        };

        if let Some((true, wait)) = delay {
            self.port.write_data_terminal_ready(true)?;
            thread::sleep(wait);
            self.port.write_data_terminal_ready(false)?;
        }
        if let Some((false, wait)) = delay {
            thread::sleep(wait);
        }
        Ok(())
    }
}
