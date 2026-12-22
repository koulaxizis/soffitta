// Soffitta Junk cleaner: UI logic. Scanning and deleting run in Rust, by category id only.
{
  const TEXT = {
    en: {
      title: 'Junk cleaner', other: 'ΕΛ', canFree: 'You can free up', scanning: 'Checking…',
      clean: (s) => 'Clean selected (' + s + ')', nothing: 'Nothing selected', sure: (s) => 'Delete ' + s + ' for good?',
      no: 'No', yes: 'Yes, delete', go: (s) => 'Clean and continue (' + s + ')', goNothing: 'Nothing to clean, continue', skip: 'Skip', cleaning: 'Cleaning…', freed: (s) => 'Freed ' + s, again: 'Check again',
      skipped: (n) => n + ' skipped (in use)', failed: 'The cleaning stopped part-way; nothing else was deleted. Close open programs and press Check again.',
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
      last: (d, s, all) => 'Last clean: ' + d + ', ' + s + ' · ' + all + ' in total',
      space: (a, b) => 'Free space: ' + a + ' → ' + b + ' after cleaning', spaceNow: (a) => 'Free space: ' + a,
      info: 'What is this?',
      why: {
        temp: 'Files programs leave behind while they work. Nobody needs them once a day has passed.',
        thumbs: 'Small previews of your pictures and videos. The system makes them again when you open a folder.',
        trash: 'Files you already deleted. After this they cannot be taken back.',
        crash: 'Reports written when a program crashed. Only useful to its makers, and only for a few days.',
        logs: 'Diaries the system and programs keep about what they did. Old ones are not read by anyone.',
        shader: 'Ready-made pieces of graphics for games and the screen. They are made again when needed.',
        browser: 'Copies of web pages the browser kept to load them faster. Your passwords and history stay.'
      }
    },
    el: {
      title: 'Καθαρισμός άχρηστων', other: 'EN', canFree: 'Μπορείς να ελευθερώσεις', scanning: 'Έλεγχος…',
      clean: (s) => 'Καθάρισε τα επιλεγμένα (' + s + ')', nothing: 'Δεν επέλεξες τίποτα', sure: (s) => 'Οριστική διαγραφή ' + s + ';',
      no: 'Όχι', yes: 'Ναι, διαγραφή', go: (s) => 'Καθάρισε και συνέχισε (' + s + ')', goNothing: 'Τίποτα για καθάρισμα, συνέχεια', skip: 'Παράλειψη', cleaning: 'Καθαρισμός…', freed: (s) => 'Ελευθερώθηκαν ' + s, again: 'Νέος έλεγχος',
      skipped: (n) => n + ' παραλείφθηκαν (σε χρήση)', failed: 'Το καθάρισμα σταμάτησε στη μέση· δεν διαγράφηκε τίποτα άλλο. Κλείσε τα ανοιχτά προγράμματα και πάτα Νέος έλεγχος.',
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
      last: (d, s, all) => 'Τελευταίος καθαρισμός: ' + d + ', ' + s + ' · ' + all + ' συνολικά',
      space: (a, b) => 'Ελεύθερος χώρος: ' + a + ' → ' + b + ' μετά τον καθαρισμό', spaceNow: (a) => 'Ελεύθερος χώρος: ' + a,
      info: 'Τι είναι αυτό;',
      why: {
        temp: 'Αρχεία που αφήνουν τα προγράμματα όσο δουλεύουν. Μετά από μία μέρα δεν τα χρειάζεται κανείς.',
        thumbs: 'Μικρές προεπισκοπήσεις των εικόνων και βίντεό σου. Το σύστημα τις ξαναφτιάχνει όταν ανοίξεις έναν φάκελο.',
        trash: 'Αρχεία που έχεις ήδη σβήσει. Μετά από αυτό δεν επανέρχονται.',
        crash: 'Αναφορές που γράφονται όταν ένα πρόγραμμα κολλήσει. Χρήσιμες μόνο στους κατασκευαστές του, και μόνο για λίγες μέρες.',
        logs: 'Ημερολόγια που κρατούν το σύστημα και τα προγράμματα για ό,τι έκαναν. Τα παλιά δεν τα διαβάζει κανείς.',
        shader: 'Έτοιμα κομμάτια γραφικών για παιχνίδια και οθόνη. Ξαναφτιάχνονται όταν χρειαστούν.',
        browser: 'Αντίγραφα σελίδων που κράτησε ο περιηγητής για να ανοίγουν πιο γρήγορα. Οι κωδικοί και το ιστορικό σου μένουν.'
      }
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
    if (cmd === 'disk_space') return Promise.resolve([40802189312, 255999344640]);
    if (cmd === 'scan') return new Promise((r) => setTimeout(() => r(PREVIEW.scan), 400));
    if (cmd === 'clean') return Promise.resolve(args.ids.map((id) => { const f = PREVIEW.scan.find((x) => x.id === id); return { id, files: f.files, bytes: f.bytes - (id === 'temp' ? 4096 : 0), skipped: id === 'temp' ? 2 : 0 }; }));
    return Promise.resolve(null);
  };

  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    on: new Set(DEFAULT_ON), os: '', found: [], busy: true, phase: 'pick', result: null,
    last: null, // { at: ms, bytes, total } of the last clean, kept in the settings file
    disk: null, // [free, total] bytes of the home disk
    why: new Set(), // categories whose ⓘ explanation is open
    chain: null // the Hub step this window runs, if any: it waits here for the person's OK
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
      const info = document.createElement('button');
      info.type = 'button';
      info.className = 'info';
      info.textContent = 'ⓘ';
      info.title = T.info;
      info.setAttribute('aria-label', T.info + ' ' + name);
      info.setAttribute('aria-expanded', String(st.why.has(f.id)));
      info.addEventListener('click', (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        if (st.why.has(f.id)) st.why.delete(f.id); else st.why.add(f.id);
        paint();
      });
      strong.append(info);
      const small = document.createElement('span');
      small.className = 'note';
      small.textContent = note;
      text.append(strong, small);
      if (st.why.has(f.id)) {
        const w = document.createElement('span');
        w.className = 'why';
        w.textContent = T.why[f.id];
        text.append(w);
      }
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
    paintSpace(scanning);
    paintList();
    const n = chosen().length;
    $('cleanBtn').textContent = st.phase === 'cleaning' ? T.cleaning : st.chain ? (n ? T.go(size(chosenBytes())) : T.goNothing) : (n ? T.clean(size(chosenBytes())) : T.nothing);
    $('cleanBtn').disabled = st.busy || (n === 0 && !st.chain);
    $('skipBtn').hidden = !st.chain || st.phase === 'cleaning';
    $('skipBtn').disabled = st.busy;
    $('skipBtn').textContent = T.skip;
    $('cleanBtn').hidden = st.phase === 'confirm';
    $('confirm').hidden = st.phase !== 'confirm';
    $('sure').textContent = T.sure(size(chosenBytes()));
  }

  function paintSpace(scanning) {
    const T = t();
    const d = st.disk;
    $('space').hidden = !d || !(d[1] > 0);
    if ($('space').hidden) return;
    const [free, total] = d;
    const gain = scanning ? 0 : Math.min(chosenBytes(), total - free);
    $('spaceNow').style.width = (100 * free / total).toFixed(2) + '%';
    $('spaceGain').style.width = (100 * gain / total).toFixed(2) + '%';
    $('spaceText').textContent = gain > 0 ? T.space(size(free), size(free + gain)) : T.spaceNow(size(free));
  }

  const readSpace = () => call('disk_space').then((d) => { st.disk = Array.isArray(d) ? d : null; }).catch(() => { st.disk = null; });

  function showError() { $('error').textContent = t().failed; $('error').hidden = false; }

  function scan() {
    st.busy = true; st.phase = 'pick'; $('error').hidden = true;
    paint();
    return Promise.all([call('scan', { ids: IDS }).then((found) => { st.found = found; }), readSpace()])
      .catch(() => { showError(); if (st.chain) window.SoffittaChain.fail('scan failed'); })
      .finally(() => { st.busy = false; paint(); if (!st.chain) $('cleanBtn').focus(); });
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
      if (st.chain) window.SoffittaChain.done('bytes:' + st.result.bytes);
    }).catch(() => { st.phase = 'pick'; showError(); if (st.chain) window.SoffittaChain.fail('clean failed'); })
      .finally(() => { st.busy = false; paint(); if (st.phase === 'done') $('again').focus(); });
  }

  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  // In a chain the list itself is the preview and this press is the OK: it deletes only what is ticked.
  $('cleanBtn').addEventListener('click', () => {
    if (!st.chain) { st.phase = 'confirm'; paint(); $('no').focus(); return; }
    if (chosen().length) clean(); else window.SoffittaChain.done('bytes:0');
  });
  $('skipBtn').addEventListener('click', () => { if (st.chain) window.SoffittaChain.done('skipped'); });
  $('no').addEventListener('click', () => { st.phase = 'pick'; paint(); $('cleanBtn').focus(); });
  $('yes').addEventListener('click', clean);
  $('again').addEventListener('click', scan);
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.phase === 'confirm') { st.phase = 'pick'; paint(); } });

  // A step of a Hub chain: {ids}. Ticks those categories, checks, and waits for the person:
  // "Clean and continue", "Skip" or "Stop chain". Nothing is deleted without that press.
  function useChain(step) {
    if (!step) return;
    const ids = Array.isArray(step.params.ids) ? step.params.ids.filter((id) => IDS.includes(id)) : [];
    st.chain = step;
    st.on = new Set(ids);
    $('cleanBtn').removeAttribute('data-main'); // Enter never deletes in a chain: it takes a click
    window.SoffittaChain.bar(step);
  }

  Promise.all([load(), call('platform').then((os) => { st.os = os || ''; }).catch(() => {})])
    .then(() => window.SoffittaChain.get()).then(useChain).then(scan);
  paint();
}
