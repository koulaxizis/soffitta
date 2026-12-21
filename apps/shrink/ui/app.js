// Soffitta Image shrinker: the picture work, with orOS's shrink-core.js (vendor/, unchanged).
// Rust lists, reads and writes files; everything else happens here, on this computer.
{
  const K = window.OrosShrink;
  const TEXT = {
    en: {
      title: 'Image shrinker', other: 'ΕΛ', drop: 'Drop photos or folders here', pick: 'Choose pictures',
      count: (n) => n + (n === 1 ? ' picture' : ' pictures'), clear: 'Clear',
      side: 'Longest side', asIs: 'As is', fmt: 'Format', q: 'Quality', under: 'Under', strip: 'Remove hidden details (location, camera)',
      noWebp: 'WebP cannot be made on this computer.',
      go: (n) => (n ? 'Make ' + n + (n === 1 ? ' picture' : ' pictures') + ' smaller' : 'Choose pictures first'),
      working: (i, n) => 'Working… ' + i + ' / ' + n,
      sum: (n, a, b) => n + (n === 1 ? ' picture, ' : ' pictures, ') + a + ' → ' + b,
      over: (n) => n + ' did not fit under the size; the smallest try was kept.',
      skipped: 'skipped', big: 'over 200 MB', failed: 'could not open', show: 'Show the new files', newFolder: 'In a new folder "Small"', folder: 'Small',
      none: 'No pictures there (JPG, PNG, WebP, GIF, BMP, AVIF).',
      for: 'Ready choices', uses: { email: 'For email', web: 'For the web', print: 'For printing' },
      sumFrom: (n, a, b, p) => n + (n === 1 ? ' picture' : ' pictures') + ': from ' + a + ' to ' + b + (p > 0 ? ' (' + p + '% smaller)' : '')
    },
    el: {
      title: 'Σμίκρυνση εικόνων', other: 'EN', drop: 'Ρίξε εδώ φωτογραφίες ή φακέλους', pick: 'Διάλεξε εικόνες',
      count: (n) => n + (n === 1 ? ' εικόνα' : ' εικόνες'), clear: 'Καθαρισμός',
      side: 'Μεγαλύτερη πλευρά', asIs: 'Όπως είναι', fmt: 'Μορφή', q: 'Ποιότητα', under: 'Κάτω από', strip: 'Αφαίρεση κρυφών στοιχείων (τοποθεσία, κάμερα)',
      noWebp: 'Σε αυτόν τον υπολογιστή δεν γίνεται WebP.',
      go: (n) => (n ? 'Μίκρυνε ' + n + (n === 1 ? ' εικόνα' : ' εικόνες') : 'Διάλεξε πρώτα εικόνες'),
      working: (i, n) => 'Δουλεύω… ' + i + ' / ' + n,
      sum: (n, a, b) => n + (n === 1 ? ' εικόνα, ' : ' εικόνες, ') + a + ' → ' + b,
      over: (n) => n + ' δεν χώρεσαν στο μέγεθος· κράτησα τη μικρότερη δοκιμή.',
      skipped: 'παράλειψη', big: 'πάνω από 200 MB', failed: 'δεν ανοίγει', show: 'Δείξε τα νέα αρχεία', newFolder: 'Σε νέο φάκελο «Μικρές»', folder: 'Μικρές',
      none: 'Δεν βρέθηκαν εικόνες (JPG, PNG, WebP, GIF, BMP, AVIF).',
      for: 'Έτοιμες επιλογές', uses: { email: 'Για email', web: 'Για web', print: 'Για εκτύπωση' },
      sumFrom: (n, a, b, p) => n + (n === 1 ? ' εικόνα' : ' εικόνες') + ': από ' + a + ' σε ' + b + (p > 0 ? ' (' + p + '% μικρότερες)' : '')
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args, opts) => (T ? T.core.invoke(cmd, args, opts) : Promise.reject(new Error('no app')));
  const ui = { lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en', side: 1920, fmt: 'jpg', q: 82, underOn: false, underMb: 2, strip: true, folder: false };
  let pics = [];           // { path, name, size, big, status, out }
  let busy = false;
  let made = [];           // paths of new files
  let webp = true;
  const t = () => TEXT[ui.lang];
  // Ready choices: they only set the controls below, which stay free to change.
  const USES = {
    email: { side: 1280, fmt: 'jpg', q: 75, underOn: true, underMb: 1, strip: true },
    web: { side: 1920, fmt: 'webp', q: 80, underOn: false, strip: true },
    print: { side: 0, fmt: 'jpg', q: 92, underOn: false, strip: false }
  };
  const useNow = () => Object.keys(USES).find((k) => {
    const u = USES[k], f = u.fmt === 'webp' && !webp ? 'jpg' : u.fmt;
    return ui.side === u.side && ui.fmt === f && ui.q === u.q && ui.underOn === u.underOn && ui.strip === u.strip && (!u.underOn || ui.underMb === u.underMb);
  }) || '';

  const mb = (b) => {
    const v = b / 1048576;
    const s = v >= 10 ? v.toFixed(0) : v >= 0.1 ? v.toFixed(1) : (b / 1024).toFixed(0);
    const unit = v >= 0.1 ? ' MB' : ' KB';
    return (ui.lang === 'el' ? s.replace('.', ',') : s) + unit;
  };

  const save = () => call('save_settings', { json: JSON.stringify({ lang: ui.lang, side: ui.side, fmt: ui.fmt, q: ui.q, underOn: ui.underOn, underMb: ui.underMb, strip: ui.strip, folder: ui.folder }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (K.SIDES.includes(s.side)) ui.side = s.side;
    if (['jpg', 'webp', 'png'].includes(s.fmt)) ui.fmt = s.fmt;
    if (Number.isFinite(s.q) && s.q >= 40 && s.q <= 95) ui.q = Math.round(s.q);
    ui.underOn = s.underOn === true;
    ui.folder = s.folder === true;
    if (Number.isFinite(s.underMb) && s.underMb >= 0.1 && s.underMb <= 100) ui.underMb = s.underMb;
    ui.strip = s.strip !== false;
  }).catch(() => {});

  function canWebp() {
    const c = document.createElement('canvas');
    c.width = c.height = 1;
    return c.toDataURL('image/webp').startsWith('data:image/webp');
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('dropText').textContent = L.drop;
    $('pick').textContent = L.pick;
    $('clear').textContent = L.clear;
    $('forLabel').textContent = L.for;
    const cur = useNow();
    for (const b of document.querySelectorAll('[data-use]')) { b.textContent = L.uses[b.dataset.use]; b.setAttribute('aria-pressed', String(b.dataset.use === cur)); }
    $('sideLabel').textContent = L.side;
    $('fmtLabel').textContent = L.fmt;
    $('qLabel').textContent = L.q;
    $('underLabel').textContent = L.under;
    $('stripLabel').textContent = L.strip;
    $('show').textContent = L.show;
    for (const b of document.querySelectorAll('[data-side]')) {
      if (b.dataset.side === '0') b.textContent = L.asIs;
      b.setAttribute('aria-pressed', String(Number(b.dataset.side) === ui.side));
    }
    for (const b of document.querySelectorAll('[data-fmt]')) {
      b.setAttribute('aria-checked', String(b.dataset.fmt === ui.fmt));
      if (b.dataset.fmt === 'webp') { b.disabled = !webp; b.title = webp ? '' : L.noWebp; }
    }
    $('q').value = ui.q;
    $('qOut').textContent = ui.q;
    $('qBox').hidden = ui.fmt === 'png';
    $('underOn').checked = ui.underOn;
    $('underMb').value = ui.underMb;
    $('underMb').disabled = !ui.underOn;
    $('strip').checked = ui.strip;
    $('folder').checked = ui.folder;
    $('folderLabel').textContent = L.newFolder;
    const usable = pics.filter((p) => !p.big).length;
    $('listHead').hidden = $('list').hidden = !pics.length;
    $('count').textContent = L.count(pics.length);
    const list = $('list');
    list.replaceChildren(...pics.map((p) => {
      const li = document.createElement('li');
      const n = document.createElement('span'); n.className = 'n'; n.textContent = p.name; n.title = p.path;
      const s = document.createElement('span'); s.className = 's';
      if (p.big) { s.textContent = L.big; s.classList.add('bad'); }
      else if (p.status === 'failed') { s.textContent = L.failed; s.classList.add('bad'); }
      else if (p.out) { s.textContent = mb(p.size) + ' → ' + mb(p.out); s.classList.add('ok'); }
      else s.textContent = mb(p.size);
      li.append(n, s);
      return li;
    }));
    $('go').disabled = busy || !usable;
    if (!busy) $('go').textContent = L.go(usable);
    $('pick').disabled = $('clear').disabled = busy;
    $('show').hidden = busy || !made.length;
  }

  function add(list) {
    if (!list || !list.length) { if (list) toast(t().none); return; }
    const known = new Set(pics.map((p) => p.path));
    for (const p of list) if (!known.has(p.path)) { pics.push(p); known.add(p.path); }
    $('done').hidden = true;
    made = [];
    paint();
  }
  function toast(msg) { $('error').textContent = msg; $('error').hidden = false; setTimeout(() => { $('error').hidden = true; }, 5000); }

  // ---------- one picture ----------

  function decode(bytes) {
    const url = URL.createObjectURL(new Blob([bytes]));
    const img = new Image();
    img.src = url;
    return img.decode().then(() => img).finally(() => URL.revokeObjectURL(url));
  }

  function encode(img, w, h, fmt, q) {
    const c = document.createElement('canvas');
    c.width = w; c.height = h;
    const g = c.getContext('2d');
    if (fmt === 'jpg') { g.fillStyle = '#fff'; g.fillRect(0, 0, w, h); }   // transparent → white
    g.imageSmoothingQuality = 'high';
    g.drawImage(img, 0, 0, w, h);
    return new Promise((ok, no) => c.toBlob((b) => {
      c.width = c.height = 0;
      if (b) ok(b); else no(new Error('encode'));
    }, K.MIME[fmt], q / 100));
  }

  // The new picture's bytes and whether it fit under the limit.
  async function shrinkOne(bytes, opt) {
    const src = new Uint8Array(bytes);
    const img = await decode(src);
    const size = K.fit(img.naturalWidth, img.naturalHeight, opt.side);
    const limit = opt.under > 0 ? opt.under : 0;
    let tries = K.ladder(opt.q, limit);
    if (opt.fmt === 'png') tries = tries.filter((a, i) => i === 0 || a.scale < 1);   // PNG has no quality
    let out = null;
    let fits = !limit;
    for (const a of tries) {
      const w = Math.max(1, Math.round(size.w * a.scale));
      const h = Math.max(1, Math.round(size.h * a.scale));
      out = new Uint8Array(await (await encode(img, w, h, opt.fmt, a.q)).arrayBuffer());
      if (!limit || out.length <= limit) { fits = true; break; }
    }
    if (!opt.strip && opt.fmt === 'jpg') {
      const seg = K.upright(K.exifApp1(src));
      if (seg) out = K.withExif(out, seg);
    }
    return { bytes: out, fits };
  }
  window.__shrinkOne = shrinkOne;   // for the UI tests

  async function run() {
    if (busy) return;
    const todo = pics.filter((p) => !p.big);
    if (!todo.length) return;
    busy = true;
    made = [];
    $('done').hidden = true;
    $('error').hidden = true;
    paint();
    const opt = { side: ui.side, fmt: ui.fmt, q: ui.q, under: ui.underOn ? Math.round(ui.underMb * 1048576) : 0, strip: ui.strip };
    let before = 0, after = 0, n = 0, over = 0;
    for (let i = 0; i < todo.length; i++) {
      const p = todo[i];
      $('go').textContent = t().working(i + 1, todo.length);
      try {
        const bytes = await call('read', { path: p.path });
        const r = await shrinkOne(bytes, opt);
        const path = await call('save', r.bytes, { headers: { 'x-orig': encodeURIComponent(p.path), 'x-name': encodeURIComponent(K.outName(p.name, opt.fmt)), 'x-folder': encodeURIComponent(ui.folder ? t().folder : '') } });
        p.out = r.bytes.length; p.status = 'done';
        made.push(path);
        before += p.size; after += p.out; n++;
        if (!r.fits) over++;
      } catch (e) {
        p.status = 'failed';
      }
      paint();
    }
    busy = false;
    const pct = before > 0 ? Math.round(100 * (1 - after / before)) : 0;
    $('done').textContent = t().sumFrom(n, mb(before), mb(after), pct) + (over ? ' ' + t().over(over) : '');
    $('done').hidden = !n;
    paint();
  }

  // ---------- events ----------

  $('pick').addEventListener('click', () => call('pick_files').then(add).catch(() => {}));
  $('clear').addEventListener('click', () => { pics = []; made = []; $('done').hidden = true; paint(); });
  $('uses').addEventListener('click', (e) => {
    const b = e.target.closest('[data-use]');
    if (!b) return;
    const u = USES[b.dataset.use];
    Object.assign(ui, u);
    if (ui.fmt === 'webp' && !webp) ui.fmt = 'jpg';
    save(); paint();
  });
  $('sides').addEventListener('click', (e) => { const b = e.target.closest('[data-side]'); if (b) { ui.side = Number(b.dataset.side); save(); paint(); } });
  $('fmts').addEventListener('click', (e) => { const b = e.target.closest('[data-fmt]'); if (b && !b.disabled) { ui.fmt = b.dataset.fmt; save(); paint(); } });
  $('q').addEventListener('input', (e) => { ui.q = Number(e.target.value); $('qOut').textContent = ui.q; });
  $('q').addEventListener('change', () => { save(); paint(); });
  $('underOn').addEventListener('change', (e) => { ui.underOn = e.target.checked; save(); paint(); });
  $('underMb').addEventListener('change', (e) => {
    const v = Number(e.target.value);
    ui.underMb = Number.isFinite(v) ? Math.min(100, Math.max(0.1, v)) : 2;
    save(); paint();
  });
  $('strip').addEventListener('change', (e) => { ui.strip = e.target.checked; save(); paint(); });
  $('folder').addEventListener('change', (e) => { ui.folder = e.target.checked; save(); paint(); });
  $('go').addEventListener('click', run);
  $('show').addEventListener('click', () => { if (made.length) call('reveal', { path: made[0] }).catch(() => {}); });
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; save(); paint(); });

  if (T) {
    const drop = $('drop');
    T.event.listen('tauri://drag-enter', () => drop.classList.add('over'));
    T.event.listen('tauri://drag-leave', () => drop.classList.remove('over'));
    T.event.listen('tauri://drag-drop', (e) => {
      drop.classList.remove('over');
      if (busy) return;
      const paths = (e.payload && e.payload.paths) || [];
      call('add_paths', { paths }).then(add).catch(() => {});
    });
  }

  webp = canWebp();
  load().then(() => {
    if (!webp && ui.fmt === 'webp') ui.fmt = 'jpg';
    if (!T && location.search.includes('demo')) {
      pics = [
        { path: '/demo/IMG_2041.jpg', name: 'IMG_2041.jpg', size: 5.2 * 1048576 },
        { path: '/demo/Παραλία.png', name: 'Παραλία.png', size: 8.9 * 1048576 },
        { path: '/demo/scan.webp', name: 'scan.webp', size: 1.4 * 1048576 },
        { path: '/demo/huge.jpg', name: 'huge.jpg', size: 230 * 1048576, big: true }
      ];
    }
    paint();
  });
}
