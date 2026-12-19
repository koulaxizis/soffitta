//! A picture of one screen, per system:
//! - Windows: GDI (BitBlt) of the monitor's rectangle.
//! - macOS: the system's `screencapture` (asks once for Screen Recording permission).
//! - Linux: X11 GetImage; on Wayland (or if X11 fails) the desktop's screenshot portal.

/// RGBA pixels, row by row.
pub struct Shot {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Shot {
    /// A part of the picture (clamped to it), in pixels.
    #[allow(dead_code)]
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Option<Shot> {
        let x = x.min(self.width);
        let y = y.min(self.height);
        let w = w.min(self.width - x);
        let h = h.min(self.height - y);
        if w == 0 || h == 0 {
            return None;
        }
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * self.width + x) * 4) as usize;
            rgba.extend_from_slice(&self.rgba[start..start + (w * 4) as usize]);
        }
        Some(Shot { width: w, height: h, rgba })
    }

    #[allow(dead_code)]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = ((y * self.width + x) * 4) as usize;
        Some([self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]])
    }
}

/// Where a screen is: in physical pixels and in logical points.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub lx: f64,
    pub ly: f64,
    pub lw: f64,
    pub lh: f64,
}

/// 4 bytes a pixel in blue, green, red, (unused) order → RGBA, opaque.
#[allow(dead_code)]
fn bgrx_to_rgba(mut px: Vec<u8>) -> Vec<u8> {
    for p in px.chunks_exact_mut(4) {
        p.swap(0, 2);
        p[3] = 255;
    }
    px
}

#[cfg(windows)]
pub fn capture(a: Area) -> Result<Shot, String> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
    };
    let (w, h) = (a.w as i32, a.h as i32);
    if w <= 0 || h <= 0 {
        return Err("empty screen".into());
    }
    unsafe {
        let screen = GetDC(null_mut());
        if screen.is_null() {
            return Err("no screen".into());
        }
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp);
        let ok = BitBlt(mem, 0, 0, w, h, screen, a.x, a.y, SRCCOPY | CAPTUREBLT);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h; // top row first
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut px = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(mem, bmp, 0, h as u32, px.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        ReleaseDC(null_mut(), screen);
        if ok == 0 || lines == 0 {
            return Err("capture failed".into());
        }
        Ok(Shot { width: a.w, height: a.h, rgba: bgrx_to_rgba(px) })
    }
}

#[cfg(target_os = "macos")]
pub fn capture(a: Area) -> Result<Shot, String> {
    let file = std::env::temp_dir().join(format!("soffitta-shot-{}.png", std::process::id()));
    let rect = format!("{},{},{},{}", a.lx.round(), a.ly.round(), a.lw.round(), a.lh.round());
    let status = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-t", "png", "-R", &rect])
        .arg(&file)
        .status()
        .map_err(|e| e.to_string())?;
    let read = image::open(&file);
    let _ = std::fs::remove_file(&file);
    if !status.success() {
        return Err("permission".into());
    }
    let img = read.map_err(|_| "permission".to_string())?.to_rgba8();
    Ok(Shot { width: img.width(), height: img.height(), rgba: img.into_raw() })
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn capture(a: Area) -> Result<Shot, String> {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    if !wayland {
        if let Ok(s) = x11(a) {
            return Ok(s);
        }
    }
    let full = portal()?;
    // The portal gives the whole desktop; keep this screen when the numbers fit.
    if a.x >= 0 && a.y >= 0 && (a.x as u32 + a.w) <= full.width && (a.y as u32 + a.h) <= full.height && (a.w, a.h) != (full.width, full.height) {
        if let Some(c) = full.crop(a.x as u32, a.y as u32, a.w, a.h) {
            return Ok(c);
        }
    }
    Ok(full)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn x11(a: Area) -> Result<Shot, String> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};
    let (conn, n) = x11rb::connect(None).map_err(|e| e.to_string())?;
    let screen = &conn.setup().roots[n];
    if screen.root_depth < 24 {
        return Err("depth".into());
    }
    let img = conn
        .get_image(ImageFormat::Z_PIXMAP, screen.root, a.x as i16, a.y as i16, a.w as u16, a.h as u16, !0)
        .map_err(|e| e.to_string())?
        .reply()
        .map_err(|e| e.to_string())?;
    if img.data.len() != (a.w * a.h * 4) as usize {
        return Err("format".into());
    }
    Ok(Shot { width: a.w, height: a.h, rgba: bgrx_to_rgba(img.data) })
}

/// org.freedesktop.portal.Screenshot: the desktop saves a PNG and tells where; it is read and
/// then deleted, so no file is left behind.
#[cfg(all(unix, not(target_os = "macos")))]
fn portal() -> Result<Shot, String> {
    use std::collections::HashMap;
    use zbus::zvariant::{OwnedValue, Value};
    let conn = zbus::blocking::Connection::session().map_err(|e| e.to_string())?;
    let token = format!("soffitta{}", std::process::id());
    let sender = conn.unique_name().map(|n| n.trim_start_matches(':').replace('.', "_")).ok_or("no bus name")?;
    let path = format!("/org/freedesktop/portal/desktop/request/{sender}/{token}");
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.portal.Request")
        .map_err(|e| e.to_string())?
        .member("Response")
        .map_err(|e| e.to_string())?
        .path(path.as_str())
        .map_err(|e| e.to_string())?
        .build();
    let mut answers = zbus::blocking::MessageIterator::for_match_rule(rule, &conn, Some(4)).map_err(|e| e.to_string())?;
    let mut opts: HashMap<&str, Value> = HashMap::new();
    opts.insert("handle_token", Value::from(token.as_str()));
    opts.insert("interactive", Value::from(false));
    conn.call_method(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        Some("org.freedesktop.portal.Screenshot"),
        "Screenshot",
        &("", opts),
    )
    .map_err(|e| e.to_string())?;
    let msg = answers.next().ok_or("no answer")?.map_err(|e| e.to_string())?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = msg.body().deserialize().map_err(|e| e.to_string())?;
    if code != 0 {
        return Err("cancelled".into());
    }
    let uri: String = results.get("uri").and_then(|v| String::try_from(v.clone()).ok()).ok_or("no picture")?;
    let file = std::path::PathBuf::from(
        percent_encoding::percent_decode_str(uri.trim_start_matches("file://")).decode_utf8_lossy().into_owned(),
    );
    let img = image::open(&file).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&file);
    let img = img?.to_rgba8();
    Ok(Shot { width: img.width(), height: img.height(), rgba: img.into_raw() })
}
