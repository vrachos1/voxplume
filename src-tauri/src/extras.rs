//! Small optional helpers applied to dictation: a signature, the clipboard
//! said aloud, and a count of the words spoken.

use crate::audio_toolkit::{remove_filler_words, OutputLanguageEvidence};
use crate::settings::{self, AppSettings};
use once_cell::sync::Lazy;
use regex::Regex;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

static SIGNATURE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)\badd my signature\b[.!?]?").unwrap());
static CLIPBOARD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\bmy clipboard\b").unwrap());

/// Days of word counts kept.
const DAYS_KEPT: i64 = 30;

/// The most of the clipboard that is typed.
const COPIED_LIMIT: usize = 5000;

/// Copied text on one line with no control characters, so that typing it can
/// never press Enter, Tab or any other key in the program in front.
fn plain(copied: &str) -> String {
    copied
        .trim()
        .replace("\r\n", " ")
        .chars()
        .take(COPIED_LIMIT)
        .map(|c| match c {
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => ' ',
            c => c,
        })
        .collect()
}

/// Puts the signature and the clipboard where they were asked for.
fn fill(text: &str, signature: &str, clipboard: Option<&str>) -> String {
    let mut out = text.to_string();
    if !signature.trim().is_empty() {
        out = SIGNATURE
            .replace_all(&out, regex::NoExpand(&format!("\n{}", signature.trim())))
            .trim()
            .to_string();
    }
    if let Some(copied) = clipboard {
        out = CLIPBOARD
            .replace_all(&out, regex::NoExpand(&plain(copied)))
            .into_owned();
    }
    out
}

/// What gets typed for `text`, with the helpers the user turned on. History
/// keeps what was heard, so a copied secret is never written there.
pub fn expand(app: &AppHandle, text: String) -> String {
    let settings = settings::get_settings(app);
    let copied = (settings.say_clipboard && CLIPBOARD.is_match(&text))
        .then(|| app.clipboard().read_text().ok())
        .flatten();
    fill(&text, &settings.signature, copied.as_deref())
}

fn today() -> i64 {
    chrono::Local::now().timestamp() / 86_400
}

/// Adds the words of a finished dictation to today's count, when asked to.
pub fn count(app: &AppHandle, text: &str) {
    let mut settings = settings::get_settings(app);
    if !settings.count_words {
        return;
    }
    add(
        &mut settings,
        today(),
        text.split_whitespace().count() as u32,
    );
    settings::write_settings(app, settings);
}

fn add(settings: &mut AppSettings, day: i64, words: u32) {
    settings.word_days.retain(|d| day - d.day < DAYS_KEPT);
    match settings.word_days.iter_mut().find(|d| d.day == day) {
        Some(found) => found.words = found.words.saturating_add(words),
        None => settings.word_days.push(settings::DayWords { day, words }),
    }
}

/// Words spoken in the last seven days.
#[tauri::command]
#[specta::specta]
pub fn words_this_week(app: AppHandle) -> u32 {
    let first = today() - 6;
    settings::get_settings(&app)
        .word_days
        .iter()
        .filter(|d| d.day >= first)
        .map(|d| d.words)
        .sum()
}

/// What the clean-up would make of a typed sentence, with today's choices.
#[tauri::command]
#[specta::specta]
pub fn tidy_preview(app: AppHandle, text: String) -> String {
    let settings = settings::get_settings(&app);
    let language = match settings.selected_language.as_str() {
        "auto" => "en",
        chosen => chosen,
    };
    let without = remove_filler_words(
        &text,
        &OutputLanguageEvidence::UserSelected(language.to_string()),
        &settings.custom_filler_words,
        settings.filler_word_removal_enabled,
    );
    crate::speech_tidy::tidy(
        &without,
        settings.spoken_breaks,
        settings.self_corrections,
        settings.tech_names,
        settings.number_digits,
    )
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn fills_in_what_was_asked_for() {
        assert_eq!(
            fill("Thanks. Add my signature.", "Sam", None),
            "Thanks. \nSam"
        );
        assert_eq!(
            fill("See my clipboard now", "", Some("$1 link")),
            "See $1 link now"
        );
        assert_eq!(fill("Add my signature", "", None), "Add my signature");
        assert_eq!(
            fill("Run my clipboard", "", Some("del x\r\ny\tz\n")),
            "Run del x y z"
        );
    }
}
