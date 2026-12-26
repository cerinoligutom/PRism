//! The number on the app icon: the macOS dock badge, the Windows taskbar
//! overlay, and the Unity LauncherEntry signal on Linux. Zero clears it.

use tauri::{AppHandle, Runtime};

/// Anything past three digits is illegible in a dock badge.
pub(crate) const BADGE_MAX: i64 = 999;

fn clamped(count: i64) -> i64 {
    count.clamp(0, BADGE_MAX)
}

/// Pushes `count` onto the platform's badge surface. Runs on the caller's
/// thread and logs failures rather than returning them.
pub fn update_badge<R: Runtime>(app: &AppHandle<R>, count: i64) {
    apply_badge(app, clamped(count));
}

#[cfg(target_os = "macos")]
fn apply_badge<R: Runtime>(app: &AppHandle<R>, count: i64) {
    use tauri::Manager;
    let Some(window) = app.get_webview_window("main") else {
        tracing::warn!("the main window is missing, so the badge was not updated");
        return;
    };
    if let Err(err) = window.set_badge_count(badge_number(count)) {
        tracing::warn!(%err, "couldn't update the dock badge");
    }
}

#[cfg(target_os = "macos")]
fn badge_number(count: i64) -> Option<i64> {
    (count > 0).then_some(count)
}

#[cfg(target_os = "windows")]
fn apply_badge<R: Runtime>(app: &AppHandle<R>, count: i64) {
    use tauri::Manager;
    let Some(window) = app.get_webview_window("main") else {
        tracing::warn!("the main window is missing, so the badge was not updated");
        return;
    };
    let icon = (count > 0).then(|| windows::render_overlay_tile(count));
    if let Err(err) = window.set_overlay_icon(icon) {
        tracing::warn!(%err, "couldn't update the taskbar badge");
    }
}

#[cfg(target_os = "linux")]
fn apply_badge<R: Runtime>(_app: &AppHandle<R>, count: i64) {
    if let Err(err) = linux::emit_launcher_update(count) {
        tracing::debug!(%err, "couldn't update the launcher badge");
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn apply_badge<R: Runtime>(_app: &AppHandle<R>, _count: i64) {}

#[cfg(target_os = "windows")]
mod windows {
    use tauri::image::Image;

    const TILE: u32 = 16;
    const ACCENT: [u8; 4] = [0xE5, 0x4C, 0x4C, 0xFF];
    const WHITE: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];

    const GLYPH_3X5: [(char, [u8; 5]); 11] = [
        ('0', [0b111, 0b101, 0b101, 0b101, 0b111]),
        ('1', [0b010, 0b110, 0b010, 0b010, 0b111]),
        ('2', [0b111, 0b001, 0b111, 0b100, 0b111]),
        ('3', [0b111, 0b001, 0b111, 0b001, 0b111]),
        ('4', [0b101, 0b101, 0b111, 0b001, 0b001]),
        ('5', [0b111, 0b100, 0b111, 0b001, 0b111]),
        ('6', [0b111, 0b100, 0b111, 0b101, 0b111]),
        ('7', [0b111, 0b001, 0b010, 0b010, 0b010]),
        ('8', [0b111, 0b101, 0b111, 0b101, 0b111]),
        ('9', [0b111, 0b101, 0b111, 0b001, 0b111]),
        ('+', [0b000, 0b010, 0b111, 0b010, 0b000]),
    ];

    pub(super) fn render_overlay_tile(count: i64) -> Image<'static> {
        let label = format_label(count);
        let mut rgba = vec![0u8; (TILE * TILE * 4) as usize];
        draw_circle(&mut rgba, ACCENT);
        draw_label(&mut rgba, &label, WHITE);
        Image::new_owned(rgba, TILE, TILE)
    }

    fn format_label(count: i64) -> String {
        if count >= 100 {
            "99+".to_string()
        } else {
            count.to_string()
        }
    }

    fn draw_circle(rgba: &mut [u8], colour: [u8; 4]) {
        let radius_sq = 7.5_f32 * 7.5_f32;
        for y in 0..TILE {
            for x in 0..TILE {
                let dx = x as f32 - 7.5;
                let dy = y as f32 - 7.5;
                if dx * dx + dy * dy <= radius_sq {
                    write_pixel(rgba, x, y, colour);
                }
            }
        }
    }

    fn draw_label(rgba: &mut [u8], label: &str, colour: [u8; 4]) {
        let glyph_count = label.chars().count() as u32;
        let width = glyph_count * 3 + glyph_count.saturating_sub(1);
        let start_x = TILE.saturating_sub(width) / 2;
        let start_y = (TILE - 5) / 2;
        let mut pen_x = start_x;
        for ch in label.chars() {
            if let Some(rows) = glyph_rows(ch) {
                blit_glyph(rgba, pen_x, start_y, rows, colour);
            }
            pen_x += 4;
        }
    }

    fn glyph_rows(ch: char) -> Option<&'static [u8; 5]> {
        GLYPH_3X5
            .iter()
            .find_map(|(c, rows)| (*c == ch).then_some(rows))
    }

    fn blit_glyph(rgba: &mut [u8], origin_x: u32, origin_y: u32, rows: &[u8; 5], colour: [u8; 4]) {
        for (row_idx, row) in rows.iter().enumerate() {
            for col_idx in 0..3u32 {
                if row & (0b100u8 >> col_idx) != 0 {
                    write_pixel(rgba, origin_x + col_idx, origin_y + row_idx as u32, colour);
                }
            }
        }
    }

    fn write_pixel(rgba: &mut [u8], x: u32, y: u32, colour: [u8; 4]) {
        if x >= TILE || y >= TILE {
            return;
        }
        let idx = ((y * TILE + x) * 4) as usize;
        rgba[idx..idx + 4].copy_from_slice(&colour);
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::badge::BADGE_MAX;

        #[test]
        fn labels_under_a_hundred_are_decimal() {
            assert_eq!(format_label(1), "1");
            assert_eq!(format_label(42), "42");
            assert_eq!(format_label(99), "99");
        }

        #[test]
        fn labels_past_ninety_nine_are_folded() {
            assert_eq!(format_label(100), "99+");
            assert_eq!(format_label(BADGE_MAX), "99+");
        }

        #[test]
        fn the_widest_label_stays_inside_the_circle() {
            let blank = || vec![0u8; (TILE * TILE * 4) as usize];
            let (mut circle, mut label) = (blank(), blank());
            draw_circle(&mut circle, ACCENT);
            draw_label(&mut label, &format_label(BADGE_MAX), WHITE);
            let outside = label
                .as_chunks::<4>()
                .0
                .iter()
                .zip(circle.as_chunks::<4>().0)
                .filter(|(glyph, disc)| glyph[3] != 0 && disc[3] == 0)
                .count();
            assert_eq!(outside, 0);
        }

        #[test]
        fn the_tile_is_sixteen_square_rgba_with_transparent_corners() {
            let image = render_overlay_tile(5);
            assert_eq!((image.width(), image.height()), (16, 16));
            assert_eq!(image.rgba().len(), 16 * 16 * 4);
            assert_eq!(&image.rgba()[0..4], &[0, 0, 0, 0]);
            let disc = ((2 * 16 + 8) * 4) as usize;
            assert_eq!(&image.rgba()[disc..disc + 4], &ACCENT);
            let digit = ((8 * 16 + 8) * 4) as usize;
            assert_eq!(&image.rgba()[digit..digit + 4], &WHITE);
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;
    use zbus::Variant;

    /// Docks find the app by the desktop entry that its package installs, which
    /// Tauri names after the product.
    const DESKTOP_ENTRY_URI: &str = "application://PRism.desktop";
    const INTERFACE: &str = "com.canonical.Unity.LauncherEntry";
    const SIGNAL: &str = "Update";

    pub(super) fn emit_launcher_update(count: i64) -> zbus::Result<()> {
        let path = launcher_object_path(DESKTOP_ENTRY_URI);
        let mut props: HashMap<&str, Variant<'_>> = HashMap::new();
        props.insert("count", Variant::I64(count));
        props.insert("count-visible", Variant::Bool(count > 0));
        zbus::block_on(async {
            let connection = zbus::Connection::session().await?;
            connection
                .emit_signal(
                    None::<&str>,
                    path.as_str(),
                    INTERFACE,
                    SIGNAL,
                    &(DESKTOP_ENTRY_URI, props),
                )
                .await
        })
    }

    fn launcher_object_path(uri: &str) -> String {
        let id = crc32fast::hash(uri.as_bytes());
        format!("/com/canonical/unity/launcherentry/{id}")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_desktop_entry_is_the_one_the_package_installs() {
            let config: serde_json::Value =
                serde_json::from_str(include_str!("../tauri.conf.json")).expect("valid JSON");
            let name = config["productName"].as_str().expect("a product name");
            assert_eq!(DESKTOP_ENTRY_URI, format!("application://{name}.desktop"));
        }

        #[test]
        fn the_launcher_path_is_derived_from_the_desktop_entry() {
            let path = launcher_object_path(DESKTOP_ENTRY_URI);
            let suffix = path
                .strip_prefix("/com/canonical/unity/launcherentry/")
                .expect("the path sits under the Unity prefix");
            assert!(suffix.parse::<u32>().is_ok(), "{suffix}");
        }

        #[test]
        fn different_desktop_entries_have_different_paths() {
            assert_ne!(
                launcher_object_path("application://a.desktop"),
                launcher_object_path("application://b.desktop")
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_clamped_between_zero_and_the_cap() {
        assert_eq!(clamped(-4), 0);
        assert_eq!(clamped(0), 0);
        assert_eq!(clamped(BADGE_MAX + 1), BADGE_MAX);
        assert_eq!(clamped(7), 7);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn zero_clears_the_dock_badge() {
        assert_eq!(badge_number(0), None);
        assert_eq!(badge_number(7), Some(7));
    }
}
