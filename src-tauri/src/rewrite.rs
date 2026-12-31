//! Rewrite the selected text with the chosen skill, on the model set up for
//! post-processing. Nothing is replaced unless it is clearly safe to.

use std::collections::HashMap;

/// The numbers in `text`, each with how often it appears. Signs and decimals
/// count; "1,200" is 1200 and "3,5" is 3.5. List numbering does not count.
fn numbers(text: &str) -> HashMap<String, usize> {
    let mut found = HashMap::new();
    for line in text.lines() {
        let line = line.trim_start();
        let after = line.trim_start_matches(|c: char| c.is_ascii_digit());
        let listed =
            after.len() < line.len() && (after.starts_with(". ") || after.starts_with(") "));
        let chars: Vec<char> = if listed { after } else { line }.chars().collect();
        let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
        let mut i = 0;
        while i < chars.len() {
            if !digit(i) {
                i += 1;
                continue;
            }
            let negative = i > 0
                && matches!(chars[i - 1], '-' | '\u{2212}')
                && (i == 1 || !chars[i - 2].is_alphanumeric());
            let mut number = String::from(if negative { "-" } else { "" });
            while digit(i) || (matches!(chars.get(i), Some('.' | ',')) && digit(i + 1)) {
                match chars[i] {
                    // Three digits after a comma: a thousands separator.
                    ',' if digit(i + 1) && digit(i + 2) && digit(i + 3) && !digit(i + 4) => {}
                    ',' => number.push('.'),
                    c => number.push(c),
                }
                i += 1;
            }
            // "10:00" says the same as "10".
            if chars[i..].starts_with(&[':', '0', '0']) {
                i += 3;
            }
            *found.entry(number).or_insert(0) += 1;
        }
    }
    found
}

/// Every number is still there at least as often, and none was invented.
pub fn numbers_survive(original: &str, rewritten: &str) -> bool {
    let (before, after) = (numbers(original), numbers(rewritten));
    before
        .iter()
        .all(|(number, count)| after.get(number).is_some_and(|now| now >= count))
        && after.keys().all(|number| before.contains_key(number))
}

/// Small models like writing "2" as "two". Puts the figure back wherever the
/// original had it and the rewrite spelled it out instead.
pub(crate) fn keep_digits(original: &str, mut new: String) -> String {
    const WORDS: [&str; 11] = [
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    ];
    let before = numbers(original);
    for (i, word) in WORDS.iter().enumerate() {
        let figure = (i + 2).to_string();
        if !before.contains_key(&figure) || numbers(&new).contains_key(&figure) {
            continue;
        }
        let found = new.match_indices(word).map(|(at, _)| at).find(|&at| {
            let apart = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
            apart(new[..at].chars().next_back()) && apart(new[at + word.len()..].chars().next())
        });
        if let Some(at) = found {
            new.replace_range(at..at + word.len(), &figure);
        }
    }
    new
}

/// Whether keys sent to the focused control would edit text rather than act
/// as shortcuts. `read_only` is `None` when Windows cannot say, which counts
/// as not editable.
fn accepts_text(is_field: bool, password: bool, read_only: Option<bool>) -> bool {
    is_field && !password && read_only == Some(false)
}

/// What a skill asks for, without the place where the text goes.
pub(crate) fn instruction(skill: &str) -> String {
    skill
        .replace("<text>\n${output}\n</text>", "")
        .replace("${output}", "the user's message")
        .trim()
        .to_string()
}

/// Removes hidden control characters from a model's reply. A tab would leave
/// the box, so it stays only if the selection had one; line breaks stay.
fn typeable(reply: &str, keep_tabs: bool) -> String {
    reply
        .replace("\r\n", "\n")
        .chars()
        .map(|c| match c {
            '\n' => c,
            '\t' if keep_tabs => c,
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

#[cfg(target_os = "windows")]
pub(crate) use windows_impl::paste_line_breaks;
#[cfg(target_os = "windows")]
pub use windows_impl::rewrite_selection;
#[cfg(target_os = "windows")]
pub(crate) use windows_impl::{corrections_after, focused_text};

#[cfg(not(target_os = "windows"))]
pub(crate) fn focused_text() -> Option<String> {
    None
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn corrections_after(_: std::time::Duration) -> Vec<crate::word_memory::Word> {
    Vec::new()
}

pub async fn ask(app: &tauri::AppHandle, instruction: &str, text: &str) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    return windows_impl::ask(app, instruction, text).await;
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, instruction, text);
        Err("Only on Windows".into())
    }
}

#[tauri::command]
#[specta::specta]
pub async fn try_rewrite(app: tauri::AppHandle, text: String) -> Result<String, String> {
    let text: String = text.chars().take(2000).collect();
    #[cfg(target_os = "windows")]
    return windows_impl::try_on(app, text).await;
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, text);
        Err("Only on Windows".into())
    }
}

#[cfg(target_os = "windows")]
pub use windows_impl::suggest_word;

#[cfg(not(target_os = "windows"))]
pub async fn suggest_word(_app: tauri::AppHandle) {}

/// Splits what the app calls a word into what is before the letters, the
/// letters, and what follows (usually a space).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn letters(word: &str) -> Option<(&str, &str, &str)> {
    let start = word.find(char::is_alphabetic)?;
    let end = word
        .char_indices()
        .rfind(|(_, c)| c.is_alphabetic())
        .map(|(i, c)| i + c.len_utf8())?;
    let core = &word[start..end];
    (!core.contains(char::is_whitespace)).then_some((&word[..start], core, &word[end..]))
}

#[cfg(not(target_os = "windows"))]
pub async fn rewrite_selection(_app: tauri::AppHandle) {}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Debug, PartialEq)]
enum Model {
    /// The downloaded pack; the text stays on this PC.
    OnThisPc(std::path::PathBuf),
    /// The one set up under Post Process, which may be online.
    SetUp,
}

/// With post processing off, only the model on this PC may read the text.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn pick_model(enabled: bool, chosen: bool, pack: Option<std::path::PathBuf>) -> Option<Model> {
    if enabled && chosen {
        return Some(Model::SetUp);
    }
    match pack {
        Some(folder) => Some(Model::OnThisPc(folder)),
        None => enabled.then_some(Model::SetUp),
    }
}

/// The look of the suggestion and tone lists, matching the correction card:
/// its colours and font, a diamond heading, the chosen row filled. Windows
/// still handles the keys, clicks and focus.
#[cfg(target_os = "windows")]
mod menu_look {
    use std::cell::RefCell;
    use std::sync::Once;
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows::Win32::Graphics::Gdi::{
        AddFontMemResourceEx, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW,
        FillRect, GetDC, GetStockObject, GetTextExtentPoint32W, Polygon, ReleaseDC, RoundRect,
        SelectObject, SetBkMode, SetTextColor, WindowFromDC, CLEARTYPE_QUALITY,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
        DT_VCENTER, FF_DONTCARE, HBRUSH, HDC, HFONT, NULL_PEN, OUT_DEFAULT_PRECIS, PS_SOLID,
        TRANSPARENT,
    };
    use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, DefWindowProcW, SetMenuInfo, SetWindowLongPtrW, GWLP_WNDPROC, HMENU,
        MENUINFO, MIM_BACKGROUND, MIM_STYLE, MNS_NOCHECK, WM_DRAWITEM, WM_MEASUREITEM, WNDPROC,
    };

    /// The card's colours, as 0x00BBGGRR.
    #[derive(Clone, Copy)]
    struct Colours {
        surface: COLORREF,
        text: COLORREF,
        muted: COLORREF,
        border: COLORREF,
    }
    const LIGHT: Colours = Colours {
        surface: COLORREF(0x00FF_FFFF),
        text: COLORREF(0x000C_0B0B),
        muted: COLORREF(0x0057_514E),
        border: COLORREF(0x008C_8683),
    };
    const DARK: Colours = Colours {
        surface: COLORREF(0x001E_1C1B),
        text: COLORREF(0x00FF_FFFF),
        muted: COLORREF(0x00A1_9D9B),
        border: COLORREF(0x0096_918E),
    };
    /// The diamond before the heading: rewriting, or a mistake.
    const STYLE: COLORREF = COLORREF(0x00C7_5C8A);
    const MISTAKE: COLORREF = COLORREF(0x0030_30E6);

    pub(super) struct Row {
        text: Vec<u16>,
        /// The number that picks it.
        key: Vec<u16>,
        live: bool,
    }

    impl Row {
        pub(super) fn new(text: &str, key: Option<usize>, live: bool) -> Self {
            Self {
                text: text.encode_utf16().collect(),
                key: key.map_or_else(Vec::new, |k| k.to_string().encode_utf16().collect()),
                live,
            }
        }
    }

    thread_local! {
        static ROWS: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
        static BEFORE: RefCell<isize> = const { RefCell::new(0) };
        static COLOURS: RefCell<Colours> = const { RefCell::new(LIGHT) };
    }

    /// Lives as long as the menu; frees the background brush with it.
    pub(super) struct Look(HBRUSH);
    impl Drop for Look {
        fn drop(&mut self) {
            // SAFETY: the brush was made in `dress` and the menu is gone.
            let _ = unsafe { DeleteObject(self.0.into()) };
        }
    }

    /// The app's own lettering, lent to Windows for as long as VoxPlume runs.
    fn lend_font() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            static FILE: &[u8] =
                include_bytes!("../../src/assets/fonts/InstrumentSans-wdth-wght.ttf");
            let mut count = 0u32;
            // SAFETY: the bytes live as long as the program.
            let _ = unsafe {
                AddFontMemResourceEx(FILE.as_ptr().cast(), FILE.len() as u32, None, &mut count)
            };
        });
    }

    /// # Safety
    /// `owner` and `list` belong to this thread.
    pub(super) unsafe fn dress(owner: HWND, list: HMENU, rows: Vec<Row>, dark: bool) -> Look {
        lend_font();
        let colours = if dark { DARK } else { LIGHT };
        COLOURS.with(|held| *held.borrow_mut() = colours);
        ROWS.with(|held| *held.borrow_mut() = rows);
        let before = SetWindowLongPtrW(owner, GWLP_WNDPROC, draw as *const () as isize);
        BEFORE.with(|held| *held.borrow_mut() = before);
        let back = CreateSolidBrush(colours.surface);
        let info = MENUINFO {
            cbSize: std::mem::size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_STYLE,
            dwStyle: MNS_NOCHECK,
            hbrBack: back,
            ..Default::default()
        };
        let _ = SetMenuInfo(list, &info);
        Look(back)
    }

    unsafe fn font(dpi: i32, size: i32, weight: i32) -> HFONT {
        CreateFontW(
            -size * dpi / 96,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            FF_DONTCARE.0 as u32,
            w!("Instrument Sans"),
        )
    }

    unsafe fn write(
        canvas: HDC,
        face: HFONT,
        colour: COLORREF,
        text: &mut [u16],
        area: RECT,
        right: bool,
    ) {
        if text.is_empty() {
            return;
        }
        let old = SelectObject(canvas, face.into());
        SetTextColor(canvas, colour);
        let mut area = area;
        let side = if right { DT_RIGHT } else { DT_LEFT };
        DrawTextW(
            canvas,
            text,
            &mut area,
            side | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(canvas, old);
    }

    unsafe fn paint(item: &DRAWITEMSTRUCT, row: &mut Row, dpi: i32) {
        let px = |n: i32| n * dpi / 96;
        let colours = COLOURS.with(|held| *held.borrow());
        let canvas = item.hDC;
        let whole = item.rcItem;
        let back = CreateSolidBrush(colours.surface);
        FillRect(canvas, &whole, back);
        let _ = DeleteObject(back.into());
        SetBkMode(canvas, TRANSPARENT);

        if !row.live {
            // The heading: a small diamond and muted words.
            let diamond = if row.text == "Rewrite as".encode_utf16().collect::<Vec<_>>() {
                STYLE
            } else {
                MISTAKE
            };
            let (x, y, r) = (whole.left + px(14), (whole.top + whole.bottom) / 2, px(4));
            let brush = CreateSolidBrush(diamond);
            let old_brush = SelectObject(canvas, brush.into());
            let old_pen = SelectObject(canvas, GetStockObject(NULL_PEN));
            let points = [
                POINT { x, y: y - r },
                POINT { x: x + r, y },
                POINT { x, y: y + r },
                POINT { x: x - r, y },
            ];
            let _ = Polygon(canvas, &points);
            SelectObject(canvas, old_pen);
            SelectObject(canvas, old_brush);
            let _ = DeleteObject(brush.into());
            let face = font(dpi, 12, 600);
            let area = RECT {
                left: whole.left + px(26),
                ..whole
            };
            write(canvas, face, colours.muted, &mut row.text, area, false);
            let _ = DeleteObject(face.into());
            return;
        }

        let chosen = item.itemState.0 & ODS_SELECTED.0 != 0;
        if chosen {
            let brush = CreateSolidBrush(colours.text);
            let pen = CreatePen(PS_SOLID, 1, colours.text);
            let old_brush = SelectObject(canvas, brush.into());
            let old_pen = SelectObject(canvas, pen.into());
            let _ = RoundRect(
                canvas,
                whole.left + px(6),
                whole.top + px(1),
                whole.right - px(6),
                whole.bottom - px(1),
                px(12),
                px(12),
            );
            SelectObject(canvas, old_pen);
            SelectObject(canvas, old_brush);
            let _ = DeleteObject(pen.into());
            let _ = DeleteObject(brush.into());
        }
        let area = RECT {
            left: whole.left + px(16),
            right: whole.right - px(16),
            ..whole
        };
        let (ink, soft) = if chosen {
            (colours.surface, colours.surface)
        } else {
            (colours.text, colours.muted)
        };
        let face = font(dpi, 14, if chosen { 600 } else { 500 });
        write(canvas, face, ink, &mut row.text, area, false);
        write(canvas, face, soft, &mut row.key, area, true);
        let _ = DeleteObject(face.into());
    }

    /// Rounds the menu's own window and gives it the card's edge.
    unsafe fn frame(canvas: HDC) {
        let menu = WindowFromDC(canvas);
        if menu.is_invalid() {
            return;
        }
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            menu,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            std::ptr::from_ref(&round).cast(),
            std::mem::size_of_val(&round) as u32,
        );
        let edge = COLOURS.with(|held| held.borrow().border);
        let _ = DwmSetWindowAttribute(
            menu,
            DWMWA_BORDER_COLOR,
            std::ptr::from_ref(&edge).cast(),
            std::mem::size_of_val(&edge) as u32,
        );
    }

    unsafe extern "system" fn draw(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if message == WM_MEASUREITEM {
            // SAFETY: Windows passes a MEASUREITEMSTRUCT with this message.
            let item = &mut *(l.0 as *mut MEASUREITEMSTRUCT);
            let dpi = GetDpiForWindow(window).max(96) as i32;
            let face = font(dpi, 14, 600);
            let canvas = GetDC(Some(window));
            let old = SelectObject(canvas, face.into());
            let mut size = SIZE::default();
            let mut heading = false;
            ROWS.with(|rows| {
                if let Some(row) = rows.borrow().get(item.itemData) {
                    let _ = GetTextExtentPoint32W(canvas, &row.text, &mut size);
                    heading = !row.live;
                }
            });
            SelectObject(canvas, old);
            ReleaseDC(Some(window), canvas);
            let _ = DeleteObject(face.into());
            item.itemWidth = (size.cx + 64 * dpi / 96).max(220 * dpi / 96) as u32;
            item.itemHeight = (if heading { 28 } else { 34 } * dpi / 96) as u32;
            return LRESULT(1);
        }
        if message == WM_DRAWITEM {
            // SAFETY: Windows passes a DRAWITEMSTRUCT with this message.
            let item = &*(l.0 as *const DRAWITEMSTRUCT);
            let dpi = GetDpiForWindow(window).max(96) as i32;
            frame(item.hDC);
            ROWS.with(|rows| {
                if let Some(row) = rows.borrow_mut().get_mut(item.itemData) {
                    paint(item, row, dpi);
                }
            });
            return LRESULT(1);
        }
        let before = BEFORE.with(|held| *held.borrow());
        if before == 0 {
            return DefWindowProcW(window, message, w, l);
        }
        // SAFETY: the value Windows returned when the procedure was swapped.
        let before: WNDPROC = std::mem::transmute(before);
        CallWindowProcW(before, window, message, w, l)
    }
}

#[cfg(target_os = "windows")]
pub(crate) mod windows_impl {
    use super::menu_look;
    use super::{accepts_text, instruction, letters, numbers_survive, pick_model, typeable, Model};
    use crate::actions::{post_process_transcription, PostProcessOutcome, POST_PROCESS_TIMEOUT};
    use crate::clipboard::with_enigo;
    use crate::notices::{self, Notice, NoticeCode, NoticeSource};
    use crate::settings::{
        get_settings, AppSettings, AutoSubmitKey, ClipboardHandling, PasteMethod,
    };
    use arboard::SetExtWindows;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};
    use tauri::AppHandle;
    use tauri_plugin_clipboard_manager::ClipboardExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetUBound, SafeArrayUnaccessData,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationTextPattern,
        IUIAutomationValuePattern, UIA_DocumentControlTypeId, UIA_EditControlTypeId,
        UIA_GroupControlTypeId, UIA_IsReadOnlyAttributeId, UIA_TextPatternId, UIA_ValuePatternId,
    };
    use windows::Win32::UI::Accessibility::{IUIAutomationTextRange, TextUnit_Word};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CallNextHookEx, CreatePopupMenu, CreateWindowExW, DestroyMenu, DestroyWindow,
        EndMenu, GetClassNameW, GetCursorPos, GetForegroundWindow, SetWindowsHookExW,
        TrackPopupMenu, UnhookWindowsHookEx, WindowFromPoint, KBDLLHOOKSTRUCT, MF_GRAYED,
        MF_OWNERDRAW, MSLLHOOKSTRUCT, TPM_NONOTIFY, TPM_RETURNCMD, WH_KEYBOARD_LL, WH_MOUSE_LL,
        WM_KEYDOWN, WM_LBUTTONDOWN, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    pub(crate) static BUSY: AtomicBool = AtomicBool::new(false);

    /// Whether the app is shown dark: its own setting, else Windows'.
    fn is_dark(app: &AppHandle) -> bool {
        use tauri::Manager;
        match get_settings(app).theme {
            crate::settings::Theme::Dark => true,
            crate::settings::Theme::Light => false,
            crate::settings::Theme::System => app
                .get_webview_window("fix_card")
                .and_then(|w| w.theme().ok())
                .is_some_and(|theme| theme == tauri::Theme::Dark),
        }
    }

    pub(crate) fn foreground() -> isize {
        // SAFETY: takes no pointers.
        unsafe { GetForegroundWindow().0 as isize }
    }

    fn modifier_down() -> bool {
        // Shift, Ctrl, Alt and the Windows keys.
        [0x10, 0x11, 0x12, 0x5B, 0x5C]
            .iter()
            // SAFETY: reads the key state; no pointers involved.
            .any(|&key| unsafe { GetAsyncKeyState(key) as u16 & 0x8000 != 0 })
    }

    /// Puts text on the clipboard without it entering clipboard history or
    /// being synced to the cloud.
    fn write_private(text: &str) -> Result<(), String> {
        arboard::Clipboard::new()
            .and_then(|mut clipboard| {
                clipboard
                    .set()
                    .exclude_from_monitoring()
                    .exclude_from_history()
                    .exclude_from_cloud()
                    .text(text)
            })
            .map_err(|e| e.to_string())
    }

    /// The selection as Windows accessibility reports it, so the clipboard is
    /// never touched. `None` when the app does not offer it.
    pub(crate) fn read_selection() -> Option<String> {
        // SAFETY: COM initialised for this thread; the objects stay on it.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
            let element = automation.GetFocusedElement().ok()?;
            if element.CurrentIsPassword().ok()?.as_bool() {
                return Some(String::new());
            }
            let pattern: IUIAutomationTextPattern =
                element.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
            let ranges = pattern.GetSelection().ok()?;
            if ranges.Length().ok()? != 1 {
                return None;
            }
            let text = ranges.GetElement(0).ok()?.GetText(-1).ok()?.to_string();
            Some(text)
        }
    }

    /// The selected text: asked for directly, else by copying it and putting
    /// the clipboard back.
    fn copy_selection(app: &AppHandle) -> Option<String> {
        // Held keys would turn Ctrl+C into another shortcut.
        let deadline = Instant::now() + Duration::from_secs(2);
        while modifier_down() {
            if Instant::now() > deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // In a terminal Ctrl+C stops the running program.
        if crate::live_typing::in_terminal() {
            return None;
        }
        match read_selection() {
            Some(text) if !text.trim().is_empty() => return Some(text),
            // Empty: nothing selected, or a password box. Do not copy.
            Some(_) => return None,
            None => {}
        }
        let clipboard = app.clipboard();
        let text = clipboard.read_text().ok();
        let image = clipboard.read_image().ok().map(|i| i.to_owned());
        write_private("").ok()?;
        with_enigo(app, |enigo| {
            use enigo::{Direction, Key, Keyboard};
            let fail = |e: enigo::InputError| e.to_string();
            enigo.key(Key::Control, Direction::Press).map_err(fail)?;
            // Virtual key C, so any keyboard layout copies.
            let sent = enigo.key(Key::Other(0x43), Direction::Click);
            enigo.key(Key::Control, Direction::Release).map_err(fail)?;
            sent.map_err(fail)
        })
        .ok()?;
        let deadline = Instant::now() + Duration::from_millis(600);
        let mut selected = String::new();
        while selected.is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(30));
            selected = clipboard.read_text().unwrap_or_default();
        }
        let restored = match (text, image) {
            (Some(text), _) => write_private(&text),
            (None, Some(image)) => clipboard.write_image(&image).map_err(|e| e.to_string()),
            (None, None) => clipboard.clear().map_err(|e| e.to_string()),
        };
        if let Err(e) = restored {
            log::warn!("Could not restore the clipboard: {e}");
        }
        (!selected.trim().is_empty()).then_some(selected)
    }

    /// Selects the line the cursor is in. Only for a box known to be editable.
    fn select_line(app: &AppHandle) -> Option<()> {
        with_enigo(app, |enigo| {
            use enigo::{Direction, Key, Keyboard};
            let fail = |e: enigo::InputError| e.to_string();
            enigo.key(Key::Home, Direction::Click).map_err(fail)?;
            enigo.key(Key::Shift, Direction::Press).map_err(fail)?;
            let sent = enigo.key(Key::End, Direction::Click);
            enigo.key(Key::Shift, Direction::Release).map_err(fail)?;
            sent.map_err(fail)
        })
        .ok()?;
        std::thread::sleep(Duration::from_millis(120));
        Some(())
    }

    pub(crate) fn automation() -> Option<IUIAutomation> {
        // SAFETY: COM initialised for this thread; repeating it is harmless.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()
        }
    }

    /// What Windows says about writing in `element`; `None` if it cannot.
    /// All the text of the focused box; never a password.
    pub(crate) fn text_of(element: &IUIAutomationElement) -> Option<String> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            if element.CurrentIsPassword().ok()?.as_bool() {
                return None;
            }
            if let Ok(pattern) =
                element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            {
                let range = pattern.DocumentRange().ok()?;
                return Some(range.GetText(4000).ok()?.to_string());
            }
            let value: IUIAutomationValuePattern =
                element.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
            let text = value.CurrentValue().ok()?.to_string();
            Some(text.chars().take(4000).collect())
        }
    }

    pub(crate) fn focused_text() -> Option<String> {
        let automation = automation()?;
        // SAFETY: a call on the automation object just made.
        text_of(&unsafe { automation.GetFocusedElement().ok()? })
    }

    /// Names changed in the focused box during `wait`.
    pub(crate) fn corrections_after(wait: std::time::Duration) -> Vec<crate::word_memory::Word> {
        let found = (|| {
            let automation = automation()?;
            let element = editable_focus(&automation)?;
            let before = text_of(&element)?;
            std::thread::sleep(wait);
            let after = text_of(&element)?;
            Some(crate::word_finder::from_correction(&before, &after))
        })();
        let mut words = found.unwrap_or_default();
        // Only a word put in place of another, not something newly written.
        words.retain(|w| !w.heard_as.is_empty());
        words
    }

    pub(crate) fn read_only(element: &IUIAutomationElement) -> Option<bool> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            if let Ok(value) =
                element.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            {
                return value.CurrentIsReadOnly().ok().map(|b| b.as_bool());
            }
            // Editors such as Word only say so about the selected text.
            let text: IUIAutomationTextPattern =
                element.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
            let range = text.GetSelection().ok()?.GetElement(0).ok()?;
            let answer = range.GetAttributeValue(UIA_IsReadOnlyAttributeId).ok()?;
            bool::try_from(&answer).ok()
        }
    }

    /// The focused control, only when it is surely an editable text box.
    pub(crate) fn editable_focus(automation: &IUIAutomation) -> Option<IUIAutomationElement> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            let element = automation.GetFocusedElement().ok()?;
            let kind = element.CurrentControlType().ok()?;
            // Web pages show a bare rich text box as a group; only its being
            // writable tells it apart, which `accepts_text` demands.
            let is_field = kind == UIA_EditControlTypeId
                || kind == UIA_DocumentControlTypeId
                || kind == UIA_GroupControlTypeId;
            let password = element.CurrentIsPassword().ok()?.as_bool();
            let read_only = read_only(&element);
            // A terminal inside an editor names itself so; its lines can run.
            let name = element.CurrentName().ok()?.to_string();
            let terminal = name.starts_with("Terminal");
            // Says why a box is refused, without any of its text.
            log::trace!(
                "Rewrite focus: type {} password {password} read-only {read_only:?}",
                kind.0
            );
            (accepts_text(is_field, password, read_only) && !terminal).then_some(element)
        }
    }

    /// The focus is still on the very box the text was taken from.
    pub(crate) fn still_on(automation: &IUIAutomation, taken_from: &IUIAutomationElement) -> bool {
        editable_focus(automation).is_some_and(|now| {
            // SAFETY: both elements belong to this thread's automation.
            unsafe { automation.CompareElements(&now, taken_from) }.is_ok_and(|same| same.as_bool())
        })
    }

    /// Adds line breaks at the cursor without pressing Enter.
    pub(crate) fn paste_line_breaks(app: &AppHandle, count: usize) -> Result<(), String> {
        paste_private(app, &"\r\n".repeat(count))
    }

    /// Pastes `text` out of clipboard history, and puts the clipboard back only
    /// once the app has read it, so a slow app never gets the old contents.
    pub(crate) fn paste_private(app: &AppHandle, text: &str) -> Result<(), String> {
        let (pasted, handle) = (text.to_string(), app.clone());
        with_enigo(app, move |enigo| {
            crate::paste_tx::try_reliable_paste(
                &pasted,
                &handle,
                &PasteMethod::CtrlV,
                enigo,
                false,
                AutoSubmitKey::Enter,
                ClipboardHandling::DontModify,
            )
        })?;
        crate::paste_tx::wait_until_read(Duration::from_secs(10))
    }

    /// Pasted, never typed key by key: some editors (Windows 11 Notepad among
    /// them) scramble fast typing, and a typed line break would send a message.
    fn replace_selection(app: &AppHandle, text: &str) -> Result<(), String> {
        paste_private(app, text)
    }

    fn failed(app: &AppHandle, detail: &str) {
        log::warn!("Rewrite did not replace the text: {detail}");
        notices::raise(
            app,
            Notice::new(NoticeCode::PostProcessFailed, NoticeSource::Dictation)
                .with_detail(detail.to_string()),
        );
    }

    /// Frees the shortcut again however the job ends.
    pub(crate) struct Busy;
    impl Drop for Busy {
        fn drop(&mut self) {
            BUSY.store(false, Ordering::SeqCst);
        }
    }

    pub async fn rewrite_selection(app: AppHandle) {
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        // One thread throughout: the text box found first is compared last.
        let done = tauri::async_runtime::spawn_blocking(move || {
            let _busy = Busy;
            run(&app)
        })
        .await;
        if let Err(e) = done {
            log::error!("Rewrite stopped: {e}");
        }
    }

    /// Lists the tones under the text box. False when closed without a choice.
    fn pick_tone(settings: &mut AppSettings, box_: &IUIAutomationElement, dark: bool) -> bool {
        let chosen = settings.post_process_selected_prompt_id.clone();
        let usual = chosen.as_deref().unwrap_or("voxplume_fix_only");
        let mut tones: Vec<_> = settings
            .post_process_prompts
            .iter()
            // The dictation clean-up is not a tone.
            .filter(|p| p.id != "default_improve_transcriptions")
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        tones.sort_by_key(|(id, _)| id != usual);
        if tones.len() < 2 {
            return true;
        }
        // SAFETY: a call on the element just found.
        let at = match unsafe { box_.CurrentBoundingRectangle() } {
            Ok(area) => POINT {
                x: area.left,
                y: area.top,
            },
            Err(_) => POINT { x: 60, y: 60 },
        };
        let names: Vec<String> = tones.iter().map(|(_, name)| name.clone()).collect();
        let Some(picked) = menu(at, &names, "Rewrite as", true, dark) else {
            return false;
        };
        settings.post_process_selected_prompt_id = Some(tones[picked].0.clone());
        true
    }

    /// Which model may read the selected text.
    fn model_for(app: &AppHandle, settings: &AppSettings) -> Option<Model> {
        let chosen = settings
            .active_post_process_provider()
            .is_some_and(|provider| {
                settings
                    .post_process_models
                    .get(&provider.id)
                    .is_some_and(|model| !model.trim().is_empty())
            });
        pick_model(
            settings.post_process_enabled,
            chosen,
            crate::checking::smart_pack(app),
        )
    }

    /// The chosen skill, or "Fix only" when none was chosen.
    async fn with_own_model(
        folder: &std::path::Path,
        settings: &AppSettings,
        selected: &str,
    ) -> PostProcessOutcome {
        let chosen = settings.post_process_selected_prompt_id.as_deref();
        let skill = settings
            .post_process_prompts
            .iter()
            .find(|prompt| Some(prompt.id.as_str()) == chosen)
            .or_else(|| {
                settings
                    .post_process_prompts
                    .iter()
                    .find(|prompt| prompt.id == "voxplume_fix_only")
            });
        let Some(skill) = skill else {
            return PostProcessOutcome::Failed;
        };
        match crate::checking_model::rewrite(folder, &instruction(&skill.prompt), selected).await {
            Ok(new) => PostProcessOutcome::Done(super::keep_digits(selected, new)),
            Err(e) => {
                log::warn!("Rewrite with the model on this PC failed: {e}");
                PostProcessOutcome::Failed
            }
        }
    }

    /// The word the cursor is in, as a range that can be selected again, and
    /// where it is on screen.
    fn word_at_cursor(element: &IUIAutomationElement) -> Option<(IUIAutomationTextRange, String)> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            let pattern: IUIAutomationTextPattern =
                element.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
            let selection = pattern.GetSelection().ok()?.GetElement(0).ok()?;
            let range = selection.Clone().ok()?;
            if selection.GetText(-1).ok()?.is_empty() {
                range.ExpandToEnclosingUnit(TextUnit_Word).ok()?;
            }
            let text = range.GetText(200).ok()?.to_string();
            Some((range, text))
        }
    }

    /// Just under the word; the mouse when the app does not say where it is.
    fn below(range: &IUIAutomationTextRange) -> POINT {
        // SAFETY: the array belongs to us; it is read within its bounds and freed.
        unsafe {
            if let Ok(array) = range.GetBoundingRectangles() {
                let mut data = std::ptr::null_mut::<f64>();
                let count = SafeArrayGetUBound(array, 1).map_or(0, |last| last + 1);
                let mut at = None;
                if count >= 4 && SafeArrayAccessData(array, &mut data as *mut _ as *mut _).is_ok() {
                    let rect = std::slice::from_raw_parts(data, 4);
                    at = Some(POINT {
                        x: rect[0] as i32,
                        y: (rect[1] + rect[3]) as i32 + 4,
                    });
                    let _ = SafeArrayUnaccessData(array);
                }
                let _ = SafeArrayDestroy(array);
                if let Some(at) = at {
                    return at;
                }
            }
            let mut mouse = POINT::default();
            let _ = GetCursorPos(&mut mouse);
            mouse
        }
    }

    /// How many words the open menu offers, and the one picked by key.
    static OFFERED: AtomicUsize = AtomicUsize::new(0);
    static PICKED: AtomicUsize = AtomicUsize::new(0);

    /// The menu does not take the keyboard from the app, so its keys are read
    /// here: a number or Enter picks, Esc closes, typing closes and goes on.
    unsafe extern "system" fn menu_keys(code: i32, event: WPARAM, data: LPARAM) -> LRESULT {
        let down = event.0 == WM_KEYDOWN as usize || event.0 == WM_SYSKEYDOWN as usize;
        if code >= 0 && down {
            // SAFETY: for this hook Windows passes a valid KBDLLHOOKSTRUCT.
            let key = unsafe { (*(data.0 as *const KBDLLHOOKSTRUCT)).vkCode };
            let offered = OFFERED.load(Ordering::SeqCst);
            let pick = match key {
                0x31..=0x39 => Some((key - 0x30) as usize),
                0x61..=0x69 => Some((key - 0x60) as usize),
                0x0D => Some(1),
                _ => None,
            }
            .filter(|&pick| pick <= offered);
            // Shift, Ctrl, Alt and the Windows keys do nothing by themselves.
            let modifier = matches!(key, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5);
            if !modifier {
                PICKED.store(pick.unwrap_or(0), Ordering::SeqCst);
                // SAFETY: the menu belongs to this thread.
                let _ = unsafe { EndMenu() };
                if pick.is_some() || key == 0x1B {
                    return LRESULT(1);
                }
            }
        }
        // SAFETY: passes the event on unchanged.
        unsafe { CallNextHookEx(None, code, event, data) }
    }

    /// A click anywhere but on the menu closes it.
    unsafe extern "system" fn menu_clicks(code: i32, event: WPARAM, data: LPARAM) -> LRESULT {
        let pressed = event.0 == WM_LBUTTONDOWN as usize || event.0 == WM_RBUTTONDOWN as usize;
        if code >= 0 && pressed {
            let mut class = [0u16; 8];
            // SAFETY: for this hook Windows passes a valid MSLLHOOKSTRUCT.
            let length = unsafe {
                let at = (*(data.0 as *const MSLLHOOKSTRUCT)).pt;
                GetClassNameW(WindowFromPoint(at), &mut class)
            };
            // "#32768" is the class of every Windows menu.
            if String::from_utf16_lossy(&class[..length.max(0) as usize]) != "#32768" {
                // SAFETY: the menu belongs to this thread.
                let _ = unsafe { EndMenu() };
            }
        }
        // SAFETY: passes the event on unchanged.
        unsafe { CallNextHookEx(None, code, event, data) }
    }

    /// Shows a Windows menu and waits for a choice: a number key, the arrows
    /// with Enter, a click, or Esc. Returns the chosen place in `words`.
    pub(crate) fn menu(
        at: POINT,
        words: &[String],
        note: &str,
        keys_pick: bool,
        dark: bool,
    ) -> Option<usize> {
        // SAFETY: the window and menu are made, used and destroyed here, on one
        // thread; every string outlives the call that reads it.
        unsafe {
            let owner = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("VoxPlume suggestions"),
                WS_POPUP | WS_VISIBLE,
                at.x,
                at.y,
                0,
                0,
                None,
                None,
                None,
                None,
            )
            .ok()?;
            let list = CreatePopupMenu().ok()?;
            let mut rows: Vec<menu_look::Row> = Vec::new();
            if !note.is_empty() {
                rows.push(menu_look::Row::new(note, None, false));
            }
            for (i, word) in words.iter().enumerate() {
                let key = keys_pick.then_some(i + 1);
                rows.push(menu_look::Row::new(word, key, true));
            }
            // Rows keep their places until the menu is gone.
            let first = usize::from(!note.is_empty());
            let _look = menu_look::dress(owner, list, rows, dark);
            if first == 1 {
                let _ = AppendMenuW(list, MF_OWNERDRAW | MF_GRAYED, 0, PCWSTR(0 as _));
            }
            for i in 0..words.len() {
                let data = PCWSTR((first + i) as *const u16);
                let _ = AppendMenuW(list, MF_OWNERDRAW, i + 1, data);
            }
            let pickable = if keys_pick { words.len() } else { 0 };
            OFFERED.store(pickable, Ordering::SeqCst);
            PICKED.store(0, Ordering::SeqCst);
            let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(menu_keys), None, 0).ok();
            let clicks = SetWindowsHookExW(WH_MOUSE_LL, Some(menu_clicks), None, 0).ok();
            let chosen = TrackPopupMenu(
                list,
                TPM_RETURNCMD | TPM_NONOTIFY,
                at.x,
                at.y,
                None,
                owner,
                None,
            )
            .0;
            log::debug!("Suggestion list closed, clicked {chosen}");
            for hook in [keys, clicks].into_iter().flatten() {
                let _ = UnhookWindowsHookEx(hook);
            }
            let _ = DestroyMenu(list);
            let _ = DestroyWindow(owner);
            let picked = if chosen > 0 {
                chosen as usize
            } else {
                PICKED.load(Ordering::SeqCst)
            };
            picked.checked_sub(1).filter(|&i| i < words.len())
        }
    }

    pub async fn suggest_word(app: AppHandle) {
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        let done = tauri::async_runtime::spawn_blocking(move || {
            let _busy = Busy;
            suggest(&app)
        })
        .await;
        if let Err(e) = done {
            log::error!("Word suggestions stopped: {e}");
        }
    }

    fn suggest(app: &AppHandle) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while modifier_down() {
            if Instant::now() > deadline {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // A terminal runs what is pasted into it.
        if crate::live_typing::in_terminal() {
            failed(app, "Word suggestions are off in a terminal");
            return;
        }
        let window = foreground();
        let found = automation().and_then(|automation| {
            let element = editable_focus(&automation)?;
            let (range, text) = word_at_cursor(&element)?;
            Some((automation, element, range, text))
        });
        let Some((automation, element, range, text)) = found else {
            failed(app, "Put your cursor on a word in a text box first");
            return;
        };
        let Some((lead, word, tail)) = letters(&text) else {
            failed(app, "Put your cursor on a word first");
            return;
        };
        let (words, note) = match crate::checking::word_help(app, word) {
            None => (
                Vec::new(),
                format!("\u{201c}{word}\u{201d} is spelled right"),
            ),
            Some(words) => {
                let note = if words.is_empty() {
                    "No suggestions"
                } else {
                    ""
                };
                (words, note.to_string())
            }
        };
        let mut choices = words.clone();
        // Only a word marked as wrong has a note other than "spelled right".
        let wrong = !note.ends_with("is spelled right") && crate::word_memory::can_add(word);
        if wrong {
            choices.push(crate::word_memory::ADD_CHOICE.into());
        }
        let Some(chosen) = menu(below(&range), &choices, &note, true, is_dark(&app)) else {
            return;
        };
        if chosen >= words.len() {
            crate::word_memory::remember(app, word);
            return;
        }
        // SAFETY: re-selects the word through the element it came from.
        let selected = unsafe { range.Select().is_ok() };
        std::thread::sleep(Duration::from_millis(80));
        // Only replace the very word that was looked at, in the same box.
        if !selected
            || crate::live_typing::in_terminal()
            || foreground() != window
            || !still_on(&automation, &element)
            || read_selection().as_deref() != Some(text.as_str())
        {
            failed(app, "The word moved, so nothing was replaced");
        } else if paste_private(app, &format!("{lead}{}{tail}", words[chosen])).is_err() {
            failed(app, "The new word could not be pasted");
        }
    }

    /// The chosen tone applied to a sentence typed on the Rewrite page.
    pub(super) async fn try_on(app: AppHandle, text: String) -> Result<String, String> {
        let settings = get_settings(&app);
        let Some(model) = model_for(&app, &settings) else {
            return Err("Download a writing model first".into());
        };
        let outcome = tokio::time::timeout(POST_PROCESS_TIMEOUT, async {
            match &model {
                Model::OnThisPc(folder) => with_own_model(folder, &settings, &text).await,
                Model::SetUp => post_process_transcription(&settings, &text).await,
            }
        })
        .await
        .unwrap_or(PostProcessOutcome::Failed);
        match outcome {
            PostProcessOutcome::Done(new) if !new.trim().is_empty() => Ok(new),
            _ => Err("No text model answered".into()),
        }
    }

    /// The writing model's answer to an instruction about a piece of text.
    pub(super) async fn ask(
        app: &AppHandle,
        instruction: &str,
        text: &str,
    ) -> Result<String, String> {
        let mut settings = get_settings(app);
        let Some(model) = model_for(app, &settings) else {
            return Err("Download a writing model on the Rewrite page first".into());
        };
        let answer = tokio::time::timeout(POST_PROCESS_TIMEOUT * 3, async {
            match &model {
                Model::OnThisPc(folder) => {
                    crate::checking_model::rewrite(folder, instruction, text)
                        .await
                        .ok()
                }
                Model::SetUp => {
                    settings
                        .post_process_prompts
                        .push(crate::settings::LLMPrompt {
                            id: "voxplume_ask".into(),
                            name: "Ask".into(),
                            prompt: format!("{instruction}\n\n${{output}}"),
                        });
                    settings.post_process_selected_prompt_id = Some("voxplume_ask".into());
                    match post_process_transcription(&settings, text).await {
                        PostProcessOutcome::Done(answer) => Some(answer),
                        _ => None,
                    }
                }
            }
        })
        .await
        .ok()
        .flatten();
        answer
            .filter(|a| !a.trim().is_empty())
            .ok_or_else(|| "No text model answered".into())
    }

    fn run(app: &AppHandle) {
        let mut settings = get_settings(app);
        #[cfg(target_os = "windows")]
        {
            let front = crate::live_check::front_app_name(foreground());
            if let Some(tone) = settings.app_tones.iter().find(|t| t.app == front) {
                settings.post_process_selected_prompt_id = Some(tone.prompt_id.clone());
            }
        }
        // Decided before any text is selected or copied.
        let Some(model) = model_for(app, &settings) else {
            failed(app, "Download a writing model on the Correct page first");
            return;
        };
        let window = foreground();
        let automation = automation();
        let taken_from = automation.as_ref().and_then(editable_focus);
        let has_app_tone = {
            let front = crate::live_check::front_app_name(window);
            settings.app_tones.iter().any(|t| t.app == front)
        };
        // Nothing selected: take the line the cursor is in.
        let selected = copy_selection(app).or_else(|| {
            if crate::live_typing::in_terminal() {
                return None;
            }
            taken_from.as_ref()?;
            select_line(app)?;
            copy_selection(app)
        });
        let Some(selected) = selected else {
            failed(app, "Put your cursor in a line of text first");
            return;
        };
        let (Some(automation), Some(taken_from)) = (automation, taken_from) else {
            failed(app, "That text is not in a box that can be edited");
            return;
        };
        // With no tone set for this app, ask which one. The usual one is first.
        if !has_app_tone && !pick_tone(&mut settings, &taken_from, is_dark(&app)) {
            return;
        }
        // Shown until the model has answered.
        // SAFETY: a call on the element just found.
        let area = unsafe { taken_from.CurrentBoundingRectangle() };
        let sign = area
            .ok()
            .map(|area| crate::sign::show("Rewriting\u{2026}", area));
        // Read before the wait, to tell later whether the selection moved.
        let seen = read_selection();
        let outcome = tauri::async_runtime::block_on(async {
            tokio::time::timeout(POST_PROCESS_TIMEOUT, async {
                match &model {
                    Model::OnThisPc(folder) => with_own_model(folder, &settings, &selected).await,
                    Model::SetUp => post_process_transcription(&settings, &selected).await,
                }
            })
            .await
        })
        .unwrap_or(PostProcessOutcome::Failed);
        drop(sign);
        match outcome {
            PostProcessOutcome::Done(new) if new.trim().is_empty() => {
                failed(app, "The model returned nothing")
            }
            PostProcessOutcome::Done(new) if !numbers_survive(&selected, &new) => failed(
                app,
                "The rewrite lost a number, so your text was left as it is",
            ),
            PostProcessOutcome::Done(new) if new.trim() == selected.trim() => {
                failed(app, "Nothing to change in that text")
            }
            PostProcessOutcome::Done(new) => {
                let new = typeable(&new, selected.contains('\t'));
                if foreground() != window
                    || !still_on(&automation, &taken_from)
                    || read_selection() != seen
                {
                    failed(app, "You moved elsewhere, so nothing was replaced");
                } else if replace_selection(app, &new).is_err() {
                    failed(app, "The new text could not be pasted");
                }
            }
            _ => failed(app, "No text model answered"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        accepts_text, instruction, keep_digits, letters, numbers_survive, pick_model, typeable,
        Model,
    };

    #[test]
    fn a_figure_spelled_out_is_put_back() {
        assert_eq!(
            keep_digits("need 2 days", "I need two days.".into()),
            "I need 2 days."
        );
        assert_eq!(keep_digits("need days", "two days".into()), "two days");
        assert_eq!(keep_digits("10 of them", "often ten".into()), "often 10");
    }

    #[test]
    fn a_skill_is_asked_apart_from_the_text() {
        assert_eq!(
            instruction(
                "Be kind.

<text>
${output}
</text>"
            ),
            "Be kind."
        );
        assert_eq!(instruction("Make it kind"), "Make it kind");
        assert_eq!(
            instruction("Shorten ${output}"),
            "Shorten the user's message"
        );
    }

    #[test]
    fn a_word_keeps_its_space_and_punctuation() {
        assert_eq!(letters("buyed "), Some(("", "buyed", " ")));
        assert_eq!(letters("(isn't),"), Some(("(", "isn't", "),")));
        assert_eq!(letters("été"), Some(("", "été", "")));
        assert_eq!(letters("42 "), None);
        assert_eq!(letters("two words"), None);
    }

    #[test]
    fn with_post_processing_off_the_text_stays_on_this_pc() {
        let pack = Some(std::path::PathBuf::from("pack"));
        let here = Some(Model::OnThisPc("pack".into()));
        assert_eq!(pick_model(false, true, pack.clone()), here);
        assert_eq!(pick_model(false, false, pack.clone()), here);
        assert_eq!(pick_model(false, true, None), None);
        assert_eq!(pick_model(true, true, pack.clone()), Some(Model::SetUp));
        assert_eq!(pick_model(true, false, pack), here);
    }

    #[test]
    fn a_rewrite_may_not_lose_or_change_a_number() {
        assert!(numbers_survive("Pay 40 by 3.5.", "Please pay 40 by 3.5."));
        assert!(numbers_survive("1,200 euros", "1200 euros"));
        assert!(numbers_survive("at 10?", "at 10:00?"));
        assert!(!numbers_survive("at 10?", "at 10:30?"));
        assert!(numbers_survive("no figures", "still none"));
        assert!(!numbers_survive("Pay 40 euros", "Pay the amount"));
        assert!(!numbers_survive("Room 12", "Room 21"));
        assert!(!numbers_survive("3.5 kg", "35 kg"));
        assert!(!numbers_survive("-5 degrees", "5 degrees"));
        assert!(!numbers_survive("2 and 2", "2 of them"));
        assert!(!numbers_survive("Pay 40", "Pay 40 by 5"));
        assert!(numbers_survive("3,5 kg", "3.5 kg"));
        assert!(numbers_survive("Buy milk and 2 eggs", "1. Milk\n2. 2 eggs"));
    }

    #[test]
    fn nothing_is_typed_outside_an_editable_box() {
        assert!(accepts_text(true, false, Some(false)));
        assert!(
            !accepts_text(false, false, Some(false)),
            "a list or a button"
        );
        assert!(!accepts_text(true, false, Some(true)), "a web page");
        assert!(!accepts_text(true, true, Some(false)), "a password box");
        assert!(!accepts_text(true, false, None), "Windows cannot say");
    }

    #[test]
    fn a_reply_carries_no_hidden_control_key() {
        assert_eq!(typeable("a\tb\u{1b}c é", false), "a b c é");
        assert_eq!(typeable("a\tb", true), "a\tb");
        assert_eq!(typeable("a\r\nb\rc", false), "a\nb c");
    }
}

#[cfg(all(test, target_os = "windows"))]
mod menu_picture {
    use windows::core::w;
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, GetDC, GetDIBits, SelectObject, BITMAPINFO,
        BITMAPINFOHEADER, DIB_RGB_COLORS,
    };
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        keybd_event, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowRect};

    /// Run by hand: opens the real list, saves it to logs/menu.raw, presses Esc.
    #[test]
    #[ignore]
    fn the_real_list_is_drawn() {
        let watcher = std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(900));
            // SAFETY: draws the open menu into a bitmap this test owns.
            unsafe {
                let window = FindWindowW(w!("#32768"), None).unwrap();
                let mut area = RECT::default();
                GetWindowRect(window, &mut area).unwrap();
                let (width, height) = (area.right - area.left, area.bottom - area.top);
                let screen = GetDC(None);
                let memory = CreateCompatibleDC(Some(screen));
                let bitmap = CreateCompatibleBitmap(screen, width, height);
                SelectObject(memory, bitmap.into());
                assert!(PrintWindow(window, memory, PRINT_WINDOW_FLAGS(2)).as_bool());
                let mut info = BITMAPINFO::default();
                info.bmiHeader = BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                };
                let mut pixels = vec![0u8; (width * height * 4) as usize];
                GetDIBits(
                    memory,
                    bitmap,
                    0,
                    height as u32,
                    Some(pixels.as_mut_ptr().cast()),
                    &mut info,
                    DIB_RGB_COLORS,
                );
                let mut file = format!("{width} {height}\n").into_bytes();
                file.extend(pixels);
                std::fs::write("../../logs/menu.raw", file).unwrap();
                keybd_event(0x1B, 0, KEYBD_EVENT_FLAGS(0), 0);
                keybd_event(0x1B, 0, KEYEVENTF_KEYUP, 0);
            }
        });
        let words: Vec<String> = ["meeting", "meting", "Add to dictionary"]
            .map(String::from)
            .to_vec();
        let chosen =
            super::windows_impl::menu(POINT { x: 60, y: 60 }, &words, "Spelling", true, true);
        watcher.join().unwrap();
        assert_eq!(chosen, None);
    }
}
