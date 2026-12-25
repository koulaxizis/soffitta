# Soffitta Auto-clicker

Clicks for you at a set pace. Left or right button, single or double click, until you stop it or a
set number of times, where the pointer is or at a fixed point you pick.
**F6** (or another key from F1–F12 that you choose in the window) starts and stops it from any program. While it clicks, **Esc** stops it from any program too (Esc goes back to the other programs as soon as it stops).
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Clicker-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64, X11) | `Soffitta-Clicker-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. Works on X11 sessions; Wayland does not let apps click for you. |
| macOS 11+ | `Soffitta-Clicker-<version>-macos-universal.zip` | Unzip, right-click → **Open**. Allow it once in System Settings → Privacy & Security → Accessibility. |

## How it works

1. Set the pace (every N seconds, from 0.02 s), the button, how many times and where.
2. Press **Start**: it counts 3, 2, 1 so you can move the pointer, then clicks.
3. Press **F6** anywhere, or **Stop**, to stop. F6 also starts it at once with the same settings.

Limits are enforced in Rust: at most 50 clicks a second, at most 1,000,000 clicks a run.
The auto-clicker is a Soffitta-only tool; orOS does not include it.

Settings are kept in `soffitta-clicker.json` next to the app file.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/clicker.yml` (with the shared `app.yml`) publishes `clicker-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.5.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.4.0 (2026-12-24)
- **Chains**: the Soffitta Hub (1.1.0 or newer) can now run this tool as a step of a chain, for example clean up, click for 10 minutes, then sleep. It clicks with the settings chosen here for the minutes set in the chain. Stop, F6 or Esc stop the whole chain.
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
- While it clicks, the window shows the clicks so far and the time; in count mode also how many are left.
- The start/stop key can be any of F1–F12 (F6 by default). Esc still always stops it.

### 1.1.0 (2026-12-20)
- Esc stops the clicking from any program, not only from its own window. Esc is only taken while it clicks.

### 1.0.0 (2026-12-19)
- First version: pace, left/right, single/double, count or until stopped, pointer or fixed point, F6.
