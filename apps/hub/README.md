# Soffitta Hub

One small app for all the Soffitta tools: download, update, open and remove any of them with one
click, and read what each one does and what changed (English and Greek).
Portable: one file, no installer, no account, no tracking.

| System | File | First run |
|---|---|---|
| Windows 10/11 | `Soffitta-Hub-<version>-windows-x64.exe` | SmartScreen may warn (unsigned): **More info → Run anyway**. Needs the Microsoft Edge WebView2 runtime, which Windows 10/11 already has. |
| Linux (x86_64) | `Soffitta-Hub-<version>-linux-x86_64.AppImage` | `chmod +x` the file, then run it. |
| macOS 11+ (Intel and Apple silicon) | `Soffitta-Hub-<version>-macos-universal.zip` | Unzip, then right-click the app → **Open** (unsigned). |

## How it works

- **The list.** The Hub reads `catalog.json` from soffitta.site (or, if that does not answer, the same
  file on raw.githubusercontent.com). It holds each tool's name, description and icon (from the
  homepage cards), the newest released version with its files and SHA-256, and the changelog
  (`README.md` → `## Changelog` in English, `CHANGELOG.el.md` in Greek). `tools/build_catalog.py`
  writes it and `.github/workflows/catalog.yml` keeps it current after every release. Only released
  versions are listed. The last list is kept, so the Hub also works offline.
- **Download and update.** Files come only from this repository's GitHub Releases; the Hub builds the
  address itself from the tool, version and file name. A file is kept only when its size and
  SHA-256 match; otherwise it is deleted and the page says so.
- **Where the tools go.** Into `Soffitta tools`, a folder next to the Hub (it can be changed in
  Settings). Each tool keeps one name across versions (`Soffitta-Shutdown.exe`,
  `Soffitta-Shutdown.AppImage`, `Soffitta Shutdown.app`), so its settings file and any shortcut keep
  working. `soffitta-hub-installed.json` in that folder records the versions.
- **Chains.** The Chains tab keeps steps that run one after the other (Junk cleaner, Simple backup,
  Auto-clicker, Keep awake, Wait, and Shut down / Restart / Sleep as the last step), in
  `soffitta-hub.json`. `src-tauri/src/chains.rs` checks every chain before it is saved and opens each
  tool with `--chain <file>`; the tool does the step in its own window, answers in `<file>.result`
  and closes (`chain.rs` / `chain.js`, the same in every such tool). Stop creates `<file>.stop`.
  The Junk cleaner always waits for the person's OK. Tools need 1.4.0 or newer.
- **A running tool.** On Windows the old file is moved aside and the new one put in its place, so an
  update works while the tool is open; the new version starts next time.
- **First-run warnings.** The Hub does not mark its downloads as coming from the internet, so the
  tools it gets open without the SmartScreen or Gatekeeper warning. Only the Hub itself shows it once.
- **Remove** asks first and deletes only the tool's file (and its desktop shortcut). Its settings file stays.
- **Desktop shortcut** (Settings, off at first): a shortcut for every tool you download.
- **Updating the Hub.** When a newer Hub is out, a button downloads it, checks it and puts it in
  place of this one, then restarts.
- **Privacy.** The only requests are the catalog and the files you ask for. Nothing about you is sent.

Settings (language, tools folder, look for updates at start, shortcuts) are kept in
`soffitta-hub.json` next to the Hub.

## Build and test

Tauri 2 (Rust + plain HTML/CSS/JS in `ui/`). `src-tauri/src/core.rs` is the engine without a window
(names, downloads with SHA-256, putting files in place, records, shortcuts); `lib.rs` hands it to the page.

```
npm ci
npx tauri dev                                   # run
cargo test --manifest-path src-tauri/Cargo.toml # the engine
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored real_release   # a real download from GitHub
node tests/ui_test.cjs                          # the page in Chromium with a stand-in backend
```

`SOFFITTA_HUB_CATALOG` and `SOFFITTA_HUB_RELEASES` point the Hub at another catalog and release server.

A new tool appears in the Hub by itself once it has a card on the homepage and a release (its
workflow calls the shared `app.yml`, so the release round picks it up). Every new version gets its lines in both
`README.md` (`## Changelog`) and `CHANGELOG.el.md`.

Releases: raise `version` in `src-tauri/tauri.conf.json` (and `Cargo.toml`, `package.json`) and merge
to `main`. The "Release round" (`.github/workflows/release-round.yml`, with the shared `app.yml`) builds all
three files, waits for one Approve on GitHub, then publishes the GitHub Release `hub-vX.Y.Z` with
`SHA256SUMS.txt`, once per version. Pull requests only build (`.github/workflows/hub.yml`).

Font: IBM Plex Sans (SIL Open Font License 1.1, `ui/fonts/OFL.txt`). Code: MIT.

## Changelog

### 1.2.0 (2026-12-25)
- A theme button next to the language button: **Automatic** (like the system), **Light** or **Dark**, one click each, kept for next time. It helps when the system's dark theme is not detected (for example with some Linux desktop themes).

### 1.1.0 (2026-12-24)
- **Chains** (new tab): steps that run one after the other, for example Junk cleaner → Auto-clicker for 10 minutes → Sleep in 60 minutes. Steps: Junk cleaner, Simple backup, Auto-clicker, Keep awake, Wait, and Shut down / Restart / Sleep as the last step. No "if", no branches.
- **Start** runs a chain while the Hub stays open; a big **Stop** is always there. If a step fails or is cancelled, the chain stops there and says why.
- The Junk cleaner always stops in its own window and waits for your OK before deleting anything.
- Chains are kept in `soffitta-hub.json` next to the Hub. The tools need version 1.4.0 or newer; the Hub says which ones to download or update.

### 1.0.1 (2026-12-22)
- The Hub's dark look is now a softer grey-blue ("steel") instead of deep navy, easier on the eyes.

### 1.0.0 (2026-12-21)
- First version: every Soffitta tool with its description and changelog, one-click download, update, open and remove.
- Each file is checked with SHA-256; tools go in a portable folder next to the Hub.
- Update all, search, Mine and Updates filters, desktop shortcuts (optional), offline list, self-update.
- English and Greek; light and dark follow the system.
