# Shared window files

The same three files are in every tool. Change them here, then copy them into each tool
(byte-identical), so all tools behave the same:

| File | Copied to | What it does |
|---|---|---|
| `window.rs` | `apps/<tool>/src-tauri/src/window.rs` | Shows the window only once the page is drawn (no white flash, system light/dark background); restores its size and place (only if still on a screen) and the text size; "Report a problem" opens a prefilled GitHub issue (tool, version, system, the message without paths). Kept under `"window"` in the tool's settings file next to the app. |
| `win.js` | `apps/<tool>/ui/win.js` | Ctrl + / Ctrl − / Ctrl 0 text size (80–150 %); Enter clicks the visible `[data-main]` button, Esc the visible `[data-esc]` one; the "Report a problem" link under each visible `.error` (not when it has `data-noreport`); a dashed outline while files are dragged over a `<body data-drop>`. |
| `win.css` | `apps/<tool>/ui/win.css` | Focus outlines, the report link, the drop outline. |

Each tool's `lib.rs` declares `mod window;`, calls `window::setup(app.handle(), settings_path())` in
`setup`, registers `window::win_ready`, `window::win_zoom`, `window::win_theme` and `window::report_problem`, and saves its
settings through `window::carry` so the page never overwrites the `"window"` part. Its
`tauri.conf.json` main window has `"visible": false` (the window shows itself when ready, or after 3 s).
