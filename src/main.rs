use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};

mod context;
mod cw;
mod msg;
mod serial;
mod word;

#[derive(Deserialize)]
struct Config {
    port: String,
    wpm: u64,
    variables: HashMap<String, String>,
    macros: HashMap<String, String>,
}

fn main() -> Result<()> {
    let f = File::open("cw_sender.yml").context("trying to open config file")?;
    let cfg: Config = serde_yaml::from_reader(f)?;

    println!("Morse Sender Ready (Rust). Enter text or shortcuts (1, 2, 4).");
    let mut ser = serial::Serial::new(&cfg.port)?;
    let mut context = context::Context::new(cfg.variables);

    let mut speed = cfg.wpm;
    loop {
        print!("\nTX> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // allow to set speed with @SPEED
        if let Some(new_speed) = input.strip_prefix('@').and_then(|s| s.parse().ok()) {
            speed = new_speed;
            continue;
        }

        // Process Macros
        let mut final_text = String::new();
        for part in input.split_whitespace() {
            if let Some(expanded) = cfg.macros.get(part) {
                final_text.push_str(expanded);
            } else {
                final_text.push_str(part);
            }
            final_text.push(' ');
        }

        println!("Sending: {}", final_text.trim());

        let m = msg::Message::new(speed, &final_text)?;

        let elements = m.generate(&mut context)?;
        for elt in elements {
            ser.handle_element(elt)?;
        }
    }
}
