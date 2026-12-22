// Soffitta Disk space: UI logic. Scanning, hashing and the Trash run in Rust; bars use the shared orOS space core.
{
  const TEXT = {
    en: {
      title: 'Disk space', other: 'ΕΛ', ask: 'Which part should I check?', home: 'My files', choose: 'Another folder or disk…', dropHint: 'or drag a folder here',
      readonly: 'It deletes nothing by itself. It shows you where things are, so you decide.',
      since: (d, s) => 'Since last time (' + d + '): ' + s, sinceNone: (d) => 'Since last time (' + d + '): about the same', scanning: (n, s) => 'Checking… ' + n + ' files, ' + s,
      again: 'Another folder', folders: 'Folders', files: 'Big files', dups: 'Duplicates', show: 'Show', in: (n) => n + ' files',
      total: (s, n) => s + ' in ' + n + ' files', dupWork: (a, b) => 'Comparing… ' + a + ' / ' + b, dupNone: 'No duplicate files of 1 MB or more.',
      dupHead: (n, s) => n + ' copies of ' + s, dupHint: 'Files of 1 MB or more with exactly the same content.',
      failed: 'This folder could not be read. Choose another one, or one you have permission to open.', bin: 'To the Trash', no: 'No', yes: 'Yes, to the Trash',
      sure: (n, s) => 'Move "' + n + '" (' + s + ') to the Trash? You can take it back from there.',
      binFailed: 'It did not go to the Trash. Close any program that uses it and try again.',
      kinds: { video: 'Videos', images: 'Pictures', music: 'Music', docs: 'Documents', archives: 'Archives', other: 'Other' }
    },
    el: {
      title: 'Τι γεμίζει τον δίσκο', other: 'EN', ask: 'Ποιο μέρος να ελέγξω;', home: 'Τα αρχεία μου', dropHint: 'ή σύρε εδώ έναν φάκελο', choose: 'Άλλος φάκελος ή δίσκος…',
      readonly: 'Δεν σβήνει τίποτα μόνο του. Σου δείχνει πού είναι κάτι, για να αποφασίσεις εσύ.',
      since: (d, s) => 'Από την προηγούμενη φορά (' + d + '): ' + s, sinceNone: (d) => 'Από την προηγούμενη φορά (' + d + '): περίπου ίδια', scanning: (n, s) => 'Έλεγχος… ' + n + ' αρχεία, ' + s,
      again: 'Άλλος φάκελος', folders: 'Φάκελοι', files: 'Μεγάλα αρχεία', dups: 'Διπλότυπα', show: 'Δείξε', in: (n) => n + ' αρχεία',
      total: (s, n) => s + ' σε ' + n + ' αρχεία', dupWork: (a, b) => 'Σύγκριση… ' + a + ' / ' + b, dupNone: 'Δεν βρέθηκαν διπλά αρχεία 1 MB και πάνω.',
      dupHead: (n, s) => n + ' ίδια αντίγραφα των ' + s, dupHint: 'Αρχεία 1 MB και πάνω με ακριβώς ίδιο περιεχόμενο.',
      failed: 'Αυτός ο φάκελος δεν διαβάστηκε. Διάλεξε άλλον, ή έναν που έχεις άδεια να ανοίξεις.', bin: 'Στον Κάδο', no: 'Όχι', yes: 'Ναι, στον Κάδο',
      sure: (n, s) => 'Να πάει το «' + n + '» (' + s + ') στον Κάδο; Μπορείς να το πάρεις πίσω από εκεί.',
      binFailed: 'Δεν πήγε στον Κάδο. Κλείσε όποιο πρόγραμμα το χρησιμοποιεί και ξαναδοκίμασε.',
      kinds: { video: 'Βίντεο', images: 'Εικόνες', music: 'Μουσική', docs: 'Έγγραφα', archives: 'Αρχεία zip/iso', other: 'Άλλα' }
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const core = window.OrosSpaceCore;
  const SEP = navigator.userAgent.includes('Windows') ? '\\' : '/';
  const PREVIEW = {
    root: 'C:\\Users\\Maria',
    rows: { 'C:\\Users\\Maria': [['Videos', 1, 48318382080, 120], ['Downloads', 1, 21474836480, 860], ['Pictures', 1, 9663676416, 5400], ['AppData', 1, 6442450944, 91000], ['Documents', 1, 2147483648, 2200], ['backup-old.zip', 0, 1288490188, 1]] }
  };
  const call = (cmd, args) => {
    if (T) return T.core.invoke(cmd, args);
    if (cmd === 'home_folder') return Promise.resolve(PREVIEW.root);
    if (cmd === 'scan') return new Promise((r) => setTimeout(() => r({ root: PREVIEW.root, bytes: 89335319756, files: 99581, kinds: [['video', 50e9], ['images', 12e9], ['music', 4e9], ['docs', 3e9], ['archives', 9e9], ['other', 11.3e9]] }), 400));
    if (cmd === 'to_trash') return Promise.resolve(null);
    if (cmd === 'list') return Promise.resolve((PREVIEW.rows[args.at] || []).map(([name, dir, bytes, files]) => ({ name, dir: !!dir, bytes, files, path: args.at + '\\' + name })));
    if (cmd === 'largest') return Promise.resolve([{ name: 'Wedding 2019.mp4', path: 'C:\\Users\\Maria\\Videos\\Wedding 2019.mp4', dir: false, bytes: 8589934592, files: 1 }, { name: 'Win11.iso', path: 'C:\\Users\\Maria\\Downloads\\Win11.iso', dir: false, bytes: 5905580032, files: 1 }]);
    if (cmd === 'find_duplicates') return Promise.resolve([{ bytes: 2147483648, paths: ['C:\\Users\\Maria\\Downloads\\movie.mkv', 'C:\\Users\\Maria\\Videos\\movie.mkv'] }]);
    return Promise.resolve(null);
  };
  // The last scan of each place (total and first-level folders), kept in the settings file, so
  // the next scan can say what grew. Only sizes and names, at most 5 places × 60 folders.
  const SNAP_PLACES = 5, SNAP_DIRS = 60, NOISE = 50 * 1024 * 1024;
  let snaps = {};
  const st = { diff: null, ask: null, lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en', root: '', at: '', sum: null, tab: 'folders', rows: [], dups: null, busy: false, progress: null };
  const t = () => TEXT[st.lang];
  const loc = () => (st.lang === 'el' ? 'el-GR' : 'en-GB');
  function size(bytes) {
    const u = ['B', 'KB', 'MB', 'GB', 'TB']; let i = 0, n = bytes;
    while (n >= 1000 && i < u.length - 1) { n /= 1024; i++; }
    const d = i >= 3 ? 1 : 0;
    return n.toLocaleString(loc(), { maximumFractionDigits: d, minimumFractionDigits: d }) + ' ' + u[i];
  }
  const save = () => call('save_settings', { json: JSON.stringify({ lang: st.lang, snaps }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (s.snaps && typeof s.snaps === 'object') {
      for (const [root, v] of Object.entries(s.snaps)) {
        if (v && Number.isFinite(v.at) && Number.isFinite(v.bytes) && v.dirs && typeof v.dirs === 'object') snaps[root] = v;
      }
    }
  }).catch(() => {});
  const signed = (b) => (b >= 0 ? '+' : '−') + size(Math.abs(b));

  // Compares this scan of the root with the last one, then keeps this one for next time.
  function compare(root, total, rows) {
    const old = snaps[root];
    const dirs = {};
    for (const r of rows.filter((x) => x.dir).slice(0, SNAP_DIRS)) dirs[r.name] = r.bytes;
    st.diff = null;
    if (old) {
      const grew = rows.filter((r) => r.dir).map((r) => [r.name, r.bytes - (old.dirs[r.name] || 0)])
        .filter(([, d]) => Math.abs(d) >= NOISE).sort((a, b) => b[1] - a[1]);
      st.diff = { at: old.at, delta: total - old.bytes, grew, by: Object.fromEntries(grew) };
    }
    snaps[root] = { at: Date.now(), bytes: total, dirs };
    const keep = Object.entries(snaps).sort((a, b) => b[1].at - a[1].at).slice(0, SNAP_PLACES);
    snaps = Object.fromEntries(keep);
    save();
  }

  function paintSince() {
    const L = t();
    const d = st.diff;
    const show = !!d && st.tab === 'folders' && st.at === st.root;
    $('since').hidden = !show;
    if (!show) return;
    const when = new Date(d.at).toLocaleDateString(loc(), { day: 'numeric', month: 'numeric' });
    $('sinceHead').textContent = Math.abs(d.delta) < NOISE ? L.sinceNone(when) : L.since(when, signed(d.delta));
    $('sinceText').textContent = d.grew.filter(([, b]) => b > 0).slice(0, 3).map(([n, b]) => n + ' ' + signed(b)).join(' · ');
  }

  function el(tag, cls, text) { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  function showBtn(path) {
    const b = el('button', 'ghost show', t().show);
    b.type = 'button';
    b.addEventListener('click', (ev) => { ev.stopPropagation(); call('show', { path }).catch(() => {}); });
    return b;
  }

  // "To the Trash": asks first in the yellow box, then moves only that one item.
  function binBtn(path, name, bytes) {
    const b = el('button', 'ghost bin', t().bin);
    b.type = 'button';
    b.addEventListener('click', (ev) => { ev.stopPropagation(); st.ask = { path, name, bytes }; paint(); $('no').focus(); });
    return b;
  }
  const baseName = (p) => p.split(/[\\/]/).filter(Boolean).pop() || p;

  function paintKinds() {
    const L = t();
    const bar = $('kinds'), leg = $('legend');
    bar.textContent = ''; leg.textContent = '';
    const kinds = (st.sum && st.sum.kinds) || [];
    const all = kinds.reduce((a, k) => a + k[1], 0);
    kinds.forEach(([k, b], i) => {
      if (!b) return;
      const seg = el('i', 'k' + i);
      seg.style.width = (100 * b / all) + '%';
      bar.append(seg);
      const li = el('li');
      li.append(el('span', 'dot k' + i), el('span', '', L.kinds[k]), el('b', '', size(b)));
      leg.append(li);
    });
    bar.hidden = leg.hidden = !all;
  }

  function trashIt() {
    const a = st.ask;
    st.ask = null;
    $('error').hidden = true;
    call('to_trash', { path: a.path }).then((s) => {
      if (s) st.sum = s;
      st.dups = null;
      if (st.tab === 'dups') tab('dups'); else if (st.tab === 'files') tab('files'); else open(st.at === a.path ? st.root : st.at);
    }).catch(() => { $('error').textContent = t().binFailed; $('error').hidden = false; paint(); });
  }

  function paintRows() {
    const L = t();
    const ul = $('rows');
    ul.textContent = '';
    $('dupNote').hidden = st.tab !== 'dups';
    $('crumbs').hidden = st.tab !== 'folders';
    if (st.tab === 'dups') {
      if (!st.dups) { $('dupNote').textContent = st.progress && st.progress.stage === 'dups' ? L.dupWork(st.progress.a, st.progress.b) : L.dupHint; return; }
      $('dupNote').textContent = st.dups.length ? L.dupHint : L.dupNone;
      for (const g of st.dups) {
        const li = el('li', 'group');
        li.append(el('span', 'head', L.dupHead(g.paths.length, size(g.bytes))));
        for (const p of g.paths) { const row = el('div', 'p'); row.append(el('span', '', p), showBtn(p), binBtn(p, baseName(p), g.bytes)); row.firstChild.title = p; li.append(row); }
        ul.append(li);
      }
      return;
    }
    const max = st.rows.length ? st.rows[0].bytes : 0;
    for (const r of st.rows) {
      const li = el('li', 'row' + (r.dir && st.tab === 'folders' ? ' dir' : ''));
      const n = el('span', 'n');
      const name = el('b', '', r.dir ? r.name + SEP : r.name);
      n.append(name);
      const grew = st.diff && st.tab === 'folders' && st.at === st.root && r.dir ? st.diff.by[r.name] : 0;
      if (grew) n.append(el('span', 'grow', (grew > 0 ? '▲ ' : '▼ ') + size(Math.abs(grew))));
      if (st.tab === 'files') { n.append(el('span', 'muted', ' · ' + r.path)); n.title = r.path; }
      else if (r.dir) n.append(el('span', 'muted', ' · ' + L.in(r.files.toLocaleString(loc()))));
      const bar = el('div', 'bar');
      const fill = el('i');
      fill.style.width = core.share(r.bytes, max) + '%';
      bar.append(fill);
      li.append(n, el('span', 's', size(r.bytes)), showBtn(r.path), binBtn(r.path, r.name, r.bytes), bar);
      if (r.dir && st.tab === 'folders') {
        li.tabIndex = 0;
        const go = () => open(r.path);
        li.addEventListener('click', go);
        li.addEventListener('keydown', (e) => { if (e.key === 'Enter') go(); });
      }
      ul.append(li);
    }
  }

  function paintCrumbs() {
    const c = $('crumbs');
    c.textContent = '';
    if (!st.root) return;
    const rel = st.at.slice(st.root.length).split(/[\\/]/).filter(Boolean);
    const parts = [[st.root.split(/[\\/]/).filter(Boolean).pop() || st.root, st.root]];
    let acc = st.root;
    for (const p of rel) { acc = acc.replace(/[\\/]$/, '') + SEP + p; parts.push([p, acc]); }
    parts.forEach(([name, path], i) => {
      if (i) c.append(el('span', 'muted', '›'));
      const b = el('button', '', name);
      b.type = 'button';
      b.addEventListener('click', () => open(path));
      if (i === parts.length - 1) b.setAttribute('aria-current', 'page');
      c.append(b);
    });
  }

  function paint() {
    const L = t();
    document.documentElement.lang = st.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('askLabel').textContent = L.ask;
    $('home').textContent = L.home;
    $('choose').textContent = L.choose;
    $('readonly').textContent = L.readonly;
    $('again').textContent = L.again;
    for (const b of document.querySelectorAll('[data-tab]')) { b.textContent = L[b.dataset.tab]; b.setAttribute('aria-selected', String(b.dataset.tab === st.tab)); }
    $('pick').hidden = !!st.sum;
    $('results').hidden = !st.sum;
    $('home').disabled = $('choose').disabled = st.busy;
    $('scanning').hidden = !(st.busy && !st.sum);
    $('dropHint').textContent = t().dropHint;
    $('dropHint').hidden = st.busy;
    if (st.progress && st.progress.stage === 'scan') $('scanning').textContent = L.scanning(st.progress.a.toLocaleString(loc()), size(st.progress.b));
    else $('scanning').textContent = L.scanning(0, size(0));
    if (st.sum) $('total').textContent = L.total(size(st.sum.bytes), st.sum.files.toLocaleString(loc()));
    $('confirm').hidden = !st.ask;
    if (st.ask) $('sure').textContent = L.sure(st.ask.name, size(st.ask.bytes));
    $('no').textContent = L.no;
    $('yes').textContent = L.yes;
    paintKinds();
    paintSince();
    paintCrumbs();
    paintRows();
  }

  function open(path) { st.at = path; call('list', { at: path }).then((r) => { st.rows = r || []; paint(); }); }

  function scan(root) {
    if (!root) return;
    $('error').hidden = true;
    st.busy = true; st.progress = null; st.dups = null; st.tab = 'folders';
    paint();
    st.diff = null;
    call('scan', { root }).then((s) => {
      st.sum = s; st.root = s.root; st.at = s.root;
      return call('list', { at: s.root }).then((r) => { st.rows = r || []; compare(s.root, s.bytes, st.rows); });
    })
      .catch(() => { $('error').textContent = t().failed; $('error').hidden = false; })
      .finally(() => { st.busy = false; paint(); });
  }

  function tab(name) {
    st.tab = name;
    if (name === 'folders') open(st.at || st.root);
    else if (name === 'files') call('largest').then((r) => { st.rows = r || []; paint(); });
    else if (!st.dups) { paint(); call('find_duplicates').then((g) => { st.dups = g || []; paint(); }).catch(() => paint()); }
    paint();
  }

  if (T && T.event) T.event.listen('space', (e) => { st.progress = e.payload; paint(); });
  $('home').addEventListener('click', () => call('home_folder').then(scan));
  $('choose').addEventListener('click', () => call('pick_folder').then(scan));
  if (T && T.event) T.event.listen('tauri://drag-drop', (e) => { if (!st.busy && !st.ask) call('dropped_folder', { paths: (e.payload && e.payload.paths) || [] }).then(scan).catch(() => {}); });
  $('again').addEventListener('click', () => { st.ask = null; st.sum = null; st.root = ''; st.rows = []; st.dups = null; paint(); });
  for (const b of document.querySelectorAll('[data-tab]')) b.addEventListener('click', () => tab(b.dataset.tab));
  $('no').addEventListener('click', () => { st.ask = null; paint(); });
  $('yes').addEventListener('click', trashIt);
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.ask) { st.ask = null; paint(); } });
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });

  paint();
  load().then(paint);
}
