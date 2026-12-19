# Soffitta Password generator

Makes strong random passwords: pick the length and whether you want symbols, or no look-alike characters (I l 1 O 0) for passwords you will type by hand. Copy clears the clipboard after 30 seconds. Nothing is stored or sent anywhere.

Pick the **length** (8–64) and whether you want **symbols** and **No look-alikes** (leaves out I l 1 O 0 and the like, for passwords typed by hand). Every chosen kind of character appears at least once. Shows how strong it is in plain words. Randomness is the system's secure generator (`crypto.getRandomValues`, no modulo bias). **Copy** clears the clipboard after 30 s if it still holds the password, and marks it so clipboard history and cloud clipboard skip it where the system allows. Nothing is stored; only your choices are kept in the settings file.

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

### 1.0.0 (2026-12-19)
- First version.
