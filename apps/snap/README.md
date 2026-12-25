# Soffitta Screenshot

Captures a part of the screen or all of it, then lets you add arrows and boxes and blur what should stay hidden. Save as PNG or copy, ready to paste.

**New screenshot** (with a 0/3/5/10 s delay) hides the window; drag over an area, or click once for the whole screen; **Esc** cancels. Then mark it: **Arrow**, **Box**, **Blur** (pixelates what must not be read), in red, lemon or cobalt; **Undo**. **Save PNG** or **Copy** (Ctrl+S, Ctrl+C, Ctrl+Z work too). Blur is burnt into the saved picture.

**Copy it at once** (on by default) puts every new screenshot on the clipboard as soon as it is taken, so you can paste it straight away; after marking it, press **Copy** again. **Ctrl+Alt+S** (Ctrl+Option+S on a Mac) starts a new screenshot from any program, even with the window hidden; then drag for an area or click for the whole screen. If another program owns that key, the button still works.

Screen capture is native per system: GDI on Windows, `screencapture` on macOS (asks for **Screen Recording** permission the first time), X11 on Linux, and the desktop portal on Wayland.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Snap-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Snap-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Snap-<version>-macos-universal.zip` | Unzip, right-click → **Open**. Allow **Screen Recording** in System Settings → Privacy & Security, then open it again. |

Settings, if any, are kept in `soffitta-snap.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/snap.yml` (with the shared `app.yml`) publishes `snap-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Fixed on Windows: the frozen screen came up black and closed by itself, so nothing was captured.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- Two new marks: **Text** (click, type, Enter) and numbered **Steps** ① ② ③ that count up by themselves.

### 1.1.0 (2026-12-20)
- **Copy it at once**: each new screenshot goes to the clipboard as soon as it is taken (on by default).
- **Ctrl+Alt+S** (Ctrl+Option+S on a Mac) takes a new screenshot from any program; drag for an area or click for the whole screen.

### 1.0.0 (2026-12-19)
- First version.
