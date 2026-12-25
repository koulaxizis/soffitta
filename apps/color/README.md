# Soffitta Colour picker

Picks any colour on the screen with a magnifier and copies it as HEX, RGB or HSL. Keeps your last 12 colours.

**Take a colour from the screen** hides the window and shows a magnifier over the screen under the pointer; click to take the colour, or move one pixel at a time with the **arrow keys** (Shift: ten) and press **Enter**; **Esc** or right-click cancels. HEX is copied at once; RGB and HSL have their own **Copy**. Under the codes, the colour is shown as text on white and on black with its contrast ratio (WCAG; 4.5:1 or more reads well). The last 12 colours are kept in the settings file.

Screen capture is native per system: GDI on Windows, `screencapture` on macOS (asks for **Screen Recording** permission the first time), X11 on Linux, and the desktop portal on Wayland (the system may ask to share the screen).

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Color-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Color-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Color-<version>-macos-universal.zip` | Unzip, right-click → **Open**. Allow **Screen Recording** in System Settings → Privacy & Security, then open it again. |

Settings, if any, are kept in `soffitta-color.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/color.yml` (with the shared `app.yml`) publishes `color-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Fixed on Windows: the frozen screen came up black and closed by itself, so no colour could be picked.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- Five shades of the picked colour, two darker and two lighter; click one to copy its HEX.

### 1.1.0 (2026-12-20)
- Arrow keys move the magnifier one pixel at a time (Shift: ten), Enter takes the colour.
- Contrast of the colour as text on white and on black (WCAG ratio), with a small sample.

### 1.0.0 (2026-12-19)
- First version.
