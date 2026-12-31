//! Optional helpers around a dictation, each off until asked for: the middle
//! mouse button, a spoken "stop", a second Esc for long takes, names read from
//! the screen, and learning from corrections.

use crate::settings;
use once_cell::sync::Lazy;
use regex::Regex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::AppHandle;

/// Said at the end of a live dictation, it stops it.
static STOP_PHRASE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)[,.]?\s*\bstop dictation\b[.!?]?\s*$").unwrap());
static STOPPING: AtomicBool = AtomicBool::new(false);
static STARTED: Mutex<Option<Instant>> = Mutex::new(None);
static ASKED: Mutex<Option<Instant>> = Mutex::new(None);
static NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A take this long is not thrown away on one key press.
const LONG_TAKE: Duration = Duration::from_secs(30);

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A dictation has started.
pub fn started(app: &AppHandle) {
    STOPPING.store(false, Ordering::SeqCst);
    *lock(&STARTED) = Some(Instant::now());
    *lock(&ASKED) = None;
    lock(&NAMES).clear();
    if settings::get_settings(app).screen_names {
        std::thread::spawn(|| {
            if let Some(text) = crate::rewrite::focused_text() {
                *lock(&NAMES) = crate::word_finder::names_in(&text);
            }
        });
    }
}

/// Names on screen when this dictation started, for the model to expect.
pub fn screen_names() -> Vec<String> {
    lock(&NAMES).clone()
}

/// Called with the words so far; stops the take once it ends in the phrase.
pub fn heard(app: &AppHandle, text: &str) {
    if !settings::get_settings(app).stop_phrase || !STOP_PHRASE.is_match(text) {
        return;
    }
    if !STOPPING.swap(true, Ordering::SeqCst) {
        crate::signal_handle::send_transcription_input(app, "transcribe", "stop phrase");
    }
}

/// The text without the phrase that ended it.
pub fn without_stop_phrase(app: &AppHandle, text: String) -> String {
    if !settings::get_settings(app).stop_phrase {
        return text;
    }
    STOP_PHRASE.replace(&text, "").into_owned()
}

/// Whether the cancel key should cancel now. A long take asks once more.
pub fn may_discard(app: &AppHandle) -> bool {
    if !settings::get_settings(app).confirm_discard
        || lock(&STARTED).is_none_or(|at| at.elapsed() < LONG_TAKE)
    {
        return true;
    }
    let mut asked = lock(&ASKED);
    if asked.is_some_and(|at| at.elapsed() < Duration::from_secs(4)) {
        return true;
    }
    *asked = Some(Instant::now());
    ask_again();
    false
}

#[cfg(target_os = "windows")]
fn ask_again() {
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut at = POINT::default();
    // SAFETY: the point is ours.
    let _ = unsafe { GetCursorPos(&mut at) };
    let area = RECT {
        left: at.x - 300,
        top: at.y - 40,
        right: at.x + 60,
        bottom: at.y + 40,
    };
    std::thread::spawn(move || {
        let _sign = crate::sign::show("Press again to throw this dictation away", area);
        std::thread::sleep(Duration::from_secs(4));
    });
}

#[cfg(not(target_os = "windows"))]
fn ask_again() {}

/// Starts and stops dictation with the middle mouse button, when turned on.
/// The click still reaches the program under the pointer.
pub fn watch_mouse(app: &AppHandle) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MBUTTON};
        let app = app.clone();
        std::thread::spawn(move || {
            let mut on = false;
            let mut down = false;
            let mut checked: Option<Instant> = None;
            loop {
                if checked.is_none_or(|at| at.elapsed() > Duration::from_secs(1)) {
                    on = settings::get_settings(&app).middle_click_dictation;
                    checked = Some(Instant::now());
                }
                if !on {
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
                // SAFETY: reads the state of one button.
                let now = unsafe { GetAsyncKeyState(VK_MBUTTON.0 as i32) } < 0;
                if now && !down {
                    crate::signal_handle::send_transcription_input(
                        &app,
                        "transcribe",
                        "middle button",
                    );
                }
                down = now;
                std::thread::sleep(Duration::from_millis(30));
            }
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

/// How long a correction has to be made before the box is read again.
const TIME_TO_FIX: Duration = Duration::from_secs(20);

/// After typing, reads the box twice and remembers the names that were
/// corrected in between.
pub fn learn_from_fixes(app: &AppHandle) {
    if !settings::get_settings(app).learn_fixes {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(800));
        for word in crate::rewrite::corrections_after(TIME_TO_FIX) {
            crate::word_memory::remember_correction(&app, word);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::STOP_PHRASE;

    #[test]
    fn only_a_closing_phrase_stops() {
        assert_eq!(
            STOP_PHRASE.replace("Send it. Stop dictation.", ""),
            "Send it"
        );
        assert!(!STOP_PHRASE.is_match("How do I stop dictation on a phone"));
    }
}
