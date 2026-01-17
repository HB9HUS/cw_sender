use serde::Deserialize;
use serialport::SerialPort;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

#[derive(Deserialize)]
struct Config {
    port: String,
    wpm: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Load Configuration
    let f = File::open("cw_sender.yml")?;
    let cfg: Config = serde_yaml::from_reader(f)?;

    // 2. Timing Calculations
    let dit_ms = 1200 / cfg.wpm;
    let dit = Duration::from_millis(dit_ms);
    let dah = Duration::from_millis(dit_ms * 3);
    let intra_char = dit;
    let inter_char = Duration::from_millis(dit_ms * 3);
    let word_space = Duration::from_millis(dit_ms * 7);

    // 3. Setup Dictionaries
    let macros: HashMap<&str, &str> = HashMap::from([
        ("1", "QRL?"),
        ("2", "CQ CQ CQ DE HB9HUS HB9HUS K"),
        ("3", "GM UR 5NN OP STEFAN BK"),
        ("4", "DE"),
    ]);

    let mut char_lookup = HashMap::new();
    let pairs = [
        ('A', ".-"),
        ('B', "-..."),
        ('C', "-.-."),
        ('D', "-.."),
        ('E', "."),
        ('F', "..-."),
        ('G', "--."),
        ('H', "...."),
        ('I', ".."),
        ('J', ".---"),
        ('K', "-.-"),
        ('L', ".-.."),
        ('M', "--"),
        ('N', "-."),
        ('O', "---"),
        ('P', ".--."),
        ('Q', "--.-"),
        ('R', ".-."),
        ('S', "..."),
        ('T', "-"),
        ('U', "..-"),
        ('V', "...-"),
        ('W', ".--"),
        ('X', "-..-"),
        ('Y', "-.--"),
        ('Z', "--.."),
        ('1', ".----"),
        ('2', "..---"),
        ('3', "...--"),
        ('4', "....-"),
        ('5', "....."),
        ('6', "-...."),
        ('7', "--..."),
        ('8', "---.."),
        ('9', "----."),
        ('0', "-----"),
        ('?', "..--.."),
        ('/', "-..-."),
        ('=', "-...-"),
    ];
    for (ch, code) in pairs {
        char_lookup.insert(ch, code);
    }

    // 4. Open Serial Port
    let mut port = serialport::new(&cfg.port, 9_600)
        .timeout(Duration::from_millis(10))
        .open()?;

    port.write_data_terminal_ready(false)?;

    println!("Morse Sender Ready (Rust). Enter text or shortcuts (1, 2, 4).");

    loop {
        print!("\nTX> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Process Macros
        let mut final_text = String::new();
        for part in input.split_whitespace() {
            if let Some(expanded) = macros.get(part) {
                final_text.push_str(expanded);
            } else {
                final_text.push_str(part);
            }
            final_text.push(' ');
        }

        println!("Sending: {}", final_text.trim());

        // 5. Transmission Logic
        let words: Vec<&str> = final_text.split_whitespace().collect();
        for (i, word) in words.iter().enumerate() {
            for ch in word.to_uppercase().chars() {
                if let Some(code) = char_lookup.get(&ch) {
                    for element in code.chars() {
                        port.write_data_terminal_ready(true)?;
                        thread::sleep(if element == '.' { dit } else { dah });
                        port.write_data_terminal_ready(false)?;
                        thread::sleep(intra_char);
                    }
                    // Space between letters (minus the intra_char already slept)
                    thread::sleep(inter_char - intra_char);
                }
            }
            // Space between words
            if i < words.len() - 1 {
                thread::sleep(word_space - inter_char);
            }
        }
    }
}
