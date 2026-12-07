use std::sync::atomic::{AtomicI64, Ordering};

use tauri::{Manager, Runtime, WebviewWindow};

use crate::{
    i18n::{pick, Lang},
    settings, MAIN_WINDOW,
};

/// The unread chat count inject.js last reported.
static UNREAD: AtomicI64 = AtomicI64::new(0);

/// Called by inject.js with the number of unread chats in the list. (The page
/// title counts Facebook's own notifications, so it can't be used.)
#[tauri::command]
pub fn set_unread_count<R: Runtime>(app: tauri::AppHandle<R>, count: i64) {
    #[cfg(debug_assertions)]
    eprintln!("[messdesk] unread chats: {count}");
    UNREAD.store(count, Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        refresh(&window);
    }
}

/// Shows the last reported count, or nothing when the badge is turned off,
/// on the badge and in the tray icon's tooltip ("main", menu.rs).
pub fn refresh<R: Runtime>(window: &WebviewWindow<R>) {
    let settings = settings::current(window.app_handle());
    let count = if settings.badge {
        UNREAD.load(Ordering::Relaxed)
    } else {
        0
    };
    show(window, count);
    if let Some(tray) = window.app_handle().tray_by_id("main") {
        let name = settings.app_name();
        let tooltip = match count {
            1.. => {
                let unread = pick(Lang::from_setting(settings.language.as_deref()), "unread", "tin chưa đọc");
                format!("{name} - {count} {unread}")
            }
            _ => name.to_owned(),
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}

#[cfg(not(target_os = "windows"))]
fn show<R: Runtime>(window: &WebviewWindow<R>, count: i64) {
    let _ = window.set_badge_count((count > 0).then_some(count));
}

/// Windows has no numeric taskbar badge; show a red overlay with the count.
#[cfg(target_os = "windows")]
fn show<R: Runtime>(window: &WebviewWindow<R>, count: i64) {
    let _ = window.set_overlay_icon(label(count).map(|label| red_badge(&label)));
}

/// What the Windows badge says: 1 to 9, then "9+".
#[cfg(any(target_os = "windows", test))]
fn label(count: i64) -> Option<String> {
    match count {
        ..=0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".to_owned()),
    }
}

/// 3x5 pixel glyphs for 0-9, then "+": a row per byte, its low three bits
/// left to right.
#[cfg(target_os = "windows")]
const FONT: [[u8; 5]; 11] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
    [0b000, 0b010, 0b111, 0b010, 0b000],
];

#[cfg(target_os = "windows")]
fn glyph(char: char) -> &'static [u8; 5] {
    &FONT[char.to_digit(10).map_or(10, |digit| digit as usize)]
}

/// A 16x16 red circle with `label` in white, its glyphs drawn twice their
/// size, a pixel apart.
#[cfg(target_os = "windows")]
fn red_badge(label: &str) -> tauri::image::Image<'static> {
    const SIZE: usize = 16;
    const SCALE: usize = 2;
    const ADVANCE: usize = 3 * SCALE + 1;
    let glyphs: Vec<&[u8; 5]> = label.chars().map(glyph).collect();
    let (left, top) = ((SIZE + 1 - (glyphs.len() * ADVANCE - 1)) / 2, (SIZE + 1 - 5 * SCALE) / 2);
    let white = |x: usize, y: usize| {
        let (Some(x), Some(y)) = (x.checked_sub(left), y.checked_sub(top)) else {
            return false;
        };
        let (glyph, column, row) = (x / ADVANCE, x % ADVANCE / SCALE, y / SCALE);
        column < 3 && row < 5 && glyphs.get(glyph).is_some_and(|glyph| glyph[row] >> (2 - column) & 1 == 1)
    };
    let center = (SIZE as f32 - 1.0) / 2.0;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let distance = ((x as f32 - center).powi(2) + (y as f32 - center).powi(2)).sqrt();
            let alpha = ((center + 0.5 - distance).clamp(0.0, 1.0) * 255.0) as u8;
            let [r, g, b] = if white(x, y) { [0xFF; 3] } else { [0xE5, 0x39, 0x35] };
            rgba.extend_from_slice(&[r, g, b, alpha]);
        }
    }
    tauri::image::Image::new_owned(rgba, SIZE as u32, SIZE as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_counts_to_nine() {
        assert_eq!(label(-1), None);
        assert_eq!(label(0), None);
        assert_eq!(label(1).as_deref(), Some("1"));
        assert_eq!(label(9).as_deref(), Some("9"));
        assert_eq!(label(10).as_deref(), Some("9+"));
        assert_eq!(label(250).as_deref(), Some("9+"));
    }

    /// Every lit pixel of the font lands, opaque, inside the circle.
    #[cfg(target_os = "windows")]
    #[test]
    fn badge_draws_every_glyph_pixel() {
        for label in ["1", "8", "9+"] {
            let lit: u32 = label.chars().flat_map(glyph).map(|row| row.count_ones()).sum();
            let badge = red_badge(label);
            let white = badge.rgba().chunks(4).filter(|pixel| pixel[..3] == [0xFF; 3] && pixel[3] > 200).count();
            assert_eq!(white as u32, lit * 4, "{label}");
        }
    }
}
