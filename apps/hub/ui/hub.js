// Soffitta Hub: the page. It shows the catalog, and asks Rust (src-tauri) to download, check,
// open and remove. Everything from the catalog is put on the page as text, never as HTML.
{
  const TEXT = {
    en: {
      other: 'ΕΛ', settings: 'Settings', back: '← Back',
      sub: (n) => n + ' small tools · free · nothing to install',
      all: 'All', mine: 'Mine', updates: 'Updates', search: 'Search…',
      get: 'Download', update: 'Update', open: 'Open', remove: 'Remove', folder: 'Folder',
      waiting: 'Waiting…', checking: 'Checking…',
      nUpdates: (n) => n === 1 ? '1 update is ready.' : n + ' updates are ready.',
      updateAll: 'Update all',
      unknown: 'installed', notYet: '—',
      none: 'Nothing here.',
      noNet: 'No connection to soffitta.site. Showing the last list.',
      noNetEmpty: 'Could not load the list of tools. Check the internet connection.',
      retry: 'Try again', checkNow: 'Check now',
      checked: (t) => 'Checked ' + t, never: 'Not checked yet',
      folderLine: (p) => 'Folder: ' + p,
      sha: 'Each file is checked with SHA-256 before it is kept.',
      installed: (v) => 'Installed ' + v, latest: (v, d) => 'Latest ' + v + (d ? ' (' + d + ')' : ''),
      whatsNew: 'What changed', isNew: 'new',
      size: 'Size', ownSettings: 'Its settings', stay: 'stay as they are',
      verify: 'Check', verified: '✓ SHA-256 matches', notChecked: 'checked on download',
      downloading: 'Downloading', of: 'of', thenCheck: 'then the SHA-256 check',
      updateTo: (v) => 'Update to ' + v, getV: (v) => 'Download ' + v,
      reopen: (n) => n + ' is updated. If it was open, close it and open it again.',
      got: (n) => n + ' is ready.',
      failSha: 'The SHA-256 check failed, so the file was deleted. Please try again.',
      fail: 'The download did not finish. Check the connection and try again.',
      askRemove: (n) => 'Remove ' + n + '? Its settings file stays.',
      cancel: 'Cancel', removed: (n) => n + ' was removed.',
      source: 'Source code',
      sFolder: 'Tools folder', sFolderNote: 'Tools already downloaded stay where they are.',
      change: 'Change', openFolder: 'Open',
      sCheck: 'Look for updates when the Hub opens',
      sCheckNote: 'Reads only the tool list from soffitta.site. Sends nothing about you.',
      sShortcut: 'Desktop shortcut', sShortcutNote: 'For every tool you download',
      sLang: 'Language', langName: 'English',
      theme: 'Theme', themes: { auto: 'Automatic (like the system)', light: 'Light', dark: 'Dark' },
      sHub: (v) => 'Soffitta Hub ' + v,
      hubLatest: 'This is the latest version.',
      hubNew: (v) => 'Soffitta Hub ' + v + ' is out.',
      hubUpdate: 'Update the Hub', hubManual: 'Download it from soffitta.site.',
      hubReady: 'The new Hub is in place.', restart: 'Restart',
      privacy: 'No account, no tracking. Files come only from github.com/koulaxizis/soffitta.'
    },
    el: {
      other: 'EN', settings: 'Ρυθμίσεις', back: '← Πίσω',
      sub: (n) => n + ' μικρά εργαλεία · δωρεάν · χωρίς εγκατάσταση',
      all: 'Όλα', mine: 'Τα δικά μου', updates: 'Ενημερώσεις', search: 'Αναζήτηση…',
      get: 'Λήψη', update: 'Ενημέρωση', open: 'Άνοιγμα', remove: 'Αφαίρεση', folder: 'Φάκελος',
      waiting: 'Σε αναμονή…', checking: 'Έλεγχος…',
      nUpdates: (n) => n === 1 ? 'Υπάρχει 1 ενημέρωση.' : 'Υπάρχουν ' + n + ' ενημερώσεις.',
      updateAll: 'Ενημέρωση όλων',
      unknown: 'εγκατεστημένο', notYet: '—',
      none: 'Τίποτα εδώ.',
      noNet: 'Δεν υπάρχει σύνδεση με το soffitta.site. Δείχνω την τελευταία λίστα.',
      noNetEmpty: 'Η λίστα των εργαλείων δεν φόρτωσε. Έλεγξε τη σύνδεση στο ίντερνετ.',
      retry: 'Ξανά', checkNow: 'Έλεγχος τώρα',
      checked: (t) => 'Έλεγχος: ' + t, never: 'Δεν έγινε έλεγχος ακόμα',
      folderLine: (p) => 'Φάκελος: ' + p,
      sha: 'Κάθε αρχείο ελέγχεται με SHA-256 πριν μπει.',
      installed: (v) => 'Εγκατεστημένη ' + v, latest: (v, d) => 'Νέα ' + v + (d ? ' (' + d + ')' : ''),
      whatsNew: 'Τι άλλαξε', isNew: 'νέο',
      size: 'Μέγεθος', ownSettings: 'Οι ρυθμίσεις του', stay: 'μένουν ως έχουν',
      verify: 'Επαλήθευση', verified: '✓ Το SHA-256 ταιριάζει', notChecked: 'γίνεται στη λήψη',
      downloading: 'Λήψη', of: 'από', thenCheck: 'μετά ο έλεγχος SHA-256',
      updateTo: (v) => 'Ενημέρωση σε ' + v, getV: (v) => 'Λήψη ' + v,
      reopen: (n) => 'Το «' + n + '» ενημερώθηκε. Αν ήταν ανοιχτό, κλείσ’ το και άνοιξέ το ξανά.',
      got: (n) => 'Το «' + n + '» είναι έτοιμο.',
      failSha: 'Ο έλεγχος SHA-256 απέτυχε και το αρχείο σβήστηκε. Δοκίμασε ξανά.',
      fail: 'Η λήψη δεν ολοκληρώθηκε. Έλεγξε τη σύνδεση και δοκίμασε ξανά.',
      askRemove: (n) => 'Να αφαιρεθεί το «' + n + '»; Το αρχείο ρυθμίσεών του μένει.',
      cancel: 'Άκυρο', removed: (n) => 'Το «' + n + '» αφαιρέθηκε.',
      source: 'Κώδικας',
      sFolder: 'Φάκελος εργαλείων', sFolderNote: 'Όσα έχεις ήδη κατεβάσει μένουν εκεί που είναι.',
      change: 'Αλλαγή', openFolder: 'Άνοιγμα',
      sCheck: 'Έλεγχος για ενημερώσεις όταν ανοίγει το Hub',
      sCheckNote: 'Διαβάζει μόνο τη λίστα του soffitta.site. Δεν στέλνει τίποτα για σένα.',
      sShortcut: 'Συντόμευση στην επιφάνεια εργασίας', sShortcutNote: 'Για κάθε εργαλείο που κατεβάζεις',
      sLang: 'Γλώσσα', langName: 'Ελληνικά',
      theme: 'Θέμα', themes: { auto: 'Αυτόματο (όπως το σύστημα)', light: 'Φωτεινό', dark: 'Σκούρο' },
      sHub: (v) => 'Soffitta Hub ' + v,
      hubLatest: 'Είναι η τελευταία έκδοση.',
      hubNew: (v) => 'Βγήκε το Soffitta Hub ' + v + '.',
      hubUpdate: 'Ενημέρωση του Hub', hubManual: 'Κατέβασέ το από το soffitta.site.',
      hubReady: 'Το νέο Hub μπήκε στη θέση του.', restart: 'Επανεκκίνηση',
      privacy: 'Χωρίς λογαριασμό, χωρίς παρακολούθηση. Τα αρχεία έρχονται μόνο από το github.com/koulaxizis/soffitta.'
    }
  };

  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__ && window.__TAURI__.core;
  const call = (cmd, args) => (tauri ? tauri.invoke(cmd, args) : (window.HUB_PREVIEW ? window.HUB_PREVIEW(cmd, args) : Promise.reject(new Error('no backend'))));
  const listen = (ev, fn) => (window.__TAURI__ && window.__TAURI__.event ? window.__TAURI__.event.listen(ev, fn) : (window.HUB_LISTEN ? window.HUB_LISTEN(ev, fn) : null));

  const st = {
    theme: 'auto',
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    settings: { checkOnStart: true, shortcuts: false },
    catalog: null, state: null, offline: false, checkedAt: 0, loading: true,
    view: 'list', filter: 'all', query: '',
    queue: [], busy: null, progress: {}, errors: {}, notice: null, askRemove: null, verified: {},
    hub: { busy: false, ready: false, error: '' }
  };
  const t = () => TEXT[st.lang];

  // ------------------------------------------------------------ helpers

  const el = (tag, props, ...kids) => {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v == null || v === false) continue;
      if (k === 'class') n.className = v;
      else if (k === 'text') n.textContent = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else n.setAttribute(k, v === true ? '' : v);
    }
    for (const c of kids.flat()) if (c != null && c !== false) n.append(c);
    return n;
  };
  const btn = (label, cls, fn, extra) => el('button', Object.assign({ type: 'button', class: 'btn ' + (cls || ''), text: label, onclick: (e) => { e.stopPropagation(); fn(); } }, extra || {}));
  const vkey = (v) => String(v || '0.0.0').split('.').map((x) => parseInt(x, 10) || 0);
  const newer = (a, b) => { const x = vkey(a), y = vkey(b); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i]; return false; };
  const mb = (n) => (n / 1048576).toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB', { maximumFractionDigits: 1 }) + ' MB';
  const date = (d) => { if (!d) return ''; const [y, m, dd] = d.split('-'); return st.lang === 'el' ? `${+dd}/${+m}/${y}` : d; };
  const name = (tool) => (tool.name && (tool.name[st.lang] || tool.name.en)) || tool.id;
  const desc = (tool) => (tool.desc && (tool.desc[st.lang] || tool.desc.en)) || '';
  const icon = (tool, big) => el('img', { class: 'ic' + (big ? ' big' : ''), alt: '', src: 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(tool.icon || '') });
  const os = () => (st.state && st.state.os) || 'windows';
  const fileOf = (tool) => tool.files && tool.files[os()];
  const labelOf = (tool) => { const f = fileOf(tool); const m = f && /^Soffitta-([A-Za-z0-9]+)-\d+\.\d+\.\d+-/.exec(f.name); return m ? m[1] : ''; };
  const tools = () => ((st.catalog && st.catalog.tools) || []).filter((x) => fileOf(x));
  const inst = (tool) => st.state && st.state.installed[tool.id];
  const needsUpdate = (tool) => { const i = inst(tool); return !!i && (i.version == null || newer(tool.version, i.version)); };

  // Inline **bold**, *italic* and `code` from the changelog, after escaping everything.
  const md = (s) => {
    const frag = document.createDocumentFragment();
    const re = /(\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`)/g;
    let last = 0, m;
    while ((m = re.exec(s))) {
      if (m.index > last) frag.append(s.slice(last, m.index));
      const tok = m[0];
      if (tok.startsWith('**')) frag.append(el('b', { text: tok.slice(2, -2) }));
      else if (tok.startsWith('`')) frag.append(el('code', { text: tok.slice(1, -1) }));
      else frag.append(el('i', { text: tok.slice(1, -1) }));
      last = m.index + tok.length;
    }
    if (last < s.length) frag.append(s.slice(last));
    return frag;
  };

  // Errors and notices are kept as keys, so they follow a language change.
  const errKey = (e) => (String(e).includes('sha256') ? 'failSha' : 'fail');
  const errText = (k) => (k === 'failSha' || k === 'fail' ? t()[k] : String(k));
  const noticeText = () => (st.notice ? t()[st.notice.key](st.notice.name) : '');

  // ------------------------------------------------------------ data

  const saveSettings = () => call('save_settings', { lang: st.lang, checkOnStart: st.settings.checkOnStart, shortcuts: st.settings.shortcuts }).catch(() => {});

  async function refreshState() {
    const pairs = ((st.catalog && st.catalog.tools) || []).map((x) => [x.id, labelOf(x)]);
    try { st.state = await call('state', { tools: pairs }); } catch (e) { /* keep the old one */ }
  }

  function useCatalog(text) {
    try { const c = JSON.parse(text); if (c && Array.isArray(c.tools)) { st.catalog = c; return true; } } catch (e) { /* ignore */ }
    return false;
  }

  async function check() {
    st.loading = true; render();
    try {
      useCatalog(await call('fetch_catalog'));
      st.offline = false; st.checkedAt = Date.now();
    } catch (e) {
      st.offline = true;
    }
    st.loading = false;
    await refreshState();
    render();
  }

  // ------------------------------------------------------------ actions

  function enqueue(tool) {
    if (st.busy === tool.id || st.queue.includes(tool.id)) return;
    delete st.errors[tool.id];
    st.queue.push(tool.id);
    st.notice = null;
    pump();
    render();
  }

  async function pump() {
    if (st.busy || !st.queue.length) return;
    const id = st.queue.shift();
    const tool = tools().find((x) => x.id === id);
    if (!tool) return pump();
    const wasInstalled = !!inst(tool);
    st.busy = id; st.progress[id] = { done: 0, total: fileOf(tool).size };
    render();
    try {
      const f = fileOf(tool);
      await call('install', { id, version: tool.version, file: { name: f.name, size: f.size, sha256: f.sha256 }, title: name(tool) });
      st.verified[id] = true;
      st.notice = { key: wasInstalled ? 'reopen' : 'got', name: name(tool) };
    } catch (e) {
      st.errors[id] = errKey(e);
    }
    st.busy = null; delete st.progress[id];
    await refreshState();
    render();
    pump();
  }

  async function launch(tool) {
    try { await call('launch', { id: tool.id, label: labelOf(tool) }); } catch (e) { st.errors[tool.id] = String(e); render(); }
  }

  async function remove(tool) {
    st.askRemove = null;
    try {
      await call('remove', { id: tool.id, label: labelOf(tool) });
      st.notice = { key: 'removed', name: name(tool) };
      delete st.verified[tool.id];
    } catch (e) { st.errors[tool.id] = String(e); }
    await refreshState();
    render();
  }

  async function hubUpdate() {
    const h = st.catalog.hub, f = h.files[os()];
    st.hub = { busy: true, ready: false, error: '' }; render();
    try {
      await call('self_update', { version: h.version, file: { name: f.name, size: f.size, sha256: f.sha256 } });
      st.hub = { busy: false, ready: true, error: '' };
    } catch (e) { st.hub = { busy: false, ready: false, error: errKey(e) }; }
    render();
  }

  listen('hub-progress', (ev) => {
    const p = ev.payload || {};
    if (p.id === 'hub') { st.hub.done = p.done; st.hub.total = p.total; }
    else st.progress[p.id] = { done: p.done, total: p.total };
    paintProgress();
  });

  // ------------------------------------------------------------ views

  function actionButtons(tool, wide) {
    const i = inst(tool), T = t();
    const out = [];
    if (st.busy === tool.id) {
      const p = st.progress[tool.id] || { done: 0, total: 1 };
      out.push(btn(Math.floor((100 * p.done) / Math.max(1, p.total)) + '%', 'pri', () => {}, { disabled: true, 'data-pct': tool.id }));
    } else if (st.queue.includes(tool.id)) {
      out.push(btn(T.waiting, '', () => {}, { disabled: true }));
    } else if (!i) {
      out.push(btn(wide ? T.getV(tool.version) : T.get, 'pri', () => enqueue(tool)));
    } else if (needsUpdate(tool)) {
      out.push(btn(wide ? T.updateTo(tool.version) : T.update, 'pri', () => enqueue(tool)));
    } else if (!wide) {
      out.push(el('span', { class: 'slot' }));
    }
    if (!wide) out.push(i ? btn(T.open, '', () => launch(tool)) : el('span', { class: 'slot' }));
    return out;
  }

  function versionCell(tool) {
    const i = inst(tool);
    if (!i) return el('div', { class: 'ver', text: t().notYet });
    if (needsUpdate(tool)) return el('div', { class: 'ver' }, el('span', { class: 'up', text: (i.version || '?') + ' → ' + tool.version }));
    return el('div', { class: 'ver', text: i.version + ' ✓' });
  }

  function listView() {
    const T = t(), all = tools();
    const mine = all.filter(inst), ups = all.filter(needsUpdate);
    const q = st.query.trim().toLowerCase();
    let shown = st.filter === 'mine' ? mine : st.filter === 'updates' ? ups : all;
    if (q) shown = shown.filter((x) => (name(x) + ' ' + desc(x) + ' ' + (x.name && x.name.en)).toLowerCase().includes(q));
    const parts = [];

    const h = st.catalog && st.catalog.hub;
    if (h && st.state && h.files && h.files[os()] && newer(h.version, st.state.hubVersion)) {
      parts.push(hubNote(h));
    }
    if (st.offline) parts.push(el('div', { class: 'note' }, el('p', { text: all.length ? T.noNet : T.noNetEmpty }), btn(T.retry, '', check)));
    if (ups.length) {
      const pending = ups.filter((x) => st.busy !== x.id && !st.queue.includes(x.id));
      parts.push(el('div', { class: 'note' }, el('p', {}, el('b', { text: T.nUpdates(ups.length) })),
        pending.length ? btn(T.updateAll, 'ink', () => pending.forEach(enqueue)) : null));
    }
    if (st.notice) parts.push(el('div', { class: 'note info' }, el('p', { text: noticeText() }), btn('×', '', () => { st.notice = null; render(); }, { 'aria-label': T.cancel })));

    const tab = (key, label, n) => el('button', { type: 'button', class: 'tab', 'aria-pressed': String(st.filter === key), text: label + ' ' + n, onclick: () => { st.filter = key; render(); } });
    const search = el('input', { class: 'search', type: 'search', placeholder: T.search, value: st.query, 'aria-label': T.search });
    search.addEventListener('input', () => { st.query = search.value; renderList(); });
    parts.push(el('div', { class: 'bar' }, tab('all', T.all, all.length), tab('mine', T.mine, mine.length), tab('updates', T.updates, ups.length), search));

    const list = el('div', { class: 'list', id: 'list' });
    const fill = (items) => {
      list.replaceChildren();
      if (!items.length) { list.append(el('p', { class: 'empty muted', text: st.loading && !all.length ? T.checking : T.none })); return; }
      for (const tool of items) {
        const row = el('div', { class: 'row', tabindex: '0', role: 'button', 'data-id': tool.id, onclick: () => go('tool:' + tool.id), onkeydown: (e) => { if (e.key === 'Enter') go('tool:' + tool.id); } },
          icon(tool), el('div', { class: 't' }, el('b', { text: name(tool) }), el('span', { text: desc(tool) }), st.errors[tool.id] ? el('div', { class: 'err', text: errText(st.errors[tool.id]) }) : null),
          versionCell(tool), el('div', { class: 'acts' }, actionButtons(tool, false)));
        list.append(row);
      }
    };
    fill(shown);
    renderList = () => {
      const qq = st.query.trim().toLowerCase();
      let s2 = st.filter === 'mine' ? all.filter(inst) : st.filter === 'updates' ? all.filter(needsUpdate) : all;
      if (qq) s2 = s2.filter((x) => (name(x) + ' ' + desc(x) + ' ' + (x.name && x.name.en)).toLowerCase().includes(qq));
      fill(s2);
    };
    parts.push(list);
    return parts;
  }
  let renderList = () => {};

  function hubNote(h) {
    const T = t();
    if (st.hub.ready) return el('div', { class: 'note' }, el('p', { text: T.hubReady }), btn(T.restart, 'ink', () => call('restart').catch(() => {})));
    const p = el('p', {}, el('b', { text: T.hubNew(h.version) }), ' ', st.state.canSelfUpdate ? '' : T.hubManual);
    if (st.hub.error) p.append(el('div', { class: 'err', text: errText(st.hub.error) }));
    let b = null;
    if (st.state.canSelfUpdate) {
      b = st.hub.busy ? btn(Math.floor((100 * (st.hub.done || 0)) / Math.max(1, st.hub.total || 1)) + '%', 'ink', () => {}, { disabled: true, 'data-pct': 'hub' }) : btn(T.hubUpdate, 'ink', hubUpdate);
    }
    return el('div', { class: 'note' }, p, b);
  }

  function toolView(id) {
    const T = t(), tool = tools().find((x) => x.id === id);
    if (!tool) { st.view = 'list'; return listView(); }
    const i = inst(tool), f = fileOf(tool);
    const sub = [];
    if (i) sub.push(T.installed(i.version || '?'));
    if (!i || needsUpdate(tool)) sub.push(T.latest(tool.version, date(tool.date)));
    const head = el('div', { class: 'head' }, btn(T.back, '', () => go('list')), icon(tool, true),
      el('div', { class: 'grow' }, el('h2', { text: name(tool) }), el('p', { class: 'k', text: sub.join(' · ') || (i.version + ' ✓') })),
      el('div', { class: 'btns' }, actionButtons(tool, true)));

    const cl = el('div', { class: 'box cl' }, el('h3', { text: T.whatsNew }));
    const en = (tool.changelog && tool.changelog.en) || [];
    const loc = (tool.changelog && tool.changelog[st.lang]) || [];
    for (const entry of en) {
      const own = loc.find((x) => x.version === entry.version) || entry;
      const fresh = i && i.version && newer(entry.version, i.version);
      cl.append(el('h3', {}, entry.version + (entry.date ? ' · ' + date(entry.date) : '') + ' ', fresh ? el('span', { class: 'up', text: T.isNew }) : null));
      cl.append(el('ul', {}, own.items.map((x) => el('li', {}, md(x)))));
    }

    const side = el('div', { class: 'side' });
    if (st.busy === tool.id) {
      const p = st.progress[tool.id] || { done: 0, total: f.size };
      side.append(el('div', { class: 'box' }, el('div', { class: 'k', text: T.downloading }),
        el('div', { class: 'prog' }, el('i', { 'data-bar': tool.id, style: null })),
        el('div', { class: 'k', 'data-txt': tool.id, text: mb(p.done) + ' ' + T.of + ' ' + mb(p.total) + ' · ' + T.thenCheck })));
    }
    if (st.errors[tool.id]) side.append(el('div', { class: 'note' }, el('p', { class: 'err', text: errText(st.errors[tool.id]) })));
    if (st.askRemove === tool.id) {
      side.append(el('div', { class: 'note' }, el('div', {}, el('p', { text: T.askRemove(name(tool)) }),
        el('div', { class: 'btns', style: null }, btn(T.remove, 'ink', () => remove(tool)), btn(T.cancel, '', () => { st.askRemove = null; render(); })))));
    }
    side.append(el('div', { class: 'box' },
      el('div', { class: 'k', text: T.size }), el('div', { class: 'kv', text: mb(f.size) }),
      el('div', { class: 'k', text: T.ownSettings }), el('div', { class: 'kv', text: T.stay }),
      el('div', { class: 'k', text: T.verify }), el('div', { class: 'kv' }, st.verified[tool.id] ? el('span', { class: 'okc', text: T.verified }) : T.notChecked),
      i ? el('div', { class: 'btns' }, btn(T.open, '', () => launch(tool)), btn(T.folder, '', () => call('open_folder').catch(() => {})),
        btn(T.remove, '', () => { st.askRemove = tool.id; render(); }, { disabled: st.busy === tool.id })) : null));

    return [head, el('div', { class: 'det' }, el('div', { class: 'main' }, el('p', { text: desc(tool) }), cl), side)];
  }

  function settingsView() {
    const T = t(), s = st.settings;
    const sw = (on, fn, label) => el('button', { type: 'button', class: 'switch', role: 'switch', 'aria-checked': String(on), 'aria-label': label, onclick: fn });
    const h = st.catalog && st.catalog.hub;
    const hubNewer = h && st.state && h.files && h.files[os()] && newer(h.version, st.state.hubVersion);
    return [
      el('div', { class: 'head' }, btn(T.back, '', () => go('list')), el('h2', { text: T.settings })),
      el('div', { class: 'set' },
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sFolder }), el('div', { class: 'k path', text: (st.state && st.state.toolsDir) || '' }), el('div', { class: 'k', text: T.sFolderNote })),
          el('div', { class: 'btns' }, btn(T.openFolder, '', () => call('open_folder').catch(() => {})), btn(T.change, '', async () => {
            try { const p = await call('pick_folder'); if (p) { await refreshState(); render(); } } catch (e) { /* ignore */ }
          }))),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sCheck }), el('div', { class: 'k', text: T.sCheckNote })),
          sw(s.checkOnStart, () => { s.checkOnStart = !s.checkOnStart; saveSettings(); render(); }, T.sCheck)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sShortcut }), el('div', { class: 'k', text: T.sShortcutNote })),
          sw(s.shortcuts, async () => {
            s.shortcuts = !s.shortcuts; await saveSettings(); render();
            for (const tool of tools().filter(inst)) {
              await call('shortcut', { id: tool.id, label: labelOf(tool), title: name(tool), on: s.shortcuts }).catch(() => {});
            }
          }, T.sShortcut)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sLang })), btn(TEXT[st.lang === 'el' ? 'en' : 'el'].langName, '', toggleLang)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sHub((st.state && st.state.hubVersion) || '') }),
          el('div', { class: 'k', text: hubNewer ? T.hubNew(h.version) : T.hubLatest })), btn(T.checkNow, '', check)),
        el('p', { class: 'k', text: T.privacy, style: null })),
      hubNewer ? hubNote(h) : null
    ];
  }

  function paintProgress() {
    for (const [id, p] of Object.entries(st.progress)) {
      const pct = Math.floor((100 * p.done) / Math.max(1, p.total));
      document.querySelectorAll(`[data-pct="${id}"]`).forEach((b) => { b.textContent = pct + '%'; });
      document.querySelectorAll(`[data-bar="${id}"]`).forEach((b) => { b.style.width = pct + '%'; });
      document.querySelectorAll(`[data-txt="${id}"]`).forEach((b) => { b.textContent = mb(p.done) + ' ' + t().of + ' ' + mb(p.total) + ' · ' + t().thenCheck; });
    }
    if (st.hub.busy) {
      const pct = Math.floor((100 * (st.hub.done || 0)) / Math.max(1, st.hub.total || 1));
      document.querySelectorAll('[data-pct="hub"]').forEach((b) => { b.textContent = pct + '%'; });
    }
  }

  function go(view) {
    st.view = view; st.askRemove = null;
    render();
    window.scrollTo(0, 0);
  }

  // Theme button: Automatic (the system's) → Light → Dark; the icon shows the one in use.
  const THEMES = ['auto', 'light', 'dark'];
  const ICONS = {
    auto: '<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17z" fill="currentColor"/>',
    light: '<circle cx="12" cy="12" r="4.2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M5.3 18.7l1.6-1.6M17.1 6.9l1.6-1.6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>',
    dark: '<path d="M19.5 14.6A8 8 0 0 1 9.4 4.5a8 8 0 1 0 10.1 10.1z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>',
  };

  function paintTheme() {
    const T = t(), b = $('theme'), text = T.theme + ': ' + T.themes[st.theme];
    if (b.dataset.t === text) return;
    b.dataset.t = text;
    b.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true">' + ICONS[st.theme] + '</svg>';
    b.title = text;
    b.setAttribute('aria-label', text);
  }

  function nextTheme() {
    st.theme = THEMES[(THEMES.indexOf(st.theme) + 1) % THEMES.length];
    paintTheme();
    call('set_theme', { theme: st.theme }).catch(() => {});
  }

  function toggleLang() {
    st.lang = st.lang === 'el' ? 'en' : 'el';
    saveSettings();
    render();
  }

  function render() {
    const T = t();
    document.documentElement.lang = st.lang;
    $('lang').textContent = T.other;
    $('lang').setAttribute('aria-label', TEXT[st.lang === 'el' ? 'en' : 'el'].langName);
    paintTheme();
    $('toSettings').textContent = T.settings;
    $('toSettings').hidden = st.view === 'settings';
    $('sub').textContent = T.sub(tools().length || 20);
    const focusSearch = document.activeElement && document.activeElement.classList.contains('search');
    const v = st.view === 'settings' ? settingsView() : st.view.startsWith('tool:') ? toolView(st.view.slice(5)) : listView();
    $('view').replaceChildren(...v.filter(Boolean));
    if (focusSearch) { const s = document.querySelector('.search'); if (s) { s.focus(); s.setSelectionRange(s.value.length, s.value.length); } }
    paintProgress();
    const left = st.state ? T.folderLine(st.state.toolsDir) + ' · ' + T.sha : T.sha;
    const when = st.checkedAt ? T.checked(new Date(st.checkedAt).toLocaleTimeString(st.lang === 'el' ? 'el-GR' : 'en-GB', { hour: '2-digit', minute: '2-digit' })) : T.never;
    $('foot').replaceChildren(el('span', { text: left }), el('span', {}, st.loading ? T.checking : when, ' · ', el('button', { type: 'button', class: 'link', text: T.checkNow, onclick: check })));
  }

  $('lang').addEventListener('click', toggleLang);
  $('theme').addEventListener('click', nextTheme);
  $('toSettings').addEventListener('click', () => go('settings'));
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.view !== 'list') go('list'); });

  (async () => {
    try {
      const s = await call('get_settings');
      if (s) {
        if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
        st.settings.checkOnStart = s.checkOnStart !== false;
        st.settings.shortcuts = !!s.shortcuts;
        if (THEMES.includes(s.theme)) st.theme = s.theme;
      }
    } catch (e) { /* defaults */ }
    try { const c = await call('cached_catalog'); if (c) useCatalog(c); } catch (e) { /* none */ }
    await refreshState();
    st.loading = st.settings.checkOnStart;
    render();
    if (st.settings.checkOnStart || !st.catalog) await check();
    else { st.loading = false; render(); }
  })();
}
