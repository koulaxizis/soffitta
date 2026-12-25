# Soffitta Password generator

Makes strong random passwords: pick the length and whether you want symbols, or no look-alike characters (I l 1 O 0) for passwords you will type by hand. Copy clears the clipboard after 30 seconds. Nothing is stored or sent anywhere.

Pick the **length** (8–64) and whether you want **symbols** and **No look-alikes** (leaves out I l 1 O 0 and the like, for passwords typed by hand). Every chosen kind of character appears at least once. Shows how strong it is in plain words. Randomness is the system's secure generator (`crypto.getRandomValues`, no modulo bias). **Copy** clears the clipboard after 30 s if it still holds the password, and marks it so clipboard history and cloud clipboard skip it where the system allows. Nothing is stored; only your choices are kept in the settings file.

**Words** makes a passphrase that is easier to remember and type, such as `Oxidize-ample-tusk7-slogan-reopen-viper`: 4–10 random words (6 by default) from the EFF Large Wordlist (7776 words, about 12.9 bits each), optionally **with a capital and a number**. Its strength is shown the same way.

The word list is `ui/words.js`: the [EFF Large Wordlist](https://www.eff.org/dice) by the Electronic Frontier Foundation, CC BY 3.0 US.

The generator is `ui/vendor/pass-core.js` (MIT), shared with orOS through `Claude/Κοινό/shared/soffitta-oros/`.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Password-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Password-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Password-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-pass.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/pass.yml` (with the shared `app.yml`) publishes `pass-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.1 (2026-12-23)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.3.0 (2026-12-22)
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **PIN** mode: 4–12 digits, never an easy one (1234, 1111, 1212, a year).
- **How strong is mine?**: a local check of a password you already have, with tips. It is not sent, saved or copied, and is cleared when the check closes.

### 1.1.0 (2026-12-20)
- **Words** mode: a passphrase of 4–10 random words that is easier to remember (EFF Large Wordlist, CC BY 3.0 US), optionally with a capital and a number, with the same strength meter.

### 1.0.0 (2026-12-19)
- First version.
