# Soffitta Secure delete

Deletes files and folders for good: overwrites them first, so recovery tools find nothing. Shows the list first and deletes only what you tick; refuses system folders and whole disks.

Drop files or folders, or **Choose files** / **Choose a folder**: you first get a list of everything inside, with a tick box each; nothing happens until you press **Delete forever** and confirm. Each file is overwritten with random data, shortened to zero, renamed and then deleted; links are deleted, never followed. It refuses whole disks, system folders, your home folder and its parents, mounted volumes, more than 50,000 files and itself, and says why. Progress and **Stop**.

**SSD and USB sticks** move data around on their own (wear levelling), so no app can promise every old copy is gone there; for a whole disk use full-disk encryption (BitLocker, FileVault, LUKS). The app tells you which case you are in, in a yellow box above the button and again in the confirmation: on Windows, macOS and Linux it checks the disk of the ticked items (SSD, USB stick or card, or a spinning hard disk); a network drive, or a disk it cannot tell, gets the warning anyway. Drop files or folders on the window, or choose them.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Shred-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Shred-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Shred-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-shred.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/shred.yml` (with the shared `app.yml`) publishes `shred-vX.Y.Z`.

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
- **Empty the Trash for good**: lists what is in the Trash (Recycle Bin) first; only the ticked items are overwritten and deleted, after the same confirmation. On a Mac this needs "Full Disk Access".

### 1.1.1 (2026-12-20)
- Windows now checks the disk too (SSD, USB stick or card, or hard disk), so the warning there is as exact as on Linux and macOS.

### 1.1.0 (2026-12-20)
- A clear yellow warning above the button and in the confirmation when the ticked items are on an SSD, a USB stick or a memory card (Linux and macOS check the disk; Windows always warns), and a calm note on a spinning hard disk.

### 1.0.0 (2026-12-19)
- First version.
