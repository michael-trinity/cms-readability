//! Readability checks for the editor's Checks panel: sentences and paragraphs too long to read
//! comfortably, and long bodies with no subheadings to scan by. They're warnings, so nothing is
//! held back from publishing. Japanese, Chinese and Korean text has no spaces between words, so
//! each of its characters counts as half a word.
//! Off with `READABILITY_ENABLED=false`, removed with `npm run module:remove readability`.

use laravel::config::{Config, Section};

use cms_kernel::modules::{Extensions, Module};
use cms_module_pages::hooks::{Content, PageHooks, Problem};

pub static MODULE: Readability = Readability;

pub struct Readability;

pub const SENTENCE_WORDS: usize = 35;
pub const PARAGRAPH_WORDS: usize = 150;
/// A body this long reads better with subheadings.
pub const BODY_WORDS: usize = 600;

#[derive(Debug, Clone, Section)]
pub struct ReadabilityConfig {
    #[env("READABILITY_ENABLED", default = true)]
    pub enabled: bool,
}

impl Module for Readability {
    fn name(&self) -> &'static str {
        "readability"
    }

    fn enabled(&self, config: &Config) -> bool {
        config.section::<ReadabilityConfig>().enabled
    }

    fn extend(&'static self, extensions: &mut Extensions) {
        extensions.add::<dyn PageHooks>(self);
    }
}

impl PageHooks for Readability {
    fn content_checks(&self, content: &Content) -> Vec<Problem> {
        let paragraphs: Vec<String> = content
            .select("p, li")
            .iter()
            .map(|element| element.text().collect::<String>())
            .collect();
        let mut problems = Vec::new();

        let long_sentences = paragraphs
            .iter()
            .flat_map(|text| sentences(text))
            .filter(|sentence| words(sentence) > SENTENCE_WORDS)
            .count();
        if long_sentences > 0 {
            problems.push(
                Problem::warning(
                    "readability-sentences",
                    ":count sentence(s) run past :limit words.",
                    "Split them, or move asides into a sentence of their own.",
                )
                .with("count", long_sentences)
                .with("limit", SENTENCE_WORDS),
            );
        }

        let long_paragraphs = paragraphs
            .iter()
            .filter(|text| words(text) > PARAGRAPH_WORDS)
            .count();
        if long_paragraphs > 0 {
            problems.push(
                Problem::warning(
                    "readability-paragraphs",
                    ":count paragraph(s) run past :limit words.",
                    "Break them where the subject changes.",
                )
                .with("count", long_paragraphs)
                .with("limit", PARAGRAPH_WORDS),
            );
        }

        let total: usize = paragraphs.iter().map(|text| words(text)).sum();
        if total > BODY_WORDS && content.select("h2, h3").is_empty() {
            problems.push(
                Problem::warning(
                    "readability-headings",
                    "A body of :count words has no subheadings.",
                    "Add a few (## in Markdown) so readers can scan it.",
                )
                .with("count", total),
            );
        }
        problems
    }
}

/// The text split after full stops, question marks and exclamation marks, Western or CJK.
pub fn sentences(text: &str) -> Vec<&str> {
    text.split_inclusive(['.', '!', '?', '。', '！', '？'])
        .map(str::trim)
        .filter(|sentence| !sentence.is_empty())
        .collect()
}

/// Words separated by spaces, with each CJK character counting as half a word.
pub fn words(text: &str) -> usize {
    let cjk = text.chars().filter(|c| is_cjk(*c)).count();
    let spaced = text
        .split_whitespace()
        .filter(|word| word.chars().any(|c| c.is_alphanumeric() && !is_cjk(c)))
        .count();
    spaced + cjk.div_ceil(2)
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30ff}' // kana
        | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' // CJK ideographs
        | '\u{ac00}'..='\u{d7af}') // Hangul
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn counts_spaced_words_and_cjk_characters() {
        assert_eq!(words("A short sentence here."), 4);
        assert_eq!(words("日本語の文章"), 3);
        assert_eq!(words("Rust で書く"), 3);
    }

    #[test]
    fn splits_sentences_in_either_script() {
        assert_eq!(sentences("One. Two? Three"), vec!["One.", "Two?", "Three"]);
        assert_eq!(sentences("一つ。二つ。"), vec!["一つ。", "二つ。"]);
    }
}
