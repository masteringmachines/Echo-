//! Pure text-processing logic: splitting raw text into sentences, and
//! sentences into tokens. No I/O lives here on purpose, which is what makes
//! it easy to unit test with hand-constructed strings.

/// Splits raw text into sentence strings. A sentence ends at `.`, `!`, or
/// `?` followed by whitespace (or end of input), or at a blank line — the
/// latter matters because journal entries often don't end sentences with
/// punctuation before a paragraph break.
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();

    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        current.push(c);

        if c == '.' || c == '!' || c == '?' {
            let boundary = chars.get(i + 1).map_or(true, |nc| nc.is_whitespace());
            if boundary {
                push_trimmed(&mut sentences, &current);
                current.clear();
            }
        } else if c == '\n' && chars.get(i + 1) == Some(&'\n') {
            push_trimmed(&mut sentences, &current);
            current.clear();
        }

        i += 1;
    }
    push_trimmed(&mut sentences, &current);

    sentences
}

fn push_trimmed(sentences: &mut Vec<String>, current: &str) {
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        sentences.push(trimmed.to_string());
    }
}

/// Splits a single raw word into tokens, peeling punctuation off into its
/// own token while keeping contractions (`don't`) and hyphenated words
/// (`well-worn`) intact as one token.
fn split_token(word: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();

    for c in word.chars() {
        if c.is_alphanumeric() || c == '\'' || c == '-' {
            current.push(c);
        } else {
            if !current.is_empty() {
                result.push(current.clone());
                current.clear();
            }
            result.push(c.to_string());
        }
    }
    if !current.is_empty() {
        result.push(current);
    }

    result
}

/// Tokenizes a single sentence into words and punctuation marks.
pub fn tokenize_sentence(sentence: &str) -> Vec<String> {
    sentence.split_whitespace().flat_map(split_token).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_simple_sentences() {
        let text = "I am here. I am gone.";
        assert_eq!(split_sentences(text), vec!["I am here.", "I am gone."]);
    }

    #[test]
    fn splits_on_blank_lines() {
        let text = "First entry\n\nSecond entry";
        assert_eq!(split_sentences(text), vec!["First entry", "Second entry"]);
    }

    #[test]
    fn tokenizes_punctuation_separately() {
        let tokens = tokenize_sentence("I keep thinking about the ocean.");
        assert_eq!(
            tokens,
            vec!["I", "keep", "thinking", "about", "the", "ocean", "."]
        );
    }

    #[test]
    fn keeps_contractions_intact() {
        let tokens = tokenize_sentence("I don't know why.");
        assert_eq!(tokens, vec!["I", "don't", "know", "why", "."]);
    }

    #[test]
    fn keeps_hyphenated_words_intact() {
        let tokens = tokenize_sentence("A well-worn path.");
        assert_eq!(tokens, vec!["A", "well-worn", "path", "."]);
    }
}
