# Soffitta QR code

Makes a QR code for a link, any text or your Wi-Fi, so guests join with their phone camera. Save as PNG or SVG for print, or copy.

**Link or text**, **Wi-Fi** (network name, password, WPA/WEP/none, hidden network) or **Contact** (name, phone, email, company: a vCard that phone cameras offer to save as a new contact, handy on a business card or a shop window). The code updates as you type. **Save PNG** (large, for print), **Save SVG** (sharp at any size) or **Copy** the picture. Error correction M with a quiet margin, so it scans from paper and screens.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-QR-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-QR-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-QR-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-qr.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/qr.yml` (with the shared `app.yml`) publishes `qr-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). QR reading: [rqrr](https://github.com/WanzenBug/rqrr) (MIT or Apache-2.0). Code: MIT.

## Changelog

### 1.4.0 (2026-12-24)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.3.0 (2026-12-22)
- The dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.
- Drag a picture onto the window to read the QR code in it. A picture that could not be saved or copied now says so.
- The window opens without a white flash, in the light or dark look of your system.
- It comes back at the size and place you left it, and stays on screen if that screen is gone.
- **Ctrl +** / **Ctrl −** make the text bigger or smaller (80–150 %), **Ctrl 0** resets it; the size is kept.
- Works fully from the keyboard: Tab reaches every button and shows where you are; Enter runs the main button, Esc cancels.
- Error messages say in plain words what to do next, with a **Report a problem** link that opens a new GitHub issue with the tool, its version and the system (no file paths, nothing sent until you send it).

### 1.2.0 (2026-12-21)
- **Print a Wi‑Fi card** (A6): network name, password and the code on one card for the fridge or the front desk.
- **Read a QR code from a picture**: a photo or a screenshot; Wi‑Fi and contact codes fill their own form. Reading uses rqrr (MIT/Apache-2.0).

### 1.1.0 (2026-12-20)
- **Contact**: a QR code with a name, phone, email and company (vCard); phone cameras offer to save it as a new contact.

### 1.0.0 (2026-12-19)
- First version.
