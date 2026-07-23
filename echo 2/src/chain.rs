//! The Markov chain itself: a bigram model and a trigram model built side
//! by side over the same sentences, plus a list of valid sentence-starting
//! n-grams. Generation (in `generate.rs`) tries the trigram first and falls
//! back to the bigram when the trigram has no entry — see the README for
//! why that backoff matters on a small, personal-scale corpus.

use std::collections::HashMap;

/// Maps an n-gram (the context) to every word that has followed it
/// anywhere in the source text, with duplicates preserved so that word
/// frequency doubles as sampling weight — no separate weights array needed.
pub type Chain = HashMap<Vec<String>, Vec<String>>;

pub struct MarkovModel {
    /// keyed by a 2-word context -> next word (higher order, more coherent, less coverage)
    pub trigrams: Chain,
    /// keyed by a 1-word context -> next word (lower order, used as fallback)
    pub bigrams: Chain,
    /// valid sentence-opening 2-word sequences, so generation always starts
    /// the way sentences actually start in your source text
    pub starters: Vec<Vec<String>>,
}

impl MarkovModel {
    pub fn build(sentences: &[Vec<String>]) -> Self {
        let mut trigrams: Chain = HashMap::new();
        let mut bigrams: Chain = HashMap::new();
        let mut starters: Vec<Vec<String>> = Vec::new();

        for tokens in sentences {
            if tokens.len() < 2 {
                continue;
            }

            starters.push(tokens[0..2].to_vec());

            for i in 0..tokens.len() {
                if i + 1 < tokens.len() {
                    let key = vec![tokens[i].clone()];
                    bigrams
                        .entry(key)
                        .or_insert_with(Vec::new)
                        .push(tokens[i + 1].clone());
                }
                if i + 2 < tokens.len() {
                    let key = vec![tokens[i].clone(), tokens[i + 1].clone()];
                    trigrams
                        .entry(key)
                        .or_insert_with(Vec::new)
                        .push(tokens[i + 2].clone());
                }
            }
        }

        MarkovModel {
            trigrams,
            bigrams,
            starters,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn builds_bigrams_and_trigrams() {
        let sentences = vec![toks(&["I", "am", "here", "."])];
        let model = MarkovModel::build(&sentences);

        assert_eq!(model.bigrams.get(&toks(&["I"])), Some(&vec!["am".to_string()]));
        assert_eq!(
            model.trigrams.get(&toks(&["I", "am"])),
            Some(&vec!["here".to_string()])
        );
        assert_eq!(model.starters, vec![toks(&["I", "am"])]);
    }

    #[test]
    fn frequency_is_preserved_via_duplicates() {
        let sentences = vec![
            toks(&["I", "keep", "going", "."]),
            toks(&["I", "keep", "trying", "."]),
            toks(&["I", "keep", "going", "."]),
        ];
        let model = MarkovModel::build(&sentences);
        let choices = model.bigrams.get(&toks(&["keep"])).unwrap();

        let going_count = choices.iter().filter(|w| w.as_str() == "going").count();
        let trying_count = choices.iter().filter(|w| w.as_str() == "trying").count();

        assert_eq!(going_count, 2);
        assert_eq!(trying_count, 1);
    }

    #[test]
    fn ignores_sentences_too_short_to_chain() {
        let sentences = vec![toks(&["Hi"])];
        let model = MarkovModel::build(&sentences);
        assert!(model.starters.is_empty());
    }
}
