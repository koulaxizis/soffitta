# Soffitta Image shrinker

Makes smaller copies of pictures, for e-mail, messages or the web:
- **Ready choices**: **For email** (1280, JPG 75, under 1 MB), **For the web** (1920, WebP 80) and
  **For printing** (as is, JPG 92, details kept). They only set the controls below, which you can still change.
- **Longest side** 1280, 1920 (default), 2560 or as is (never enlarged).
- **Format** JPG (default), WebP or PNG; **quality** 82 by default.
- **Under N MB** (optional): lowers the quality step by step, then the size, until it fits; if nothing fits, the smallest try is kept and you are told.
- **Remove hidden details** (on by default): the location (GPS), camera and other EXIF details are dropped.
  Untick it to keep them in JPG copies (the picture is turned upright and marked so).

Drop pictures or folders on the window, or **Choose pictures**. JPG, PNG, WebP, GIF (first frame), BMP and
AVIF; files over 200 MB are skipped. Each copy is saved next to its original as `Name (small).jpg`
(`Name (small) 2.jpg` if that is taken). **The originals never change**, and nothing leaves your computer.
At the end it says how much was saved, for example *12 pictures: from 48 MB to 6,1 MB (87% smaller)*.
Transparent parts become white in JPG.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Shrink-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Shrink-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Shrink-<version>-macos-universal.zip` | Unzip, right-click → **Open**. Where the system cannot make WebP, that choice is greyed out. |

The picture rules are orOS's own `shrink-core.js` (`ui/vendor/`, MIT, unchanged, from
`Claude/Κοινό/shared/soffitta-oros/`), so orOS's «Make smaller» and this app give the same results.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/shrink.yml` (with the shared `app.yml`) publishes `shrink-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.3.0 (2026-12-22)
- Fixed on Windows: every picture said «could not open».
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **In a new folder "Small"**: the smaller copies go into a "Small" folder next to the originals instead of beside them.

### 1.1.0 (2026-12-20)
- Ready choices: **For email**, **For the web**, **For printing**; one click sets size, format, quality and details.
- The result says *from 48 MB to 6,1 MB (87% smaller)*.

### 1.0.0 (2026-12-19)
- First version: size, format, quality, under N MB, hidden details removed, drop folders, copies next to the originals.
