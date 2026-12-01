//! The Pill theme: the island floats a little below the top edge as a black
//! capsule instead of hanging from it, and the theme is its layouts as much
//! as its look. At rest it shows the time and the battery; while music plays,
//! the song (and the line being sung); open, every page sits on a rounded
//! card. Everything else (pages' behaviour, services, settings) is shared
//! with the other themes.
//!
//! How it plugs in: `poni_core::look::PILL` has `Shape::Pill`, the island
//! floats [`TOP_GAP`] below the edge (`Island::set_floating`), [`shape`]
//! draws the outline, and the hooks below let each surface lay itself out
//! and draw the Pill way. A hook that returns `None` / `false` leaves that
//! surface to the Classic code, so every surface can move over on its own.
//!
//! One module per surface: [`idle`] (the resting pill), [`status`] (the
//! resting pill under the pointer), [`media`] (music, collapsed), [`lyric`]
//! (the line being sung, for the music pill), [`live`] (timer, prayer,
//! game), [`hud`] (volume, charging, Bluetooth), [`notice`], [`expanded`]
//! (the open card's frame and header), [`music`] (the open Music page) and
//! [`motion`] (how the floating shape moves).

pub mod expanded;
pub mod hud;
pub mod idle;
pub mod live;
pub mod lyric;
pub mod media;
pub mod motion;
pub mod music;
pub mod notice;
pub mod quick_captions;
pub mod shape;
pub mod status;

use crate::activities::{Activity, Mode};
use crate::island::Geom;
use crate::state::AppState;
use crate::ui::Ui;
use poni_core::geom::Rect;
use poni_core::settings::Theme;

/// Script-aware text width estimate in DIPs before DirectWrite has measured a frame (A18):
/// combining marks of Thai, Lao, Khmer, Myanmar and Tamil count 0, CJK and Hangul count 2,
/// and all other characters count 1, multiplied by 7.6 DIPs.
pub fn estimate_text_width(s: &str) -> f32 {
    let units: usize = s
        .chars()
        .map(|c| {
            let u = c as u32;
            let combining = matches!(
                u,
                0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E // Thai combining vowels & tone marks
                    | 0x0EB1 | 0x0EB4..=0x0EBC | 0x0EC8..=0x0ECE // Lao combining vowels & tone marks
                    | 0x17B4..=0x17B5 | 0x17B7..=0x17BD | 0x17C6 | 0x17C9..=0x17D3 | 0x17DD // Khmer combining marks
                    | 0x102D..=0x1030 | 0x1032..=0x1037 | 0x1039..=0x103A | 0x103D..=0x103E
                    | 0x1058..=0x1059 | 0x105E..=0x1060 | 0x1071..=0x1074 | 0x1082
                    | 0x1085..=0x1086 | 0x108D | 0x109D // Myanmar combining marks
                    | 0x0B82 | 0x0BC0 | 0x0BCD // Tamil combining marks
            );
            if combining {
                return 0;
            }
            let wide = matches!(
                u,
                0x1100..=0x11FF
                    | 0x2E80..=0x30FF
                    | 0x3130..=0x318F
                    | 0x3400..=0x4DBF
                    | 0x4E00..=0x9FFF
                    | 0xAC00..=0xD7AF
                    | 0xF900..=0xFAFF
                    | 0xFE30..=0xFE4F
                    | 0xFF01..=0xFF60
                    | 0xFFE0..=0xFFE6
                    | 0x20000..=0x2FA1F
            );
            if wide { 2 } else { 1 }
        })
        .sum();
    units as f32 * 7.6
}

/// The island floats this far below the screen's top edge (DIPs).
pub const TOP_GAP: f32 = 8.0;

pub fn on(theme: Theme) -> bool {
    matches!(theme, Theme::Pill | Theme::Paper)
}

/// The island's size for `m` in the Pill theme, or `None` for Classic's.
pub fn geom(m: &Mode, st: &AppState) -> Option<Geom> {
    if !on(st.settings.theme) {
        return None;
    }
    match m {
        Mode::Idle => idle::geom(st),
        Mode::Activity(Activity::Media) => media::geom(st),
        Mode::Activity(a) => live::geom(*a, st),
        Mode::Hud(t) => hud::geom(*t, st),
        Mode::Notice => notice::geom(st),
        Mode::Expanded(p) => expanded::geom(*p, st),
        // Classic's invisible strip, as for the Hidden idle look.
        Mode::Aside => None,
    }
}

/// Draw the collapsed `m` the Pill way. `false` = draw it as Classic does.
pub fn draw(ui: &mut Ui, st: &mut AppState, m: &Mode, body: Rect) -> bool {
    if !on(st.settings.theme) {
        return false;
    }
    match m {
        Mode::Idle => idle::draw(ui, st, body),
        Mode::Activity(Activity::Media) => media::draw(ui, st, body),
        Mode::Activity(a) => live::draw(ui, st, *a, body),
        Mode::Hud(t) => hud::draw(ui, st, *t, body),
        Mode::Notice => notice::draw(ui, st, body),
        Mode::Expanded(_) | Mode::Aside => false,
    }
}

/// Whether the collapsed `m` needs ambient frames in the Pill theme
/// (`None` = as in Classic).
pub fn is_live(m: &Mode, st: &AppState) -> Option<bool> {
    if !on(st.settings.theme) {
        return None;
    }
    match m {
        Mode::Activity(Activity::Media) => media::is_live(st),
        Mode::Activity(a) => live::is_live(*a, st),
        _ => None,
    }
}

/// The next time the Pill content of `m` changes on its own (a one-shot
/// wake, never a poll), on top of Classic's.
pub fn next_wake(m: &Mode, st: &AppState) -> Option<f64> {
    if !on(st.settings.theme) {
        return None;
    }
    match m {
        Mode::Idle => idle::next_wake(st),
        Mode::Activity(Activity::Media) => media::next_wake(st),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_text_width_weights_combining_marks_zero_and_cjk_hangul_two() {
        let approx = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(approx(estimate_text_width("Hello"), 5.0 * 7.6));
        // Thai "สวัสดี" has 4 base chars (ส ว ส ด) + 2 combining marks (ั ี).
        assert!(approx(estimate_text_width("สวัสดี"), 4.0 * 7.6));
        // Lao "ສະບາຍດີ" has 6 base chars + 1 combining mark (ີ).
        assert!(approx(estimate_text_width("ສະບາຍດີ"), 6.0 * 7.6));
        // Khmer "សួស្តី": ស(1) + ួ(0) + ស(1) + ្(0) + ត(1) + ី(0) = 3.
        assert!(approx(estimate_text_width("សួស្តី"), 3.0 * 7.6));
        // Burmese "မင်္ဂလာ": မ(1) + င(1) + ်(0) + ္(0) + ဂ(1) + လ(1) + ာ(1) = 5.
        assert!(approx(estimate_text_width("မင်္ဂလာ"), 5.0 * 7.6));
        // Tamil "தமிழ்": த(1) + ம(1) + ி(1) + ழ(1) + ்(0) = 4.
        assert!(approx(estimate_text_width("தமிழ்"), 4.0 * 7.6));
        // CJK "你好" (2*2=4) and Hangul "안녕" (2*2=4).
        assert!(approx(estimate_text_width("你好"), 4.0 * 7.6));
        assert!(approx(estimate_text_width("안녕"), 4.0 * 7.6));
    }
}
