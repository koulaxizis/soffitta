# Soffitta Shutdown timer

Shut down, restart or put the computer to sleep after a set number of minutes.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Shutdown-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. Needs the Microsoft Edge WebView2 runtime, which Windows 10/11 already has. |
| Linux (x86_64) | `Soffitta-Shutdown-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. Shutdown uses `systemctl`. |
| macOS 11+ (Intel and Apple silicon) | `Soffitta-Shutdown-<version>-macos-universal.zip` | Unzip, then right-click the app → **Open** (unsigned). Shut down/restart ask once for permission to control "System Events". |

## How it works

1. Pick **Shut down**, **Restart** or **Sleep**.
2. Set the minutes with − / + or a preset (15′, 30′, 1 h, 2 h).
3. Press **Start**. One minute before, the window comes to the front and stays on top, with a yellow box that counts the last seconds and a big **Cancel** button. You can also add 5 minutes.

Closing the window cancels the timer.

**Wake at…** (only with Sleep): turn the switch on and pick a time. The computer sleeps when the countdown ends
and wakes at that time (the first time after the sleep, at least one minute later; the app says "today" or "tomorrow").
- Windows: a wake timer of the app itself (`SetWaitableTimer`), no admin. Leave the app open; "Allow wake timers"
  must be on in Power Options. After the wake the screen is turned on and kept on for 5 minutes.
- macOS: `pmset schedule wake`, asked once with the system's admin password dialog at Start (and again if you cancel).
- Linux: `rtcwake -m no` through `pkexec` (password dialog of the system), then `systemctl suspend`.
- The app never types or stores a password. It does not power on a computer that is fully off (that is a BIOS/UEFI setting).

Settings (language, last action, minutes, wake switch and time) are kept in `soffitta-shutdown.json` next to the app file
(next to the `.exe`, the `.AppImage` or the `.app`). On a read-only folder nothing is remembered.

## Build

Tauri 2 (Rust + plain HTML/CSS/JS in `ui/`). The UI only keeps the timer; `src-tauri/src/lib.rs`
runs one of three fixed commands, so no text from the UI reaches a shell. `src-tauri/src/wake.rs` sets the wake time from checked numbers only.

```
npm ci
npx tauri dev                 # run
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge
to `main`. The "Release round" (`.github/workflows/release-round.yml`, with the shared `app.yml`) builds all
three files, waits for one Approve on GitHub, then publishes the GitHub Release `shutdown-vX.Y.Z` with
`SHA256SUMS.txt`, once per version. Pull requests only build (`.github/workflows/shutdown.yml`).

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.6.0 (2026-12-25)
- **Wake at…**: with **Sleep** you can also set a time when the computer wakes up by itself (e.g. 07:00). The screen turns on, stays on for a few minutes, and the app says "Good morning".
- On Windows no password is needed; leave the app open and keep wake timers allowed in Power Options. On macOS and Linux the system asks once for an admin password at Start, in its own window; the app never sees it.
- Your sign-in password after the wake stays as it is; whatever was running carries on behind the lock screen.
- Under the switch it says when it will wake ("today" or "tomorrow" at…), and so does the yellow chip during the countdown. The wake time must be at least one minute after the sleep, otherwise it means tomorrow.
- If the computer does not accept a wake time (some laptops with Modern Standby, for example), the switch is greyed out and says so.

### 1.5.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.4.0 (2026-12-24)
- **Chains**: the Soffitta Hub (1.1.0 or newer) can now run this tool as a step of a chain, for example clean up, click for 10 minutes, then sleep. It starts the countdown set in the chain (shut down, restart or sleep); Cancel works as always and stops the chain.
- While it is a chain step, a strip at the top names the chain and has **Stop chain**; the values of the step do not replace your own settings. Opened by hand, the tool works as before.

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **At…**: pick a clock time (for example 23:30) instead of a number of minutes; a time already past means tomorrow.

### 1.1.0 (2026-12-20)
- The last-minute warning is a yellow box with its own big **Cancel** button and a seconds countdown.
- In the last minute the window stays on top of other windows until you cancel, add time or the action runs.

### 1.0.0 (2026-12-19)
- First version: shut down / restart / sleep after N minutes, presets, +5 minutes, cancel.
- Window comes to the front one minute before the action.
- Portable settings file next to the app.
- English and Greek; light and dark follow the system.
