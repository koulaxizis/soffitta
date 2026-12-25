# Soffitta Simple backup

Copies your folders to a USB stick or a second disk.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Backup-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Backup-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Backup-<version>-macos-universal.zip` | Unzip, right-click → **Open**. macOS may ask once for access to Documents or a removable volume. |

## How it works

1. **What to keep safe**: add one or more folders.
2. **Where**: pick the USB stick or disk. Everything goes into a `Soffitta Backup` folder there.
3. **How**:
   - **Copy (changes only)**: a normal folder you can open, `Soffitta Backup/<folder name>/`. Each run copies
     only new or changed files (size or modified time). Files you deleted from the source stay in the copy.
   - **Zip with date**: `Soffitta Backup/<folder name> 2026-12-19_2000.zip` each run; keeps the last N (default 5)
     and deletes only its own older zips. **Restore** unpacks a zip into a new folder next to it and opens it;
     it never overwrites anything.
4. Optional: **Every day at HH:MM**, while the app is open (once a day, at or after that time).

A line shows the last backup (for example *Last backup: yesterday 21:00, OK*). While the app is open, it
notices when the backup disk is plugged in and offers **Back up now** in a yellow box.

Safety (in `src-tauri/src/lib.rs`, with tests): sources are only read, never changed; symlinks are not
followed; the destination may not be inside a source or the other way round; files are written under a
temporary name and renamed when complete.

Settings (folders, destination, mode, daily time, last backup) are kept in `soffitta-backup.json` next to the app file.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/backup.yml` (with the shared `app.yml`) publishes `backup-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.5.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.4.0 (2026-12-24)
- **Chains**: the Soffitta Hub (1.1.0 or newer) can now run this tool as a step of a chain, for example clean up, click for 10 minutes, then sleep. It runs the backup set up here, once; the chain goes on when it is done.
- While it is a chain step, a strip at the top names the chain and has **Stop chain**. Opened by hand, the tool works as before.

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.3.0 (2026-12-22)
- Two zips made within the same minute no longer replace each other (the second is named «… -2»).
- Drag folders onto the window to add them to what is kept safe.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Skip temporary files** (on by default): caches, node_modules, Thumbs.db, .DS_Store, half-downloaded files and the like are left out.
- Every copy is checked after it is made (each file read back and compared; a ZIP fully read); the last line says «checked ✓». Old ZIPs are only removed after the new one checks out.

### 1.1.0 (2026-12-20)
- A line with the last backup and whether it went well, e.g. *Last backup: yesterday 21:00, OK*.
- When the backup disk is plugged in while the app is open, a yellow box offers **Back up now** and the app asks for attention.

### 1.0.0 (2026-12-19)
- First version: copy (changes only) or dated zips with keep-last-N, restore to a new folder, daily time.
