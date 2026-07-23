//! Moods partition your writing into separate voices. A sentence either
//! carries an explicit tag (from a `#tag` line in the source file) or gets
//! bucketed by a naive heuristic based on punctuation and sentence length.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mood {
    LateNight,
    Work,
    Reflective,
    Wired,
    Custom(String),
}

impl Mood {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().replace('_', "-").as_str() {
            "late-night" | "latenight" => Mood::LateNight,
            "work" => Mood::Work,
            "reflective" => Mood::Reflective,
            "wired" => Mood::Wired,
            other => Mood::Custom(other.to_string()),
        }
    }

    /// Naive heuristic classifier used when a sentence has no explicit tag:
    /// short + exclamation-heavy reads as "wired", long + comma-heavy reads
    /// as "reflective". Not machine learning — just two counts and a
    /// threshold, which is enough signal for a personal-scale corpus.
    pub fn classify(tokens: &[String]) -> Mood {
        let exclamations = tokens.iter().filter(|t| t.as_str() == "!").count();
        let commas = tokens.iter().filter(|t| t.as_str() == ",").count();
        let len = tokens.len();

        if exclamations >= 1 && len < 12 {
            Mood::Wired
        } else if commas >= 2 && len >= 12 {
            Mood::Reflective
        } else {
            Mood::Custom("general".to_string())
        }
    }
}

impl fmt::Display for Mood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mood::LateNight => write!(f, "late-night"),
            Mood::Work => write!(f, "work"),
            Mood::Reflective => write!(f, "reflective"),
            Mood::Wired => write!(f, "wired"),
            Mood::Custom(s) => write!(f, "{}", s),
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
    fn parses_known_tags() {
        assert_eq!(Mood::from_str("late-night"), Mood::LateNight);
        assert_eq!(Mood::from_str("Work"), Mood::Work);
    }

    #[test]
    fn falls_back_to_custom_tag() {
        assert_eq!(Mood::from_str("gym"), Mood::Custom("gym".to_string()));
    }

    #[test]
    fn classifies_short_exclamatory_as_wired() {
        let tokens = toks(&["Let", "s", "go", "!"]);
        assert_eq!(Mood::classify(&tokens), Mood::Wired);
    }

    #[test]
    fn classifies_long_comma_heavy_as_reflective() {
        let tokens = toks(&[
            "I", "keep", "thinking", "about", "it", ",", "turning", "it", "over", ",", "again",
            ",", "and", "again", ".",
        ]);
        assert_eq!(Mood::classify(&tokens), Mood::Reflective);
    }
}
