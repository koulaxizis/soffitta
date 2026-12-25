# Soffitta Break reminder

Two gentle reminders, both off until you turn them on:
- **Rest your eyes (20-20-20)**: every 20 minutes of use, look at something about 6 metres away for 20 seconds.
- **Stand up**: every 30, 45 or 60 minutes of use.

Only the time you use the computer counts (keyboard or mouse in the last minute). A minute away rests your
eyes; five minutes away count as standing up. The reminder is a small card in the bottom corner that takes
no focus and blocks nothing: **Start, 20 s**, **Done**, **In 5 min** or **Skip**.
It waits while Windows says you are in a full-screen game or video, presenting, in Focus / quiet hours, or
locked; on macOS while a window of another app covers a whole display (a full-screen app, video or slides);
on Linux while the window in front is full screen (X11 and XWayland windows) or the screen is locked.
**Pause for 1 hour** (window or tray menu) holds every reminder for an hour, on every system; on Linux with
Wayland, a full-screen window of a Wayland-native app is not seen, so use the pause there.

It lives in the tray, next to the clock: closing the window keeps it running; **Quit** (window or tray) stops it.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Breaks-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Breaks-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. The idle time comes from GNOME or KDE; elsewhere all running time counts. |
| macOS 11+ | `Soffitta-Breaks-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

The timing rules are orOS's own `breaks-core.js` (`ui/vendor/`, MIT, unchanged, from
`Claude/Κοινό/shared/soffitta-oros/`), so orOS and this app behave the same.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/breaks.yml` (with the shared `app.yml`) publishes `breaks-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- «Show one now» keeps the card up until you answer it (it used to close by itself after a few seconds).

### 1.3.0 (2026-12-22)
- Fixed on Windows: the reminder card opened white and the app stopped responding.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Only** between two times and, if you like, **Mon–Fri**: outside working hours there are no reminders and the time does not count (overnight spans such as 22:00–06:00 work too).

### 1.1.1 (2026-12-20)
- macOS: no reminders while another app is full screen (a video, slides, a game), as on Windows and Linux.

### 1.1.0 (2026-12-20)
- **Pause for 1 hour**, in the window and in the tray menu, with a yellow *Paused until 15:30* line and **Resume reminders**.
- Linux: no reminders while the window in front is full screen (a video, a presentation, a game), as on Windows.
- The card's **Later** button now says what it does: **In 5 min**.

### 1.0.0 (2026-12-19)
- First version: eyes 20-20-20 and stand-up reminders by time in use, corner card, tray, quiet moments.
