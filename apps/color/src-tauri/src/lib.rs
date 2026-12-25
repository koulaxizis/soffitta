//! Soffitta Colour picker: take the colour of any point on the screen, as HEX, RGB and HSL,
//! with Copy. The screen is frozen in a picture first (see grab.rs), so the pointer can be
//! moved with a magnifier over it; nothing is recorded or kept.

mod capture;
mod grab;
mod settings;

use tauri::{AppHandle, Emitter};

/// The overlay's answer: the colour under the click.
#[tauri::command]
fn color_picked(app: AppHandle, r: u8, g: u8, b: u8, grab: tauri::State<'_, grab::Grab>) {
    grab::close_overlay(&app, &grab);
    let _ = app.emit_to("main", "picked", serde_json::json!({ "r": r, "g": g, "b": b }));
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(grab::Grab::default())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            grab::grab_start,
            grab::grab_frame,
            grab::grab_cancel,
            color_picked,
            settings::load_settings,
            settings::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta Colour picker");
}

#[cfg(test)]
mod tests {
    use super::capture::Shot;

    fn shot() -> Shot {
        // 3 × 2: red green blue / white black grey
        let px = [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 255], [0, 0, 0], [128, 128, 128]];
        Shot { width: 3, height: 2, rgba: px.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect() }
    }

    #[test]
    fn pixels_and_crops() {
        let s = shot();
        assert_eq!(s.pixel(2, 0), Some([0, 0, 255]));
        assert_eq!(s.pixel(2, 1), Some([128, 128, 128]));
        assert_eq!(s.pixel(3, 0), None);
        let c = s.crop(1, 0, 5, 5).unwrap();
        assert_eq!((c.width, c.height), (2, 2));
        assert_eq!(c.pixel(0, 1), Some([0, 0, 0]));
        assert!(s.crop(3, 0, 1, 1).is_none());
    }

    /// Needs a screen: `xvfb-run cargo test -- --ignored` on Linux.
    #[test]
    #[ignore]
    fn real_screen() {
        let a = super::capture::Area { x: 0, y: 0, w: 120, h: 80, lx: 0.0, ly: 0.0, lw: 120.0, lh: 80.0 };
        let s = super::capture::capture(a).unwrap();
        assert_eq!((s.width, s.height), (120, 80));
        assert_eq!(s.rgba.len(), 120 * 80 * 4);
        assert!(s.rgba.chunks(4).all(|p| p[3] == 255));
    }
}
