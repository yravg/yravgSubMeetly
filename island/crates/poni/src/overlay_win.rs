//! The subtitle overlay on Windows: a layered, topmost, non-activating popup window with the live
//! captions in it. What it shows and where it sits is `poni_core::overlay`; this file is the window.
//!
//! The text is rasterised with GDI (anti-aliased, white on black) into coverage masks, and
//! `poni_core::overlay::compose_bgra` lays them over the rounded, translucent background as the
//! premultiplied pixels `UpdateLayeredWindow` wants, so the background opacity and the text are separate
//! (the background can be 0% while the text stays solid). Click-through is `WS_EX_TRANSPARENT`; without
//! it the strip is dragged by its body (`HTCAPTION`) and where it was left is read back by [`dragged_to`].
//! Its buttons (languages, Aa, ✕) open the overlay's menus or hide it, and a right-click anywhere
//! opens all of them (`crate::app::overlay_menu`).
//!
//! Everything runs on the UI thread.

use crate::window::MonitorInfo;
use poni_core::geom::Rect;
use poni_core::overlay::{self, Mask, OverlaySettings, Sentence, LINE_GAP, PAD_X, PAD_Y, SENTENCE_GAP};
use std::borrow::Cow;
use std::sync::Mutex;
use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Globalization::{ubrk_close, ubrk_next, ubrk_open, UErrorCode, UBRK_LINE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW, GetDC, GetTextExtentPoint32W, ReleaseDC, SelectObject, SetBkMode, SetTextColor, ANTIALIASED_QUALITY,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_LEFT, DT_RIGHT, DRAW_TEXT_FORMAT, DT_NOPREFIX, DT_SINGLELINE, DT_WORDBREAK,FF_DONTCARE, FW_BOLD, FW_MEDIUM, FW_SEMIBOLD,
    HBITMAP, HDC, HGDIOBJ, OUT_DEFAULT_PRECIS, TRANSPARENT, DEFAULT_PITCH, AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("yravgSubMeetly.Overlay");

/// What the strip is asked to show.
#[derive(Clone, Debug, PartialEq)]
pub struct Content {
    pub sentences: Vec<Sentence>,
    pub settings: OverlaySettings,
    pub paused: bool,
    /// The strip's own button, naming the languages; it opens the overlay's menu. The buttons
    /// (this, Aa and ✕) are hidden with click-through on, where nothing can be clicked.
    pub chip: String,
}

/// What a press on the strip was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// The languages chip: languages, lines, pause, copy, hide.
    Lang,
    /// Aa: how the strip looks and where it sits.
    Look,
    /// ✕: hide the strip (Alt+Shift+O or the menus bring it back).
    Hide,
    /// A right-click anywhere: every menu at once.
    Strip,
}

const BUTTONS: [Button; 3] = [Button::Lang, Button::Look, Button::Hide];

struct Overlay {
    hwnd: HWND,
    shown: Option<(Content, RECT)>,
    /// Where the strip was placed last (physical pixels), to tell a drag from our own move.
    placed: RECT,
    click_through: bool,
}

thread_local! {
    static OVERLAY: std::cell::RefCell<Option<Overlay>> = const { std::cell::RefCell::new(None) };
    /// Where the buttons are in the strip (client pixels, in `BUTTONS` order); empty while there are none.
    static CHIP: std::cell::Cell<[RECT; 3]> = const { std::cell::Cell::new([RECT { left: 0, top: 0, right: 0, bottom: 0 }; 3]) };
}

/// Where a drag ended: set by the window procedure, taken by the app's tick.
static DRAGGED: Mutex<Option<RECT>> = Mutex::new(None);

/// The button under client point (`x`, `y`), if any.
fn button_at(x: i32, y: i32) -> Option<Button> {
    let rs = CHIP.get();
    BUTTONS.into_iter().zip(rs).find(|(_, c)| x >= c.left && x < c.right && y >= c.top && y < c.bottom).map(|(b, _)| b)
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        // The body is the title bar: the system drags it, and snaps it to nothing. The chip is not.
        WM_NCHITTEST => {
            let mut r = RECT::default();
            let _ = GetWindowRect(hwnd, &mut r);
            let (x, y) = ((lp.0 & 0xffff) as i16 as i32 - r.left, ((lp.0 >> 16) & 0xffff) as i16 as i32 - r.top);
            LRESULT(if button_at(x, y).is_some() { HTCLIENT } else { HTCAPTION } as isize)
        }
        // Only the buttons are client area, so a left click there is a button's.
        WM_LBUTTONUP => {
            let (x, y) = ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32);
            crate::app::overlay_menu(button_at(x, y).unwrap_or(Button::Strip));
            LRESULT(0)
        }
        WM_RBUTTONUP | WM_NCRBUTTONUP => {
            crate::app::overlay_menu(Button::Strip);
            LRESULT(0)
        }
        // Swallowed, so the system's caption handling does not take the release.
        WM_NCRBUTTONDOWN => LRESULT(0),
        WM_EXITSIZEMOVE => {
            let mut r = RECT::default();
            if GetWindowRect(hwnd, &mut r).is_ok() {
                if let Ok(mut d) = DRAGGED.lock() {
                    *d = Some(r);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_DPICHANGED => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn create() -> Option<Overlay> {
    unsafe {
        let hinst = GetModuleHandleW(None).ok()?;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Registered again after the first time: the call fails harmlessly.
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, CLASS, w!("Kasi overlay"), WS_POPUP, 0, 0, 1, 1, None, None, hinst, None).ok()?;
        Some(Overlay { hwnd, shown: None, placed: RECT::default(), click_through: false })
    }
}

struct Font(windows::Win32::Graphics::Gdi::HFONT);
impl Font {
    fn new(px: i32, bold: bool) -> Font {
        Font::face(px, if bold { FW_SEMIBOLD.0 } else { FW_MEDIUM.0 } as i32, "Segoe UI")
    }
    fn face(px: i32, weight: i32, family: &str) -> Font {
        let name: Vec<u16> = family.encode_utf16().chain(std::iter::once(0)).collect();
        Font(unsafe {
            CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32, CLIP_DEFAULT_PRECIS.0 as u32, ANTIALIASED_QUALITY.0 as u32, (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32, PCWSTR(name.as_ptr()))
        })
    }
}

/// A caption line's font: the person's face and size, bold all through when they asked.
fn line_font(px: i32, translation: bool, s: &OverlaySettings) -> Font {
    let weight = if s.bold { FW_BOLD.0 } else if translation { FW_SEMIBOLD.0 } else { FW_MEDIUM.0 } as i32;
    Font::face(px, weight, s.face.family())
}

fn align_flag(a: overlay::Align) -> DRAW_TEXT_FORMAT {
    match a {
        overlay::Align::Left => DT_LEFT,
        overlay::Align::Center => DT_CENTER,
        overlay::Align::Right => DT_RIGHT,
    }
}
impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(self.0 .0));
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// A 32-bit top-down DIB section of `w`×`h` and its pixel pointer.
unsafe fn dib(hdc: HDC, w: i32, h: i32) -> Option<(HBITMAP, *mut u8)> {
    let bmi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let bmp = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
    (!bits.is_null()).then_some((bmp, bits as *mut u8))
}

/// True when `text` contains a script written without spaces between words (Thai, Lao, Khmer,
/// Burmese) so GDI `DT_WORDBREAK` alone cannot wrap it at word boundaries.
pub(crate) fn needs_script_wrap(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c as u32,
            0x0E00..=0x0E7F // Thai
                | 0x0E80..=0x0EFF // Lao
                | 0x1000..=0x109F // Myanmar
                | 0xA9E0..=0xA9FF // Myanmar Extended-B
                | 0xAA60..=0xAA7F // Myanmar Extended-A
                | 0x1780..=0x17FF // Khmer
                | 0x19E0..=0x19FF // Khmer Symbols
        )
    })
}

/// Line-break opportunities (sorted UTF-16 code-unit offsets) from Windows' system ICU (`icu.dll`).
pub(crate) fn icu_line_breaks(units: &[u16]) -> Vec<usize> {
    if units.is_empty() {
        return Vec::new();
    }
    let mut status = UErrorCode(0);
    let mut out = Vec::new();
    unsafe {
        let bi = ubrk_open(UBRK_LINE, s!(""), units.as_ptr(), units.len() as i32, &mut status);
        if status.0 <= 0 && !bi.is_null() {
            loop {
                let pos = ubrk_next(bi);
                if pos < 0 {
                    break;
                }
                let p = pos as usize;
                if p > 0 && p <= units.len() && out.last().copied() != Some(p) {
                    out.push(p);
                }
            }
            ubrk_close(bi);
        }
    }
    if out.last().copied() != Some(units.len()) {
        out.push(units.len());
    }
    out
}

/// Wrap UTF-16 `units` into lines no wider than `max_width` using sorted UTF-16 break offsets
/// `breaks` and a width callback `measure`.
pub(crate) fn wrap_at_breaks<F>(units: &[u16], breaks: &[usize], max_width: i32, mut measure: F) -> Vec<String>
where
    F: FnMut(&[u16]) -> i32,
{
    if units.is_empty() {
        return vec![String::new()];
    }
    fn trim_end(s: &[u16]) -> &[u16] {
        let mut n = s.len();
        while n > 0 && s[n - 1] == b' ' as u16 {
            n -= 1;
        }
        &s[..n]
    }
    let skip_spaces = |mut i: usize| -> usize {
        while i < units.len() && units[i] == b' ' as u16 {
            i += 1;
        }
        i
    };

    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut last_fit: Option<usize> = None;

    for &b in breaks {
        if b <= start || b > units.len() {
            continue;
        }
        let seg = trim_end(&units[start..b]);
        if measure(seg) <= max_width {
            last_fit = Some(b);
            continue;
        }
        if let Some(cut) = last_fit.take() {
            lines.push(String::from_utf16_lossy(trim_end(&units[start..cut])));
            start = skip_spaces(cut);
            if b <= start {
                continue;
            }
            let seg = trim_end(&units[start..b]);
            if measure(seg) <= max_width {
                last_fit = Some(b);
            } else {
                lines.push(String::from_utf16_lossy(seg));
                start = skip_spaces(b);
            }
        } else {
            lines.push(String::from_utf16_lossy(seg));
            start = skip_spaces(b);
        }
    }
    if start < units.len() {
        lines.push(String::from_utf16_lossy(trim_end(&units[start..])));
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Insert `\n` at ICU word/line boundaries for scripts without spaces; spaced text passes through.
fn wrap_for_overlay<'a>(hdc: HDC, font: &Font, text: &'a str, width: i32) -> Cow<'a, str> {
    if !needs_script_wrap(text) || width <= 0 {
        return Cow::Borrowed(text);
    }
    unsafe {
        let old = SelectObject(hdc, HGDIOBJ(font.0 .0));
        let mut out = Vec::new();
        for para in text.split('\n') {
            let units = wide(para);
            let breaks = icu_line_breaks(&units);
            let wrapped = wrap_at_breaks(&units, &breaks, width, |slice| {
                if slice.is_empty() {
                    return 0;
                }
                let mut sz = SIZE::default();
                if GetTextExtentPoint32W(hdc, slice, &mut sz).as_bool() {
                    sz.cx
                } else {
                    0
                }
            });
            out.extend(wrapped);
        }
        SelectObject(hdc, old);
        Cow::Owned(out.join("\n"))
    }
}

/// How tall `text` is at the font's size when wrapped to `width` px.
fn measure(hdc: HDC, font: &Font, text: &str, width: i32, align: DRAW_TEXT_FORMAT) -> i32 {
    let text = wrap_for_overlay(hdc, font, text, width);
    unsafe {
        let old = SelectObject(hdc, HGDIOBJ(font.0 .0));
        let mut t = wide(&text);
        let mut r = RECT { left: 0, top: 0, right: width, bottom: 0 };
        DrawTextW(hdc, &mut t, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX | align);
        SelectObject(hdc, old);
        (r.bottom - r.top).max(1)
    }
}

/// The width of `text` on one line.
fn text_width(hdc: HDC, font: &Font, text: &str) -> i32 {
    unsafe {
        let old = SelectObject(hdc, HGDIOBJ(font.0 .0));
        let mut t = wide(text);
        let mut r = RECT::default();
        DrawTextW(hdc, &mut t, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(hdc, old);
        r.right - r.left
    }
}

/// The coverage of `text` drawn white on black into a `width`×`height` mask.
fn raster(hdc: HDC, font: &Font, text: &str, width: i32, height: i32, align: DRAW_TEXT_FORMAT) -> Option<Mask> {
    let text = wrap_for_overlay(hdc, font, text, width);
    unsafe {
        let (bmp, bits) = dib(hdc, width, height)?;
        let old_bmp = SelectObject(hdc, HGDIOBJ(bmp.0));
        let old_font = SelectObject(hdc, HGDIOBJ(font.0 .0));
        std::ptr::write_bytes(bits, 0, (width * height * 4) as usize);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, COLORREF(0x00FF_FFFF));
        let mut t = wide(&text);
        let mut r = RECT { left: 0, top: 0, right: width, bottom: height };
        DrawTextW(hdc, &mut t, &mut r, DT_WORDBREAK | DT_NOPREFIX | align);
        let px: Vec<u8> = (0..(width * height) as usize).map(|i| *bits.add(i * 4)).collect();
        SelectObject(hdc, old_font);
        SelectObject(hdc, old_bmp);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        Some(Mask { w: width as usize, h: height as usize, px })
    }
}

/// Show `content` on `mon`, building the strip if it isn't what is up.
pub fn show(content: &Content, mon: &MonitorInfo) {
    OVERLAY.with(|o| {
        let mut o = o.borrow_mut();
        if o.is_none() {
            *o = create();
        }
        let Some(ov) = o.as_mut() else { return };
        let rect = mon.rect;
        if ov.shown.as_ref().is_some_and(|(c, r)| c == content && r.left == rect.left && r.top == rect.top && r.right == rect.right && r.bottom == rect.bottom) {
            return;
        }
        let s = &content.settings;
        let scale = mon.scale();
        let screen_dip = Rect::new(0.0, 0.0, (rect.right - rect.left) as f32 / scale, (rect.bottom - rect.top) as f32 / scale);
        let width_dip = overlay::strip_width(screen_dip.w, s.width_pct);
        let align = align_flag(s.align);
        let (width_px, pad_x, pad_y) = ((width_dip * scale).round() as i32, (PAD_X * scale).round() as i32, (PAD_Y * scale).round() as i32);
        let inner = (width_px - 2 * pad_x).max(40);
        let px_size = (s.font_size as f32 * mon.dpi as f32 / 72.0).round() as i32;

        unsafe {
            let screen_dc = GetDC(None);
            let hdc = CreateCompatibleDC(screen_dc);

            // The lines, top to bottom: each sentence's original, then its translation.
            struct Line {
                text: String,
                color: overlay::Rgb,
                bold: bool,
                small: bool,
                gap: i32,
                h: i32,
            }
            let mut lines: Vec<Line> = Vec::new();
            let n = content.sentences.len();
            for (i, sent) in content.sentences.iter().enumerate() {
                let mut first = true;
                let mut parts = [(&sent.original, s.original_color, false), (&sent.translation, s.translation_color, true)];
                if s.translation_first {
                    parts.reverse();
                }
                for (text, color, bold) in parts {
                    if text.is_empty() {
                        continue;
                    }
                    let text = if sent.live && i + 1 == n && !content.paused { format!("{text} …") } else { text.clone() };
                    let gap = if lines.is_empty() { 0.0 } else if first { SENTENCE_GAP } else { LINE_GAP };
                    lines.push(Line { text, color, bold, small: false, gap: (gap * scale).round() as i32, h: 0 });
                    first = false;
                }
            }
            if content.paused {
                lines.push(Line { text: "Paused".into(), color: overlay::Rgb(200, 200, 200), bold: false, small: true, gap: (SENTENCE_GAP * scale).round() as i32, h: 0 });
            }
            if lines.is_empty() {
                lines.push(Line { text: "Listening …".into(), color: overlay::Rgb(180, 180, 180), bold: false, small: true, gap: 0, h: 0 });
            }
            let font_of = |l: &Line| if l.small { Font::new(((px_size as f32 * 0.6).round() as i32).max(12), false) } else { line_font(px_size, l.bold, s) };
            for l in lines.iter_mut() {
                l.h = measure(hdc, &font_of(l), &l.text, inner, align);
            }
            let text_h: i32 = lines.iter().map(|l| l.h + l.gap).sum();
            // The buttons have their own row on top, at the right, so they never cover a caption:
            // the languages, Aa, and ✕ (hide).
            let chip_font = Font::new(((px_size as f32 * 0.6).round() as i32).max(12), true);
            let labels: [&str; 3] = [content.chip.as_str(), "Aa", "✕"];
            let chip: Option<(Vec<i32>, i32)> = (!s.click_through).then(|| {
                let h = measure(hdc, &chip_font, "Aa", inner, DT_CENTER);
                let ws = labels.iter().map(|l| if l.is_empty() { 0 } else { (text_width(hdc, &chip_font, l) + h).min(inner) }).collect();
                (ws, h)
            });
            let chip_row = chip.as_ref().map_or(0, |(_, h)| h + (LINE_GAP * scale).round() as i32);
            let height_px = text_h + chip_row + 2 * pad_y;

            // Where it goes: the same rule as on every platform, in DIPs, then back to pixels.
            let placed = overlay::place(screen_dip, width_dip, height_px as f32 / scale, s.spot);
            let (x, y) = (rect.left + (placed.x * scale).round() as i32, rect.top + (placed.y * scale).round() as i32);
            let (w, h) = (((placed.w * scale).round() as i32).max(1), ((placed.h * scale).round() as i32).max(1));

            // The pixels.
            let masks: Vec<(overlay::Rgb, Mask, usize, usize)> = {
                let mut out = Vec::new();
                let mut top = pad_y;
                let mut chip_at = [RECT::default(); 3];
                if let Some((ws, ch)) = &chip {
                    let gap = (6.0 * scale).round() as i32;
                    let mut right = w - pad_x;
                    // Right to left: ✕, Aa, then the languages.
                    for i in (0..3).rev() {
                        let cw = ws[i];
                        if cw == 0 {
                            continue;
                        }
                        let left = (right - cw).max(0);
                        chip_at[i] = RECT { left, top, right: left + cw, bottom: top + ch };
                        // A solid plate under the label: clickable even on a see-through strip.
                        let plate = Mask { w: cw as usize, h: *ch as usize, px: vec![255; (cw * ch) as usize] };
                        out.push((overlay::Rgb(60, 60, 64), plate, left as usize, top as usize));
                        if let Some(m) = raster(hdc, &chip_font, labels[i], cw, *ch, DT_CENTER) {
                            out.push((overlay::Rgb(235, 235, 235), m, left as usize, top as usize));
                        }
                        right = left - gap;
                    }
                }
                CHIP.set(chip_at);
                top += chip_row;
                let shadow = s.shadow.then(|| ((px_size as f32 / 14.0).round() as usize).max(1));
                for l in &lines {
                    top += l.gap;
                    if let Some(m) = raster(hdc, &font_of(l), &l.text, inner, l.h, align) {
                        // The shadow is the same coverage in black, a little down and right, under the text.
                        if let Some(d) = shadow {
                            out.push((overlay::Rgb(0, 0, 0), m.clone(), pad_x as usize + d, top as usize + d));
                        }
                        out.push((l.color, m, pad_x as usize, top as usize));
                    }
                    top += l.h;
                }
                out
            };
            let refs: Vec<(overlay::Rgb, &Mask, usize, usize)> = masks.iter().map(|(c, m, ox, oy)| (*c, m, *ox, *oy)).collect();
            let buf = overlay::compose_bgra(w as usize, h as usize, s.background, s.background_alpha(), 14.0 * scale, &refs);

            if let Some((bmp, bits)) = dib(hdc, w, h) {
                std::ptr::copy_nonoverlapping(buf.as_ptr(), bits, buf.len());
                let old = SelectObject(hdc, HGDIOBJ(bmp.0));
                // Click-through: the mouse goes to what is under it.
                let mut ex = GetWindowLongPtrW(ov.hwnd, GWL_EXSTYLE);
                let want = s.click_through;
                if want != ov.click_through || (ex & WS_EX_TRANSPARENT.0 as isize != 0) != want {
                    if want {
                        ex |= WS_EX_TRANSPARENT.0 as isize;
                    } else {
                        ex &= !(WS_EX_TRANSPARENT.0 as isize);
                    }
                    SetWindowLongPtrW(ov.hwnd, GWL_EXSTYLE, ex);
                    ov.click_through = want;
                }
                let pos = POINT { x, y };
                let size = SIZE { cx: w, cy: h };
                let src = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                let _ = UpdateLayeredWindow(ov.hwnd, screen_dc, Some(&pos), Some(&size), hdc, Some(&src), COLORREF(0), Some(&blend), ULW_ALPHA);
                let _ = SetWindowPos(ov.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                SelectObject(hdc, old);
                let _ = DeleteObject(HGDIOBJ(bmp.0));
                ov.placed = RECT { left: x, top: y, right: x + w, bottom: y + h };
            }
            let _ = DeleteDC(hdc);
            ReleaseDC(None, screen_dc);
        }
        ov.shown = Some((content.clone(), rect));
    });
}

/// Take the strip off the screen.
pub fn hide() {
    OVERLAY.with(|o| {
        if let Some(ov) = o.borrow_mut().as_mut() {
            if ov.shown.is_some() {
                unsafe {
                    let _ = ShowWindow(ov.hwnd, SW_HIDE);
                }
                ov.shown = None;
            }
        }
    });
}

/// When the person dragged the strip: the share of the screen its centre and bottom edge now stand at
/// (what `OverlaySettings::spot` keeps).
pub fn dragged_to(mon: &MonitorInfo) -> Option<(f32, f32)> {
    let r = DRAGGED.lock().ok()?.take()?;
    let scale = mon.scale();
    let screen = Rect::new(0.0, 0.0, (mon.rect.right - mon.rect.left) as f32 / scale, (mon.rect.bottom - mon.rect.top) as f32 / scale);
    let strip = Rect::new((r.left - mon.rect.left) as f32 / scale, (r.top - mon.rect.top) as f32 / scale, (r.right - r.left) as f32 / scale, (r.bottom - r.top) as f32 / scale);
    Some(overlay::spot_of(screen, strip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_wrap_detects_unspaced_asean_scripts_only() {
        assert!(needs_script_wrap("สวัสดีครับ"));
        assert!(needs_script_wrap("ສະບາຍດີ"));
        assert!(needs_script_wrap("សួស្តី"));
        assert!(needs_script_wrap("မင်္ဂလာပါ"));
        assert!(!needs_script_wrap("Hello world 123"));
        assert!(!needs_script_wrap("Selamat pagi"));
    }

    #[test]
    fn wrap_at_breaks_wraps_by_width_at_word_boundaries() {
        let units = wide("abcdefghij");
        // Word breaks at 3, 6, 10; each UTF-16 unit is 10 px wide, max width 60 px.
        let lines = wrap_at_breaks(&units, &[3, 6, 10], 60, |s| s.len() as i32 * 10);
        assert_eq!(lines, vec!["abcdef", "ghij"]);
        // A single segment wider than max_width still makes progress without looping.
        let narrow = wrap_at_breaks(&units, &[3, 6, 10], 20, |s| s.len() as i32 * 10);
        assert_eq!(narrow, vec!["abc", "def", "ghij"]);
    }

    #[test]
    fn icu_returns_word_breaks_inside_a_thai_sentence() {
        let sentence = "วันนี้อากาศดีมากเรามาประชุมเรื่องโครงการใหม่กันเถอะ";
        let units = wide(sentence);
        let breaks = icu_line_breaks(&units);
        assert!(breaks.len() > 3, "expected multiple ICU word breaks inside Thai sentence, got {breaks:?}");
        assert_eq!(breaks.last().copied(), Some(units.len()));
        let wrapped = wrap_at_breaks(&units, &breaks, 150, |s| s.len() as i32 * 10);
        assert!(wrapped.len() >= 3, "expected long Thai sentence to wrap into multiple lines, got {wrapped:?}");
        assert_eq!(wrapped.concat(), sentence);
    }

    #[test]
    #[ignore = "writes PNGs to .checkpoints/ for visual glyph check (A19)"]
    fn render_asean_script_glyphs() {
        use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F};
        use windows::Win32::Graphics::Direct2D::{
            D2D1CreateFactory, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
            D2D1_RENDER_TARGET_USAGE_NONE,
        };
        use windows::Win32::Graphics::DirectWrite::{
            DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_MEDIUM,
        };
        use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

        let samples: [(&str, &str); 5] = [
            ("Thai", "Thai: วันนี้อากาศดีมากเรามาประชุมเรื่องโครงการใหม่กันเถอะ"),
            ("Khmer", "Khmer: សួស្តី ថ្ងៃនេះយើងមានកិច្ចប្រជុំអំពីគម្រោងថ្មី"),
            ("Lao", "Lao: ສະບາຍດີ ມື້ນີ້ພວກເຮົາມີກອງປະຊຸມກ່ຽວກັບໂຄງການໃໝ່"),
            ("Burmese", "Burmese: မင်္ဂလာပါ ဒီနေ့ စီမံကိန်းအသစ်အကြောင်း အစည်းအဝေးရှိပါတယ်"),
            ("Tamil", "Tamil: வணக்கம் இன்று புதிய திட்டம் பற்றி கூட்டம் உள்ளது"),
        ];

        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../.checkpoints");
        let _ = std::fs::create_dir_all(&dir);

        // 1. Overlay (GDI DrawTextW + ICU line wrapping)
        unsafe {
            let screen_dc = GetDC(None);
            let hdc = CreateCompatibleDC(screen_dc);
            let font = Font::new(26, false);
            let w = 680i32;
            let pad = 20i32;
            let inner = w - 2 * pad;
            let mut masks = Vec::new();
            let mut y = pad;
            for (_, text) in &samples {
                let h = measure(hdc, &font, text, inner, DT_LEFT);
                if let Some(m) = raster(hdc, &font, text, inner, h, DT_LEFT) {
                    masks.push((overlay::Rgb(245, 245, 245), m, pad as usize, y as usize));
                }
                y += h + 14;
            }
            let total_h = y + pad;
            let refs: Vec<(overlay::Rgb, &Mask, usize, usize)> = masks.iter().map(|(c, m, ox, oy)| (*c, m, *ox, *oy)).collect();
            let buf = overlay::compose_bgra(w as usize, total_h as usize, overlay::Rgb(18, 18, 22), 0.95, 16.0, &refs);
            crate::services::imaging::save_png(&dir.join("overlay-asean-glyphs.png"), w as u32, total_h as u32, &buf).unwrap();

            // 2. Pill (DirectWrite + Direct2D DC render target, same font stack as gfx.rs)
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
            let fmt = dwrite
                .CreateTextFormat(w!("Segoe UI"), None, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, 20.0, w!("en-us"))
                .unwrap();
            let pw = 680i32;
            let ph = 260i32;
            let (bmp, bits) = dib(hdc, pw, ph).unwrap();
            let old_bmp = SelectObject(hdc, HGDIOBJ(bmp.0));
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                ..Default::default()
            };
            let rt = d2d.CreateDCRenderTarget(&props).unwrap();
            let rc = RECT { left: 0, top: 0, right: pw, bottom: ph };
            rt.BindDC(hdc, &rc).unwrap();
            let brush = rt.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.95, g: 0.95, b: 0.97, a: 1.0 }, None).unwrap();
            rt.BeginDraw();
            rt.Clear(Some(&D2D1_COLOR_F { r: 0.07, g: 0.07, b: 0.09, a: 1.0 }));
            for (i, (_, text)) in samples.iter().enumerate() {
                let u16s = wide(text);
                let top = 16.0 + i as f32 * 46.0;
                rt.DrawText(&u16s, &fmt, &D2D_RECT_F { left: 20.0, top, right: (pw - 20) as f32, bottom: top + 42.0 }, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, Default::default());
            }
            rt.EndDraw(None, None).unwrap();
            let pixels = std::slice::from_raw_parts(bits, (pw * ph * 4) as usize);
            crate::services::imaging::save_png(&dir.join("pill-asean-glyphs.png"), pw as u32, ph as u32, pixels).unwrap();
            SelectObject(hdc, old_bmp);
            let _ = DeleteObject(HGDIOBJ(bmp.0));
            let _ = DeleteDC(hdc);
            ReleaseDC(None, screen_dc);
        }
    }
}
