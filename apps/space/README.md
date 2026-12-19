# Soffitta Disk space

Shows what fills a folder or a disk: the biggest folders (go into any of them), the biggest files, and
duplicate files (1 MB and up, same SHA-256). **Show** opens the place in your file manager.
It deletes nothing: you decide what to remove, in your own file manager.
Portable: one file, no installer, no account, no tracking, works offline. English and Greek.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Space-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. |
| Linux (x86_64) | `Soffitta-Space-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ | `Soffitta-Space-<version>-macos-universal.zip` | Unzip, right-click → **Open**. macOS may ask for access to folders. |

Notes: symlinks and other disks are not followed. Bars use `share()` from orOS's shared
`space-core.js` (`ui/vendor/space-core.js`, MIT, from `Claude/Κοινό/shared/soffitta-oros/`), so both
show the same proportions.

## Build

```
npm ci
npx tauri dev
cargo test --manifest-path src-tauri/Cargo.toml
```

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge to
`main`; `.github/workflows/space.yml` (with the shared `app.yml`) publishes `space-vX.Y.Z`.

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.0.0 (2026-12-19)
- First version: folders by size with drill-down, biggest files, duplicates by SHA-256, Show in file manager.
