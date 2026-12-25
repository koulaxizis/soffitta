//! Soffitta PDF tools: pictures into one PDF, several PDFs into one, and a PDF split into pages.
//! All on this computer. The original files are only read; the result is a new file.

mod settings;

use image::{ImageDecoder, ImageReader};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};
use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const MAX_FILES: usize = 500;
/// A4 in points (1/72 inch), and a 10 mm margin.
const A4: (f64, f64) = (595.28, 841.89);
const MARGIN: f64 = 28.35;

#[derive(serde::Serialize, Clone, Debug)]
struct FileInfo {
    path: String,
    name: String,
    size: f64,
    /// PDFs: the number of pages (0 for pictures).
    pages: u32,
    /// Empty, or why it cannot be used: "protected", "broken", "kind".
    problem: String,
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

fn is_picture(p: &Path) -> bool {
    ["jpg", "jpeg", "png", "webp", "gif", "bmp", "tif", "tiff"].contains(&ext(p).as_str())
}

/// Opens a PDF; one locked with an open password is refused (owner-only locks are lifted).
fn open_pdf(p: &Path) -> Result<Document, String> {
    let mut doc = Document::load(p).map_err(|_| "broken".to_string())?;
    if doc.is_encrypted() && doc.decrypt("").is_err() {
        return Err("protected".into());
    }
    doc.trailer.remove(b"Encrypt");
    Ok(doc)
}

fn describe(p: &Path, want_pdf: bool) -> FileInfo {
    let mut f = FileInfo {
        path: p.to_string_lossy().into_owned(),
        name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        size: std::fs::metadata(p).map(|m| m.len() as f64).unwrap_or(0.0),
        pages: 0,
        problem: String::new(),
    };
    if !p.is_file() {
        f.problem = "kind".into();
    } else if want_pdf {
        if ext(p) != "pdf" {
            f.problem = "kind".into();
        } else {
            match open_pdf(p) {
                Ok(d) => f.pages = d.get_pages().len() as u32,
                Err(e) => f.problem = e,
            }
        }
    } else if !is_picture(p) {
        f.problem = "kind".into();
    }
    f
}

/// `kind`: "pdf" or "image".
#[tauri::command]
async fn describe_paths(paths: Vec<String>, kind: String) -> Vec<FileInfo> {
    let pdf = kind == "pdf";
    paths.iter().take(MAX_FILES).map(|p| describe(Path::new(p), pdf)).collect()
}

#[tauri::command]
async fn pick(app: AppHandle, kind: String, many: bool) -> Vec<FileInfo> {
    let pdf = kind == "pdf";
    let d = app.dialog().file();
    let d = if pdf {
        d.add_filter("PDF", &["pdf"])
    } else {
        d.add_filter("Images", &["jpg", "jpeg", "png", "webp", "gif", "bmp", "tif", "tiff"])
    };
    let picked: Vec<PathBuf> = if many {
        d.blocking_pick_files().unwrap_or_default().into_iter().filter_map(|f| f.into_path().ok()).collect()
    } else {
        d.blocking_pick_file().and_then(|f| f.into_path().ok()).into_iter().collect()
    };
    picked.iter().map(|p| describe(p, pdf)).collect()
}

// ---------- pictures → PDF ----------

struct Picture {
    width: u32,
    height: u32,
    /// "DeviceRGB" or "DeviceGray".
    space: &'static str,
    /// "DCTDecode" (JPEG bytes as they are) or "FlateDecode".
    filter: &'static str,
    data: Vec<u8>,
}

fn deflate(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(raw).map_err(|e| e.to_string())?;
    z.finish().map_err(|e| e.to_string())
}

/// "Smaller, for email": longest side at most this many pixels, JPEG at this quality.
const SMALL_SIDE: u32 = 1600;
const SMALL_QUALITY: u8 = 72;

/// A JPEG in RGB or grey and upright goes in unchanged (no quality loss); anything else is
/// decoded, turned upright, put on white (no transparency in the page) and stored losslessly.
/// With `small`, every picture is made at most 1600 px on its longest side and stored as JPEG.
fn load_picture(p: &Path, small: bool) -> Result<Picture, String> {
    let reader = ImageReader::open(p).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?;
    let is_jpeg = reader.format() == Some(image::ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let original = decoder.original_color_type();
    let (w, h) = decoder.dimensions();
    if !small && is_jpeg && orientation == image::metadata::Orientation::NoTransforms {
        let space = match original {
            image::ExtendedColorType::Rgb8 => Some("DeviceRGB"),
            image::ExtendedColorType::L8 => Some("DeviceGray"),
            _ => None,
        };
        if let Some(space) = space {
            let data = std::fs::read(p).map_err(|e| e.to_string())?;
            return Ok(Picture { width: w, height: h, space, filter: "DCTDecode", data });
        }
    }
    let mut img = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    img.apply_orientation(orientation);
    if small && img.width().max(img.height()) > SMALL_SIDE {
        img = img.resize(SMALL_SIDE, SMALL_SIDE, image::imageops::FilterType::Triangle);
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for px in rgba.pixels() {
        let a = px[3] as u32;
        for c in 0..3 {
            rgb.push(((px[c] as u32 * a + 255 * (255 - a)) / 255) as u8);
        }
    }
    if small {
        let mut data = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, SMALL_QUALITY)
            .encode(&rgb, w, h, image::ExtendedColorType::Rgb8)
            .map_err(|e| e.to_string())?;
        return Ok(Picture { width: w, height: h, space: "DeviceRGB", filter: "DCTDecode", data });
    }
    Ok(Picture { width: w, height: h, space: "DeviceRGB", filter: "FlateDecode", data: deflate(&rgb)? })
}

/// Page size and where the picture sits: (page w, page h, x, y, w, h) in points.
fn place(px_w: u32, px_h: u32, a4: bool) -> (f64, f64, f64, f64, f64, f64) {
    let (iw, ih) = (px_w.max(1) as f64, px_h.max(1) as f64);
    if !a4 {
        // The picture's own size, at 96 pixels per inch.
        let (w, h) = (iw * 0.75, ih * 0.75);
        return (w, h, 0.0, 0.0, w, h);
    }
    let (pw, ph) = if iw > ih { (A4.1, A4.0) } else { A4 };
    let k = ((pw - 2.0 * MARGIN) / iw).min((ph - 2.0 * MARGIN) / ih);
    let (w, h) = (iw * k, ih * k);
    (pw, ph, (pw - w) / 2.0, (ph - h) / 2.0, w, h)
}

fn pictures_to_pdf(paths: &[PathBuf], a4: bool, small: bool) -> Result<Document, String> {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();
    for p in paths {
        let pic = load_picture(p, small).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut idict = dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => pic.width as i64,
            "Height" => pic.height as i64,
            "ColorSpace" => pic.space,
            "BitsPerComponent" => 8,
            "Filter" => pic.filter,
        };
        idict.set("Length", pic.data.len() as i64);
        let img_id = doc.add_object(Stream::new(idict, pic.data));
        let (pw, ph, x, y, w, h) = place(pic.width, pic.height, a4);
        let content = format!("q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /Im1 Do Q");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(pw), Object::Real(ph)],
            "Contents" => content_id,
            "Resources" => dictionary! { "XObject" => dictionary! { "Im1" => img_id } },
        });
        kids.push(Object::Reference(page_id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }));
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    Ok(doc)
}

// ---------- merge ----------

/// A page's value for `key`, looked up through its parents (MediaBox and the like inherit).
fn inherited(doc: &Document, page: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current = page;
    let mut seen = HashSet::new();
    while seen.insert(current) {
        let node = doc.get_dictionary(current).ok()?;
        if let Ok(v) = node.get(key) {
            if !matches!(doc.dereference(v), Ok((_, Object::Null)) | Err(_)) {
                return Some(v.clone());
            }
        }
        current = node.get(b"Parent").ok()?.as_reference().ok()?;
    }
    None
}

/// Copies inherited attributes onto each page, so it keeps them in a new page tree.
fn settle_pages(doc: &mut Document) {
    for id in doc.get_pages().into_values() {
        let Ok(mut page) = doc.get_dictionary(id).cloned() else { continue };
        let media = inherited(doc, id, b"MediaBox").unwrap_or_else(|| vec![0.into(), 0.into(), 595.into(), 842.into()].into());
        page.set("MediaBox", media.clone());
        if let Some(c) = inherited(doc, id, b"CropBox") {
            page.set("CropBox", c);
        }
        page.set("Resources", inherited(doc, id, b"Resources").unwrap_or_else(|| Object::Dictionary(Dictionary::new())));
        if let Some(r) = inherited(doc, id, b"Rotate") {
            page.set("Rotate", r);
        }
        doc.objects.insert(id, Object::Dictionary(page));
    }
}

/// A quarter turn the window asked for: 0, 90, 180 or 270 (clockwise), anything else is refused.
fn turn(deg: i64) -> Result<i64, String> {
    if [0, 90, 180, 270].contains(&deg) {
        Ok(deg)
    } else {
        Err("bad rotation".into())
    }
}

/// Turns pages clockwise by `deg`, added to what they already have (/Rotate, inherited too).
/// `which`: page numbers from 1, or None for every page.
fn rotate_pages(doc: &mut Document, deg: i64, which: Option<&[u32]>) {
    if deg == 0 {
        return;
    }
    for (n, id) in doc.get_pages() {
        if which.map(|w| !w.contains(&n)).unwrap_or(false) {
            continue;
        }
        let now = inherited(doc, id, b"Rotate").and_then(|o| o.as_i64().ok()).unwrap_or(0);
        if let Ok(page) = doc.get_dictionary_mut(id) {
            page.set("Rotate", (now + deg).rem_euclid(360));
        }
    }
}

/// One turn per file (missing ones are 0), each checked.
fn turns(rotations: Option<Vec<i64>>, n: usize) -> Result<Vec<i64>, String> {
    let r = rotations.unwrap_or_default();
    (0..n).map(|i| turn(r.get(i).copied().unwrap_or(0))).collect()
}

fn merge(docs: Vec<Document>) -> Result<Document, String> {
    let mut max_id = 1;
    let mut pages: Vec<(ObjectId, Dictionary)> = Vec::new();
    let mut objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    for mut doc in docs {
        settle_pages(&mut doc);
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;
        for id in doc.get_pages().into_values() {
            if let Ok(d) = doc.get_dictionary(id) {
                pages.push((id, d.clone()));
            }
        }
        objects.extend(doc.objects);
    }
    if pages.is_empty() {
        return Err("no pages".into());
    }
    let mut out = Document::with_version("1.7");
    for (id, obj) in objects {
        match obj.type_name().unwrap_or(b"") {
            b"Catalog" | b"Pages" | b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                out.objects.insert(id, obj);
            }
        }
    }
    let pages_id = (max_id, 0);
    let catalog_id = (max_id + 1, 0);
    out.max_id = max_id + 1;
    let kids: Vec<Object> = pages.iter().map(|(id, _)| Object::Reference(*id)).collect();
    let count = pages.len() as i64;
    for (id, mut d) in pages {
        d.set("Parent", pages_id);
        out.objects.insert(id, Object::Dictionary(d));
    }
    out.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }));
    out.objects.insert(catalog_id, Object::Dictionary(dictionary! { "Type" => "Catalog", "Pages" => pages_id }));
    out.trailer.set("Root", catalog_id);
    out.renumber_objects();
    Ok(out)
}

// ---------- split ----------

/// "1-3, 5, 8-" → the page numbers (1-based, in order, no doubles), within 1..=total.
fn parse_ranges(text: &str, total: u32) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for part in text.split([',', ';', ' ']).map(str::trim).filter(|s| !s.is_empty()) {
        let (a, b) = match part.split_once(['-', '–']) {
            Some((a, b)) => {
                let a: u32 = if a.trim().is_empty() { 1 } else { a.trim().parse().map_err(|_| part.to_string())? };
                let b: u32 = if b.trim().is_empty() { total } else { b.trim().parse().map_err(|_| part.to_string())? };
                (a, b)
            }
            None => {
                let n: u32 = part.parse().map_err(|_| part.to_string())?;
                (n, n)
            }
        };
        if a == 0 || b == 0 || a > total || b > total || a > b {
            return Err(part.to_string());
        }
        for n in a..=b {
            if seen.insert(n) {
                out.push(n);
            }
        }
    }
    if out.is_empty() {
        return Err(String::new());
    }
    Ok(out)
}

/// A copy of `doc` with only `keep` (1-based) pages.
fn only_pages(doc: &Document, keep: &[u32]) -> Document {
    let mut d = doc.clone();
    let total = d.get_pages().len() as u32;
    let keep: HashSet<u32> = keep.iter().copied().collect();
    let drop: Vec<u32> = (1..=total).filter(|n| !keep.contains(n)).collect();
    if !drop.is_empty() {
        d.delete_pages(&drop);
    }
    d.prune_objects();
    d
}

fn save(doc: &mut Document, path: &Path) -> Result<(), String> {
    doc.compress();
    // Write next to it first, then move into place: a failed save never leaves half a file.
    let tmp = path.with_extension("pdf.part");
    doc.save(&tmp).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

fn ask_save(app: &AppHandle, name: &str) -> Option<PathBuf> {
    let base: String = name.chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(80).collect();
    let file = format!("{}.pdf", if base.trim().is_empty() { "document" } else { base.trim() });
    let mut p = app.dialog().file().add_filter("PDF", &["pdf"]).set_file_name(&file).blocking_save_file()?.into_path().ok()?;
    if ext(&p) != "pdf" {
        p.set_extension("pdf");
    }
    Some(p)
}

#[derive(serde::Serialize)]
struct Done {
    path: String,
    files: u32,
    pages: u32,
}

/// Pictures → one PDF. Returns None when the person cancels.
#[tauri::command]
async fn make_from_pictures(
    app: AppHandle,
    paths: Vec<String>,
    a4: bool,
    small: Option<bool>,
    name: String,
    rotations: Option<Vec<i64>>,
) -> Result<Option<Done>, String> {
    let paths: Vec<PathBuf> = paths.iter().take(MAX_FILES).map(PathBuf::from).collect();
    if paths.is_empty() {
        return Err("nothing".into());
    }
    let turns = turns(rotations, paths.len())?;
    let Some(out) = ask_save(&app, &name) else { return Ok(None) };
    if paths.iter().any(|p| *p == out) {
        return Err("same".into());
    }
    let mut doc = pictures_to_pdf(&paths, a4, small.unwrap_or(false))?;
    for (i, deg) in turns.iter().enumerate() {
        rotate_pages(&mut doc, *deg, Some(&[i as u32 + 1]));
    }
    save(&mut doc, &out)?;
    Ok(Some(Done { path: out.to_string_lossy().into_owned(), files: 1, pages: paths.len() as u32 }))
}

#[tauri::command]
async fn merge_pdfs(app: AppHandle, paths: Vec<String>, name: String, rotations: Option<Vec<i64>>) -> Result<Option<Done>, String> {
    let paths: Vec<PathBuf> = paths.iter().take(MAX_FILES).map(PathBuf::from).collect();
    if paths.len() < 2 {
        return Err("nothing".into());
    }
    let turns = turns(rotations, paths.len())?;
    let Some(out) = ask_save(&app, &name) else { return Ok(None) };
    if paths.iter().any(|p| *p == out) {
        return Err("same".into());
    }
    let mut docs = paths.iter().map(|p| open_pdf(p).map_err(|e| format!("{}: {e}", p.display()))).collect::<Result<Vec<_>, _>>()?;
    for (d, deg) in docs.iter_mut().zip(&turns) {
        rotate_pages(d, *deg, None);
    }
    let mut doc = merge(docs)?;
    let pages = doc.get_pages().len() as u32;
    save(&mut doc, &out)?;
    Ok(Some(Done { path: out.to_string_lossy().into_owned(), files: 1, pages }))
}

/// `ranges` empty: every page as its own file, in a folder the person picks. Otherwise the
/// chosen pages, in that order, in one new PDF.
#[tauri::command]
async fn split_pdf(app: AppHandle, path: String, ranges: String, rotation: Option<i64>) -> Result<Option<Done>, String> {
    let src = PathBuf::from(&path);
    let mut doc = open_pdf(&src)?;
    // The new files are turned; the original file is never changed.
    rotate_pages(&mut doc, turn(rotation.unwrap_or(0))?, None);
    let total = doc.get_pages().len() as u32;
    let stem = src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "document".into());
    if ranges.trim().is_empty() {
        let Some(dir) = app.dialog().file().blocking_pick_folder().and_then(|f| f.into_path().ok()) else { return Ok(None) };
        let width = total.to_string().len().max(2);
        for n in 1..=total {
            let mut one = only_pages(&doc, &[n]);
            save(&mut one, &dir.join(format!("{stem}-{n:0width$}.pdf")))?;
        }
        return Ok(Some(Done { path: dir.join(format!("{stem}-{:0width$}.pdf", 1)).to_string_lossy().into_owned(), files: total, pages: total }));
    }
    let keep = parse_ranges(&ranges, total).map_err(|bad| format!("range:{bad}"))?;
    let Some(out) = ask_save(&app, &format!("{stem} ({})", ranges.trim())) else { return Ok(None) };
    if out == src {
        return Err("same".into());
    }
    let mut part = only_pages(&doc, &keep);
    // delete_pages keeps the original order; put pages in the order asked for.
    reorder(&mut part, &keep);
    save(&mut part, &out)?;
    Ok(Some(Done { path: out.to_string_lossy().into_owned(), files: 1, pages: keep.len() as u32 }))
}

/// Puts the kept pages (numbered as in the original) in the order of `wanted`.
fn reorder(doc: &mut Document, wanted: &[u32]) {
    let mut sorted = wanted.to_vec();
    sorted.sort_unstable();
    if sorted == wanted {
        return;
    }
    let ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    // ids[i] is the page that was sorted[i] in the original.
    let order: Vec<Object> = wanted
        .iter()
        .filter_map(|n| sorted.iter().position(|s| s == n).map(|i| Object::Reference(ids[i])))
        .collect();
    let Ok(root) = doc.catalog().and_then(|c| c.get(b"Pages")).and_then(Object::as_reference) else { return };
    settle_pages(doc);
    for id in &ids {
        if let Ok(p) = doc.get_dictionary_mut(*id) {
            p.set("Parent", root);
        }
    }
    if let Ok(pages) = doc.get_dictionary_mut(root) {
        pages.set("Kids", order);
        pages.set("Count", wanted.len() as i64);
    }
}

#[tauri::command]
fn reveal(app: AppHandle, path: String) -> Result<(), String> {
    app.opener().reveal_item_in_dir(PathBuf::from(path)).map_err(|e| e.to_string())
}

mod window;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            window::setup(app.handle(), settings::settings_path());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            window::win_ready,
            window::win_zoom,
            window::win_theme,
            window::report_problem,
            describe_paths,
            pick,
            make_from_pictures,
            merge_pdfs,
            split_pdf,
            reveal,
            settings::load_settings,
            settings::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Soffitta PDF tools");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("soffitta-pdf-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// SOFFITTA_KEEP=1 keeps the files, to open them in a PDF viewer.
    fn done(d: &Path) {
        if std::env::var_os("SOFFITTA_KEEP").is_none() {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    fn picture(dir: &Path, name: &str, w: u32, h: u32, shade: u8) -> PathBuf {
        let p = dir.join(name);
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([shade, 100, 200]));
        img.save(&p).unwrap();
        p
    }

    /// A PDF with `n` pages made from pictures of different widths (page n is 100+n px wide).
    fn pdf_with(dir: &Path, name: &str, n: u32) -> PathBuf {
        let pics: Vec<PathBuf> = (1..=n).map(|i| picture(dir, &format!("{name}-{i}.png"), 100 + i, 50, i as u8)).collect();
        let mut doc = pictures_to_pdf(&pics, false, false).unwrap();
        let p = dir.join(format!("{name}.pdf"));
        save(&mut doc, &p).unwrap();
        p
    }

    fn widths(p: &Path) -> Vec<f64> {
        let doc = Document::load(p).unwrap();
        doc.get_pages()
            .values()
            .map(|id| {
                let mb = doc.get_dictionary(*id).unwrap().get(b"MediaBox").unwrap().as_array().unwrap().clone();
                mb[2].as_float().unwrap() as f64
            })
            .collect()
    }

    #[test]
    fn pictures_become_pages() {
        let d = tmp("pics");
        let a = picture(&d, "a.png", 400, 300, 10);
        let b = picture(&d, "b.jpg", 300, 600, 20);
        let mut doc = pictures_to_pdf(&[a, b], true, false).unwrap();
        let out = d.join("out.pdf");
        save(&mut doc, &out).unwrap();
        let back = Document::load(&out).unwrap();
        assert_eq!(back.get_pages().len(), 2);
        // Wide picture → landscape A4, tall → portrait.
        let w = widths(&out);
        assert!((w[0] - A4.1).abs() < 0.5 && (w[1] - A4.0).abs() < 0.5, "{w:?}");
        assert!(!d.join("out.pdf.part").exists());
        done(&d);
    }

    #[test]
    fn jpeg_goes_in_unchanged() {
        let d = tmp("jpeg");
        let j = picture(&d, "x.jpg", 64, 48, 5);
        let pic = load_picture(&j, false).unwrap();
        assert_eq!(pic.filter, "DCTDecode");
        assert_eq!(pic.data, std::fs::read(&j).unwrap());
        let p = picture(&d, "x.png", 64, 48, 5);
        assert_eq!(load_picture(&p, false).unwrap().filter, "FlateDecode");
        done(&d);
    }

    #[test]
    fn small_makes_every_picture_a_smaller_jpeg() {
        let d = tmp("small");
        let big = picture(&d, "big.png", 3200, 1200, 9);
        let pic = load_picture(&big, true).unwrap();
        assert_eq!((pic.filter, pic.width, pic.height), ("DCTDecode", 1600, 600));
        let little = picture(&d, "little.jpg", 400, 300, 9);
        assert_eq!(load_picture(&little, true).unwrap().width, 400);
        // a photo-like (noisy) picture gets much smaller
        let noisy = d.join("noisy.png");
        let mut seed = 0x2545_f491_u32;
        image::RgbImage::from_fn(2400, 1800, |_, _| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let [a, b, c, _] = seed.to_le_bytes();
            image::Rgb([a, b, c])
        })
        .save(&noisy)
        .unwrap();
        let (fa, fb) = (d.join("a.pdf"), d.join("b.pdf"));
        save(&mut pictures_to_pdf(&[noisy.clone()], true, false).unwrap(), &fa).unwrap();
        save(&mut pictures_to_pdf(&[noisy], true, true).unwrap(), &fb).unwrap();
        let (a, b) = (std::fs::metadata(&fa).unwrap().len(), std::fs::metadata(&fb).unwrap().len());
        assert!(b * 2 < a, "{a} {b}");
        done(&d);
    }

    #[test]
    fn merge_keeps_order_and_pages() {
        let d = tmp("merge");
        let a = pdf_with(&d, "a", 2);
        let b = pdf_with(&d, "b", 3);
        let mut m = merge(vec![open_pdf(&b).unwrap(), open_pdf(&a).unwrap()]).unwrap();
        let out = d.join("m.pdf");
        save(&mut m, &out).unwrap();
        assert_eq!(widths(&out), vec![75.75, 76.5, 77.25, 75.75, 76.5]);
        done(&d);
    }

    fn rotations(p: &Path) -> Vec<i64> {
        let doc = Document::load(p).unwrap();
        doc.get_pages().into_values().map(|id| inherited(&doc, id, b"Rotate").and_then(|o| o.as_i64().ok()).unwrap_or(0)).collect()
    }

    #[test]
    fn pages_turn_by_quarters_only() {
        let d = tmp("rotate");
        let a = pdf_with(&d, "a", 3);
        let mut doc = open_pdf(&a).unwrap();
        rotate_pages(&mut doc, 90, Some(&[2]));
        rotate_pages(&mut doc, 270, None);
        let out = d.join("r.pdf");
        save(&mut doc, &out).unwrap();
        assert_eq!(rotations(&out), vec![270, 0, 270]);
        assert!(turn(45).is_err());
        assert_eq!(turns(Some(vec![90]), 3).unwrap(), vec![90, 0, 0]);
        assert!(turns(Some(vec![1]), 1).is_err());
        done(&d);
    }

    #[test]
    fn split_and_reorder() {
        let d = tmp("split");
        let a = pdf_with(&d, "a", 5);
        let doc = open_pdf(&a).unwrap();
        let keep = parse_ranges("4, 1-2", 5).unwrap();
        assert_eq!(keep, vec![4, 1, 2]);
        let mut part = only_pages(&doc, &keep);
        reorder(&mut part, &keep);
        let out = d.join("p.pdf");
        save(&mut part, &out).unwrap();
        assert_eq!(widths(&out), vec![78.0, 75.75, 76.5]);
        let mut one = only_pages(&doc, &[3]);
        let o1 = d.join("one.pdf");
        save(&mut one, &o1).unwrap();
        assert_eq!(widths(&o1), vec![77.25]);
        assert!(std::fs::metadata(&o1).unwrap().len() < std::fs::metadata(&a).unwrap().len());
        done(&d);
    }

    #[test]
    fn ranges() {
        assert_eq!(parse_ranges("1-3,5", 10).unwrap(), vec![1, 2, 3, 5]);
        assert_eq!(parse_ranges("8-", 10).unwrap(), vec![8, 9, 10]);
        assert_eq!(parse_ranges("-2 2 2", 10).unwrap(), vec![1, 2]);
        assert_eq!(parse_ranges("3–4", 10).unwrap(), vec![3, 4]);
        assert!(parse_ranges("0", 10).is_err());
        assert!(parse_ranges("11", 10).is_err());
        assert!(parse_ranges("5-2", 10).is_err());
        assert!(parse_ranges("abc", 10).is_err());
        assert!(parse_ranges("", 10).is_err());
    }

    #[test]
    fn describes_files() {
        let d = tmp("describe");
        let a = pdf_with(&d, "a", 3);
        assert_eq!(describe(&a, true).pages, 3);
        let junk = d.join("junk.pdf");
        std::fs::write(&junk, b"not a pdf").unwrap();
        assert_eq!(describe(&junk, true).problem, "broken");
        assert_eq!(describe(&d.join("a-1.png"), true).problem, "kind");
        assert_eq!(describe(&d.join("a-1.png"), false).problem, "");
        done(&d);
    }
}
