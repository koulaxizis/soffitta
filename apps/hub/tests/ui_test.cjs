// Runs the Hub page in Chromium against a stand-in backend and the real catalog.json.
// node tests/ui_test.cjs [--shots DIR]   (needs Playwright; no Tauri needed)
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const CATALOG = fs.readFileSync(path.join(ROOT, '..', '..', 'catalog.json'), 'utf8');
const shots = process.argv.includes('--shots') ? process.argv[process.argv.indexOf('--shots') + 1] : null;

// hubVersion 9.9.9: newer than any release, so the Hub's own update note stays out of these checks.
const STUB = `
window.__calls = [];
(() => {
  const listeners = {};
  const installed = { shutdown: { version: '1.0.0' }, cleaner: { version: '1.1.0' }, awake: { version: null } };
  let settings = { lang: 'el', checkOnStart: true, shortcuts: false };
  let chains = [];
  window.__installed = installed;
  window.HUB_LISTEN = (ev, fn) => { (listeners[ev] = listeners[ev] || []).push(fn); };
  const emit = (ev, payload) => (listeners[ev] || []).forEach((f) => f({ payload }));
  window.HUB_PREVIEW = async (cmd, args) => {
    window.__calls.push([cmd, args]);
    switch (cmd) {
      case 'get_settings': return settings;
      case 'save_settings': settings = Object.assign({}, settings, args); return null;
      case 'set_theme': settings = Object.assign({}, settings, { theme: args.theme }); return args.theme;
      case 'cached_catalog': return null;
      case 'fetch_catalog': return ${JSON.stringify(CATALOG)};
      case 'state': return { os: 'windows', hubVersion: '9.9.9', canSelfUpdate: true, toolsDir: 'C:\\\\Users\\\\me\\\\Soffitta tools', installed: JSON.parse(JSON.stringify(installed)) };
      case 'install': {
        const total = args.file.size;
        for (let i = 1; i <= 4; i++) { await new Promise((r) => setTimeout(r, 40)); emit('hub-progress', { id: args.id, done: Math.floor(total * i / 4), total }); }
        if (args.id === 'qr') throw 'sha256';
        installed[args.id] = { version: args.version }; return args.version;
      }
      case 'remove': delete installed[args.id]; return null;
      case 'get_chains': return chains;
      case 'save_chains': chains = JSON.parse(JSON.stringify(args.list)); return chains;
      case 'run_step': {
        await new Promise((r) => setTimeout(r, 150));
        if (args.id === 'cleaner') return { ok: true, stop: false, summary: 'bytes:2254857830' };
        if (args.id === 'clicker') return { ok: true, stop: false, summary: 'clicks:600' };
        return { ok: true, stop: false, summary: '' };
      }
      default: return null;
    }
  };
})();
`;

(async () => {
  const errors = [];
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 900, height: 760 }, deviceScaleFactor: shots ? 2 : 1, colorScheme: 'light' });
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
  await page.addInitScript(STUB);
  await page.goto('file://' + path.join(ROOT, 'ui', 'index.html'));
  await page.waitForSelector('.row');
  const ok = (cond, msg) => { if (!cond) { errors.push(msg); } };

  // Every text exists in both languages.
  const src = fs.readFileSync(path.join(ROOT, 'ui', 'hub.js'), 'utf8');
  const keyset = (s) => new Set([...s.matchAll(/^\s+(\w+):|,\s(\w+):/gm)].map((m) => m[1] || m[2]));
  const en = keyset(src.slice(src.indexOf('en: {'), src.indexOf('el: {')));
  const el = keyset(src.slice(src.indexOf('el: {'), src.indexOf('const $')));
  for (const k of en) ok(el.has(k), 'missing Greek text: ' + k);
  for (const k of el) ok(en.has(k), 'missing English text: ' + k);

  const rows = await page.$$eval('.row', (r) => r.length);
  ok(rows === 20, 'expected 20 rows, got ' + rows);
  const note = await page.textContent('.note');
  // The stand-in has shutdown 1.0.0, cleaner 1.1.0 and awake of unknown version: count from the real catalog.
  const cat = JSON.parse(CATALOG).tools;
  const vk = (v) => v.split('.').map(Number);
  const gt = (a, b) => { const x = vk(a), y = vk(b); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i]; return false; };
  const ver = (id) => cat.find((x) => x.id === id).version;
  const nUp = 1 + (gt(ver('shutdown'), '1.0.0') ? 1 : 0) + (gt(ver('cleaner'), '1.1.0') ? 1 : 0);
  ok(new RegExp(nUp + ' ενημερώσεις').test(note), 'update count note: ' + note);
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-list.png'), fullPage: true });

  // Filters and search.
  await page.click('.tab:nth-of-type(2)');
  ok((await page.$$eval('.row', (r) => r.length)) === 3, 'Mine shows 3');
  await page.click('.tab:nth-of-type(1)');
  await page.fill('.search', 'qr');
  ok((await page.$$eval('.row', (r) => r.length)) === 1, 'search finds QR');
  await page.fill('.search', '');

  // Tool page with changelog in Greek and "new" marks.
  await page.click('.row[data-id="shutdown"]');
  await page.waitForSelector('.cl');
  const cl = await page.textContent('.cl');
  ok(cl.includes('Τι άλλαξε') && cl.includes('Ακύρωση'), 'Greek changelog');
  const newShutdown = cat.find((x) => x.id === 'shutdown').changelog.en.filter((e) => gt(e.version, '1.0.0')).length;
  ok((await page.$$eval('.cl .up', (x) => x.length)) === newShutdown, 'versions after 1.0.0 marked new');
  ok(!(await page.$('.cl script')), 'no markup from data');
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-tool.png'), fullPage: true });

  // Update from the tool page.
  await page.click('.head .btns .pri');
  await page.waitForFunction(() => document.querySelector('.note.info') === null && window.__calls.some((c) => c[0] === 'install'));
  await page.waitForSelector('.okc');
  const sub = await page.textContent('.head .k');
  ok(sub.includes('1.1.0'), 'installed version after update: ' + sub);

  // Remove asks first.
  await page.click('text=Αφαίρεση');
  ok(await page.isVisible('text=Να αφαιρεθεί'), 'remove asks first');
  await page.click('.side .note .ink');
  await page.waitForFunction(() => window.__calls.some((c) => c[0] === 'remove'));
  await page.click('text=← Πίσω');

  // A failed SHA-256 shows a clear message.
  await page.click('.row[data-id="qr"] .pri');
  await page.waitForSelector('.row[data-id="qr"] .err');
  ok((await page.textContent('.row[data-id="qr"] .err')).includes('SHA-256'), 'sha error text');

  // Update all.
  await page.click('.note .ink >> text=Ενημέρωση όλων');
  await page.waitForFunction(() => !/Ενημέρωση όλων/.test(document.body.textContent));

  // Chains: make one, it cannot start until its tools are new enough, then run it and stop it.
  await page.click('.tab >> nth=3');
  ok((await page.textContent('#view')).includes('Δεν έχεις αλυσίδες'), 'empty chains text');
  await page.click('text=+ Νέα αλυσίδα');
  await page.waitForSelector('.chipbtn');
  await page.click('.chipbtn >> nth=0'); // cleaner
  await page.click('text=+ Προσθήκη βήματος');
  await page.click('.chipbtn >> nth=5'); // shutdown (sleep in 60)
  await page.click('text=+ Προσθήκη βήματος');
  await page.click('.chipbtn >> nth=2'); // clicker: goes before the shutdown step
  await page.click('text=+ Προσθήκη βήματος');
  ok(await page.$eval('.chipbtn >> nth=5', (b) => b.disabled), 'only one shutdown step');
  await page.click('.chipbtn >> nth=4'); // wait
  await page.fill('.name', 'Βραδινό κλείσιμο');
  const kinds = await page.$$eval('.step .grow', (b) => b.map((x) => x.textContent));
  ok(kinds.length === 4 && kinds[2] === 'Αναμονή', 'shutdown stays last: ' + kinds.join(','));
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-chain-edit.png'), fullPage: true });
  await page.click('.head .pri');
  await page.waitForFunction(() => window.__calls.some((c) => c[0] === 'save_chains'));
  const saved = (await page.evaluate(() => window.__calls.filter((c) => c[0] === 'save_chains').pop()[1].list))[0];
  ok(saved.steps.map((x) => x.tool).join() === 'cleaner,clicker,wait,shutdown', 'saved order: ' + saved.steps.map((x) => x.tool).join());
  await page.waitForSelector('.row.chain');
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-chains.png'), fullPage: true });
  await page.click('.row.chain .pri');
  ok((await page.textContent('#view')).includes('Κατέβασε ή ενημέρωσε πρώτα'), 'old tools block the start');
  await page.evaluate(() => { for (const id of ['cleaner', 'clicker', 'shutdown', 'backup', 'awake']) window.__installed[id] = { version: '1.4.0' }; });
  await page.click('text=← Πίσω');
  await page.click('.foot .link');
  await page.waitForFunction(() => !/Έλεγχος…/.test(document.querySelector('.foot').textContent));
  await page.click('.row.chain .pri');
  await page.waitForSelector('.st-now >> text=Αναμονή');
  ok((await page.textContent('#view')).includes('Ελευθερώθηκαν 2,1 GB'), 'cleaner outcome');
  ok((await page.textContent('#view')).includes('600 κλικ'), 'clicker outcome');
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-chain-run.png'), fullPage: true });
  await page.click('text=■ Διακοπή');
  await page.waitForSelector('text=Η αλυσίδα σταμάτησε.');
  ok(!(await page.evaluate(() => window.__calls.some((c) => c[0] === 'run_step' && c[1].id === 'shutdown'))), 'no shutdown after stop');
  await page.click('.head .btn:last-child');
  await page.click('.tab >> nth=0');

  // Settings and English.
  await page.click('#toSettings');
  await page.waitForSelector('.set');
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-settings.png'), fullPage: true });
  await page.click('.switch >> nth=1');
  await page.waitForFunction(() => window.__calls.some((c) => c[0] === 'save_settings' && c[1].shortcuts === true));
  await page.click('#lang');
  ok((await page.textContent('h2')) === 'Settings', 'English settings');
  // Theme button: Automatic → Light → Dark, said in the page's language.
  ok((await page.getAttribute('#theme', 'aria-label')) === 'Theme: Automatic (like the system)', 'theme label');
  await page.click('#theme');
  await page.click('#theme');
  ok((await page.getAttribute('#theme', 'aria-label')) === 'Theme: Dark', 'theme goes to dark');
  ok((await page.evaluate(() => window.__calls.filter((c) => c[0] === 'set_theme').map((c) => c[1].theme).join(','))) === 'light,dark', 'theme saved each click');
  await page.keyboard.press('Escape');

  await page.emulateMedia({ colorScheme: 'dark' });
  await page.waitForSelector('.row');
  if (shots) await page.screenshot({ path: path.join(shots, 'hub-dark.png'), fullPage: false });

  await browser.close();
  const real = errors.filter(Boolean);
  if (real.length) { console.error('FAIL\n' + real.join('\n')); process.exit(1); }
  console.log('ui_test: all checks passed');
})();
