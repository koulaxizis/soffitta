# Soffitta Secure delete

Deletes files and folders for good: overwrites them first, so recovery tools find nothing. Shows the list first and deletes only what you tick; refuses system folders and whole disks.

Drop files or folders, or **Choose files** / **Choose a folder**: you first get a list of everything inside, with a tick box each; nothing happens until you press **Delete forever** and confirm. Each file is overwritten with random data, shortened to zero, renamed and then deleted; links are deleted, never followed. It refuses whole disks, system folders, your home folder and its parents, mounted volumes, more than 50,000 files and itself, and says why. Progress and **Stop**.

**SSD and USB sticks** move data around on their own (wear levelling), so no app can promise every old copy is gone there; for a whole disk use full-disk encryption (BitLocker, FileVault, LUKS).

Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Shred-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Shred-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Shred-<version>-macos-universal.zip` | Unzip, right-click → **Open**. |

Settings, if any, are kept in `soffitta-shred.json` next to the app.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/shred.yml` (with the shared `app.yml`) publishes `shred-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.0.0 (2026-12-19)
- First version.
