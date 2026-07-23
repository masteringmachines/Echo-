mod chain;
mod display;
mod generate;
mod ingest;
mod mood;
mod tokenize;

use clap::Parser;
use rand::Rng;

use chain::MarkovModel;
use mood::Mood;

/// Echo — a personal Markov voice generator, trained on your own writing.
#[derive(Parser, Debug)]
#[command(name = "echo", about = "A personal Markov voice generator")]
struct Args {
    /// Path to your source text file. Entries are separated by blank lines;
    /// prefix an entry with a "#tag" line to explicitly set its mood.
    #[arg(short, long, default_value = "data/sample.txt")]
    input: String,

    /// Filter generation to a specific mood (e.g. late-night, work, reflective).
    /// Falls back to the full corpus if the mood has no matching sentences.
    #[arg(short, long)]
    mood: Option<String>,

    /// Number of fragments to generate.
    #[arg(short = 'n', long, default_value_t = 3)]
    count: usize,

    /// Disable the typewriter animation and print instantly.
    #[arg(long)]
    no_typewriter: bool,

    /// Append generated fragments to fragments.log.
    #[arg(long)]
    save: bool,
}

fn main() {
    let args = Args::parse();

    let entries = match ingest::load_entries(&args.input) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("could not read {}: {}", args.input, err);
            std::process::exit(1);
        }
    };

    if entries.is_empty() {
        eprintln!(
            "no entries found in {} — add some text (separated by blank lines) to get started",
            args.input
        );
        std::process::exit(1);
    }

    // Tokenize every entry into sentences, tagging each sentence with its
    // mood (explicit tag if the entry had one, otherwise inferred per
    // sentence from punctuation and length).
    let mut tagged_sentences: Vec<(Mood, Vec<String>)> = Vec::new();
    for entry in &entries {
        for sentence in tokenize::split_sentences(&entry.text) {
            let tokens = tokenize::tokenize_sentence(&sentence);
            if tokens.is_empty() {
                continue;
            }
            let sentence_mood = entry
                .mood
                .clone()
                .unwrap_or_else(|| Mood::classify(&tokens));
            tagged_sentences.push((sentence_mood, tokens));
        }
    }

    let requested_mood = args.mood.as_deref().map(Mood::from_str);

    let filtered: Vec<Vec<String>> = tagged_sentences
        .iter()
        .filter(|(m, _)| requested_mood.as_ref().map_or(true, |req| req == m))
        .map(|(_, t)| t.clone())
        .collect();

    let (pool, mood_label) = if filtered.is_empty() {
        if requested_mood.is_some() {
            eprintln!(
                "no sentences found for that mood yet — falling back to the full voice\n"
            );
        }
        (
            tagged_sentences
                .iter()
                .map(|(_, t)| t.clone())
                .collect::<Vec<Vec<String>>>(),
            "general".to_string(),
        )
    } else {
        let label = requested_mood
            .map(|m| m.to_string())
            .unwrap_or_else(|| "general".to_string());
        (filtered, label)
    };

    let model = MarkovModel::build(&pool);

    if model.starters.is_empty() {
        eprintln!("not enough source text to build sentences yet — add more entries");
        std::process::exit(1);
    }

    let mut rng = rand::thread_rng();
    let mut log_lines = Vec::new();

    for _ in 0..args.count {
        let sentence = generate::generate_sentence(&model);
        if sentence.is_empty() {
            continue;
        }
        let id: u32 = rng.gen_range(1..9999);
        display::print_fragment(id, &mood_label, &sentence, !args.no_typewriter);
        log_lines.push(format!("[{}] {}", mood_label, sentence));
    }

    if args.save && !log_lines.is_empty() {
        use std::fs::OpenOptions;
        use std::io::Write;

        match OpenOptions::new()
            .create(true)
            .append(true)
            .open("fragments.log")
        {
            Ok(mut f) => {
                for line in &log_lines {
                    let _ = writeln!(f, "{}", line);
                }
            }
            Err(err) => eprintln!("could not write fragments.log: {}", err),
        }
    }
}
