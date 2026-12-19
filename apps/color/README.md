# Soffitta Colour picker

Picks any colour on the screen with a magnifier and copies it as HEX, RGB or HSL. Keeps your last 12 colours.

**Take a colour from the screen** hides the window and shows a magnifier over the screen under the pointer; click to take the colour, **Esc** or right-click to cancel. HEX is copied at once; RGB and HSL have their own **Copy**. The last 12 colours are kept in the settings file.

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

### 1.0.0 (2026-12-19)
- First version.
