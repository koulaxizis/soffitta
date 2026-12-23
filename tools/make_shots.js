// Makes the site's tool pictures from each tool's own UI (apps/<id>/ui/index.html),
// in English and Greek, light and dark, at the tool's window size.
// Run: node tools/make_shots.js  (needs Playwright with Chromium; output: shots/<id>-<lang>-<theme>.png)
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');

const root = path.resolve(__dirname, '..');
const out = path.join(root, 'shots');
fs.mkdirSync(out, { recursive: true });

// Tauri is not there in a browser. Settings come back empty (defaults), lists come back empty,
// the Hub gets this site's catalog.json, other calls never answer, so each tool shows its first, empty screen.
const catalog = JSON.stringify(fs.readFileSync(path.join(root, 'catalog.json'), 'utf8'));
// Tools with their own preview data for a browser (made-up numbers): shown without the stand-in.
const ownPreview = ['cleaner', 'backup', 'rename', 'space'];

const stub = `window.__TAURI__ = {
  core: { invoke: (cmd) => {
    if (cmd === 'load_settings') return Promise.resolve({});
    if (['win_ready','win_zoom','save_settings','set_lang','set_max','tray_state'].includes(cmd)) return Promise.resolve(null);
    if (cmd === 'list') return Promise.resolve([]);
    if (cmd === 'get_settings') return Promise.resolve({});
    if (cmd === 'state') return Promise.resolve({ os: 'windows', installed: {}, hubVersion: '999.0.0', folder: 'Soffitta', canSelfUpdate: false });
    if (cmd === 'cached_catalog') return Promise.resolve(null);
    if (cmd === 'fetch_catalog') return Promise.resolve(${catalog});
    return new Promise(() => {});
  } },
  event: { listen: () => Promise.resolve(() => {}), emit: () => Promise.resolve() },
  window: { getCurrentWindow: () => ({ show(){}, setSize(){}, setPosition(){}, onMoved(){}, onResized(){}, onCloseRequested(){}, listen(){ return Promise.resolve(()=>{}); } }) },
  webviewWindow: { getCurrentWebviewWindow: () => ({ show(){}, listen(){ return Promise.resolve(()=>{}); } }) },
  dpi: {}, path: {}, opener: {}
};`;

(async () => {
  const only = process.argv.slice(2);
  const apps = fs.readdirSync(path.join(root, 'apps')).filter((id) =>
    fs.existsSync(path.join(root, 'apps', id, 'ui', 'index.html')) && (!only.length || only.includes(id)));
  const browser = await chromium.launch();
  for (const id of apps) {
    const conf = JSON.parse(fs.readFileSync(path.join(root, 'apps', id, 'src-tauri', 'tauri.conf.json'), 'utf8'));
    const w = (conf.app.windows && conf.app.windows[0]) || {};
    const width = w.width || 480, height = w.height || 700;
    for (const lang of ['en', 'el']) {
      for (const theme of ['light', 'dark']) {
        const ctx = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1, colorScheme: theme, bypassCSP: true, locale: lang === 'el' ? 'el-GR' : 'en-US' });
        if (!ownPreview.includes(id)) await ctx.addInitScript(stub);
        const page = await ctx.newPage();
        page.on('pageerror', () => {});
        await page.goto('file://' + path.join(root, 'apps', id, 'ui', 'index.html'));
        await page.waitForTimeout(700);
        await page.addStyleTag({ content: 'html,body{visibility:visible!important;opacity:1!important}*{transition:none!important;animation:none!important;caret-color:transparent!important}' });
        await page.waitForTimeout(100);
        await page.screenshot({ path: path.join(out, `${id}-${lang}-${theme}.png`) });
        await ctx.close();
      }
    }
    console.log('ok', id);
  }
  await browser.close();
})();
