# Soffitta Keep awake

Stops the computer from going to sleep, and if you want the screen from turning off, for 30 minutes,
1, 2 or 4 hours, or until you stop it.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

**Tray icon**: one click turns it on (with your last choice) or off. On Linux the click opens a small menu
with the same switch. Hover for the time left; on macOS and many Linux panels it also shows next to the
icon (for example *42′*). While it is on, closing the window keeps it going in the tray; **Quit** in the
tray menu ends it.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Awake-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Awake-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Awake-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

## How it holds the computer awake

It never changes your power plan or settings. Each hold ends with the app, even if it crashes:

| OS | How |
|---|---|
| Windows | `SetThreadExecutionState` from a thread that lives while it is on |
| macOS | `caffeinate -i [-d] -w <app pid>` |
| Linux | logind `Inhibit` (sleep, or idle and sleep) and `org.freedesktop.ScreenSaver.Inhibit` for the screen. Some Wayland desktops ignore the screen part; the app then says so. |

A laptop still sleeps when you close the lid. Same spec as orOS: `Claude/Κοινό/shared/soffitta-oros/native-keepawake.md`.

Settings are kept in `soffitta-awake.json` next to the app file.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/awake.yml` (with the shared `app.yml`) publishes `awake-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.2.0 (2026-12-21)
- **Only while plugged in**: when the laptop goes on battery, the computer may sleep again; when it is plugged back in, it is kept awake again.

### 1.1.0 (2026-12-20)
- Tray icon: one click turns it on or off (on Linux through its small menu), with Open and Quit.
- The time left shows in the tray tooltip, and next to the icon on macOS and many Linux panels.
- While it is on, closing the window keeps it going in the tray.

### 1.0.0 (2026-12-19)
- First version: screen and computer, or computer only; 30 min to 4 h or until stopped.
