//! The one word memory every feature reads. No feature keeps its own list.
//! Dictation uses it today; underlines and rewrite will read the same list.

use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use specta::Type;

/// How many words are pushed to the speech model. Not measured yet (plan
/// stage 2); every saved word is still corrected after listening.
pub const PUSH_LIMIT: usize = 100;

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Type)]
pub struct Word {
    /// The spelling the user wants.
    pub word: String,
    /// Wrong spellings the speech model writes for it.
    #[serde(default)]
    pub heard_as: Vec<String>,
    /// "name", "app" or nothing: how the user files it.
    #[serde(default)]
    pub group: String,
    /// Saved from a correction.
    #[serde(default)]
    pub learned: bool,
    /// Left out of dictation.
    #[serde(default)]
    pub skip_dictation: bool,
    /// The checkers may still underline it.
    #[serde(default)]
    pub may_mark: bool,
}

/// The spellings the checkers leave alone, in lower case.
pub fn unmarked(words: &[Word]) -> Vec<String> {
    words
        .iter()
        .filter(|entry| !entry.may_mark)
        .map(|entry| entry.word.to_lowercase())
        .collect()
}

/// Reads an exported list, or plain text with one word per line.
pub fn from_file(text: &str) -> Result<Vec<Word>, String> {
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.starts_with('[') {
        return serde_json::from_str(text).map_err(|e| format!("Not a word list: {e}"));
    }
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && line.chars().count() <= 50)
        .map(|line| Word {
            word: line.to_string(),
            ..Word::default()
        })
        .collect())
}

/// Trims, drops empty entries and merges entries that differ only in case.
pub fn tidy(words: Vec<Word>) -> Vec<Word> {
    let mut tidied: Vec<Word> = Vec::new();
    for entry in words {
        let word = entry.word.trim().to_string();
        if word.is_empty() {
            continue;
        }
        let index = tidied
            .iter()
            .position(|kept| same(&kept.word, &word))
            .unwrap_or_else(|| {
                tidied.push(Word {
                    word,
                    group: entry.group.clone(),
                    skip_dictation: entry.skip_dictation,
                    may_mark: entry.may_mark,
                    ..Word::default()
                });
                tidied.len() - 1
            });
        let kept = &mut tidied[index];
        kept.learned |= entry.learned;
        if kept.group.is_empty() {
            kept.group = entry.group;
        }
        for form in entry.heard_as {
            let form = form.trim();
            let known = kept.heard_as.iter().any(|other| same(other, form));
            if !form.is_empty() && !known && !same(form, &kept.word) {
                kept.heard_as.push(form.to_string());
            }
        }
    }
    tidied
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The choice offered next to a correction.
pub const ADD_CHOICE: &str = "Add to dictionary";

/// Whether what was marked can be saved as a word: one word with a letter.
pub fn can_add(found: &str) -> bool {
    found.split_whitespace().count() == 1 && found.chars().any(char::is_alphabetic)
}

/// Saves a word chosen from a correction and tells the settings window.
pub fn remember(app: &tauri::AppHandle, word: &str) {
    use tauri::Emitter;
    let mut settings = crate::settings::get_settings(app);
    let mut words = std::mem::take(&mut settings.words);
    words.push(Word {
        word: word.to_string(),
        learned: true,
        ..Word::default()
    });
    settings.words = tidy(words);
    crate::settings::write_settings(app, settings);
    let _ = app.emit(
        "settings-changed",
        serde_json::json!({ "setting": "words" }),
    );
    log::info!("A word was added to the dictionary from a correction");
}

/// Every saved spelling.
/// Keeps a name the user corrected by hand.
pub fn remember_correction(app: &tauri::AppHandle, word: Word) {
    use tauri::Emitter;
    let mut settings = crate::settings::get_settings(app);
    let mut words = std::mem::take(&mut settings.words);
    words.push(word);
    settings.words = tidy(words);
    crate::settings::write_settings(app, settings);
    let _ = app.emit("words-changed", ());
}

pub fn spellings(words: &[Word]) -> Vec<String> {
    words
        .iter()
        .filter(|entry| !entry.skip_dictation)
        .map(|entry| entry.word.clone())
        .collect()
}

/// The words to push to the speech model, most recently added first.
pub fn push_terms(words: &[Word], limit: usize) -> Vec<String> {
    words
        .iter()
        .rev()
        .filter(|entry| !entry.skip_dictation)
        .take(limit)
        .map(|entry| entry.word.clone())
        .collect()
}

/// Replaces each "heard as" form, as a whole word in any case, by its word.
pub fn apply_heard_as(text: &str, words: &[Word]) -> String {
    let mut forms: Vec<(&str, &str)> = words
        .iter()
        .filter(|entry| !entry.skip_dictation)
        .flat_map(|entry| {
            entry
                .heard_as
                .iter()
                .map(move |form| (form.as_str(), entry.word.as_str()))
        })
        .filter(|(form, _)| !form.trim().is_empty())
        .collect();
    if forms.is_empty() {
        return text.to_string();
    }
    // Longest first: "box plume" must win over "box".
    forms.sort_by_key(|(form, _)| std::cmp::Reverse(form.chars().count()));

    // One pass over the text, so a replacement is never replaced again.
    let alternatives: Vec<String> = forms
        .iter()
        .map(|(form, _)| format!("({})", whole_word_pattern(form)))
        .collect();
    let Ok(pattern) = Regex::new(&format!("(?i){}", alternatives.join("|"))) else {
        return text.to_string();
    };
    pattern
        .replace_all(text, |found: &Captures| {
            forms
                .iter()
                .enumerate()
                .find(|(i, _)| found.get(i + 1).is_some())
                .map_or_else(|| found[0].to_string(), |(_, (_, word))| word.to_string())
        })
        .into_owned()
}

/// A word boundary is only asked for where the form starts or ends with a
/// letter or digit, so "C++" still matches.
fn whole_word_pattern(form: &str) -> String {
    let parts: Vec<String> = form.split_whitespace().map(regex::escape).collect();
    let boundary = |c: Option<char>| {
        if c.is_some_and(char::is_alphanumeric) {
            r"\b"
        } else {
            ""
        }
    };
    let trimmed = form.trim();
    format!(
        "{}{}{}",
        boundary(trimmed.chars().next()),
        parts.join(r"\s+"),
        boundary(trimmed.chars().last())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_word_can_be_added() {
        assert!(can_add("Nemotron"));
        assert!(can_add("l'eau"));
        assert!(!can_add("am agree"));
        assert!(!can_add("42"));
        assert!(!can_add("  "));
    }

    fn word(word: &str, heard_as: &[&str]) -> Word {
        Word {
            word: word.into(),
            heard_as: heard_as.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn heard_as_replaces_whole_words_in_any_case() {
        let words = [word("NovaKit", &["nova kit", "no va kit"])];
        assert_eq!(
            apply_heard_as("Open Nova  Kit, then no va kit.", &words),
            "Open NovaKit, then NovaKit."
        );
        assert_eq!(apply_heard_as("the nova kitten", &words), "the nova kitten");
    }

    #[test]
    fn longest_form_wins_and_replacements_do_not_chain() {
        let words = [
            word("Vox", &["box"]),
            word("VoxPlume", &["box plume"]),
            word("box", &["Vox"]),
        ];
        assert_eq!(apply_heard_as("box plume", &words), "VoxPlume");
        assert_eq!(apply_heard_as("box", &words), "Vox");
    }

    #[test]
    fn forms_with_accents_symbols_and_arabic_work() {
        let words = [word("Élodie", &["elodi"]), word("C++", &["c plus plus"])];
        assert_eq!(
            apply_heard_as("elodi writes c plus plus", &words),
            "Élodie writes C++"
        );
        let arabic = [word("سفيان", &["صفيان"])];
        assert_eq!(apply_heard_as("مرحبا صفيان", &arabic), "مرحبا سفيان");
    }

    #[test]
    fn nothing_saved_changes_nothing() {
        assert_eq!(apply_heard_as("as said", &[]), "as said");
        assert_eq!(apply_heard_as("", &[word("a", &["b"])]), "");
    }

    #[test]
    fn tidy_merges_duplicates_and_drops_blanks() {
        let tidied = tidy(vec![
            word("  Soufiane ", &["sofia", " "]),
            word("soufiane", &["Sofia", "soufian", "Soufiane"]),
            word("   ", &["x"]),
        ]);
        assert_eq!(tidied, vec![word("Soufiane", &["sofia", "soufian"])]);
    }

    #[test]
    fn newest_words_are_pushed_first_up_to_the_limit() {
        let words = [word("old", &[]), word("middle", &[]), word("new", &[])];
        assert_eq!(push_terms(&words, 2), vec!["new", "middle"]);
        assert_eq!(spellings(&words), vec!["old", "middle", "new"]);
    }

    #[test]
    fn a_word_list_file_is_read_both_ways() {
        let lines = from_file("Figma\n\nNotion\r\n").unwrap();
        assert_eq!(spellings(&lines), ["Figma", "Notion"]);
        let exported = serde_json::to_string(&lines).unwrap();
        assert_eq!(from_file(&exported).unwrap(), lines);
        assert!(from_file("[oops").is_err());
    }

    #[test]
    fn a_switched_off_word_is_left_out() {
        let words = [Word {
            word: "Figma".into(),
            heard_as: vec!["fig ma".into()],
            skip_dictation: true,
            may_mark: true,
            ..Word::default()
        }];
        assert_eq!(apply_heard_as("fig ma", &words), "fig ma");
        assert!(push_terms(&words, 5).is_empty());
        assert!(unmarked(&words).is_empty());
    }
}
