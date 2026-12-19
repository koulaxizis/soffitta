# Soffitta Clipboard history

Keeps the last texts you copied, so you can paste an earlier one again. Press Ctrl+Alt+V, pick it, done. Kept in memory only and gone when you quit; pause it before copying anything private.

History lives in memory only: nothing is written to disk, and it is gone when you quit. Up to 10–200 texts (no images), up to 100 KB each; the same text copied again moves to the top. **Ctrl+Alt+V** (Ctrl+Option+V on a Mac) shows the window; click an entry to copy it back, then paste. **Pause** stops recording, for passwords. On Windows, copies made by the app itself are kept out of Windows clipboard history. Closing the window keeps it in the tray; **Quit** is in the tray menu.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Clips-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Clips-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Clips-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-clips.json` next to the app.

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

### 1.0.0 (2026-12-19)
- First version.
