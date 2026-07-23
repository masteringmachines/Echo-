//! The archival aesthetic: sepia-toned text and an optional typewriter
//! effect, framed as "recovered fragments" rather than raw generator output.

use colored::Colorize;
use std::io::{stdout, Write};
use std::thread::sleep;
use std::time::Duration;

const TYPEWRITER_DELAY_MS: u64 = 18;

pub fn print_fragment(id: u32, mood_label: &str, text: &str, typewriter: bool) {
    let header = format!("[fragment #{:04} — {} — recovered]", id, mood_label);
    println!("{}", header.truecolor(150, 111, 51).italic());

    if typewriter {
        let mut out = stdout();
        for c in text.chars() {
            print!("{}", c.to_string().truecolor(214, 178, 122));
            let _ = out.flush();
            sleep(Duration::from_millis(TYPEWRITER_DELAY_MS));
        }
        println!("\n");
    } else {
        println!("{}\n", text.truecolor(214, 178, 122));
    }
}
