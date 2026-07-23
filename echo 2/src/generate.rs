//! Walks a `MarkovModel` to produce one generated sentence: pick a real
//! sentence-starter, then repeatedly try the trigram table and fall back to
//! the bigram table, stopping at a sentence-ending token or a safety cap.

use rand::seq::SliceRandom;
use rand::thread_rng;

use crate::chain::MarkovModel;

const MAX_LEN: usize = 40;

fn is_sentence_end(token: &str) -> bool {
    matches!(token, "." | "!" | "?")
}

pub fn generate_sentence(model: &MarkovModel) -> String {
    let mut rng = thread_rng();

    let starter = match model.starters.choose(&mut rng) {
        Some(s) => s.clone(),
        None => return String::new(),
    };

    let mut tokens = starter;

    while tokens.len() < MAX_LEN {
        let trigram_key = vec![
            tokens[tokens.len() - 2].clone(),
            tokens[tokens.len() - 1].clone(),
        ];
        let bigram_key = vec![tokens[tokens.len() - 1].clone()];

        let next = model
            .trigrams
            .get(&trigram_key)
            .and_then(|choices| choices.choose(&mut rng))
            .cloned()
            .or_else(|| {
                model
                    .bigrams
                    .get(&bigram_key)
                    .and_then(|choices| choices.choose(&mut rng))
                    .cloned()
            });

        match next {
            Some(word) => {
                let end = is_sentence_end(&word);
                tokens.push(word);
                if end {
                    break;
                }
            }
            None => break,
        }
    }

    assemble(&tokens)
}

fn assemble(tokens: &[String]) -> String {
    let mut out = String::new();
    for (i, tok) in tokens.iter().enumerate() {
        let is_punct = !tok.chars().any(|c| c.is_alphanumeric());
        if i > 0 && !is_punct {
            out.push(' ');
        }
        out.push_str(tok);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MarkovModel;

    #[test]
    fn generates_nonempty_sentence_from_simple_model() {
        let sentences = vec![vec![
            "I".to_string(),
            "am".to_string(),
            "here".to_string(),
            ".".to_string(),
        ]];
        let model = MarkovModel::build(&sentences);
        let sentence = generate_sentence(&model);
        assert!(!sentence.is_empty());
        assert!(sentence.starts_with("I am"));
    }

    #[test]
    fn empty_model_produces_empty_string() {
        let model = MarkovModel::build(&[]);
        assert_eq!(generate_sentence(&model), "");
    }

    #[test]
    fn assemble_places_punctuation_without_leading_space() {
        let tokens = vec![
            "I".to_string(),
            "am".to_string(),
            "here".to_string(),
            ".".to_string(),
        ];
        assert_eq!(assemble(&tokens), "I am here.");
    }
}
