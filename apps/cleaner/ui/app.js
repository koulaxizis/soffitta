// Soffitta Junk cleaner: UI logic. Scanning and deleting run in Rust, by category id only.
{
  const TEXT = {
    en: {
      title: 'Junk cleaner', other: 'ΕΛ', canFree: 'You can free up', scanning: 'Checking…',
      clean: (s) => 'Clean selected (' + s + ')', nothing: 'Nothing selected', sure: (s) => 'Delete ' + s + ' for good?',
      no: 'No', yes: 'Yes, delete', cleaning: 'Cleaning…', freed: (s) => 'Freed ' + s, again: 'Check again',
      skipped: (n) => n + ' skipped (in use)', failed: 'Something went wrong. Nothing else was deleted.',
      cats: {
        temp: ['Temporary files', 'Older than 1 day'],
        thumbs: ['Thumbnails', 'Made again when needed'],
        trash: ['Trash', 'Emptied for good'],
        trashWin: ['Recycle Bin', 'Emptied for good'],
        crash: ['Crash reports', 'Older than 7 days'],
        logs: ['Old logs', 'Older than 30 days'],
        shader: ['Graphics caches', 'Older than 7 days'],
        browser: ['Browser cache', 'Only for closed browsers']
      },
      open: (b) => 'Close ' + b + ' first', perm: 'Needs permission (Full Disk Access)',
      last: (d, s, all) => 'Last clean: ' + d + ', ' + s + ' · ' + all + ' in total'
    },
    el: {
      title: 'Καθαρισμός άχρηστων', other: 'EN', canFree: 'Μπορείς να ελευθερώσεις', scanning: 'Έλεγχος…',
      clean: (s) => 'Καθάρισε τα επιλεγμένα (' + s + ')', nothing: 'Δεν επέλεξες τίποτα', sure: (s) => 'Οριστική διαγραφή ' + s + ';',
      no: 'Όχι', yes: 'Ναι, διαγραφή', cleaning: 'Καθαρισμός…', freed: (s) => 'Ελευθερώθηκαν ' + s, again: 'Νέος έλεγχος',
      skipped: (n) => n + ' παραλείφθηκαν (σε χρήση)', failed: 'Κάτι πήγε στραβά. Δεν διαγράφηκε τίποτα άλλο.',
      cats: {
        temp: ['Προσωρινά αρχεία', 'Παλιότερα από 1 μέρα'],
        thumbs: ['Μικρογραφίες', 'Ξαναφτιάχνονται όταν χρειαστούν'],
        trash: ['Κάδος', 'Αδειάζει οριστικά'],
        trashWin: ['Κάδος ανακύκλωσης', 'Αδειάζει οριστικά'],
        crash: ['Αναφορές σφαλμάτων', 'Παλιότερες από 7 μέρες'],
        logs: ['Παλιά αρχεία καταγραφής', 'Παλιότερα από 30 μέρες'],
        shader: ['Cache γραφικών', 'Παλιότερη από 7 μέρες'],
        browser: ['Cache περιηγητή', 'Μόνο για κλειστούς περιηγητές']
      },
      open: (b) => 'Κλείσε πρώτα: ' + b, perm: 'Θέλει άδεια (Πλήρης πρόσβαση δίσκου)',
      last: (d, s, all) => 'Τελευταίος καθαρισμός: ' + d + ', ' + s + ' · ' + all + ' συνολικά'
    }
  };
  const IDS = ['temp', 'thumbs', 'trash', 'crash', 'logs', 'shader', 'browser'];
  const DEFAULT_ON = ['temp', 'thumbs', 'crash'];
  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__ && window.__TAURI__.core;
  // Browser preview (no Tauri): sample numbers, nothing is touched.
  const PREVIEW = {
    platform: 'windows',
    scan: [
      { id: 'temp', offered: true, files: 812, bytes: 734003200, open: [], needs_permission: false },
      { id: 'thumbs', offered: true, files: 6, bytes: 98566144, open: [], needs_permission: false },
      { id: 'trash', offered: true, files: 41, bytes: 1288490188, open: [], needs_permission: false },
      { id: 'crash', offered: true, files: 3, bytes: 52428800, open: [], needs_permission: false },
      { id: 'logs', offered: false, files: 0, bytes: 0, open: [], needs_permission: false },
      { id: 'shader', offered: true, files: 120, bytes: 157286400, open: [], needs_permission: false },
      { id: 'browser', offered: true, files: 3000, bytes: 412090368, open: ['Chrome'], needs_permission: false }
    ]
  };
  const call = (cmd, args) => {
    if (tauri) return tauri.invoke(cmd, args);
    if (cmd === 'platform') return Promise.resolve(PREVIEW.platform);
    if (cmd === 'scan') return new Promise((r) => setTimeout(() => r(PREVIEW.scan), 400));
    if (cmd === 'clean') return Promise.resolve(args.ids.map((id) => { const f = PREVIEW.scan.find((x) => x.id === id); return { id, files: f.files, bytes: f.bytes - (id === 'temp' ? 4096 : 0), skipped: id === 'temp' ? 2 : 0 }; }));
    return Promise.resolve(null);
  };

  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    on: new Set(DEFAULT_ON), os: '', found: [], busy: true, phase: 'pick', result: null,
    last: null // { at: ms, bytes, total } of the last clean, kept in the settings file
  };
  const t = () => TEXT[st.lang];

  // Portable: settings are kept in soffitta-cleaner.json next to the app.
  const save = () => { call('save_settings', { json: JSON.stringify({ lang: st.lang, on: [...st.on], last: st.last }) }).catch(() => {}); };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (Array.isArray(s.on)) st.on = new Set(s.on.filter((id) => IDS.includes(id)));
    const l = s.last;
    if (l && Number.isFinite(l.at) && Number.isFinite(l.bytes) && Number.isFinite(l.total) && l.bytes >= 0 && l.total >= l.bytes) st.last = { at: l.at, bytes: l.bytes, total: l.total };
  }).catch(() => {});

  function size(bytes) {
    const loc = st.lang === 'el' ? 'el-GR' : 'en-GB';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let i = 0, n = bytes;
    while (n >= 1000 && i < units.length - 1) { n /= 1024; i++; }
    const digits = i >= 3 ? 1 : 0;
    return n.toLocaleString(loc, { maximumFractionDigits: digits, minimumFractionDigits: digits }) + ' ' + units[i];
  }

  const usable = (f) => f.offered && !f.needs_permission && f.files > 0;
  const chosen = () => st.found.filter((f) => usable(f) && st.on.has(f.id));
  const chosenBytes = () => chosen().reduce((a, f) => a + f.bytes, 0);

  function paintList() {
    const T = t();
    const ul = $('list');
    ul.textContent = '';
    for (const f of st.found) {
      if (!f.offered) continue;
      const [name, note] = T.cats[f.id === 'trash' && st.os === 'windows' ? 'trashWin' : f.id];
      const li = document.createElement('li');
      const label = document.createElement('label');
      const input = document.createElement('input');
      input.type = 'checkbox';
      input.checked = st.on.has(f.id) && usable(f);
      input.disabled = st.busy || !usable(f);
      input.addEventListener('change', () => {
        if (input.checked) st.on.add(f.id); else st.on.delete(f.id);
        save();
        paint();
      });
      const box = document.createElement('span');
      box.className = 'box';
      const text = document.createElement('span');
      const strong = document.createElement('span');
      strong.className = 'name';
      strong.textContent = name;
      const small = document.createElement('span');
      small.className = 'note';
      small.textContent = note;
      text.append(strong, small);
      const extra = f.needs_permission ? T.perm : (f.open && f.open.length ? T.open(f.open.join(', ')) : '');
      if (extra) {
        const a = document.createElement('span');
        a.className = 'note alert';
        a.textContent = extra;
        text.append(a);
      }
      const sz = document.createElement('span');
      sz.className = 'size';
      sz.textContent = f.needs_permission ? '–' : size(f.bytes);
      label.append(input, box, text, sz);
      li.append(label);
      ul.append(li);
    }
  }

  function paint() {
    const T = t();
    document.documentElement.lang = st.lang;
    document.title = T.title;
    $('title').textContent = T.title;
    $('lang').textContent = T.other;
    $('no').textContent = T.no;
    $('yes').textContent = T.yes;
    $('again').textContent = T.again;
    $('pick').hidden = st.phase === 'done';
    $('done').hidden = st.phase !== 'done';
    $('totalLabel').hidden = st.phase === 'done';
    $('total').parentElement.hidden = st.phase === 'done';
    if (st.phase === 'done') {
      const r = st.result;
      $('freed').textContent = T.freed(size(r.bytes));
      $('skipped').hidden = r.skipped === 0;
      $('skipped').textContent = T.skipped(r.skipped);
      return;
    }
    const scanning = st.busy && st.phase === 'pick';
    $('totalLabel').textContent = T.canFree;
    $('total').textContent = scanning ? T.scanning : size(chosenBytes());
    $('last').hidden = !st.last;
    if (st.last) {
      const d = new Date(st.last.at).toLocaleDateString(st.lang === 'el' ? 'el-GR' : 'en-GB', { day: 'numeric', month: 'short' });
      $('last').textContent = T.last(d, size(st.last.bytes), size(st.last.total));
    }
    paintList();
    const n = chosen().length;
    $('cleanBtn').textContent = st.phase === 'cleaning' ? T.cleaning : (n ? T.clean(size(chosenBytes())) : T.nothing);
    $('cleanBtn').disabled = st.busy || n === 0;
    $('cleanBtn').hidden = st.phase === 'confirm';
    $('confirm').hidden = st.phase !== 'confirm';
    $('sure').textContent = T.sure(size(chosenBytes()));
  }

  function showError() { $('error').textContent = t().failed; $('error').hidden = false; }

  function scan() {
    st.busy = true; st.phase = 'pick'; $('error').hidden = true;
    paint();
    return call('scan', { ids: IDS }).then((found) => { st.found = found; }).catch(showError)
      .finally(() => { st.busy = false; paint(); $('cleanBtn').focus(); });
  }

  function clean() {
    const ids = chosen().map((f) => f.id);
    st.busy = true; st.phase = 'cleaning';
    paint();
    call('clean', { ids }).then((res) => {
      st.result = res.reduce((a, r) => ({ bytes: a.bytes + r.bytes, skipped: a.skipped + r.skipped }), { bytes: 0, skipped: 0 });
      st.last = { at: Date.now(), bytes: st.result.bytes, total: (st.last ? st.last.total : 0) + st.result.bytes };
      save();
      st.phase = 'done';
    }).catch(() => { st.phase = 'pick'; showError(); })
      .finally(() => { st.busy = false; paint(); if (st.phase === 'done') $('again').focus(); });
  }

  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('cleanBtn').addEventListener('click', () => { st.phase = 'confirm'; paint(); $('no').focus(); });
  $('no').addEventListener('click', () => { st.phase = 'pick'; paint(); $('cleanBtn').focus(); });
  $('yes').addEventListener('click', clean);
  $('again').addEventListener('click', scan);
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.phase === 'confirm') { st.phase = 'pick'; paint(); } });

  Promise.all([load(), call('platform').then((os) => { st.os = os || ''; }).catch(() => {})]).then(scan);
  paint();
}
