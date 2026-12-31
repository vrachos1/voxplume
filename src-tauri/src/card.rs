//! The card shown under a clicked mistake: a small window of its own that
//! never takes the keyboard from the app being written in.

use crate::checking::Kind;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

const LABEL: &str = "fix_card";
/// Logical width of the window, shadow included.
const WIDTH: f64 = 256.0;

#[derive(Debug, Clone, Serialize, Type)]
pub struct CardData {
    pub kind: Kind,
    pub found: String,
    pub message: String,
    pub suggestions: Vec<String>,
    /// The word can be added to My words.
    pub addable: bool,
    /// The same kind of mistake can be turned off everywhere.
    pub has_rule: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CardChoice {
    Fix(u32),
    Add,
    Ignore,
    IgnoreRule,
    QuietApp,
    Rewrite,
    Settings,
    Close,
}

struct Open {
    data: CardData,
    /// The marked word on screen: left, top, bottom, in physical pixels.
    anchor: (i32, i32, i32),
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);
static CHOICE: Mutex<Option<CardChoice>> = Mutex::new(None);

fn locked<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Makes the window, hidden, so the first click shows it at once.
pub fn create(app: &AppHandle) {
    let mut builder =
        WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("src/card/index.html".into()))
            .title("VoxPlume suggestion")
            .inner_size(WIDTH, 200.0)
            .resizable(false)
            .shadow(false)
            .maximizable(false)
            .minimizable(false)
            .closable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .transparent(true)
            .focusable(false)
            .focused(false)
            .accept_first_mouse(true)
            .visible(false);
    if let Some(data_dir) = crate::portable::data_dir() {
        builder = builder.data_directory(data_dir.join("webview"));
    }
    if let Err(e) = builder.build() {
        log::warn!("The suggestion card could not be made: {e}");
    }
}

/// Asks the window to draw `data`; it shows itself once it knows its height.
pub fn open(app: &AppHandle, data: CardData, anchor: (i32, i32, i32)) {
    *locked(&CHOICE) = None;
    *locked(&OPEN) = Some(Open { data, anchor });
    if let Err(e) = app.emit_to(LABEL, "card-open", ()) {
        log::warn!("The suggestion card could not be opened: {e}");
    }
}

pub fn close(app: &AppHandle) {
    *locked(&OPEN) = None;
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.hide();
    }
}

/// What was pressed on the card since the last look.
pub fn take_choice() -> Option<CardChoice> {
    locked(&CHOICE).take()
}

/// Whether a point of the screen is on the card.
pub fn holds(app: &AppHandle, x: i32, y: i32) -> bool {
    let Some(window) = app.get_webview_window(LABEL) else {
        return false;
    };
    if !window.is_visible().unwrap_or(false) {
        return false;
    }
    let (Ok(at), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return false;
    };
    x >= at.x && x <= at.x + size.width as i32 && y >= at.y && y <= at.y + size.height as i32
}

#[tauri::command]
#[specta::specta]
pub fn card_data() -> Option<CardData> {
    locked(&OPEN).as_ref().map(|open| open.data.clone())
}

/// The card is `height` logical pixels tall: place it under the word, or above
/// when there is no room below, and show it.
#[tauri::command]
#[specta::specta]
pub fn card_size(app: AppHandle, height: f64) -> Result<(), String> {
    let Some((left, top, bottom)) = locked(&OPEN).as_ref().map(|open| open.anchor) else {
        return Ok(());
    };
    let window = app
        .get_webview_window(LABEL)
        .ok_or("The suggestion card is missing")?;
    let monitor = app
        .monitor_from_point(f64::from(left), f64::from(bottom))
        .ok()
        .flatten();
    let scale = monitor.as_ref().map_or(1.0, |m| m.scale_factor());
    let (width, height) = ((WIDTH * scale) as i32, (height.ceil() * scale) as i32);
    let mut at = (left - (10.0 * scale) as i32, bottom);
    if let Some(monitor) = &monitor {
        let area = monitor.work_area();
        let (min_x, min_y) = (area.position.x, area.position.y);
        let (max_x, max_y) = (
            min_x + area.size.width as i32,
            min_y + area.size.height as i32,
        );
        at.0 = at.0.min(max_x - width).max(min_x);
        if at.1 + height > max_y {
            at.1 = (top - height).max(min_y);
        }
    }
    let size = PhysicalSize::new(width as u32, height as u32);
    window
        .set_position(PhysicalPosition::new(at.0, at.1))
        .and_then(|()| window.set_size(size))
        .and_then(|()| window.show())
        .map_err(|e| e.to_string())?;
    // Above other windows that also ask to stay on top.
    #[cfg(target_os = "windows")]
    crate::overlay::force_overlay_topmost(&window);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn card_choice(choice: CardChoice) {
    *locked(&CHOICE) = Some(choice);
}
