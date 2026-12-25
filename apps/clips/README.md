# Soffitta Clipboard history

Keeps the last texts you copied, so you can paste an earlier one again. Press Ctrl+Alt+V, pick it, done. Kept in memory only and gone when you quit (except what you pin); pause it before copying anything private.

History lives in memory only: nothing is written to disk, and it is gone when you quit. Up to 10–200 texts (no images), up to 100 KB each; the same text copied again moves to the top. **Ctrl+Alt+V** (Ctrl+Option+V on a Mac) shows the window; click an entry to copy it back, then paste. **Search** filters as you type. **☆ Pin** keeps a text you use often at the top: pinned texts are never dropped, survive **Clear all**, and are the only texts saved (up to 20, in the settings file next to the app) so they are back next time; **★** unpins and removes it from the file. **Pause** stops recording, for passwords. Copies that password managers mark as private are skipped on Windows and macOS. On Windows, copies made by the app itself are kept out of Windows clipboard history. Closing the window keeps it in the tray; **Quit** is in the tray menu.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Clips-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Clips-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Clips-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings (language, list size, pinned texts) are kept in `soffitta-clips.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/clips.yml` (with the shared `app.yml`) publishes `clips-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Fixed on Windows: passwords copied from Soffitta Password generator (and others marked to stay out of history) are no longer kept.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- After Ctrl+Alt+V, the keys **1–9** paste-pick a text at once (Alt+1–9 while you search). Each of the first nine shows its number.

### 1.1.0 (2026-12-20)
- **Pin** (☆/★): pinned texts stay on top, are never dropped and survive **Clear all**. Up to 20 are saved in the settings file, so they come back next time; nothing else is ever saved.
- macOS: copies that password managers mark as private (concealed) are no longer kept, as on Windows.

### 1.0.0 (2026-12-19)
- First version.
