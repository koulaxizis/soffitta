# Soffitta Focus timer

Work for 25 minutes, rest for 5, again (Pomodoro), or pick your own lengths. A soft sound tells you when; it keeps running in the tray.

Parts of **focus** (15/25/45/50 min) and **break** (5/10/15/20 min); after 4 focus parts comes a long break (15 min). **Start / Pause / Skip / Reset**. A soft chime (can be turned off) and the window comes forward when a part ends; with **Start the next part by itself** the next one begins on its own. Closing the window keeps it counting in the tray. Choices are kept in the settings file.

The timing logic is `ui/vendor/focus-core.js` (MIT), shared with orOS.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Focus-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Focus-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Focus-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-focus.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/focus.yml` (with the shared `app.yml`) publishes `focus-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.0.0 (2026-12-19)
- First version.
