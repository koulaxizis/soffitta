# Soffitta System info

What computer is this? Model, system version, processor, memory, disks, screens and network address on one page. Copy or save as text, handy when you ask for help.

One page: computer name and user; system, version and kernel; maker and model; processor, cores and threads; memory; disks (size, free); screens; local IP addresses. **Copy for tech support** (all of it as plain text) or **Save .txt** (CRLF on Windows). **Hide personal details** leaves out the computer name, the user name (also inside disk paths) and the IP addresses, in the window, the copy and the file; the choice is remembered. Read only: it changes nothing and sends nothing.

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-SysInfo-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-SysInfo-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-SysInfo-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-sysinfo.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/sysinfo.yml` (with the shared `app.yml`) publishes `sysinfo-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.2.0 (2026-12-21)
- On laptops, a **Battery** section: charge now, health (how much it holds compared with when it was new) and charge cycles, where the system tells them.

### 1.1.0 (2026-12-20)
- **Hide personal details**: one tick leaves out the computer name, the user name (also inside paths) and the IP addresses, in the window, the copy and the saved file.
- The copy button is now **Copy for tech support**.

### 1.0.0 (2026-12-19)
- First version.
