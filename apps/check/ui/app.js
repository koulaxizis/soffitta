// Soffitta File check: native hashing (Rust), and orOS's hash-core.js (vendor/, unchanged)
// to read a pasted checksum and compare it.
{
  const H = window.OrosHashCore;
  const TEXT = {
    en: {
      title: 'File check', other: 'ΕΛ', drop: 'Drop a file here', pick: 'Choose a file', another: 'Choose another file',
      stop: 'Stop', again: 'Work it out again', copy: 'Copy', copied: 'Copied',
      cmp: 'Compare with', ph: 'Paste a checksum to compare…',
      yes: (a) => 'Matches (' + a + '): this is the same file',
      no: (a) => 'Does not match (' + a + '): this is not the same file',
      sumsFile: 'Or open a checksum file (SHA256SUMS.txt)…', notListed: (n) => 'This list has no line for ' + n + '.',
      unk: 'Not a checksum this app knows (MD5, SHA-1, SHA-256 or SHA-512).',
      what: 'A checksum is the fingerprint of a file. If it matches the one on the download page, the file is whole and is the right one. The file is only read, never changed.',
      failed: 'This could not be read. Check that it is still there and not open in another program, then choose it again.',
      pickFolder: 'Or check a whole folder…', files: (n) => n + (n === 1 ? ' file' : ' files'),
      allOk: (n) => 'All ' + n + ' match the list ✓', someBad: (b, n) => b + ' of ' + n + ' do not match ✗',
      noList: 'This folder has no SHA256SUMS list.', missing: 'missing', notListed: 'not on the list', differs: 'different',
      notOn: (n) => n + ' more ' + (n === 1 ? 'file is' : 'files are') + ' not on the list.',
      makeSums: 'Make SHA256SUMS', made: (f) => 'Written: ' + f + ' in this folder.'
    },
    el: {
      title: 'Έλεγχος αρχείου', other: 'EN', drop: 'Ρίξε εδώ ένα αρχείο', pick: 'Διάλεξε αρχείο', another: 'Διάλεξε άλλο αρχείο',
      stop: 'Διακοπή', again: 'Υπολόγισε ξανά', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε',
      cmp: 'Σύγκριση με', ph: 'Επικόλλησε checksum για σύγκριση…',
      yes: (a) => 'Ταιριάζει (' + a + '): είναι το ίδιο αρχείο',
      no: (a) => 'Δεν ταιριάζει (' + a + '): δεν είναι το ίδιο αρχείο',
      sumsFile: 'Ή άνοιξε αρχείο με checksums (SHA256SUMS.txt)…', notListed: (n) => 'Η λίστα δεν έχει γραμμή για το ' + n + '.',
      unk: 'Δεν είναι checksum που ξέρει η εφαρμογή (MD5, SHA-1, SHA-256 ή SHA-512).',
      what: 'Το checksum είναι το «δακτυλικό αποτύπωμα» ενός αρχείου. Αν ταιριάζει με αυτό της σελίδας λήψης, το αρχείο είναι ακέραιο και το σωστό. Το αρχείο μόνο διαβάζεται, δεν αλλάζει.',
      failed: 'Δεν διαβάστηκε. Δες ότι υπάρχει ακόμα και ότι δεν είναι ανοιχτό σε άλλο πρόγραμμα, και διάλεξέ το ξανά.',
      pickFolder: 'Ή έλεγξε έναν ολόκληρο φάκελο…', files: (n) => n + (n === 1 ? ' αρχείο' : ' αρχεία'),
      allOk: (n) => 'Και τα ' + n + ' ταιριάζουν με τη λίστα ✓', someBad: (b, n) => b + ' από ' + n + ' δεν ταιριάζουν ✗',
      noList: 'Ο φάκελος δεν έχει λίστα SHA256SUMS.', missing: 'λείπει', notListed: 'εκτός λίστας', differs: 'διαφέρει',
      notOn: (n) => (n === 1 ? 'Ένα ακόμη αρχείο δεν είναι' : n + ' ακόμη αρχεία δεν είναι') + ' στη λίστα.',
      makeSums: 'Φτιάξε SHA256SUMS', made: (f) => 'Γράφτηκε: ' + f + ' σε αυτόν τον φάκελο.'
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.reject(new Error('no app')));
  const ui = { lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en' };
  let file = null;          // { path, name, size }
  let sums = {};            // algo → hex
  let running = '';         // algo being worked out
  let stopped = false;
  let copiedAlgo = '';
  let folder = null;        // { name, files, sums } when a whole folder is checked
  let entries = null;       // [{ path, sha256 }] once worked out
  let madeName = '';
  const t = () => TEXT[ui.lang];

  const size = (b) => {
    const u = ['B', 'KB', 'MB', 'GB', 'TB'];
    let i = 0, v = b;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    const s = i ? v.toFixed(v >= 10 ? 0 : 1) : String(v);
    return (ui.lang === 'el' ? s.replace('.', ',') : s) + ' ' + u[i];
  };

  const save = () => call('save_settings', { json: JSON.stringify({ lang: ui.lang }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
  }).catch(() => {});

  // A pasted or opened list (one line per file, like SHA256SUMS.txt): the line for this file.
  // One line, or no line names the file: the text as it is.
  function line(text) {
    const lines = String(text || '').split(/\r?\n/).map((s) => s.trim()).filter(Boolean);
    if (lines.length < 2) return text;
    if (file) {
      const name = file.name.toLowerCase();
      const hit = lines.find((l) => { const w = l.toLowerCase().replace(/[()*]/g, ' ').split(/\s+/); return w.includes(name) || w.some((x) => x.endsWith('/' + name)); });
      if (hit) return hit;
    }
    return '';
  }
  let listMiss = false;    // a list was given, but it has no line for this file
  function wanted() {
    const d = H.detect(line($('cmp').value));
    return d ? d.algo : '';
  }

  // A SHA256SUMS list: "hex  path", "hex *path" or "SHA256 (path) = hex" → Map(path → hex).
  function parseSums(text) {
    const m = new Map();
    for (const raw of String(text || '').split(/\r?\n/)) {
      const l = raw.trim();
      let r = /^([0-9a-fA-F]{64})\s+\*?(.+)$/.exec(l);
      let path, hex;
      if (r) { hex = r[1]; path = r[2]; }
      else if ((r = /^SHA256\s*\((.+)\)\s*=\s*([0-9a-fA-F]{64})$/.exec(l))) { path = r[1]; hex = r[2]; }
      else continue;
      m.set(path.replace(/\\/g, '/').replace(/^\.\//, ''), hex.toLowerCase());
    }
    return m;
  }
  // Per file: 'ok', 'bad', 'gone' (listed, not in the folder) or 'new' (in the folder, not listed).
  function verdicts() {
    const list = parseSums(folder && folder.sums);
    const have = new Map((entries || []).map((e) => [e.path, e.sha256]));
    const rows = [];
    for (const [path, hex] of list) rows.push({ path, state: !have.has(path) ? 'gone' : have.get(path) === hex ? 'ok' : 'bad' });
    const extra = [...have.keys()].filter((p) => !list.has(p));
    return { rows, extra, listed: list.size };
  }
  function paintFolder(L) {
    $('folderBox').hidden = !folder;
    if (!folder) return;
    const fs = $('fsum');
    const rows = $('rows');
    fs.className = 'fsum';
    $('makeSums').textContent = L.makeSums;
    if (!entries) { fs.textContent = ''; rows.hidden = true; $('makeSums').hidden = true; return; }
    const v = verdicts();
    $('makeSums').hidden = !!v.listed || !!madeName || !entries.length;
    if (!v.listed) {
      fs.textContent = madeName ? L.made(madeName) : L.noList;
      rows.hidden = true;
      return;
    }
    const bad = v.rows.filter((r) => r.state !== 'ok').length;
    fs.textContent = bad ? L.someBad(bad, v.rows.length) : L.allOk(v.rows.length);
    if (v.extra.length) fs.textContent += '\n' + L.notOn(v.extra.length);
    fs.classList.add(bad ? 'no' : 'yes');
    rows.hidden = false;
    // problems first
    const order = { bad: 0, gone: 1, ok: 2 };
    rows.replaceChildren(...v.rows.sort((a, b) => order[a.state] - order[b.state] || a.path.localeCompare(b.path)).map((r) => {
      const li = document.createElement('li');
      li.className = r.state;
      const m = document.createElement('span'); m.className = 'm'; m.textContent = r.state === 'ok' ? '✓' : r.state === 'bad' ? '✗' : '–';
      const p = document.createElement('span'); p.className = 'p'; p.textContent = r.path;
      li.append(m, p);
      if (r.state !== 'ok') { const w = document.createElement('span'); w.className = 'w'; w.textContent = r.state === 'bad' ? L.differs : L.missing; li.append(w); }
      return li;
    }));
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('dropText').textContent = L.drop;
    $('dropText').hidden = !!(file || folder);
    $('file').hidden = !(file || folder);
    if (file) { $('name').textContent = file.name; $('name').title = file.path; $('size').textContent = size(file.size); }
    if (folder) { $('name').textContent = folder.name; $('name').title = ''; $('size').textContent = L.files(folder.files); }
    $('pickFolder').textContent = L.pickFolder;
    $('pickFolder').hidden = !!running;
    $('cmpBox').hidden = !!folder;
    $('what').hidden = !!folder;
    paintFolder(L);
    $('pick').textContent = file ? L.another : L.pick;
    $('pick').hidden = !!running;
    $('prog').hidden = !running;
    $('stop').textContent = L.stop;
    $('cmpLabel').textContent = L.cmp;
    $('cmp').placeholder = L.ph;
    $('what').textContent = L.what;
    $('again').textContent = L.again;
    $('again').hidden = !((file || folder) && stopped && !running);

    const show = ['sha256', ...H.ALGOS.filter((a) => a !== 'sha256' && sums[a])].filter((a) => sums[a]);
    $('sums').hidden = !show.length;
    $('sums').replaceChildren(...show.map((a) => {
      const box = document.createElement('div');
      box.className = 'sum';
      const head = document.createElement('div'); head.className = 'sumhead';
      const lab = document.createElement('span'); lab.className = 'label'; lab.textContent = H.LABELS[a];
      const cp = document.createElement('button'); cp.type = 'button'; cp.className = 'link';
      cp.textContent = copiedAlgo === a ? L.copied : L.copy;
      cp.addEventListener('click', () => copy(a));
      head.append(lab, cp);
      const hex = document.createElement('div'); hex.className = 'hex'; hex.textContent = sums[a];
      box.append(head, hex);
      return box;
    }));

    const v = $('verdict');
    if (folder) { v.hidden = true; return; }
    $('sumsFile').textContent = L.sumsFile;
    const raw = $('cmp').value.trim();
    const text = line(raw);
    listMiss = !!raw && !text && !!file;
    const d = H.detect(text);
    v.className = 'verdict';
    v.textContent = '';
    if (!raw) v.hidden = true;
    else if (listMiss) { v.hidden = false; v.classList.add('unk'); v.textContent = L.notListed(file.name); }
    else if (!d) { v.hidden = false; v.classList.add('unk'); v.textContent = L.unk; }
    else if (!sums[d.algo]) v.hidden = true;
    else {
      const ok = H.same(sums[d.algo], d.hex);
      v.hidden = false;
      v.classList.add(ok ? 'yes' : 'no');
      const mark = document.createElement('span'); mark.className = 'mark'; mark.setAttribute('aria-hidden', 'true'); mark.textContent = ok ? '✓' : '✗';
      const words = document.createElement('span'); words.textContent = ok ? L.yes(H.LABELS[d.algo]) : L.no(H.LABELS[d.algo]);
      v.append(mark, words);
    }
  }

  function copy(a) {
    const text = sums[a];
    const done = () => { copiedAlgo = a; paint(); setTimeout(() => { copiedAlgo = ''; paint(); }, 1500); };
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(text).then(done, () => fallback(text, done));
    else fallback(text, done);
  }
  function fallback(text, done) {
    const ta = document.createElement('textarea');
    ta.value = text; document.body.append(ta); ta.select();
    try { document.execCommand('copy'); done(); } catch (e) { /* nothing to do */ }
    ta.remove();
  }

  // Work out what is missing: SHA-256 first, then the pasted checksum's kind.
  async function workFolder() {
    if (!folder || running) return;
    const target = folder;
    stopped = false;
    running = 'folder';
    $('barFill').style.width = '0%';
    $('pct').textContent = '0%';
    paint();
    try {
      const got = await call('hash_folder');
      if (folder !== target) return;
      entries = got;
    } catch (e) {
      if (folder !== target) return;
      stopped = true;
      if (String(e) !== 'stopped') { $('error').textContent = t().failed; $('error').hidden = false; }
    }
    running = '';
    paint();
  }
  function chooseFolder(f) {
    if (!f) return;
    if (running) call('stop').catch(() => {});
    running = '';
    file = null; sums = {}; folder = f; entries = null; madeName = ''; stopped = false;
    $('error').hidden = true;
    paint();
    workFolder();
  }

  async function work() {
    if (folder) return workFolder();
    if (!file || running) return;
    const need = ['sha256', wanted()].filter((a, i, all) => a && all.indexOf(a) === i && !sums[a]);
    if (!need.length) { paint(); return; }
    const target = file;
    stopped = false;
    for (const algo of need) {
      running = algo;
      $('barFill').style.width = '0%';
      $('pct').textContent = '0%';
      paint();
      try {
        const hex = await call('hash', { path: target.path, algo });
        if (file !== target) return;
        sums[algo] = hex;
      } catch (e) {
        running = '';
        if (file !== target) return;
        if (String(e) === 'stopped') stopped = true;
        else { $('error').textContent = t().failed; $('error').hidden = false; stopped = true; }
        paint();
        return;
      }
    }
    running = '';
    paint();
    if (wanted() && !sums[wanted()]) work();
  }

  function choose(f) {
    if (!f) return;
    if (running) call('stop').catch(() => {});
    running = '';
    file = f;
    folder = null; entries = null;
    sums = {};
    stopped = false;
    $('error').hidden = true;
    paint();
    work();
  }

  $('pick').addEventListener('click', () => call('pick_file').then(choose).catch(() => {}));
  $('stop').addEventListener('click', () => call('stop').catch(() => {}));
  $('again').addEventListener('click', work);
  $('pickFolder').addEventListener('click', () => call('pick_folder').then(chooseFolder).catch(() => {}));
  $('makeSums').addEventListener('click', () => {
    if (!entries) return;
    call('write_sums', { entries: entries.filter((e) => e.sha256).map((e) => [e.path, e.sha256]) }).then((name) => {
      madeName = name;
      folder.sums = entries.filter((e) => e.sha256).map((e) => e.sha256 + '  ' + e.path).join('\n');
      paint();
    }).catch(() => { $('error').textContent = t().failed; $('error').hidden = false; });
  });
  $('sumsFile').addEventListener('click', () => call('pick_sums').then((text) => {
    if (typeof text !== 'string') return;
    $('cmp').value = text.length > 20000 ? text.slice(0, 20000) : text;
    paint(); if (file && !running) work();
  }).catch(() => { $('error').textContent = t().failed; $('error').hidden = false; }));
  $('cmp').addEventListener('input', () => { paint(); if (file && !running) work(); });
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; save(); paint(); });

  if (T) {
    const drop = $('drop');
    T.event.listen('tauri://drag-enter', () => drop.classList.add('over'));
    T.event.listen('tauri://drag-leave', () => drop.classList.remove('over'));
    T.event.listen('tauri://drag-drop', (e) => {
      drop.classList.remove('over');
      const paths = (e.payload && e.payload.paths) || [];
      call('file_info', { paths }).then((f) => (f ? choose(f) : call('drop_folder', { paths }).then(chooseFolder))).catch(() => {});
    });
    T.event.listen('folder-progress', (e) => {
      const [done, total] = e.payload || [0, 0];
      const pct = total ? Math.min(100, Math.floor((done / total) * 100)) : 100;
      $('barFill').style.width = pct + '%';
      $('pct').textContent = pct + '%';
    });
    T.event.listen('progress', (e) => {
      if (running === 'folder') return;
      const p = e.payload || {};
      const pct = p.total ? Math.min(100, Math.floor((p.done / p.total) * 100)) : 100;
      $('barFill').style.width = pct + '%';
      $('pct').textContent = pct + '%';
    });
  }

  load().then(() => {
    if (!T && location.search.includes('demo')) {
      file = { path: '/demo/ubuntu-24.04-desktop-amd64.iso', name: 'ubuntu-24.04-desktop-amd64.iso', size: 6114656256 };
      sums = { sha256: 'c2e6f4dc37ac944e2ed507f87c6188dd4d3179bf4a3f9e110d3c88d1f3294bdc' };
      if (location.search.includes('match')) $('cmp').value = 'c2e6f4dc37ac944e2ed507f87c6188dd4d3179bf4a3f9e110d3c88d1f3294bdc *ubuntu-24.04-desktop-amd64.iso';
      if (location.search.includes('wrong')) $('cmp').value = 'SHA256 (x.iso) = 0000f4dc37ac944e2ed507f87c6188dd4d3179bf4a3f9e110d3c88d1f3294bdc';
      if (location.search.includes('folder')) {
        file = null; sums = {};
        folder = { name: 'Downloads', files: 4, sums: 'aa'.repeat(32) + '  soffitta-shred.exe\n' + 'bb'.repeat(32) + '  Soffitta-Text.AppImage\n' + 'cc'.repeat(32) + '  notes/readme.txt\n' };
        entries = [{ path: 'soffitta-shred.exe', sha256: 'aa'.repeat(32) }, { path: 'Soffitta-Text.AppImage', sha256: 'b0'.repeat(32) }, { path: 'notes/readme.txt', sha256: 'cc'.repeat(32) }, { path: 'photo.jpg', sha256: 'dd'.repeat(32) }];
      }
      if (location.search.includes('run')) { running = 'sha256'; sums = {}; $('barFill').style.width = '42%'; $('pct').textContent = '42%'; }
    }
    paint();
  });
}
