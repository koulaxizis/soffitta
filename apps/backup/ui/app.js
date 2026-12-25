// Soffitta Simple backup: UI logic. Copying runs in Rust; sources are never changed.
{
  const TEXT = {
    en: {
      title: 'Simple backup', other: 'ΕΛ', what: 'What to keep safe', add: '+ Add a folder', dropHint: 'or drag folders here', dropNone: 'Only folders can be added here. Drag a folder, or press + Add a folder.', remove: 'Remove',
      where: 'Where', pickDest: 'Pick a USB stick or disk', how: 'How', copy: 'Copy (changes only)', zip: 'Zip with date',
      keep: 'Keep the last', daily: 'Every day at', dailyNote: 'While the app is open', go: 'Back up now', working: 'Backing up…',
      done: 'Done', copied: (n, s) => n + ' files copied (' + s + ')', unchanged: (n) => n + ' unchanged', failed: (n) => n + ' could not be read',
      removed: (n) => n + ' old zips removed', open: 'Open the backup folder', restore: 'Restore', restoreBtn: 'Restore',
      restored: 'Restored into a new folder; it is now open.', progress: (n, s) => n + ' files · ' + s,
      last: (when, ok) => 'Last backup: ' + when + ', ' + (ok ? 'OK' : 'with problems'), never: 'No backup yet',
      checked: ' · checked ✓', badCopies: (n) => n + ' did not read back the same', skipTemp: 'Skip temporary files (cache, .tmp)',
      today: 'today', yesterday: 'yesterday', plugged: 'The backup disk is connected.', pluggedGo: 'Back up now',
      errors: { overlap: 'The destination cannot be inside a folder you back up, or the other way round.', busy: 'A backup is already running. Wait for it to finish.', other: 'The backup did not run. Check that the disk is connected and has free space, then press Back up now again.' }
    },
    el: {
      title: 'Απλό backup', other: 'EN', what: 'Τι να κρατάω', add: '+ Πρόσθεσε φάκελο', dropHint: 'ή σύρε φακέλους εδώ', dropNone: 'Εδώ μπαίνουν μόνο φάκελοι. Σύρε έναν φάκελο ή πάτα + Πρόσθεσε φάκελο.', remove: 'Αφαίρεση',
      where: 'Πού', pickDest: 'Διάλεξε USB ή δίσκο', how: 'Πώς', copy: 'Αντίγραφο (μόνο αλλαγές)', zip: 'Zip με ημερομηνία',
      keep: 'Κράτα τα τελευταία', daily: 'Κάθε μέρα στις', dailyNote: 'Όσο η εφαρμογή είναι ανοιχτή', go: 'Backup τώρα', working: 'Backup σε εξέλιξη…',
      done: 'Έτοιμο', copied: (n, s) => n + ' αρχεία αντιγράφηκαν (' + s + ')', unchanged: (n) => n + ' ίδια', failed: (n) => n + ' δεν διαβάστηκαν',
      removed: (n) => n + ' παλιά zip σβήστηκαν', open: 'Άνοιγμα φακέλου backup', restore: 'Επαναφορά', restoreBtn: 'Επαναφορά',
      restored: 'Η επαναφορά έγινε σε νέο φάκελο, που άνοιξε τώρα.', progress: (n, s) => n + ' αρχεία · ' + s,
      last: (when, ok) => 'Τελευταίο αντίγραφο: ' + when + ', ' + (ok ? 'ΟΚ' : 'με προβλήματα'), never: 'Δεν έχει γίνει ακόμα backup',
      checked: ' · ελέγχθηκε ✓', badCopies: (n) => n + ' δεν διαβάστηκαν σωστά από το αντίγραφο', skipTemp: 'Παράλειψη προσωρινών αρχείων (cache, .tmp)',
      today: 'σήμερα', yesterday: 'χθες', plugged: 'Ο δίσκος του backup συνδέθηκε.', pluggedGo: 'Backup τώρα',
      errors: { overlap: 'Ο προορισμός δεν μπορεί να είναι μέσα σε φάκελο που κρατάς, ούτε το αντίθετο.', busy: 'Τρέχει ήδη backup. Περίμενε να τελειώσει.', other: 'Το backup δεν έγινε. Δες ότι ο δίσκος είναι συνδεδεμένος και έχει χώρο, και πάτα ξανά Backup τώρα.' }
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const PREVIEW = { pick: ['C:\\Users\\Maria\\Documents', 'C:\\Users\\Maria\\Pictures\\Διακοπές 2026', 'E:\\'] };
  let previewPick = 0;
  const call = (cmd, args) => {
    if (T) return T.core.invoke(cmd, args);
    if (cmd === 'pick_folder') return Promise.resolve(PREVIEW.pick[previewPick++ % 3]);
    if (cmd === 'backup') return new Promise((r) => setTimeout(() => r({ copied: 412, unchanged: 3120, bytes: 1288490188, failed: 0, removed_zips: 0, checked: 412, bad: 0 }), 600));
    if (cmd === 'list_zips') return Promise.resolve([{ file: 'Documents 2026-12-19_2000.zip', name: 'Documents', stamp: '2026-12-19_2000', bytes: 52428800 }, { file: 'Documents 2026-12-18_2000.zip', name: 'Documents', stamp: '2026-12-18_2000', bytes: 51380224 }]);
    return Promise.resolve(null);
  };
  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    sources: [], dest: '', mode: 'copy', keep: 5, daily: false, time: '20:00', lastDay: '',
    lastAt: 0, lastOk: true, lastChecked: false, // the last finished backup, kept in the settings file
    skipTemp: true, // leave out caches and half-written files
    present: null, plugged: false, // is the destination there now; did it just appear
    busy: false, report: null, progress: null, snaps: [], note: '',
    chain: null // the Hub step this window runs, if any
  };
  const t = () => TEXT[st.lang];
  const loc = () => (st.lang === 'el' ? 'el-GR' : 'en-GB');
  function size(bytes) {
    const u = ['B', 'KB', 'MB', 'GB', 'TB']; let i = 0, n = bytes;
    while (n >= 1000 && i < u.length - 1) { n /= 1024; i++; }
    const d = i >= 3 ? 1 : 0;
    return n.toLocaleString(loc(), { maximumFractionDigits: d, minimumFractionDigits: d }) + ' ' + u[i];
  }
  const pad = (n) => String(n).padStart(2, '0');
  const stamp = (d) => d.getFullYear() + '-' + pad(d.getMonth() + 1) + '-' + pad(d.getDate()) + '_' + pad(d.getHours()) + pad(d.getMinutes());
  const today = () => stamp(new Date()).slice(0, 10);

  const save = () => call('save_settings', { json: JSON.stringify({ lang: st.lang, sources: st.sources, dest: st.dest, mode: st.mode, keep: st.keep, daily: st.daily, time: st.time, lastDay: st.lastDay, lastAt: st.lastAt, lastOk: st.lastOk, lastChecked: st.lastChecked, skipTemp: st.skipTemp }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (Array.isArray(s.sources)) st.sources = s.sources.filter((x) => typeof x === 'string').slice(0, 20);
    if (typeof s.dest === 'string') st.dest = s.dest;
    if (s.mode === 'copy' || s.mode === 'zip') st.mode = s.mode;
    if (Number.isInteger(s.keep) && s.keep >= 1 && s.keep <= 100) st.keep = s.keep;
    st.daily = s.daily === true;
    if (typeof s.time === 'string' && /^\d\d:\d\d$/.test(s.time)) st.time = s.time;
    if (typeof s.lastDay === 'string') st.lastDay = s.lastDay;
    if (Number.isFinite(s.lastAt) && s.lastAt > 0) { st.lastAt = s.lastAt; st.lastOk = s.lastOk !== false; st.lastChecked = s.lastChecked === true; }
    if (typeof s.skipTemp === 'boolean') st.skipTemp = s.skipTemp;
  }).catch(() => {});

  function when(ms) {
    const d = new Date(ms), now = new Date();
    const day = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const diff = Math.round((day(now) - day(d)) / 86400000);
    const hm = pad(d.getHours()) + ':' + pad(d.getMinutes());
    if (diff === 0) return t().today + ' ' + hm;
    if (diff === 1) return t().yesterday + ' ' + hm;
    return d.toLocaleDateString(loc(), { day: 'numeric', month: 'short' }) + ' ' + hm;
  }

  const refreshSnaps = () => (st.dest && st.mode === 'zip' ? call('list_zips', { dest: st.dest }).then((v) => { st.snaps = v || []; paint(); }).catch(() => {}) : (st.snaps = [], Promise.resolve()));

  function paint() {
    const L = t();
    document.documentElement.lang = st.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('whatLabel').textContent = L.what;
    $('addSource').textContent = L.add;
    $('dropHint').textContent = L.dropHint;
    $('dropHint').hidden = st.sources.length >= 20;
    $('whereLabel').textContent = L.where;
    $('dest').textContent = '';
    const db = document.createElement('bdi'); db.textContent = st.dest || L.pickDest; $('dest').append(db);
    $('dest').title = st.dest;
    $('howLabel').textContent = L.how;
    for (const b of document.querySelectorAll('[data-mode]')) { b.textContent = L[b.dataset.mode]; b.setAttribute('aria-checked', String(b.dataset.mode === st.mode)); }
    $('keepRow').hidden = st.mode !== 'zip';
    $('keepLabel').textContent = L.keep;
    if (document.activeElement !== $('keep')) $('keep').value = st.keep;
    $('dailyLabel').textContent = L.daily;
    $('dailyNote').textContent = L.dailyNote;
    $('daily').checked = st.daily;
    $('time').value = st.time;
    $('time').disabled = !st.daily;
    const ul = $('sources');
    ul.textContent = '';
    st.sources.forEach((p, i) => {
      const li = document.createElement('li');
      const span = document.createElement('span');
      span.className = 'path'; span.title = p;
      const bd = document.createElement('bdi'); bd.textContent = p; span.append(bd);
      const x = document.createElement('button');
      x.type = 'button'; x.textContent = '✕'; x.setAttribute('aria-label', L.remove + ' ' + p);
      x.disabled = st.busy;
      x.addEventListener('click', () => { st.sources.splice(i, 1); save(); paint(); });
      li.append(span, x);
      ul.append(li);
    });
    $('addSource').disabled = st.busy || st.sources.length >= 20;
    $('dest').disabled = st.busy;
    $('go').disabled = st.busy || !st.sources.length || !st.dest;
    $('go').textContent = st.busy ? L.working : L.go;
    $('lastline').hidden = !st.sources.length;
    $('lastline').textContent = st.lastAt ? L.last(when(st.lastAt), st.lastOk) + (st.lastOk && st.lastChecked ? L.checked : '') : L.never;
    $('skipTemp').checked = st.skipTemp;
    $('skipTempLabel').textContent = L.skipTemp;
    $('lastline').classList.toggle('bad', !!st.lastAt && !st.lastOk);
    $('plugged').hidden = !st.plugged || st.busy;
    $('pluggedText').textContent = L.plugged;
    $('pluggedGo').textContent = L.pluggedGo;
    const r = st.report;
    $('report').hidden = !(st.busy || r || st.note);
    $('reportTitle').textContent = st.busy ? L.working : (r ? L.done : '');
    $('progress').hidden = !st.busy;
    if (st.progress) $('progress').textContent = L.progress(st.progress.files.toLocaleString(loc()), size(st.progress.bytes)) + ' · ' + st.progress.current;
    const parts = [];
    if (r) {
      parts.push(L.copied(r.copied.toLocaleString(loc()), size(r.bytes)));
      if (r.unchanged) parts.push(L.unchanged(r.unchanged.toLocaleString(loc())));
      if (r.failed) parts.push(L.failed(r.failed));
      if (r.bad) parts.push(L.badCopies(r.bad));
      if (r.removed_zips) parts.push(L.removed(r.removed_zips));
    }
    if (st.note) parts.push(st.note);
    $('reportText').textContent = parts.join(' · ');
    $('openDest').hidden = st.busy || !st.dest || !r;
    $('openDest').textContent = L.open;
    $('restoreBox').hidden = st.busy || st.mode !== 'zip' || !st.snaps.length;
    $('restoreLabel').textContent = L.restore;
    const sn = $('snaps');
    sn.textContent = '';
    for (const s of st.snaps.slice(0, 6)) {
      const li = document.createElement('li');
      const span = document.createElement('span');
      span.textContent = s.name + ' · ' + s.stamp.replace('_', ' ').replace(/(\d\d)(\d\d)(?=(-\d)?$)/, '$1:$2') + ' · ' + size(s.bytes);
      const b = document.createElement('button');
      b.type = 'button'; b.className = 'ghost'; b.textContent = L.restoreBtn; b.disabled = st.busy;
      b.addEventListener('click', () => {
        st.note = '';
        call('restore', { dest: st.dest, file: s.file }).then(() => { st.note = t().restored; st.report = null; paint(); }).catch(() => showError('other'));
      });
      li.append(span, b);
      sn.append(li);
    }
  }

  function showError(key) { $('error').textContent = t().errors[key] || t().errors.other; $('error').toggleAttribute('data-noreport', key === 'busy' || key === 'overlap'); $('error').hidden = false; }

  function run() {
    if (st.busy || !st.sources.length || !st.dest) return Promise.reject(new Error('not ready'));
    $('error').hidden = true;
    st.busy = true; st.report = null; st.note = ''; st.progress = null; st.plugged = false;
    paint();
    return call('backup', { job: { sources: st.sources, dest: st.dest, mode: st.mode, keep: st.keep, stamp: stamp(new Date()), skipTemp: st.skipTemp } })
      .then((r) => { st.report = r; st.lastDay = today(); st.lastAt = Date.now(); st.lastOk = !r.failed && !r.bad; st.lastChecked = !r.bad; save(); return r; })
      .catch((e) => { st.lastAt = Date.now(); st.lastOk = false; save(); showError(String(e).includes('overlap') ? 'overlap' : String(e).includes('busy') ? 'busy' : 'other'); throw e; })
      .finally(() => { st.busy = false; paint(); refreshSnaps(); });
  }

  // Daily: once a day, at or after the set time, while the app is open.
  setInterval(() => {
    if (!st.daily || st.busy || st.chain || st.lastDay === today()) return;
    const now = new Date();
    if (pad(now.getHours()) + ':' + pad(now.getMinutes()) >= st.time) run().catch(() => {});
  }, 30000);

  // The USB stick or disk: notice when it is plugged in (it was missing, now it is there).
  function watchDest() {
    if (!st.dest || st.busy) return;
    const dest = st.dest;
    call('dest_present', { dest }).then((here) => {
      if (dest !== st.dest) return;
      if (here && st.present === false && st.sources.length) { st.plugged = true; call('notice').catch(() => {}); }
      if (!here) st.plugged = false;
      st.present = !!here;
      paint();
    }).catch(() => {});
  }
  setInterval(watchDest, 4000);

  if (T && T.event) T.event.listen('backup', (e) => { st.progress = e.payload; paint(); });

  $('addSource').addEventListener('click', () => call('pick_folder').then((p) => { if (p && !st.sources.includes(p)) { st.sources.push(p); save(); paint(); } }));
  if (T) {
    T.event.listen('tauri://drag-drop', (e) => {
      if (st.busy) return;
      call('dropped_folders', { paths: (e.payload && e.payload.paths) || [] }).then((dirs) => {
        if (!dirs.length) { $('error').textContent = t().dropNone; $('error').setAttribute('data-noreport', ''); $('error').hidden = false; return; }
        $('error').hidden = true;
        dirs.forEach((p) => { if (!st.sources.includes(p) && st.sources.length < 20) st.sources.push(p); });
        save(); paint();
      }).catch(() => {});
    });
  }
  $('dest').addEventListener('click', () => call('pick_folder').then((p) => { if (p) { st.dest = p; st.present = true; st.plugged = false; save(); paint(); refreshSnaps(); } }));
  $('pluggedGo').addEventListener('click', () => run().catch(() => {}));
  for (const b of document.querySelectorAll('[data-mode]')) b.addEventListener('click', () => { st.mode = b.dataset.mode; save(); paint(); refreshSnaps(); });
  $('keep').addEventListener('change', () => { const n = Math.round(Number($('keep').value)); st.keep = Number.isFinite(n) ? Math.min(100, Math.max(1, n)) : 5; save(); paint(); });
  $('skipTemp').addEventListener('change', () => { st.skipTemp = $('skipTemp').checked; save(); paint(); });
  $('daily').addEventListener('change', () => { st.daily = $('daily').checked; save(); paint(); });
  $('time').addEventListener('change', () => { if (/^\d\d:\d\d$/.test($('time').value)) { st.time = $('time').value; save(); } });
  $('openDest').addEventListener('click', () => call('open_backup_folder', { dest: st.dest }));
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('go').addEventListener('click', () => run().catch(() => {}));

  // A step of a Hub chain (no values of its own): runs the backup set up here, once.
  // It counts as done when it ran, even if some files could not be read (the report says so).
  function runChain(step) {
    st.chain = step;
    window.SoffittaChain.bar(step);
    if (!st.sources.length || !st.dest) { window.SoffittaChain.fail('not set up'); return; }
    run().then((r) => window.SoffittaChain.done('files:' + r.copied + (r.failed || r.bad ? ':problems' : '')))
      .catch((e) => window.SoffittaChain.fail(String(e).includes('overlap') ? 'overlap' : 'backup failed'));
  }

  paint();
  load().then(() => { paint(); refreshSnaps(); watchDest(); })
    .then(() => window.SoffittaChain.get()).then((step) => { if (step) runChain(step); });
}
