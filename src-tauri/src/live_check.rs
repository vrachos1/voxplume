//! Underlines mistakes in the text box being written in, and offers the fix
//! when an underlined word is clicked. The text is read through Windows
//! accessibility and checked on this PC; it is never logged.

use crate::checking::Issue;

/// Where the `found` of `issue` is in `text`, as "the how-manyth time it
/// appears". Some checkers count in characters and some in UTF-16 units, so
/// the appearance closest to either count is the one meant.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn occurrence(text: &str, issue: &Issue) -> Option<usize> {
    if issue.found.is_empty() {
        return None;
    }
    let start = issue.start as usize;
    text.match_indices(issue.found.as_str())
        .enumerate()
        .map(|(n, (at, _))| {
            let before = &text[..at];
            let chars = before.chars().count().abs_diff(start);
            let utf16 = before.encode_utf16().count().abs_diff(start);
            (chars.min(utf16), n)
        })
        .min()
        .filter(|&(off, _)| off == 0)
        .map(|(_, n)| n)
}

#[cfg(target_os = "windows")]
pub use windows_impl::start;

#[cfg(not(target_os = "windows"))]
pub fn start(_app: tauri::AppHandle) {}

#[cfg(target_os = "windows")]
pub(crate) use windows_impl::front_app_name;

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::occurrence;
    use crate::card::{self, CardChoice, CardData};
    use crate::checking::{Issue, Kind};
    use crate::rewrite::windows_impl::{
        automation, editable_focus, foreground, paste_private, read_selection, still_on, Busy, BUSY,
    };
    use crate::settings::{get_settings, write_settings};
    use std::collections::HashSet;
    use std::sync::atomic::Ordering;
    use std::sync::mpsc::{channel, Sender};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use tauri::AppHandle;
    use windows::core::{w, Interface, BOOL, BSTR, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::CreateSolidBrush;
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetUBound, SafeArrayUnaccessData,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Accessibility::{
        AccessibleObjectFromWindow, IAccessible, IUIAutomation, IUIAutomationElement,
        IUIAutomationTextPattern, IUIAutomationTextRange, TextPatternRangeEndpoint_End,
        TextPatternRangeEndpoint_Start, TextUnit_Paragraph, UIA_TextPatternId,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumChildWindows,
        GetClassNameW, GetCursorPos, GetMessageW, GetWindowThreadProcessId, PeekMessageW,
        RegisterClassW, SendMessageTimeoutW, SetLayeredWindowAttributes, SetWindowPos,
        SetWindowsHookExW, ShowWindow, HWND_TOPMOST, LWA_ALPHA, MSG, MSLLHOOKSTRUCT, PM_REMOVE,
        SMTO_ABORTIFHUNG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WH_MOUSE_LL, WM_GETOBJECT,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    };

    /// How often the text box is read, and how long typing must pause.
    const LOOK: Duration = Duration::from_millis(300);
    const PAUSE: Duration = Duration::from_millis(600);
    /// The most text read from the screen, and the most underlines drawn.
    const MOST_TEXT: i32 = 5000;
    const MOST_MARKS: usize = 40;
    /// The text model is slow and large: it waits for a longer pause and only
    /// reads short texts.
    const DEEP_PAUSE: Duration = Duration::from_secs(3);
    const DEEP_MOST: usize = 600;

    /// One mistake, with the place in the app where it stands.
    struct Mark {
        range: IUIAutomationTextRange,
        issue: Issue,
        rects: Vec<RECT>,
    }

    struct Target {
        window: isize,
        element: IUIAutomationElement,
        marks: Vec<Mark>,
    }

    unsafe extern "system" fn plain(w: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
        // SAFETY: passes the message on unchanged.
        unsafe { DefWindowProcW(w, m, a, b) }
    }

    /// Red for spelling, blue for grammar, purple for style, orange for the
    /// rest, as Windows writes colours (blue first).
    const COLOURS: [(Kind, u32, PCWSTR); 4] = [
        (Kind::Spelling, 0x0030_30E6, w!("VoxPlumeSpelling")),
        (Kind::Grammar, 0x00C9_632B, w!("VoxPlumeGrammar")),
        (Kind::Style, 0x00C7_5C8A, w!("VoxPlumeStyle")),
        (Kind::Other, 0x0000_77C7, w!("VoxPlumeOther")),
    ];

    /// The underlines: tiny windows that never take clicks or the keyboard.
    struct Lines {
        windows: [Vec<HWND>; 4],
        shown: Vec<(RECT, Kind)>,
    }

    impl Lines {
        fn new() -> Self {
            for (_, colour, name) in COLOURS {
                // SAFETY: registers one class; the strings are static.
                unsafe {
                    let class = WNDCLASSW {
                        lpfnWndProc: Some(plain),
                        hbrBackground: CreateSolidBrush(COLORREF(colour)),
                        lpszClassName: name,
                        ..Default::default()
                    };
                    RegisterClassW(&class);
                }
            }
            Self {
                windows: Default::default(),
                shown: Vec::new(),
            }
        }

        fn show(&mut self, under: Vec<(RECT, Kind)>) {
            if under == self.shown {
                return;
            }
            for (windows, (kind, _, name)) in self.windows.iter_mut().zip(COLOURS) {
                let mut words = under.iter().filter(|u| u.1 == kind).map(|u| u.0);
                let wanted = words.clone().count();
                // SAFETY: the windows are made and used on this thread only.
                unsafe {
                    while windows.len() < wanted {
                        let made = CreateWindowExW(
                            WS_EX_LAYERED
                                | WS_EX_TRANSPARENT
                                | WS_EX_TOOLWINDOW
                                | WS_EX_TOPMOST
                                | WS_EX_NOACTIVATE,
                            name,
                            w!("VoxPlume underline"),
                            WS_POPUP,
                            0,
                            0,
                            0,
                            0,
                            None,
                            None,
                            None,
                            None,
                        );
                        let Ok(window) = made else { break };
                        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
                        windows.push(window);
                    }
                    for window in windows.iter() {
                        match words.next() {
                            Some(word) => {
                                let _ = SetWindowPos(
                                    *window,
                                    Some(HWND_TOPMOST),
                                    word.left,
                                    word.bottom - 1,
                                    word.right - word.left,
                                    2,
                                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                                );
                            }
                            None => {
                                let _ = ShowWindow(*window, SW_HIDE);
                            }
                        }
                    }
                }
            }
            self.shown = under;
        }
    }

    /// Where a range is on screen; empty when it is scrolled out of view.
    fn rects(range: &IUIAutomationTextRange) -> Vec<RECT> {
        let mut found = Vec::new();
        // SAFETY: the array belongs to us; it is read within its bounds and freed.
        unsafe {
            let Ok(array) = range.GetBoundingRectangles() else {
                return found;
            };
            let mut data = std::ptr::null_mut::<f64>();
            let count = SafeArrayGetUBound(array, 1).map_or(0, |last| last + 1);
            if count >= 4 && SafeArrayAccessData(array, &mut data as *mut _ as *mut _).is_ok() {
                // Each rectangle is left, top, width, height.
                for r in std::slice::from_raw_parts(data, count as usize).chunks_exact(4) {
                    if r[2] > 0.0 && r[3] > 0.0 {
                        found.push(RECT {
                            left: r[0] as i32,
                            top: r[1] as i32,
                            right: (r[0] + r[2]) as i32,
                            bottom: (r[1] + r[3]) as i32,
                        });
                    }
                }
                let _ = SafeArrayUnaccessData(array);
            }
            let _ = SafeArrayDestroy(array);
        }
        found
    }

    /// The text in view and the range that holds it.
    fn visible(element: &IUIAutomationElement) -> Option<(IUIAutomationTextRange, String)> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            let pattern: IUIAutomationTextPattern =
                element.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
            let seen = pattern.GetVisibleRanges().ok();
            let count = seen.as_ref().and_then(|s| s.Length().ok()).unwrap_or(0);
            let range = match seen {
                Some(seen) if count > 0 => {
                    let all = seen.GetElement(0).ok()?.Clone().ok()?;
                    let last = seen.GetElement(count - 1).ok()?;
                    all.MoveEndpointByRange(
                        TextPatternRangeEndpoint_End,
                        &last,
                        TextPatternRangeEndpoint_End,
                    )
                    .ok()?;
                    all
                }
                _ => pattern.DocumentRange().ok()?,
            };
            let text = range.GetText(MOST_TEXT).ok()?.to_string();
            Some((range, text))
        }
    }

    /// The range of the `n`th time `word` appears inside `all`.
    fn find(all: &IUIAutomationTextRange, word: &str, n: usize) -> Option<IUIAutomationTextRange> {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            let rest = all.Clone().ok()?;
            let word = BSTR::from(word);
            for _ in 0..n {
                let hit = rest.FindText(&word, false, false).ok()?;
                rest.MoveEndpointByRange(
                    TextPatternRangeEndpoint_Start,
                    &hit,
                    TextPatternRangeEndpoint_End,
                )
                .ok()?;
            }
            rest.FindText(&word, false, false).ok()
        }
    }

    fn reads(range: &IUIAutomationTextRange, word: &str) -> bool {
        // SAFETY: a call on a COM object owned by this thread.
        unsafe { range.GetText(-1) }.is_ok_and(|now| now == word)
    }

    /// The box being written in, unless it is VoxPlume's own or a terminal.
    fn writing_in(automation: &IUIAutomation) -> Option<IUIAutomationElement> {
        if crate::live_typing::in_terminal() {
            return None;
        }
        // Nothing is underlined in VoxPlume's own windows. Their web pages run
        // in another process, so the window is asked, not only the box.
        let mut owner = 0;
        // SAFETY: fills a number we own.
        unsafe { GetWindowThreadProcessId(HWND(foreground() as *mut _), Some(&mut owner)) };
        if owner == std::process::id() {
            return None;
        }
        let element = editable_focus(automation)?;
        // SAFETY: a call on a COM object owned by this thread.
        let ours =
            unsafe { element.CurrentProcessId() }.is_ok_and(|id| id as u32 == std::process::id());
        (!ours).then_some(element)
    }

    /// Browsers built on Chromium (Edge, Chrome, Brave) keep a page hidden
    /// from accessibility until something asks the way older screen readers do.
    /// Apps with a web page inside (WhatsApp) keep it in a window of their own.
    fn wake(window: isize) {
        unsafe extern "system" fn inner(child: HWND, _: LPARAM) -> BOOL {
            ask(child);
            BOOL(1)
        }
        let window = HWND(window as *mut _);
        ask(window);
        // SAFETY: the callback takes no data and runs before the call returns.
        let _ = unsafe { EnumChildWindows(Some(window), Some(inner), LPARAM(0)) };
    }

    fn ask(window: HWND) {
        /// The id of a window's client area, as MSAA names it.
        const CLIENT: u32 = 0xFFFF_FFFC;
        let mut class = [0u16; 32];
        // SAFETY: the buffer is ours; the object returned is owned and freed
        // by `IAccessible`.
        unsafe {
            let n = GetClassNameW(window, &mut class).max(0) as usize;
            if !String::from_utf16_lossy(&class[..n]).starts_with("Chrome_WidgetWin") {
                return;
            }
            let mut object = std::ptr::null_mut();
            if AccessibleObjectFromWindow(window, CLIENT, &IAccessible::IID, &mut object).is_ok()
                && !object.is_null()
            {
                let _ = IAccessible::from_raw(object).accChildCount();
            }
            SendMessageTimeoutW(
                window,
                WM_GETOBJECT,
                WPARAM(0),
                // The custom id Chromium watches for to notice a screen reader.
                LPARAM(1),
                SMTO_ABORTIFHUNG,
                500,
                None,
            );
        }
    }

    /// What the focused control is, when it was not accepted.
    fn why_not(automation: &IUIAutomation) -> String {
        // SAFETY: calls on COM objects owned by this thread.
        unsafe {
            let Ok(element) = automation.GetFocusedElement() else {
                return "nothing has the focus".into();
            };
            format!(
                "type {} text {} read-only {:?} password {}",
                element.CurrentControlType().map_or(0, |kind| kind.0),
                element
                    .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                    .is_ok(),
                crate::rewrite::windows_impl::read_only(&element),
                element.CurrentIsPassword().is_ok_and(|p| p.as_bool()),
            )
        }
    }

    /// The program name of the window in front, for the log.
    /// The program a window belongs to, as "name.exe".
    pub(crate) fn front_app_name(window: isize) -> String {
        front_app(window)
    }

    fn front_app(window: isize) -> String {
        let mut id = 0;
        let mut name = [0u16; 260];
        let mut length = name.len() as u32;
        // SAFETY: the buffers are ours and their sizes are passed with them.
        unsafe {
            GetWindowThreadProcessId(HWND(window as *mut _), Some(&mut id));
            if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) {
                let _ = QueryFullProcessImageNameW(
                    process,
                    PROCESS_NAME_WIN32,
                    PWSTR(name.as_mut_ptr()),
                    &mut length,
                );
                let _ = CloseHandle(process);
            } else {
                length = 0;
            }
        }
        let path = String::from_utf16_lossy(&name[..length as usize]);
        path.rsplit('\\').next().unwrap_or_default().into()
    }

    /// Which checker reads the text: LanguageTool once downloaded, else the
    /// built-in one.
    fn check(app: &AppHandle, all: &IUIAutomationTextRange, text: &str) -> Vec<Mark> {
        let asked = crate::checking::check_typed(app, text);
        let issues = match tauri::async_runtime::block_on(asked) {
            Ok(issues) => issues,
            Err(e) => {
                log::warn!("Live check failed: {e}");
                return Vec::new();
            }
        };
        issues
            .into_iter()
            .take(MOST_MARKS)
            .filter_map(|issue| mark(all, text, issue))
            .collect()
    }

    fn mark(all: &IUIAutomationTextRange, text: &str, issue: Issue) -> Option<Mark> {
        let n = occurrence(text, &issue)?;
        let range = find(all, &issue.found, n)?;
        Some(Mark {
            range,
            issue,
            rects: Vec::new(),
        })
    }

    /// Adds the model's findings where nothing is underlined yet.
    fn add(marks: &mut Vec<Mark>, all: &IUIAutomationTextRange, text: &str, more: &[Issue]) {
        for issue in more {
            let apart = |m: &Mark| {
                issue.start + issue.length <= m.issue.start
                    || m.issue.start + m.issue.length <= issue.start
            };
            if marks.len() < MOST_MARKS && marks.iter().all(apart) {
                let mut issue = issue.clone();
                issue.message = "Suggested by the text model".into();
                marks.extend(mark(all, text, issue));
            }
        }
    }

    /// Asks the text model beside the watch, which must not wait for it.
    fn ask_model(app: &AppHandle, text: String, answer: Sender<(String, Vec<Issue>)>) {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let asked = crate::checking::check_text(app, "smart".into(), text.clone()).await;
            let issues = asked.unwrap_or_else(|e| {
                log::debug!("Live check: the text model gave nothing: {e}");
                Vec::new()
            });
            let _ = answer.send((text, issues));
        });
    }

    /// The last click made and not yet looked at. A tap on a touchpad is down
    /// and up again in a few milliseconds, so looking at the button now and
    /// then misses it; a mouse hook hears every one.
    static CLICKED: Mutex<Option<POINT>> = Mutex::new(None);
    static PRESSED: Mutex<Option<POINT>> = Mutex::new(None);

    unsafe extern "system" fn hear(code: i32, event: WPARAM, data: LPARAM) -> LRESULT {
        if code >= 0 {
            // SAFETY: for this hook Windows passes a valid MSLLHOOKSTRUCT.
            let at = unsafe { (*(data.0 as *const MSLLHOOKSTRUCT)).pt };
            if event.0 == WM_LBUTTONDOWN as usize {
                *PRESSED.lock().unwrap_or_else(|e| e.into_inner()) = Some(at);
            } else if event.0 == WM_LBUTTONUP as usize {
                // The end of a drag is not a click.
                let from = PRESSED.lock().unwrap_or_else(|e| e.into_inner()).take();
                if from.is_some_and(|f| (at.x - f.x).abs() < 6 && (at.y - f.y).abs() < 6) {
                    *CLICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(at);
                }
            }
        }
        // SAFETY: passes the event on unchanged.
        unsafe { CallNextHookEx(None, code, event, data) }
    }

    /// The hook has a thread to itself, so the mouse never waits for a check.
    fn listen_for_clicks() {
        std::thread::spawn(|| {
            // SAFETY: the hook is called on this thread while it waits below.
            unsafe {
                if let Err(e) = SetWindowsHookExW(WH_MOUSE_LL, Some(hear), None, 0) {
                    log::warn!("Live check cannot hear clicks: {e}");
                    return;
                }
                let mut message = MSG::default();
                while GetMessageW(&mut message, None, 0, 0).as_bool() {
                    DispatchMessageW(&message);
                }
            }
        });
    }

    fn mouse() -> POINT {
        let mut at = POINT::default();
        // SAFETY: fills a point we own.
        let _ = unsafe { GetCursorPos(&mut at) };
        at
    }

    fn holds(r: &RECT, at: POINT) -> bool {
        at.x >= r.left && at.x <= r.right && at.y >= r.top && at.y <= r.bottom + 3
    }

    /// Opens the card for one clicked mistake, under its word.
    fn open_card(app: &AppHandle, mark: &Mark) {
        let at = mark.rects.last().copied().unwrap_or_else(|| {
            let at = mouse();
            RECT {
                left: at.x,
                top: at.y,
                right: at.x,
                bottom: at.y,
            }
        });
        let issue = &mark.issue;
        card::open(
            app,
            CardData {
                kind: issue.kind,
                found: issue.found.clone(),
                message: issue.message.clone(),
                suggestions: issue.suggestions.iter().take(5).cloned().collect(),
                addable: issue.kind == Kind::Spelling && crate::word_memory::can_add(&issue.found),
                has_rule: !issue.rule.is_empty(),
            },
            (at.left, at.top, at.bottom + 4),
        );
    }

    /// Does what was pressed on the card. `true` when the mistake is dealt
    /// with and its line must go.
    fn chosen(
        app: &AppHandle,
        automation: &IUIAutomation,
        target: &Target,
        mark: &Mark,
        choice: CardChoice,
        ignored: &mut HashSet<(String, String)>,
    ) -> bool {
        let issue = &mark.issue;
        let mut settings = get_settings(app);
        match choice {
            CardChoice::Fix(n) => return fix(app, automation, target, mark, n as usize),
            CardChoice::Add => {
                crate::word_memory::remember(app, &issue.found);
            }
            CardChoice::Ignore => {}
            CardChoice::IgnoreRule => {
                settings.ignored_rules.push(issue.rule.clone());
                write_settings(app, settings);
            }
            CardChoice::QuietApp => {
                settings.quiet_apps.push(front_app(target.window));
                write_settings(app, settings);
                return true;
            }
            CardChoice::Rewrite => {
                // SAFETY: selects the paragraph around the word it came from.
                let selected = unsafe {
                    mark.range.Clone().is_ok_and(|whole| {
                        whole.ExpandToEnclosingUnit(TextUnit_Paragraph).is_ok()
                            && whole.Select().is_ok()
                    })
                };
                if selected {
                    tauri::async_runtime::spawn(crate::rewrite::rewrite_selection(app.clone()));
                }
                return false;
            }
            CardChoice::Settings => {
                crate::open_section(app, "checking");
                return false;
            }
            CardChoice::Close => return false,
        }
        ignored.insert((issue.found.clone(), issue.message.clone()));
        true
    }

    /// Puts suggestion `n` in place of the marked word.
    fn fix(
        app: &AppHandle,
        automation: &IUIAutomation,
        target: &Target,
        mark: &Mark,
        n: usize,
    ) -> bool {
        let Some(new) = mark.issue.suggestions.get(n) else {
            return false;
        };
        if BUSY.swap(true, Ordering::SeqCst) {
            return false;
        }
        let _busy = Busy;
        // SAFETY: selects the word through the element it came from.
        let selected = unsafe { mark.range.Select().is_ok() };
        std::thread::sleep(Duration::from_millis(80));
        // Only replace the very word that was marked, in the same box.
        if !selected
            || foreground() != target.window
            || !still_on(automation, &target.element)
            || read_selection().as_deref() != Some(mark.issue.found.as_str())
        {
            log::warn!("Live check: the word moved, so nothing was replaced");
            return false;
        }
        // Setup may not have readied typing yet, when dictation was left for later.
        let _ = crate::commands::initialize_enigo(app.clone());
        if let Err(e) = paste_private(app, new) {
            log::warn!("Live check could not paste the fix: {e}");
            return false;
        }
        log::info!("Live check: fix applied");
        true
    }

    /// Run by hand with a Notepad window showing logs/underline-test.txt:
    /// finds the words on screen without needing that window in front.
    #[cfg(test)]
    mod real {
        use super::*;
        use windows::Win32::UI::Accessibility::{
            TreeScope_Descendants, UIA_DocumentControlTypeId, UIA_IsTextPatternAvailablePropertyId,
        };
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowTextW};

        /// Run by hand with logs/edge-test.html open in Edge: says which of
        /// its boxes VoxPlume would accept and whether it finds the words.
        #[test]
        #[ignore]
        fn edge_boxes_can_be_read() {
            let automation = automation().unwrap();
            let mut window = HWND::default();
            // SAFETY: walks the top-level browser windows; buffers are ours.
            let top = unsafe {
                loop {
                    window = FindWindowExW(None, Some(window), w!("Chrome_WidgetWin_1"), None)
                        .expect("open logs/edge-test.html in Edge first");
                    let mut title = [0u16; 128];
                    let n = GetWindowTextW(window, &mut title).max(0) as usize;
                    if String::from_utf16_lossy(&title[..n]).contains("voxplume-edge-test") {
                        break;
                    }
                }
                automation.ElementFromHandle(window).unwrap()
            };
            // The browser builds its accessibility tree once someone asks.
            wake(window.0 as isize);
            for attempt in 0..3 {
                std::thread::sleep(Duration::from_secs(2));
                // SAFETY: calls on elements owned by this thread.
                unsafe {
                    let condition = automation
                        .CreatePropertyCondition(
                            UIA_IsTextPatternAvailablePropertyId,
                            &windows::Win32::System::Variant::VARIANT::from(true),
                        )
                        .unwrap();
                    let all = top.FindAll(TreeScope_Descendants, &condition).unwrap();
                    println!("try {attempt}: {} text elements", all.Length().unwrap());
                    for i in 0..all.Length().unwrap() {
                        let element = all.GetElement(i).unwrap();
                        let Some((range, text)) = visible(&element) else {
                            continue;
                        };
                        if !text.contains("am agree") {
                            println!(
                                "  other: type {} chars {}",
                                element.CurrentControlType().unwrap().0,
                                text.chars().count()
                            );
                            continue;
                        }
                        let found = find(&range, "am agree", 0);
                        println!(
                            "  type {} read-only {:?} chars {} at {:?}",
                            element.CurrentControlType().unwrap().0,
                            crate::rewrite::windows_impl::read_only(&element),
                            text.chars().count(),
                            found.map(|r| rects(&r)),
                        );
                    }
                }
            }
        }

        #[test]
        #[ignore]
        fn notepad_tells_where_each_word_is() {
            let automation = automation().unwrap();
            let mut window = HWND::default();
            // SAFETY: walks the top-level Notepad windows; buffers are ours.
            let element = unsafe {
                loop {
                    window = FindWindowExW(None, Some(window), w!("Notepad"), None)
                        .expect("open the test note in Notepad first");
                    let mut title = [0u16; 128];
                    let n = GetWindowTextW(window, &mut title).max(0) as usize;
                    if String::from_utf16_lossy(&title[..n]).contains("underline-test") {
                        break;
                    }
                }
                let top = automation.ElementFromHandle(window).unwrap();
                let condition = automation
                    .CreatePropertyCondition(
                        UIA_IsTextPatternAvailablePropertyId,
                        &windows::Win32::System::Variant::VARIANT::from(true),
                    )
                    .unwrap();
                top.FindFirst(TreeScope_Descendants, &condition).unwrap()
            };
            let (all, text) = visible(&element).unwrap();
            // SAFETY: a call on the element just found.
            let kind = unsafe { element.CurrentControlType() }.unwrap();
            println!("document: {}", kind == UIA_DocumentControlTypeId);
            println!("read {} characters", text.chars().count());
            for word in ["am agree", "its", "go"] {
                let range = find(&all, word, 0).expect(word);
                assert!(reads(&range, word), "{word}");
                println!("{word}: {:?}", rects(&range));
            }
        }
    }

    pub fn start(app: AppHandle) {
        std::thread::spawn(move || watch(app));
    }

    fn watch(app: AppHandle) {
        let Some(automation) = automation() else {
            log::warn!("Live check: Windows accessibility is not available");
            return;
        };
        let mut lines = Lines::new();
        let mut target: Option<Target> = None;
        let mut ignored: HashSet<(String, String)> = HashSet::new();
        let (mut seen, mut checked) = (String::new(), String::new());
        let mut changed = Instant::now();
        let mut looked = Instant::now();
        listen_for_clicks();
        let mut on = false;
        let mut woken = 0;
        let (answer, answers) = channel();
        let mut asking = false;
        // The mistake whose card is open.
        let mut open: Option<usize> = None;
        // The text the model last read, and what it found there.
        let mut deep: (String, Vec<Issue>) = Default::default();
        // Each program is noted once: can its text be read or not.
        let mut noted: HashSet<(String, bool)> = HashSet::new();
        loop {
            std::thread::sleep(Duration::from_millis(if on { 25 } else { 500 }));
            // SAFETY: empties this thread's own message queue.
            unsafe {
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            // A click on an underlined word.
            let click = CLICKED.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(i) = open {
                // SAFETY: reads the state of the Escape key.
                let escape = unsafe { GetAsyncKeyState(0x1B) as u16 & 0x8000 != 0 };
                let away = click.is_some_and(|at| !card::holds(&app, at.x, at.y));
                let gone = target
                    .as_ref()
                    .is_none_or(|t| i >= t.marks.len() || foreground() != t.window);
                let choice = card::take_choice();
                if choice.is_some() || escape || away || gone {
                    open = None;
                    card::close(&app);
                }
                if let (Some(choice), Some(t)) = (choice, target.as_ref()) {
                    if let Some(mark) = t.marks.get(i) {
                        if chosen(&app, &automation, t, mark, choice, &mut ignored) {
                            lines.show(Vec::new());
                            if let Some(t) = target.as_mut() {
                                t.marks.remove(i);
                            }
                            // The text changed: read and check it afresh.
                            checked.clear();
                        }
                    }
                }
            }
            if let (Some(at), Some(t), None) = (click, target.as_ref(), open) {
                let hit = t
                    .marks
                    .iter()
                    .position(|m| m.rects.iter().any(|r| holds(r, at)));
                if let Some(i) = hit.filter(|_| foreground() == t.window) {
                    open_card(&app, &t.marks[i]);
                    open = Some(i);
                }
            }
            if looked.elapsed() < LOOK {
                continue;
            }
            looked = Instant::now();
            let settings = get_settings(&app);
            on = settings.live_check;
            if on && foreground() != woken {
                woken = foreground();
                wake(woken);
            }
            let quiet = on && settings.quiet_apps.contains(&front_app(foreground()));
            let element = if on && !quiet {
                writing_in(&automation)
            } else {
                None
            };
            let found = element.and_then(|e| visible(&e).map(|(range, text)| (e, range, text)));
            if on && !quiet {
                let note = (front_app(foreground()), found.is_some());
                if !noted.contains(&note) {
                    log::info!("Live check: {} can be read: {}", note.0, note.1);
                    if !note.1 {
                        log::info!("Live check: {}: {}", note.0, why_not(&automation));
                    }
                    noted.insert(note);
                }
            }
            let Some((element, all, text)) = found else {
                target = None;
                seen.clear();
                checked.clear();
                lines.show(Vec::new());
                continue;
            };
            let window = foreground();
            let same = target.as_ref().is_some_and(|t| {
                // SAFETY: both elements belong to this thread's automation.
                t.window == window
                    && unsafe { automation.CompareElements(&t.element, &element) }
                        .is_ok_and(|s| s.as_bool())
            });
            if !same {
                target = Some(Target {
                    window,
                    element,
                    marks: Vec::new(),
                });
                checked.clear();
            }
            let t = target.as_mut().expect("set above");
            if text != seen {
                if open.take().is_some() {
                    card::close(&app);
                }
                seen.clone_from(&text);
                changed = Instant::now();
            }
            if text != checked && changed.elapsed() >= PAUSE {
                t.marks = if text.trim().is_empty() {
                    Vec::new()
                } else {
                    check(&app, &all, &text)
                };
                let off = get_settings(&app).ignored_rules;
                t.marks.retain(|m| {
                    !ignored.contains(&(m.issue.found.clone(), m.issue.message.clone()))
                        && !off.contains(&m.issue.rule)
                });
                if text == deep.0 {
                    add(&mut t.marks, &all, &text, &deep.1);
                    t.marks.retain(|m| {
                        !ignored.contains(&(m.issue.found.clone(), m.issue.message.clone()))
                    });
                }
                log::debug!("Live check: {} to underline", t.marks.len());
                checked.clone_from(&text);
            }
            if let Ok(found) = answers.try_recv() {
                asking = false;
                deep = found;
                if deep.0 == checked && checked == text {
                    let before = t.marks.len();
                    add(&mut t.marks, &all, &text, &deep.1);
                    t.marks.retain(|m| {
                        !ignored.contains(&(m.issue.found.clone(), m.issue.message.clone()))
                    });
                    log::debug!(
                        "Live check: the text model added {}",
                        t.marks.len() - before
                    );
                }
            }
            let settled = text == checked && changed.elapsed() >= DEEP_PAUSE;
            if settled
                && !asking
                && text != deep.0
                && !text.trim().is_empty()
                && text.chars().count() <= DEEP_MOST
                && get_settings(&app).live_check_deep
                && crate::checking::smart_pack(&app).is_some()
            {
                asking = true;
                ask_model(&app, text.clone(), answer.clone());
            }
            // Follow scrolling and typing; a word that changed loses its line.
            t.marks.retain(|m| reads(&m.range, &m.issue.found));
            for mark in &mut t.marks {
                mark.rects = rects(&mark.range);
            }
            lines.show(
                t.marks
                    .iter()
                    .flat_map(|m| m.rects.iter().map(|r| (*r, m.issue.kind)))
                    .collect(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::occurrence;
    use crate::checking::Issue;

    fn at(start: u32, found: &str) -> Issue {
        Issue {
            kind: Default::default(),
            rule: String::new(),
            start,
            length: found.len() as u32,
            found: found.into(),
            message: String::new(),
            suggestions: Vec::new(),
        }
    }

    #[test]
    fn the_right_appearance_of_a_word_is_marked() {
        let text = "its here and its there";
        assert_eq!(occurrence(text, &at(0, "its")), Some(0));
        assert_eq!(occurrence(text, &at(13, "its")), Some(1));
        assert_eq!(occurrence(text, &at(4, "its")), None);
        // After an emoji the two ways of counting differ by one.
        assert_eq!(occurrence("😀 teh teh", &at(3, "teh")), Some(0));
        assert_eq!(occurrence("😀 teh teh", &at(2, "teh")), Some(0));
        assert_eq!(occurrence("😀 teh teh", &at(7, "teh")), Some(1));
    }
}
