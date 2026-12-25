# Soffitta Batch rename

Renames the files of a folder at once (all of them, or only the ones you tick):
- **Numbers**: a name you choose plus 01, 02, 03… (in the order the files are listed).
- **Date**: the date the photo was taken (EXIF), else a date in the file name, else the date it was changed;
  before the name or instead of it, with or without the time.
- **Replace**: change a word or part of the name.

You see every new name as you type, before anything changes, and a tick box on each line (with **All** /
**None**) decides which files change. Clashes are marked and nothing existing is overwritten.
**Undo last rename** puts the last batch back, even after you close and open the app again (the list is kept
in the settings file; the app opens that folder at start). Folders, hidden files and links are left alone.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Rename-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Rename-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Rename-<version>-macos-universal.zip` | Unzip, right-click → **Open**. macOS may ask for access to folders. |

The date rules match orOS's rename-by-date (`Claude/Κοινό/shared/soffitta-oros/`), so both give the same names.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/rename.yml` (with the shared `app.yml`) publishes `rename-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Drag a folder onto the window to open it (a dropped file opens its folder).
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- A fourth way, **Tidy up**: lower case or Every Word, spaces to dashes, no accents, Greek to Latin letters (greeklish). Preview first, as always.

### 1.1.0 (2026-12-20)
- A tick box on every line of the preview, with **All** / **None**: only the ticked files are renamed, and numbering counts only them.
- **Undo last rename** survives a restart: the last batch is kept in the settings file and its folder opens at start.

### 1.0.0 (2026-12-19)
- First version: numbers, photo date (EXIF), find and replace, live preview, safe two-step rename, Undo.
