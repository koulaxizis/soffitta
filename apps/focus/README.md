# Soffitta Focus timer

Work for 25 minutes, rest for 5, again (Pomodoro), or pick your own lengths. A soft sound tells you when; it keeps running in the tray.

Parts of **focus** (15/25/45/50 min) and **break** (5/10/15/20 min); after 4 focus parts comes a long break (15 min). **Start / Pause / Skip / Reset**. A short sound of your choice (**Chime**, **Bell** or **Soft**; you hear it when you choose it; can be turned off) and the window comes forward when a part ends; with **Start the next part by itself** the next one begins on its own. Closing the window keeps it counting in the tray. Under the clock, **Today: 4 rounds · 1 h 40′** counts the focus parts you finished today (skipped ones do not count); it starts again each day. Choices and today's count are kept in the settings file.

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

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.3.0 (2026-12-22)
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **What am I working on?**: one line under the clock, shown in the tray while you focus.
- Seven small bars show the minutes of focus for each of the last seven days.

### 1.1.0 (2026-12-20)
- **Today: 4 rounds · 1 h 40′** under the clock: finished focus parts of the day, kept in the settings file, new each day.
- Pick the end sound: **Chime**, **Bell** or **Soft** (you hear it when you pick it).

### 1.0.0 (2026-12-19)
- First version.
