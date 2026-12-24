# Soffitta PDF tools

Turns photos and scans into one PDF, joins several PDFs into one, and takes out the pages you need. Everything happens on your computer; your files are never uploaded.

Three tabs. **Pictures → PDF**: JPG, PNG, WebP, GIF, BMP, TIFF in the order you set; A4 that turns with each picture, or each page the size of its picture. JPEGs go in as they are (no quality loss). **Join PDFs**: one after the other, in the order you set. **Split a PDF**: write the pages you want (`1-3, 5, 8-`) and save them as a new PDF. Originals are never changed; a new file is written next to them or where you choose. Password-protected PDFs are refused with a clear message.

Drag **⠿** to put the pictures or PDFs in another order (the ↑ ↓ buttons still work). **⟳** turns by a quarter each time: one page in **Pictures → PDF**, every page of that file in **Join PDFs** and in the new files of **Split a PDF**. Only the new PDF is turned (its pages get a `/Rotate`); originals stay as they are.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-PDF-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-PDF-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-PDF-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-pdf.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/pdf.yml` (with the shared `app.yml`) publishes `pdf-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- Pictures → PDF: **Smaller, for email** makes every picture at most 1600 px and stores it as JPEG, for a much smaller file.

### 1.1.0 (2026-12-20)
- Drag ⠿ to change the order of the pictures or PDFs.
- ⟳ turns a picture's page, or every page of a PDF, by a quarter (90°, 180°, 270°) in the new file; originals never change.

### 1.0.0 (2026-12-19)
- First version.
