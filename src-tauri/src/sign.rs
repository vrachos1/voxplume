//! A small "working" label at the corner of the text box being read or
//! rewritten. It never takes the focus or a click.

use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePolygonRgn, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint,
    FillRect, GetDC, GetTextExtentPoint32W, InvalidateRect, ReleaseDC, SelectObject, SetBkMode,
    SetTextColor, SetWindowRgn, UpdateWindow, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_SEMIBOLD, HFONT,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT, WINDING,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect,
    GetWindowLongPtrW, GetWindowTextW, PeekMessageW, RegisterClassW, SetLayeredWindowAttributes,
    SetWindowLongPtrW, SetWindowPos, GWLP_USERDATA, HWND_TOPMOST, LWA_ALPHA, MSG, PM_REMOVE,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

/// Work shorter than this shows no sign, so it does not flash.
const DELAY: Duration = Duration::from_millis(500);
/// Sizes before screen scaling. The width follows the text.
const HEIGHT: i32 = 34;
const GAP: i32 = 8;
/// Room left of the text, for the three dots, and right of it.
const LEFT: i32 = 46;
const RIGHT: i32 = 16;
/// The corner cut off the box, as on VoxPlume's own cards.
const CUT: i32 = 10;
/// How long each dot stays lit.
const BEAT: Duration = Duration::from_millis(280);

/// The sign stays until this is dropped.
pub(crate) struct Sign {
    _stop: Sender<()>,
}

/// Shows `text` inside the bottom right corner of `area` (screen pixels).
pub(crate) fn show(text: &'static str, area: RECT) -> Sign {
    let (stop, stopped) = channel::<()>();
    std::thread::spawn(move || {
        if stopped.recv_timeout(DELAY) != Err(RecvTimeoutError::Timeout) {
            return;
        }
        let Some(window) = create(text, area) else {
            return;
        };
        let mut beat = std::time::Instant::now();
        let mut lit = 0;
        while stopped.recv_timeout(Duration::from_millis(50)) == Err(RecvTimeoutError::Timeout) {
            if beat.elapsed() >= BEAT {
                beat = std::time::Instant::now();
                lit = (lit + 1) % 3;
                // SAFETY: the window was made on this thread.
                unsafe {
                    let _ = SetWindowLongPtrW(window, GWLP_USERDATA, lit);
                    let _ = InvalidateRect(Some(window), None, false);
                }
            }
            // SAFETY: empties this thread's own message queue.
            unsafe {
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
        }
        // SAFETY: the window was made on this thread.
        unsafe {
            let _ = DestroyWindow(window);
        }
    });
    Sign { _stop: stop }
}

/// Where the sign goes: inside the area's bottom right, never left of or above
/// the area's own corner.
fn place(area: RECT, width: i32, height: i32, gap: i32) -> (i32, i32) {
    (
        (area.right - width - gap).max(area.left),
        (area.bottom - height - gap).max(area.top),
    )
}

fn create(text: &str, area: RECT) -> Option<HWND> {
    // SAFETY: the class and strings outlive the calls; the window is returned
    // to the thread that made it.
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(paint),
            lpszClassName: w!("VoxPlumeSign"),
            ..Default::default()
        };
        // Fails harmlessly once the class exists.
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            w!("VoxPlumeSign"),
            &HSTRING::from(text),
            WS_POPUP,
            area.left,
            area.top,
            0,
            0,
            None,
            None,
            None,
            None,
        )
        .ok()?;
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 245, LWA_ALPHA);
        let dpi = GetDpiForWindow(window).max(96) as i32;
        let scaled = |v: i32| v * dpi / 96;
        let (screen, font) = (GetDC(Some(window)), font(dpi));
        let old = SelectObject(screen, font.into());
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(screen, &mut wide, &mut size);
        SelectObject(screen, old);
        let _ = DeleteObject(font.into());
        ReleaseDC(Some(window), screen);
        let (width, height) = (size.cx + scaled(LEFT + RIGHT), scaled(HEIGHT));
        let (x, y) = place(area, width, height, scaled(GAP));
        // The window takes over the region and frees it.
        let cut = scaled(CUT);
        let shape = CreatePolygonRgn(
            &[
                POINT { x: 0, y: 0 },
                POINT {
                    x: width - cut,
                    y: 0,
                },
                POINT { x: width, y: cut },
                POINT {
                    x: width,
                    y: height,
                },
                POINT { x: 0, y: height },
            ],
            WINDING,
        );
        SetWindowRgn(window, Some(shape), false);
        let _ = SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = UpdateWindow(window);
        Some(window)
    }
}

fn font(dpi: i32) -> HFONT {
    // SAFETY: the name is a constant string.
    unsafe {
        CreateFontW(
            -13 * dpi / 96,
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            FF_DONTCARE.0 as u32,
            w!("Segoe UI"),
        )
    }
}

/// An ink box with three dots taking turns, then the words in white.
unsafe extern "system" fn paint(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message != WM_PAINT {
        return DefWindowProcW(window, message, w, l);
    }
    let mut painting = PAINTSTRUCT::default();
    let canvas = BeginPaint(window, &mut painting);
    let mut area = RECT::default();
    let _ = GetClientRect(window, &mut area);
    let dpi = GetDpiForWindow(window).max(96) as i32;
    let scaled = |v: i32| v * dpi / 96;
    // Colors are 0x00BBGGRR.
    let fill = |area: &RECT, color: u32| {
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(canvas, area, brush);
        let _ = DeleteObject(brush.into());
    };
    fill(&area, 0x000C_0B0B);
    let lit = GetWindowLongPtrW(window, GWLP_USERDATA) as i32;
    for dot in 0..3 {
        let left = scaled(14 + dot * 9);
        let top = (area.bottom - scaled(5)) / 2;
        let square = RECT {
            left,
            top,
            right: left + scaled(5),
            bottom: top + scaled(5),
        };
        fill(&square, if dot == lit { 0x00FF_FFFF } else { 0x0066_6260 });
    }
    let font = font(dpi);
    let old = SelectObject(canvas, font.into());
    SetBkMode(canvas, TRANSPARENT);
    SetTextColor(canvas, COLORREF(0x00FF_FFFF));
    let mut text = [0u16; 64];
    let length = GetWindowTextW(window, &mut text).max(0) as usize;
    area.left = scaled(LEFT);
    DrawTextW(
        canvas,
        &mut text[..length],
        &mut area,
        DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(canvas, old);
    let _ = DeleteObject(font.into());
    let _ = EndPaint(window, &painting);
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_sits_inside_the_corner_of_the_box() {
        let area = RECT {
            left: 100,
            top: 100,
            right: 900,
            bottom: 500,
        };
        assert_eq!(place(area, 176, 30, 8), (716, 462));
        // A box smaller than the sign keeps the sign at its corner.
        let small = RECT {
            left: 100,
            top: 100,
            right: 180,
            bottom: 120,
        };
        assert_eq!(place(small, 176, 30, 8), (100, 100));
    }

    /// Run by hand: saves a picture of the sign to logs/sign.raw.
    #[test]
    #[ignore]
    fn the_real_sign_is_drawn() {
        use windows::Win32::Graphics::Gdi::{
            CreateCompatibleBitmap, CreateCompatibleDC, GetDIBits, BITMAPINFO, BITMAPINFOHEADER,
            DIB_RGB_COLORS,
        };
        use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
        let area = RECT {
            left: 0,
            top: 0,
            right: 600,
            bottom: 200,
        };
        let window = create("Rewriting\u{2026}", area).unwrap();
        // Let Windows compose the window before picturing it.
        for _ in 0..20 {
            // SAFETY: empties this thread's own message queue.
            unsafe {
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: draws this test's own window into a bitmap it owns.
        unsafe {
            let mut client = RECT::default();
            GetClientRect(window, &mut client).unwrap();
            let (width, height) = (client.right, client.bottom);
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
            std::fs::write("../../logs/sign.raw", file).unwrap();
            DestroyWindow(window).unwrap();
        }
    }
}
