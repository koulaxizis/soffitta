# Soffitta Junk cleaner

Frees up space by deleting files your computer does not need: temporary files, thumbnails, crash
reports, graphics and browser caches, and the trash. You see what it found and its size first; nothing
is deleted until you press **Clean selected** and then **Yes, delete**.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Cleaner-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Cleaner-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ (Intel and Apple silicon) | `Soffitta-Cleaner-<version>-macos-universal.zip` | Unzip, then right-click the app → **Open** (unsigned). Emptying the Trash needs Full Disk Access. |

## What it cleans

Only these folders of the signed-in user, never personal folders (Documents, Desktop, Downloads,
Pictures…), never the registry, never anything that needs administrator rights.

| Category | Ticked at first | Windows | Linux | macOS | Only files older than |
|---|---|---|---|---|---|
| Temporary files | yes | `%TEMP%` | `$TMPDIR` or `/tmp` (own files only) | `$TMPDIR` | 1 day |
| Thumbnails | yes | `thumbcache_*.db`, `iconcache_*.db` in Explorer's folder | `~/.cache/thumbnails` | – | – |
| Trash / Recycle Bin | no | Recycle Bin (Windows API) | `~/.local/share/Trash` | `~/.Trash` | – |
| Crash reports | yes | `CrashDumps`, `WER\ReportArchive` | – | `~/Library/Logs/DiagnosticReports` | 7 days |
| Old logs | no | – | – | `~/Library/Logs` | 30 days |
| Graphics caches | no | `D3DSCache`, NVIDIA/AMD `DXCache` | Mesa and NVIDIA shader caches | – | 7 days |
| Browser cache | no | Edge, Chrome, Firefox cache folders | same | same | only while that browser is closed |

Rules, in `src-tauri/src/lib.rs`: the window sends only category names; the folders are built in Rust.
Clean deletes only files that the last check listed and that are still plain files and old enough.
Symlinks, junctions and other disks are never followed. Files in use are skipped and counted.
The same list is shared with orOS (`Claude/Κοινό/shared/soffitta-oros/native-clean.md`).

Settings (language, ticked categories, the last clean) are kept in `soffitta-cleaner.json` next to the app file.

## Build

```
npm ci
npx tauri dev                 # run
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge
to `main`. The "Release round" (`.github/workflows/release-round.yml`, with the shared `app.yml`) builds all
three files, waits for one Approve on GitHub, then publishes the GitHub Release `cleaner-vX.Y.Z` with
`SHA256SUMS.txt`, once per version. Pull requests only build (`.github/workflows/cleaner.yml`).

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.5.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.4.0 (2026-12-24)
- **Chains**: the Soffitta Hub (1.1.0 or newer) can now run this tool as a step of a chain, for example clean up, click for 10 minutes, then sleep. It ticks the categories chosen in the chain, checks, and waits for you: **Clean and continue**, **Skip** or **Stop chain**. Nothing is deleted without that click, and Enter never deletes.
- While it is a chain step, a strip at the top names the chain and has **Stop chain**; the values of the step do not replace your own settings. Opened by hand, the tool works as before.

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- After the check, «Clean selected» is no longer focused, so a stray Enter does nothing.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- An ⓘ next to each kind of file explains in one line what it is and why it is safe to clean.
- A bar shows the free space on the disk, and how much it grows once the selection is cleaned.

### 1.1.0 (2026-12-20)
- Under the total: when you last cleaned, how much it freed, and how much in total so far.

### 1.0.0 (2026-12-19)
- First version: seven categories, check first, then clean only what you tick, with a confirmation.
- Browser caches only for closed browsers; files in use are skipped and counted.
- Portable settings file next to the app. English and Greek; light and dark follow the system.
