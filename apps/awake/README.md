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

### 1.5.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.4.0 (2026-12-24)
- **Chains**: the Soffitta Hub (1.1.0 or newer) can now run this tool as a step of a chain, for example clean up, click for 10 minutes, then sleep. It keeps the computer awake for the minutes set in the chain, with what is chosen here (screen, or computer only).
- While it is a chain step, a strip at the top names the chain and has **Stop chain**; the values of the step do not replace your own settings. Opened by hand, the tool works as before.

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.3.0 (2026-12-22)
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Only while plugged in**: when the laptop goes on battery, the computer may sleep again; when it is plugged back in, it is kept awake again.

### 1.1.0 (2026-12-20)
- Tray icon: one click turns it on or off (on Linux through its small menu), with Open and Quit.
- The time left shows in the tray tooltip, and next to the icon on macOS and many Linux panels.
- While it is on, closing the window keeps it going in the tray.

### 1.0.0 (2026-12-19)
- First version: screen and computer, or computer only; 30 min to 4 h or until stopped.
