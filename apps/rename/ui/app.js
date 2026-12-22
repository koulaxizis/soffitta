// Soffitta Batch rename: UI logic. Names are worked out here (date rules shared with orOS,
// Claude/Κοινό/shared/soffitta-oros/rename-date.md); Rust checks every pair again and renames.
{
  const TEXT = {
    en: {
      title: 'Batch rename', other: 'ΕΛ', folder: 'Pick a folder, or drag it here', number: 'Numbers', date: 'Date', replace: 'Replace', tidy: 'Tidy up',
      cases: { keep: 'As they are', lower: 'lower case', title: 'Capital Each Word' }, dashes: 'spaces → -', noAcc: 'no accents', grk: 'greeklish',
      base: 'Name', start: 'Starting at', before: 'Before the name', instead: 'Instead of the name', datetime: 'Date and time', dateOnly: 'Date only',
      dateNote: 'From the photo (EXIF), the name, or the date it was changed.', find: 'Find', with: 'Replace with',
      undo: 'Undo', go: (n) => (n ? 'Rename ' + n + ' files' : 'Nothing to rename'), empty: 'No files in this folder.',
      sum: (n, c) => n + ' files' + (c ? ' · ' + c + ' name clashes, fix them first' : ''), done: (n) => n + ' files renamed. Undo puts them back.',
      undone: 'Names put back.', failed: 'The renaming did not happen and nothing was changed. Close any program that has these files open and try again.',
      all: 'All', none: 'None', undoN: (n) => 'Undo last rename (' + n + ')', pick: (n, m) => n + ' of ' + m + ' files ticked'
    },
    el: {
      title: 'Μαζική μετονομασία', other: 'EN', folder: 'Διάλεξε φάκελο ή σύρε τον εδώ', number: 'Αρίθμηση', date: 'Ημερομηνία', replace: 'Αντικατάσταση', tidy: 'Τακτοποίηση',
      cases: { keep: 'Ως έχουν', lower: 'πεζά', title: 'Κεφαλαίο Σε Κάθε Λέξη' }, dashes: 'κενά → -', noAcc: 'χωρίς τόνους', grk: 'greeklish',
      base: 'Όνομα', start: 'Από τον αριθμό', before: 'Πριν από το όνομα', instead: 'Αντί για το όνομα', datetime: 'Ημερομηνία και ώρα', dateOnly: 'Μόνο ημερομηνία',
      dateNote: 'Από τη φωτογραφία (EXIF), το όνομα ή την ημερομηνία αλλαγής.', find: 'Βρες', with: 'Βάλε',
      undo: 'Αναίρεση', go: (n) => (n ? 'Μετονόμασε ' + n + ' αρχεία' : 'Τίποτα για αλλαγή'), empty: 'Δεν υπάρχουν αρχεία σε αυτόν τον φάκελο.',
      sum: (n, c) => n + ' αρχεία' + (c ? ' · ' + c + ' ίδια ονόματα, διόρθωσέ τα πρώτα' : ''), done: (n) => 'Μετονομάστηκαν ' + n + ' αρχεία. Η Αναίρεση τα επαναφέρει.',
      undone: 'Τα ονόματα επανήλθαν.', failed: 'Η μετονομασία δεν έγινε και δεν άλλαξε τίποτα. Κλείσε όποιο πρόγραμμα έχει ανοιχτά αυτά τα αρχεία και ξαναδοκίμασε.',
      all: 'Όλα', none: 'Κανένα', undoN: (n) => 'Αναίρεση τελευταίας μετονομασίας (' + n + ')', pick: (n, m) => n + ' από ' + m + ' αρχεία επιλεγμένα'
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const PREVIEW = [
    { name: 'IMG_20240102_030405.jpg', mtime: 1704164645000, exif: '2024:01:02 03:04:05' },
    { name: 'IMG_2041.JPG', mtime: 1720000000000, exif: '2024:07:03 12:30:00' },
    { name: 'IMG-20240710-WA0001.jpg', mtime: 1720600000000, exif: null },
    { name: 'scan.pdf', mtime: 1734600000000, exif: null }
  ];
  const call = (cmd, args) => {
    if (T) return T.core.invoke(cmd, args);
    if (cmd === 'pick_folder') return Promise.resolve('C:\\Users\\Maria\\Pictures\\Διακοπές 2024');
    if (cmd === 'list') return Promise.resolve(PREVIEW);
    if (cmd === 'rename') return Promise.resolve({ renamed: args.pairs.length, undo: args.pairs.map((p) => ({ from: p.to, to: p.from })) });
    return Promise.resolve(null);
  };
  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    dir: '', files: [], skip: new Set(), mode: 'number', base: '', start: 1, where: 'before', fmt: 'datetime', find: '', with: '', undo: null, note: '',
    tidy: { caseMode: 'lower', dashes: true, noAccents: false, greeklish: false } // the Tidy up choices
  };
  const t = () => TEXT[st.lang];
  const pad = (n, w) => String(n).padStart(w || 2, '0');

  const splitExt = (n) => { const i = n.lastIndexOf('.'); return i > 0 ? [n.slice(0, i), n.slice(i)] : [n, '']; };
  const BAD = /[\\/:*?"<>|\u0000-\u001f]/g;
  const clean = (s) => s.replace(BAD, '_');

  // Shared with orOS: EXIF, then a date in the name, then the modified time (local wall clock).
  function dateFromName(name) {
    const m = name.match(/((?:19|20)\d\d)[-_.]?(\d\d)[-_.]?(\d\d)(?:[ _\-T.]?(\d\d)[-_.:]?(\d\d)[-_.:]?(\d\d))?/);
    if (!m) return null;
    const [y, mo, d] = [+m[1], +m[2], +m[3]];
    if (mo < 1 || mo > 12 || d < 1 || d > 31) return null;
    let h = 12, mi = 0, s = 0;
    if (m[4] != null && +m[4] < 24 && +m[5] < 60 && +m[6] < 60) { h = +m[4]; mi = +m[5]; s = +m[6]; }
    return [y, mo, d, h, mi, s];
  }
  function pickDate(f) {
    if (f.exif) { const p = f.exif.split(/[: ]/).map(Number); if (p.length === 6 && p.every(Number.isFinite)) return p; }
    const n = dateFromName(f.name);
    if (n) return n;
    const d = new Date(f.mtime);
    return [d.getFullYear(), d.getMonth() + 1, d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()];
  }
  const dateStamp = (p, fmt) => p[0] + '-' + pad(p[1]) + '-' + pad(p[2]) + (fmt === 'date' ? '' : '_' + pad(p[3]) + pad(p[4]) + pad(p[5]));

  // Only ticked files change; numbers count the ticked files only.
  function plan() {
    const n = st.files.filter((f) => !st.skip.has(f.name)).length;
    const width = Math.max(2, String(st.start + n - 1).length);
    const seen = {};
    let i = -1;
    return st.files.map((f) => {
      const [stem, ext] = splitExt(f.name);
      let to = f.name;
      if (st.skip.has(f.name)) return { from: f.name, to, off: true };
      i++;
      if (st.mode === 'number') {
        const num = pad(st.start + i, width);
        to = (st.base.trim() ? clean(st.base.trim()) + ' ' : '') + num + ext;
      } else if (st.mode === 'date') {
        const stamp = dateStamp(pickDate(f), st.fmt);
        if (st.where === 'before') to = stamp + ' ' + stem + ext;
        else { const k = stamp + ext.toLowerCase(); seen[k] = (seen[k] || 0) + 1; to = stamp + (seen[k] > 1 ? '-' + seen[k] : '') + ext; }
      } else if (st.mode === 'tidy') {
        const stem2 = clean(window.SoffittaTidy.tidyName(stem, st.tidy));
        to = (stem2 || stem) + (st.tidy.caseMode === 'lower' ? ext.toLowerCase() : ext);
      } else if (st.find) {
        to = clean(stem.split(st.find).join(st.with)).trim() + ext;
      }
      return { from: f.name, to };
    });
  }

  function clashes(pairs) {
    const count = {};
    for (const p of pairs) { const k = p.to.toLowerCase(); count[k] = (count[k] || 0) + 1; }
    return pairs.map((p) => count[p.to.toLowerCase()] > 1 || !p.to || p.to.startsWith('.'));
  }

  function paint() {
    const L = t();
    document.documentElement.lang = st.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('folder').textContent = '';
    const b = document.createElement('bdi'); b.textContent = st.dir || L.folder; $('folder').append(b);
    for (const x of document.querySelectorAll('[data-mode]')) { x.textContent = L[x.dataset.mode]; x.setAttribute('aria-checked', String(x.dataset.mode === st.mode)); }
    for (const x of document.querySelectorAll('[data-where]')) { x.textContent = L[x.dataset.where]; x.setAttribute('aria-checked', String(x.dataset.where === st.where)); }
    for (const x of document.querySelectorAll('[data-fmt]')) { x.textContent = x.dataset.fmt === 'date' ? L.dateOnly : L.datetime; x.setAttribute('aria-checked', String(x.dataset.fmt === st.fmt)); }
    $('optNumber').hidden = st.mode !== 'number';
    $('optDate').hidden = st.mode !== 'date';
    $('optReplace').hidden = st.mode !== 'replace';
    $('optTidy').hidden = st.mode !== 'tidy';
    for (const x of document.querySelectorAll('[data-case]')) { x.textContent = L.cases[x.dataset.case]; x.setAttribute('aria-checked', String(x.dataset.case === st.tidy.caseMode)); }
    $('dashes').checked = st.tidy.dashes; $('noAcc').checked = st.tidy.noAccents || st.tidy.greeklish; $('grk').checked = st.tidy.greeklish;
    $('noAcc').disabled = st.tidy.greeklish;
    $('dashesLabel').textContent = L.dashes; $('noAccLabel').textContent = L.noAcc; $('grkLabel').textContent = L.grk;
    $('baseLabel').textContent = L.base; $('startLabel').textContent = L.start;
    $('findLabel').textContent = L.find; $('withLabel').textContent = L.with;
    $('dateNote').textContent = L.dateNote;
    const undoHere = st.undo && st.undo.dir === st.dir ? st.undo.pairs : null;
    $('undo').textContent = undoHere ? L.undoN(undoHere.length) : L.undo;
    $('undo').disabled = !undoHere;
    $('picks').hidden = !st.files.length;
    $('all').textContent = L.all; $('none').textContent = L.none;
    const pairs = plan();
    const bad = clashes(pairs);
    const ul = $('preview');
    ul.textContent = '';
    if (st.dir && !st.files.length) { const li = document.createElement('li'); li.textContent = L.empty; ul.append(li); }
    pairs.forEach((p, i) => {
      const li = document.createElement('li');
      li.className = p.off ? 'off' : (bad[i] ? 'bad' : (p.from === p.to ? 'same' : ''));
      const box = document.createElement('input');
      box.type = 'checkbox'; box.checked = !p.off; box.setAttribute('aria-label', p.from);
      box.addEventListener('change', () => { if (box.checked) st.skip.delete(p.from); else st.skip.add(p.from); st.note = ''; paint(); });
      const a = document.createElement('span'); a.textContent = p.from; a.title = p.from;
      const ar = document.createElement('span'); ar.className = 'arrow'; ar.textContent = '→';
      const z = document.createElement('span'); z.className = 'to'; z.textContent = p.to; z.title = p.to;
      li.append(box, a, ar, z);
      ul.append(li);
    });
    const changes = pairs.filter((p) => p.from !== p.to).length;
    const nBad = bad.filter(Boolean).length;
    const ticked = pairs.length - st.skip.size;
    $('summary').textContent = st.note || (st.dir ? (st.skip.size ? L.pick(ticked, pairs.length) + (nBad ? ' · ' + L.sum(0, nBad).replace(/^0[^·]*· /, '') : '') : L.sum(pairs.length, nBad)) : '');
    $('go').textContent = L.go(changes);
    $('go').disabled = !changes || nBad > 0;
  }

  // The last rename's Undo list is saved too, so Undo still works after the app is closed.
  const save = () => call('save_settings', { json: JSON.stringify({ lang: st.lang, mode: st.mode, where: st.where, fmt: st.fmt, tidy: st.tidy, undo: st.undo }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (['number', 'date', 'replace', 'tidy'].includes(s.mode)) st.mode = s.mode;
    const td = s.tidy;
    if (td && ['keep', 'lower', 'title'].includes(td.caseMode)) st.tidy = { caseMode: td.caseMode, dashes: td.dashes === true, noAccents: td.noAccents === true, greeklish: td.greeklish === true };
    if (s.where === 'before' || s.where === 'instead') st.where = s.where;
    if (s.fmt === 'date' || s.fmt === 'datetime') st.fmt = s.fmt;
    const u = s.undo;
    if (u && typeof u.dir === 'string' && Array.isArray(u.pairs) && u.pairs.length && u.pairs.every((p) => p && typeof p.from === 'string' && typeof p.to === 'string')) st.undo = { dir: u.dir, pairs: u.pairs };
  }).catch(() => {});

  function openDir(dir) {
    if (!dir) return;
    st.dir = dir; st.skip = new Set(); st.note = '';
    if (!st.base) { st.base = dir.split(/[\\/]/).filter(Boolean).pop() || ''; $('base').value = st.base; }
    return call('list', { dir }).then((f) => { st.files = f || []; paint(); }).catch(() => { st.files = []; paint(); });
  }
  const reload = () => call('list', { dir: st.dir }).then((f) => { st.files = f || []; paint(); });

  function go(pairs, note) {
    $('error').hidden = true;
    call('rename', { dir: st.dir, pairs: pairs.filter((p) => p.from !== p.to) })
      .then((r) => { st.undo = note === 'undo' || !r.undo.length ? null : { dir: st.dir, pairs: r.undo }; st.skip = new Set(); save(); st.note = note === 'undo' ? t().undone : t().done(r.renamed); return reload(); })
      .catch(() => { $('error').textContent = t().failed; $('error').hidden = false; });
  }

  $('folder').addEventListener('click', () => call('pick_folder').then(openDir));
  if (T) T.event.listen('tauri://drag-drop', (e) => call('dropped_folder', { paths: (e.payload && e.payload.paths) || [] }).then(openDir).catch(() => {}));
  for (const x of document.querySelectorAll('[data-mode]')) x.addEventListener('click', () => { st.mode = x.dataset.mode; st.note = ''; save(); paint(); });
  for (const x of document.querySelectorAll('[data-where]')) x.addEventListener('click', () => { st.where = x.dataset.where; st.note = ''; save(); paint(); });
  for (const x of document.querySelectorAll('[data-fmt]')) x.addEventListener('click', () => { st.fmt = x.dataset.fmt; st.note = ''; save(); paint(); });
  for (const x of document.querySelectorAll('[data-case]')) x.addEventListener('click', () => { st.tidy.caseMode = x.dataset.case; st.note = ''; save(); paint(); });
  for (const [id, key] of [['dashes', 'dashes'], ['noAcc', 'noAccents'], ['grk', 'greeklish']]) $(id).addEventListener('change', () => { st.tidy[key] = $(id).checked; st.note = ''; save(); paint(); });
  $('base').addEventListener('input', () => { st.base = $('base').value; st.note = ''; paint(); });
  $('start').addEventListener('input', () => { const n = Math.round(Number($('start').value)); st.start = Number.isFinite(n) ? Math.min(999999, Math.max(0, n)) : 1; st.note = ''; paint(); });
  $('find').addEventListener('input', () => { st.find = $('find').value; st.note = ''; paint(); });
  $('with').addEventListener('input', () => { st.with = $('with').value; st.note = ''; paint(); });
  $('go').addEventListener('click', () => go(plan()));
  $('undo').addEventListener('click', () => { if (st.undo && st.undo.dir === st.dir) go(st.undo.pairs, 'undo'); });
  $('all').addEventListener('click', () => { st.skip = new Set(); st.note = ''; paint(); });
  $('none').addEventListener('click', () => { st.skip = new Set(st.files.map((f) => f.name)); st.note = ''; paint(); });
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });

  paint();
  // After a restart, open the folder of the last rename so its Undo is one click away.
  load().then(() => { paint(); if (st.undo && !st.dir) openDir(st.undo.dir); });
}
