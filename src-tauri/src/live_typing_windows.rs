//! The real desk: the focused Windows control and the user's own input.

use super::{Desk, Touch};
use crate::clipboard::with_enigo;
use enigo::{Direction, Key, Keyboard};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, POINT};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationValuePattern, UIA_DocumentControlTypeId,
    UIA_EditControlTypeId, UIA_ValuePatternId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetCursorInfo, GetCursorPos, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowThreadProcessId, LoadCursorW, WindowFromPoint, CURSORINFO, GUITHREADINFO, IDC_IBEAM,
};

pub struct Real {
    app: AppHandle,
    touched: Arc<AtomicU8>,
    clicked: Arc<AtomicIsize>,
    /// Milliseconds from `started` to the last key press; 0 for none.
    last_key: Arc<AtomicU64>,
    started: Instant,
    sending: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
}

fn down(key: i32) -> bool {
    // SAFETY: reads the key state; no pointers involved.
    unsafe { GetAsyncKeyState(key) as u16 & 0x8000 != 0 }
}

/// Whether a newly pressed key moves the cursor or changes text. With Ctrl,
/// Alt or Windows held only editing combinations count, so the dictation
/// shortcut (such as Ctrl+Space) does not.
fn edits_text(key: i32, modified: bool) -> bool {
    if modified {
        // Backspace, navigation, Delete, and Ctrl+A, V, X, Y, Z.
        matches!(key, 0x08 | 0x21..=0x28 | 0x2E | 0x41 | 0x56 | 0x58..=0x5A)
    } else {
        matches!(key, 0x08 | 0x09 | 0x0D | 0x20..=0x28 | 0x2E | 0x30..=0x39 | 0x41..=0x5A
            | 0x60..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDE)
    }
}

fn modifier_down() -> bool {
    // Ctrl, Alt, left and right Windows keys.
    [0x11, 0x12, 0x5B, 0x5C].iter().any(|&key| down(key))
}

const NONE: u8 = 0;
const KEY: u8 = 1;
const ON_TEXT: u8 = 2;
const ELSEWHERE: u8 = 3;
const ENTER: u8 = 4;

/// How long after a key press the user counts as still typing.
const TYPING_PAUSE_MS: u64 = 600;

fn mouse_down() -> bool {
    [0x01, 0x02, 0x04].iter().any(|&button| down(button))
}

/// The pointer is the text cursor, as it is over a text field.
fn over_text() -> bool {
    let mut info = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a correctly sized local; IDC_IBEAM is a system cursor.
    unsafe {
        GetCursorInfo(&mut info).is_ok()
            && LoadCursorW(None, IDC_IBEAM).is_ok_and(|ibeam| ibeam == info.hCursor)
    }
}

/// Whether the pointer is over another program's window. A click on
/// VoxPlume's own circle does not move the text cursor.
fn over_another_app() -> bool {
    let mut point = POINT::default();
    let mut owner = 0u32;
    // SAFETY: both calls write only into the locals passed to them.
    unsafe {
        if GetCursorPos(&mut point).is_ok() {
            GetWindowThreadProcessId(WindowFromPoint(point), Some(&mut owner));
        }
    }
    owner != std::process::id()
}

/// Window classes of Windows Terminal, the old console, ConEmu, Git's mintty,
/// PuTTY. Text there can run as a command.
fn is_terminal_class(class: &str) -> bool {
    matches!(
        class,
        "CASCADIA_HOSTING_WINDOW_CLASS"
            | "ConsoleWindowClass"
            | "VirtualConsoleClass"
            | "mintty"
            | "PuTTY"
            | "org.wezfurlong.wezterm"
    )
}

/// Alacritty's window class is one many ordinary apps share, so its program
/// name decides.
fn is_terminal(class: &str, program: &str) -> bool {
    is_terminal_class(class)
        || (class == "Window Class" && program.eq_ignore_ascii_case("alacritty.exe"))
}

/// The file name of the program that owns `window`; empty if unknown.
fn program_of(window: HWND) -> String {
    let mut process_id = 0;
    let mut path = [0u16; 260];
    let mut length = path.len() as u32;
    // SAFETY: the calls write only into the locals, within their lengths, and
    // the process handle is closed here.
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut process_id));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) else {
            return String::new();
        };
        let asked = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        if asked.is_err() {
            return String::new();
        }
    }
    let full = String::from_utf16_lossy(&path[..length as usize]);
    full.rsplit('\\').next().unwrap_or_default().to_string()
}

pub fn in_terminal() -> bool {
    let mut class = [0u16; 64];
    // SAFETY: the call writes at most the length of the local buffer.
    let window = unsafe { GetForegroundWindow() };
    // SAFETY: as above.
    let length = unsafe { GetClassNameW(window, &mut class) };
    let class = String::from_utf16_lossy(&class[..length.max(0) as usize]);
    is_terminal(&class, &program_of(window))
}

/// A password box, where nothing should be typed while it is still changing.
fn is_password(automation: Option<&IUIAutomation>) -> bool {
    let Some(automation) = automation else {
        return false;
    };
    // SAFETY: calls on COM objects owned by this thread.
    unsafe {
        automation
            .GetFocusedElement()
            .and_then(|element| element.CurrentIsPassword())
            .is_ok_and(|password| password.as_bool())
    }
}

fn new_automation() -> Option<IUIAutomation> {
    // SAFETY: initialises COM for this thread; repeating it is harmless.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()
    }
}

/// The control that would receive keys now.
fn focused_control() -> Option<isize> {
    // Windows drops keys sent to a program running as administrator.
    if crate::utils::foreground_window_is_elevated() || in_terminal() {
        return None;
    }
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a correctly sized local the call fills in.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_invalid() {
            return None;
        }
        let thread = GetWindowThreadProcessId(window, None);
        let focus = match GetGUIThreadInfo(thread, &mut info) {
            Ok(()) if !info.hwndFocus.is_invalid() => info.hwndFocus,
            _ => window,
        };
        Some(focus.0 as isize)
    }
}

/// Web pages and other views that only show text say so here. When nothing
/// can be told, the field is taken to accept typing.
fn read_only(automation: Option<&IUIAutomation>) -> bool {
    let Some(automation) = automation else {
        return false;
    };
    // SAFETY: calls on COM objects owned by this thread.
    unsafe {
        automation
            .GetFocusedElement()
            .and_then(|element| {
                element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            })
            .and_then(|value| value.CurrentIsReadOnly())
            .is_ok_and(|read_only| read_only.as_bool())
    }
}

impl Real {
    pub fn new(app: AppHandle) -> Option<Self> {
        if crate::utils::foreground_window_is_elevated() || is_password(new_automation().as_ref()) {
            return None;
        }
        let desk = Self {
            app,
            touched: Arc::default(),
            clicked: Arc::default(),
            last_key: Arc::default(),
            started: Instant::now(),
            sending: Arc::default(),
            done: Arc::default(),
        };
        let (touched, sending, done) = (
            desk.touched.clone(),
            desk.sending.clone(),
            desk.done.clone(),
        );
        let clicked = desk.clicked.clone();
        let (last_key, started) = (desk.last_key.clone(), desk.started);
        std::thread::spawn(move || {
            // A key already down, such as the shortcut's, is not a new press.
            let mut held: [bool; 256] = std::array::from_fn(|key| down(key as i32));
            let mut was_clicking = mouse_down();
            let automation = new_automation();
            while !done.load(Ordering::SeqCst) {
                let mut typed = false;
                for key in 0x08..=0xDE {
                    let is_down = down(key);
                    let pressed = is_down && !held[key as usize];
                    if pressed
                        && !sending.load(Ordering::SeqCst)
                        && edits_text(key, modifier_down())
                    {
                        let now = started.elapsed().as_millis() as u64;
                        last_key.store(now.max(1), Ordering::SeqCst);
                        // Tab moves to another control; Enter may or may not.
                        match key {
                            0x09 => touched.store(ELSEWHERE, Ordering::SeqCst),
                            0x0D => {
                                for seen in [NONE, KEY] {
                                    let _ = touched.compare_exchange(
                                        seen,
                                        ENTER,
                                        Ordering::SeqCst,
                                        Ordering::SeqCst,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                    typed |= pressed && edits_text(key, modifier_down());
                    held[key as usize] = is_down;
                }
                // Read again: our own keys may have started during the scan.
                let clicking = mouse_down();
                if clicking && !was_clicking && over_another_app() {
                    let pointer_on_text = over_text();
                    // Let the click move the focus before noting where it went.
                    std::thread::sleep(Duration::from_millis(100));
                    let control = focused_control().filter(|_| pointer_on_text);
                    let what = match control {
                        Some(control)
                            if !read_only(automation.as_ref())
                                && !is_password(automation.as_ref()) =>
                        {
                            clicked.store(control, Ordering::SeqCst);
                            ON_TEXT
                        }
                        _ => ELSEWHERE,
                    };
                    touched.store(what, Ordering::SeqCst);
                } else if typed && !sending.load(Ordering::SeqCst) {
                    // Never hide a click behind a key press.
                    let _ = touched.compare_exchange(NONE, KEY, Ordering::SeqCst, Ordering::SeqCst);
                }
                was_clicking = clicking;
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        Some(desk)
    }

    /// Gives the user a moment to let go of the shortcut.
    pub fn wait_for_quiet(&self) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while (self.modifiers_held() || self.typing_now()) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Real {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
    }
}

impl Desk for Real {
    fn target(&self) -> Option<isize> {
        focused_control()
    }

    fn modifiers_held(&self) -> bool {
        modifier_down()
    }

    fn typing_now(&self) -> bool {
        let last = self.last_key.load(Ordering::SeqCst);
        last != 0 && self.started.elapsed().as_millis() as u64 - last < TYPING_PAUSE_MS
    }

    fn in_text_field(&self) -> bool {
        let automation = new_automation();
        // SAFETY: calls on COM objects owned by this thread.
        let kind = automation.as_ref().and_then(|a| {
            unsafe { a.GetFocusedElement().and_then(|e| e.CurrentControlType()) }.ok()
        });
        matches!(kind, Some(k) if k == UIA_EditControlTypeId || k == UIA_DocumentControlTypeId)
            && !read_only(automation.as_ref())
            && !is_password(automation.as_ref())
    }

    fn take_touch(&mut self) -> Option<Touch> {
        match self.touched.swap(NONE, Ordering::SeqCst) {
            KEY => Some(Touch::Key),
            ON_TEXT => Some(Touch::ClickOnText(self.clicked.load(Ordering::SeqCst))),
            ELSEWHERE => Some(Touch::ClickElsewhere),
            ENTER => Some(Touch::Enter),
            _ => None,
        }
    }

    fn send(&mut self, backspaces: usize, text: &str) -> Result<(), String> {
        let parts = parts(text);
        // Line breaks take a moment each: every step checks nothing moved.
        let start = focused_control();
        let touched = self.touched.clone();
        let unmoved = move || {
            let same = start.is_some()
                && focused_control() == start
                && !modifier_down()
                && touched.load(Ordering::SeqCst) == NONE;
            same.then_some(())
                .ok_or_else(|| "you moved elsewhere".to_string())
        };
        let first = parts
            .first()
            .map_or(String::new(), |part| part.1.to_string());
        self.sending.store(true, Ordering::SeqCst);
        let mut result = with_enigo(&self.app, move |enigo| {
            let mut deletes = backspaces;
            if deletes > 0 {
                // Address bars and the like keep a selected suggestion after
                // the cursor, which the first Backspace would delete instead.
                // Typing a throwaway character replaces the suggestion.
                enigo.text("\u{202F}").map_err(|e| e.to_string())?;
                deletes += 1;
            }
            for _ in 0..deletes {
                enigo
                    .key(Key::Backspace, Direction::Click)
                    .map_err(|e| e.to_string())?;
            }
            if !first.is_empty() {
                enigo.text(&first).map_err(|e| e.to_string())?;
            }
            Ok(())
        });
        // Enter would send a chat message; pasted line breaks do not, and a
        // one-line box drops them.
        for (breaks, line) in parts.iter().skip(1) {
            let line = line.to_string();
            result = result
                .and_then(|()| unmoved())
                .and_then(|()| crate::rewrite::paste_line_breaks(&self.app, *breaks))
                .and_then(|()| unmoved())
                .and_then(|()| {
                    with_enigo(&self.app, move |enigo| {
                        enigo.text(&line).map_err(|e| e.to_string())
                    })
                });
        }
        if parts.len() > 1 {
            // Nothing may be submitted for someone who has left.
            result = result.and_then(|()| unmoved());
        }
        // The keys just sent must not be mistaken for the user's.
        std::thread::sleep(Duration::from_millis(40));
        self.sending.store(false, Ordering::SeqCst);
        result
    }
}

/// The text as lines, each with the number of line breaks before it.
fn parts(text: &str) -> Vec<(usize, &str)> {
    let mut parts = Vec::new();
    let mut breaks = 0;
    for (index, line) in text.split('\n').enumerate() {
        if index > 0 {
            breaks += 1;
        }
        if index == 0 || !line.is_empty() {
            parts.push((breaks, line));
            breaks = 0;
        }
    }
    if breaks > 0 {
        parts.push((breaks, ""));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::{edits_text, is_terminal, is_terminal_class, parts};

    #[test]
    fn line_breaks_are_split_from_the_words() {
        assert_eq!(parts("one two"), [(0, "one two")]);
        assert_eq!(parts("a\n\nb\nc"), [(0, "a"), (2, "b"), (1, "c")]);
        assert_eq!(parts("\nb"), [(0, ""), (1, "b")]);
        assert_eq!(parts("a\n"), [(0, "a"), (1, "")]);
    }

    #[test]
    fn terminals_are_known_by_their_window_class() {
        assert!(is_terminal_class("CASCADIA_HOSTING_WINDOW_CLASS"));
        assert!(is_terminal_class("ConsoleWindowClass"));
        assert!(!is_terminal_class("Notepad"));
        assert!(!is_terminal_class("Chrome_WidgetWin_1"));
        assert!(is_terminal("Window Class", "Alacritty.exe"));
        assert!(!is_terminal("Window Class", "some-app.exe"));
        assert!(!is_terminal("Window Class", ""));
    }

    #[test]
    fn the_shortcut_is_not_typing_but_editing_keys_are() {
        assert!(!edits_text(0x20, true), "Ctrl+Space");
        assert!(edits_text(0x20, false), "a typed space");
        assert!(edits_text(0x56, true), "Ctrl+V");
        assert!(edits_text(0x41, false), "a letter");
        assert!(
            !edits_text(0x1B, false),
            "Escape cancels, it changes no text"
        );
        assert!(!edits_text(0x78, false), "F9");
    }
}
