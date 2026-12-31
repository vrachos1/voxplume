//! Words worth saving: from a dictation the user corrected, and from the names
//! of the apps on this PC. Both only suggest; nothing is saved without a tick.

use crate::word_memory::Word;
use std::path::{Path, PathBuf};

/// Longest run of words treated as one mishearing.
const MAX_RUN: usize = 3;
const MAX_WORDS: usize = 2000;

fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| !c.is_alphanumeric())
}

fn tokens(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(bare)
        .filter(|word| !word.is_empty())
        .take(MAX_WORDS)
        .collect()
}

/// A name rather than an everyday word: capitals inside, digits mixed with
/// letters, or a capital where no sentence starts.
fn name_like(word: &str, starts_sentence: bool) -> bool {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let rest = chars.as_str();
    rest.chars().any(char::is_uppercase)
        || (word.chars().any(char::is_alphabetic) && word.chars().any(|c| c.is_ascii_digit()))
        || (first.is_uppercase() && !starts_sentence && word.chars().count() > 1)
}

/// Which words of `text` open a sentence, in the order `tokens` returns them.
fn sentence_starts(text: &str) -> Vec<bool> {
    let mut starts = Vec::new();
    let mut opening = true;
    for raw in text.split_whitespace() {
        if !bare(raw).is_empty() {
            starts.push(opening);
            opening = false;
        }
        if raw.ends_with(['.', '!', '?', '…']) {
            opening = true;
        }
    }
    starts
}

/// What the user changed, when the new spelling looks like a name.
pub fn from_correction(heard: &str, meant: &str) -> Vec<Word> {
    let old = tokens(heard);
    let new = tokens(meant);
    let starts = sentence_starts(meant);

    // Longest common subsequence, filled from the end.
    let mut common = vec![vec![0u16; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }

    let mut found: Vec<Word> = Vec::new();
    let (mut i, mut j) = (0, 0);
    let (mut from_i, mut from_j) = (0, 0);
    loop {
        let same = i < old.len() && j < new.len() && old[i] == new[j];
        let done = i == old.len() && j == new.len();
        if same || done {
            let (wrong, right) = (&old[from_i..i], &new[from_j..j]);
            let replaced = !wrong.is_empty()
                && !right.is_empty()
                && wrong.len() <= MAX_RUN
                && right.len() <= MAX_RUN;
            let named = right
                .iter()
                .enumerate()
                .any(|(k, word)| name_like(word, starts.get(from_j + k) == Some(&true)));
            if replaced && named {
                let word = right.join(" ");
                let heard_as = wrong.join(" ");
                let heard_as = if heard_as.to_lowercase() == word.to_lowercase() {
                    Vec::new()
                } else {
                    vec![heard_as]
                };
                found.push(Word {
                    word,
                    heard_as,
                    learned: true,
                    ..Word::default()
                });
            }
            if done {
                break;
            }
            i += 1;
            j += 1;
            (from_i, from_j) = (i, j);
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            i += 1;
        } else {
            j += 1;
        }
    }
    found
}

/// Words in shortcut names that say nothing about the app itself.
const GENERIC: &[&str] = &[
    "about",
    "app",
    "center",
    "command",
    "configure",
    "control",
    "desktop",
    "documentation",
    "editor",
    "file",
    "for",
    "help",
    "home",
    "manager",
    "microsoft",
    "new",
    "on",
    "online",
    "panel",
    "player",
    "preview",
    "prompt",
    "readme",
    "remove",
    "settings",
    "setup",
    "start",
    "the",
    "tool",
    "tools",
    "uninstall",
    "update",
    "viewer",
    "website",
    "windows",
    "x64",
    "x86",
];

/// The distinctive words among app names, ready to tick.
/// Words of a text that look like names, each once.
pub fn names_in(text: &str) -> Vec<String> {
    let starts = sentence_starts(text);
    let mut names: Vec<String> = Vec::new();
    for (i, word) in tokens(text).iter().enumerate() {
        if name_like(word, starts.get(i) == Some(&true)) {
            let word = bare(word).to_string();
            if !word.is_empty() && !names.contains(&word) {
                names.push(word);
            }
        }
    }
    names.truncate(40);
    names
}

pub fn from_names<I: IntoIterator<Item = String>>(names: I, known: &[Word]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for name in names {
        for word in tokens(&name) {
            let lower = word.to_lowercase();
            let worth = word.chars().count() > 2
                && word.chars().any(char::is_alphabetic)
                && !GENERIC.contains(&lower.as_str())
                && name_like(word, false);
            let new = !found.iter().any(|other| other.to_lowercase() == lower)
                && !known.iter().any(|entry| entry.word.to_lowercase() == lower);
            if worth && new {
                found.push(word.to_string());
            }
        }
    }
    found.sort_by_key(|word| word.to_lowercase());
    found
}

fn shortcut_names(folder: &Path, depth: u8, names: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && depth > 0 {
            shortcut_names(&path, depth - 1, names);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
        {
            if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(name.to_string());
            }
        }
    }
}

/// The names in the Start menu. Names only; no file is opened.
pub fn installed_app_names() -> Vec<String> {
    let mut names = Vec::new();
    for variable in ["ProgramData", "APPDATA"] {
        if let Some(base) = std::env::var_os(variable) {
            let menu = PathBuf::from(base).join("Microsoft/Windows/Start Menu/Programs");
            shortcut_names(&menu, 3, &mut names);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(word: &str, heard_as: &[&str]) -> Word {
        Word {
            word: word.to_string(),
            heard_as: heard_as.iter().map(|s| s.to_string()).collect(),
            learned: true,
            ..Default::default()
        }
    }

    #[test]
    fn a_corrected_name_is_suggested_with_what_was_heard() {
        assert_eq!(
            from_correction(
                "I opened nova kit and Vox plume today.",
                "I opened NovaKit and VoxPlume today."
            ),
            vec![
                word("NovaKit", &["nova kit"]),
                word("VoxPlume", &["Vox plume"])
            ]
        );
        assert_eq!(
            from_correction("ask amirah about it", "ask Amira about it"),
            vec![word("Amira", &["amirah"])]
        );
    }

    #[test]
    fn a_change_of_capitals_alone_needs_no_heard_as() {
        assert_eq!(
            from_correction("use voxplume now", "use VoxPlume now"),
            vec![word("VoxPlume", &[])]
        );
    }

    #[test]
    fn rewording_and_added_text_are_ignored() {
        for (heard, meant) in [
            ("it is very good", "it is really good"),
            ("hello there", "Hello there"),
            ("send it", "send it to Sam tomorrow"),
            ("same words", "same words"),
            ("", "Anything"),
            ("one two three four five", "Alpha Beta Gamma Delta Epsilon"),
        ] {
            assert_eq!(
                from_correction(heard, meant),
                Vec::new(),
                "{heard} / {meant}"
            );
        }
    }

    #[test]
    fn only_distinctive_app_names_are_offered_and_only_once() {
        let names = [
            "Uninstall OBS Studio",
            "OBS Studio",
            "Visual Studio Code",
            "VoxPlume",
            "7-Zip Help",
            "notepad",
        ]
        .map(String::from);
        let found = from_names(names, &[word("voxplume", &[])]);
        assert_eq!(
            found,
            ["7-Zip", "Code", "OBS", "Studio", "Visual"].map(String::from)
        );
    }
}
