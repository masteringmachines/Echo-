//! File I/O: reading your source text and splitting it into entries. This
//! is the one "impure" module that touches the filesystem — kept separate
//! from `tokenize.rs` and `chain.rs` so the actual logic stays testable
//! without any files on disk.

use std::fs;
use std::io;
use std::path::Path;

use crate::mood::Mood;

pub struct Entry {
    pub text: String,
    pub mood: Option<Mood>,
}

/// Loads entries from a text file. Entries are separated by blank lines.
/// An entry may start with a `#tag` line (e.g. `#late-night`) to explicitly
/// set its mood; otherwise the mood is inferred later, per sentence, from
/// punctuation and length (see `Mood::classify`).
pub fn load_entries<P: AsRef<Path>>(path: P) -> io::Result<Vec<Entry>> {
    let raw = fs::read_to_string(path)?;
    let mut entries = Vec::new();

    for block in raw.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }

        let mut lines = block.lines();
        let first = lines.next().unwrap_or("").trim();

        if let Some(tag) = first.strip_prefix('#') {
            let rest: String = lines.collect::<Vec<_>>().join(" ");
            entries.push(Entry {
                text: rest,
                mood: Some(Mood::from_str(tag.trim())),
            });
        } else {
            entries.push(Entry {
                text: block.to_string(),
                mood: None,
            });
        }
    }

    Ok(entries)
}
