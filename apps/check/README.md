# Soffitta File check

Is the file you downloaded whole, and the right one? Drop it on the window (or **Choose a file**): its
**SHA-256** is worked out, with **Copy**. Paste the checksum from the download page under **Compare with**
and you get a clear answer: ✓ *Matches: this is the same file* or ✗ *Does not match: this is not the same file*.

The kind of a pasted checksum comes from its length: MD5, SHA-1, SHA-256 or SHA-512 (that one is then
worked out too). Plain hex, `sha256:` labels, `SHA256 (file) = …` and `sha256sum` lines (`hex  name`)
all work. A whole list also works: paste it, or **open a checksum file** such as `SHA256SUMS.txt`
(up to 1 MB), and the line for your file is found by its name. The answer is a big green ✓ or red ✗.
Big files show progress and can be stopped. The file is only read, never changed.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Check-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Check-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Check-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Reading and comparing a pasted checksum is orOS's own `hash-core.js` (`ui/vendor/`, MIT, unchanged, from
`Claude/Κοινό/shared/soffitta-oros/`), so orOS Files and this app answer the same. The hashing itself is
native Rust (`sha2`, `sha1`, `md-5`), in 8 MB parts.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/check.yml` (with the shared `app.yml`) publishes `check-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Check a whole folder**: every file in it against the folder's SHA256SUMS list, with ✓ or ✗ for each and a summary; files missing from the folder are shown too.
- **Make SHA256SUMS**: writes the list for a folder that has none (never over an existing file).

### 1.1.0 (2026-12-20)
- The answer is a big green ✓ or red ✗.
- Paste a whole checksum list, or open a file like `SHA256SUMS.txt`: the line for your file is found by its name (handy for Soffitta's own downloads).

### 1.0.0 (2026-12-19)
- First version: SHA-256 with Copy, compare with a pasted MD5 / SHA-1 / SHA-256 / SHA-512, progress and Stop.
