# Soffitta Disk space

Shows what fills a folder or a disk: the biggest folders (go into any of them), the biggest files, and
duplicate files (1 MB and up, same SHA-256). **Show** opens the place in your file manager.
A coloured bar shows the space by kind of file (videos, pictures, music, documents, archives, other),
from the file extension. It deletes nothing by itself: **To the Trash** on any row asks first, then moves
only that file or folder to the system Trash / Recycle Bin, where you can take it back. On macOS the
first time may ask to let it control Finder.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Space-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Space-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Space-<version>-macos-universal.zip` | Unzip, right-click → **Open**. macOS may ask for access to folders. |

Notes: symlinks and other disks are not followed. Bars use `share()` from orOS's shared
`space-core.js` (`ui/vendor/space-core.js`, MIT, from `Claude/Κοινό/shared/soffitta-oros/`), so both
show the same proportions.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/space.yml` (with the shared `app.yml`) publishes `space-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Fixed on Windows: paths no longer show `\\?\`.
- Drag a folder onto the window to check it.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Since last time**: for a folder scanned before, it says how much it grew or shrank, and which folders grew the most (▲/▼ next to them). Kept for up to 5 places in the settings file.

### 1.1.0 (2026-12-20)
- A coloured bar and legend: how much space videos, pictures, music, documents, archives and other files take.
- **To the Trash** on every row (folders, big files, duplicates): a yellow box asks first, then only that item goes to the system Trash / Recycle Bin, never a permanent delete. Totals update at once.

### 1.0.0 (2026-12-19)
- First version: folders by size with drill-down, biggest files, duplicates by SHA-256, Show in file manager.
