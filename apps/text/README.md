# Soffitta Clean text

Paste text from a PDF or an email and fix it with one click: extra spaces, broken lines, empty lines, UPPER / lower / Title case, accents off (Greek capitals done right). Counts words and characters.

Paste (or type) text, then one click each: **Extra spaces**, **Join lines** (lines broken in the middle of a sentence, as copied from a PDF or an email), **Empty lines**, **No accents**, **CAPITALS** (Greek capitals without accents, as they should be), **small**, **Every Word**, **Sentence**, **Greeklish** (Greek letters to Latin ones, close to ELOT 743: *Καλημέρα, ευχαριστώ* → *Kalimera, efcharisto*), **No emoji** (© ® ™ stay). **Undo** steps back; **Copy** copies plain text. Live counts of characters, words and lines, and about how long it takes to read. Up to 5 MB.

The text functions are `ui/vendor/text-core.js` (MIT), shared with orOS; Greeklish and No emoji live in `ui/app.js`.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Text-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Text-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Text-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-text.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/text.yml` (with the shared `app.yml`) publishes `text-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- The reading time shows only from about a minute of text (200 words) up.

### 1.3.0 (2026-12-22)
- Drag a plain-text file (.txt, .md, .csv) onto the window to open it. Text too long to paste now says so.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Find**: find and replace all (any case), with how many were found.
- **Sort A→Z** (Greek order, 2 before 10) and **Repeated lines** (each line once).

### 1.1.0 (2026-12-20)
- **Greeklish**: Greek letters to Latin ones, close to ELOT 743 (*Καλημέρα* → *Kalimera*, *ευχαριστώ* → *efcharisto*).
- **No emoji**: removes emoji and picture characters, keeps © ® ™.
- Reading time next to the word count.

### 1.0.0 (2026-12-19)
- First version.
