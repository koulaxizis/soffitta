// Soffitta PDF tools.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'PDF tools', other: 'ΕΛ', modes: { images: 'Pictures → PDF', merge: 'Join PDFs', split: 'Split a PDF' },
      what: { images: 'Photos or scans become one PDF, one page each, in the order of the list.', merge: 'Several PDFs become one, in the order of the list.', split: 'Takes pages out of a PDF into new files. The original stays as it is.' },
      drop: { images: 'Drop pictures here (JPG, PNG, WebP…)', merge: 'Drop PDF files here', split: 'Drop a PDF here' },
      pick: { images: 'Choose pictures', merge: 'Choose PDFs', split: 'Choose a PDF' },
      clear: 'Clear', count: (n) => n + (n === 1 ? ' file' : ' files'), pages: (n) => n + (n === 1 ? ' page' : ' pages'),
      size: 'Page size', small: 'Smaller, for email (pictures up to 1600 px)', a4: 'A4', own: 'As the picture', every: 'Every page as its own file', some: 'Only these pages, into one file:',
      go: { images: 'Make the PDF', merge: 'Join into one PDF', split: 'Split' },
      up: 'Move up', down: 'Move down', remove: 'Remove', grip: 'Drag to change the order', rot: (d) => 'Turn right (now ' + d + '°)',
      rotNote: 'Drag ⠿ to change the order. ⟳ turns a page (pictures) or every page of a file by a quarter.',
      bad: { protected: 'Locked with a password', broken: 'Not a readable PDF', kind: 'Not supported' },
      done: (d) => d.files > 1 ? d.files + ' files saved' : 'Saved · ' + d.pages + (d.pages === 1 ? ' page' : ' pages'), show: 'Show in folder',
      err: { same: 'Choose another name: that is one of the files you are using.', range: (r) => 'Check the pages: “' + r + '” is not in this PDF.', other: 'The PDF was not made. Check that the files open in another program and that the folder you save to is not read-only, then try again.' }
    },
    el: {
      title: 'PDF', other: 'EN', modes: { images: 'Εικόνες → PDF', merge: 'Ένωση PDF', split: 'Χωρισμός PDF' },
      what: { images: 'Φωτογραφίες ή σαρώσεις γίνονται ένα PDF, μία σελίδα η καθεμιά, με τη σειρά της λίστας.', merge: 'Πολλά PDF γίνονται ένα, με τη σειρά της λίστας.', split: 'Βγάζει σελίδες από ένα PDF σε νέα αρχεία. Το αρχικό μένει όπως είναι.' },
      drop: { images: 'Ρίξε εδώ εικόνες (JPG, PNG, WebP…)', merge: 'Ρίξε εδώ αρχεία PDF', split: 'Ρίξε εδώ ένα PDF' },
      pick: { images: 'Διάλεξε εικόνες', merge: 'Διάλεξε PDF', split: 'Διάλεξε PDF' },
      clear: 'Άδειασμα', count: (n) => n + (n === 1 ? ' αρχείο' : ' αρχεία'), pages: (n) => n + (n === 1 ? ' σελίδα' : ' σελίδες'),
      size: 'Μέγεθος σελίδας', small: 'Μικρότερο, για email (εικόνες έως 1600 px)', a4: 'A4', own: 'Όσο η εικόνα', every: 'Κάθε σελίδα σε δικό της αρχείο', some: 'Μόνο αυτές τις σελίδες, σε ένα αρχείο:',
      go: { images: 'Φτιάξε το PDF', merge: 'Ένωσέ τα σε ένα PDF', split: 'Χώρισε' },
      up: 'Πάνω', down: 'Κάτω', remove: 'Αφαίρεση', grip: 'Σύρε για να αλλάξεις τη σειρά', rot: (d) => 'Στροφή δεξιά (τώρα ' + d + '°)',
      rotNote: 'Σύρε το ⠿ για να αλλάξεις τη σειρά. Το ⟳ στρίβει μια σελίδα (εικόνες) ή όλες τις σελίδες ενός αρχείου κατά ένα τέταρτο.',
      bad: { protected: 'Κλειδωμένο με κωδικό', broken: 'Δεν διαβάζεται ως PDF', kind: 'Δεν υποστηρίζεται' },
      done: (d) => d.files > 1 ? 'Αποθηκεύτηκαν ' + d.files + ' αρχεία' : 'Αποθηκεύτηκε · ' + d.pages + (d.pages === 1 ? ' σελίδα' : ' σελίδες'), show: 'Εμφάνιση στον φάκελο',
      err: { same: 'Διάλεξε άλλο όνομα: αυτό είναι ένα από τα αρχεία που χρησιμοποιείς.', range: (r) => 'Έλεγξε τις σελίδες: το «' + r + '» δεν υπάρχει σε αυτό το PDF.', other: 'Το PDF δεν φτιάχτηκε. Δες ότι τα αρχεία ανοίγουν σε άλλο πρόγραμμα και ότι ο φάκελος αποθήκευσης δεν είναι μόνο για ανάγνωση, και ξαναδοκίμασε.' }
    }
  };
  const ui = { lang: S.lang, mode: 'images', a4: true, small: false };
  const keep = () => S.save({ lang: ui.lang, a4: ui.a4, small: ui.small });
  const lists = { images: [], merge: [], split: [] };
  let busy = false, done = null, error = '';
  const t = () => TEXT[ui.lang];
  const kind = () => (ui.mode === 'images' ? 'image' : 'pdf');
  const list = () => lists[ui.mode];
  const usable = () => list().filter((f) => !f.problem);

  function add(files) {
    const l = list();
    const have = new Set(l.map((f) => f.path));
    (files || []).forEach((f) => { if (!have.has(f.path)) l.push(f); });
    if (ui.mode === 'split' && l.length > 1) lists.split = [l[l.length - 1]];
    done = null; error = '';
    paint();
  }

  function move(i, d) {
    const l = list(), j = i + d;
    if (j < 0 || j >= l.length) return;
    [l[i], l[j]] = [l[j], l[i]];
    paint();
  }

  // Drag to reorder, with pointer events (the window's own file drop stays on).
  let sort = null; // { from, to }
  function sortStart(e, i) {
    if (busy || e.button !== 0) return;
    e.preventDefault();
    sort = { from: i, to: i };
    document.body.classList.add('sorting');
    paintSort();
  }
  function paintSort() {
    const items = [...$('files').children];
    items.forEach((li, i) => {
      li.classList.toggle('dragging', !!sort && i === sort.from);
      li.classList.toggle('over', !!sort && i === sort.to && sort.to !== sort.from);
      li.classList.toggle('after', !!sort && i === sort.to && sort.to > sort.from);
    });
  }
  addEventListener('pointermove', (e) => {
    if (!sort) return;
    const items = [...$('files').children];
    if (!items.length) return;
    let to = sort.to;
    items.forEach((li, i) => { const r = li.getBoundingClientRect(); if (e.clientY >= r.top && e.clientY < r.bottom) to = i; });
    if (e.clientY < items[0].getBoundingClientRect().top) to = 0;
    if (e.clientY >= items[items.length - 1].getBoundingClientRect().bottom) to = items.length - 1;
    sort.to = Math.max(0, Math.min(items.length - 1, to));
    paintSort();
  });
  addEventListener('pointerup', () => {
    if (!sort) return;
    const { from, to } = sort;
    sort = null;
    document.body.classList.remove('sorting');
    if (from !== to) { const l = list(); const [f] = l.splice(from, 1); l.splice(to, 0, f); done = null; }
    paint();
  });

  function paint() {
    const L = t(), m = ui.mode, l = list();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('modes').querySelectorAll('button').forEach((b) => { b.textContent = L.modes[b.dataset.mode]; b.setAttribute('aria-checked', String(b.dataset.mode === m)); });
    $('what').textContent = L.what[m] + (l.length ? ' ' + (m === 'split' ? '' : L.rotNote) : '');
    $('dropText').textContent = L.drop[m];
    $('pick').textContent = L.pick[m];
    $('listBox').hidden = !l.length;
    $('count').textContent = m === 'split' && l[0] ? L.pages(l[0].pages) : L.count(l.length);
    $('clear').textContent = L.clear;
    $('files').replaceChildren(...l.map((f, i) => {
      const li = document.createElement('li');
      const n = document.createElement('span'); n.className = 'n'; n.textContent = f.name; n.title = f.path;
      const s = document.createElement('span'); s.className = 's';
      if (f.problem) { s.classList.add('bad'); s.textContent = L.bad[f.problem] || f.problem; } else s.textContent = (f.pages ? L.pages(f.pages) + ' · ' : '') + S.size(f.size, ui.lang);
      const grip = document.createElement('span'); grip.className = 'grip'; grip.textContent = '⠿'; grip.title = L.grip;
      grip.setAttribute('aria-hidden', 'true');
      if (m !== 'split' && l.length > 1) grip.addEventListener('pointerdown', (e) => sortStart(e, i)); else grip.style.visibility = 'hidden';
      const mv = document.createElement('span'); mv.className = 'mv';
      const btn = (txt, title, fn, off) => { const b = document.createElement('button'); b.type = 'button'; b.textContent = txt; b.title = title; b.setAttribute('aria-label', title); b.disabled = !!off || busy; b.addEventListener('click', fn); return b; };
      if (m !== 'split') mv.append(btn('↑', L.up, () => move(i, -1), i === 0), btn('↓', L.down, () => move(i, 1), i === l.length - 1));
      const rot = f.rot || 0;
      const rb = btn('⟳' + (rot ? ' ' + rot + '°' : ''), L.rot(rot), () => { f.rot = (rot + 90) % 360; done = null; paint(); }, !!f.problem);
      rb.classList.add('rot'); if (rot) rb.classList.add('on');
      mv.append(rb);
      mv.append(btn('×', L.remove, () => { l.splice(i, 1); paint(); }));
      li.append(grip, n, s, mv);
      return li;
    }));
    $('sizeBox').hidden = m !== 'images';
    $('sizeLabel').textContent = L.size;
    $('a4').textContent = L.a4; $('own').textContent = L.own;
    $('smallT').textContent = L.small; $('small').checked = ui.small;
    $('a4').setAttribute('aria-pressed', String(ui.a4)); $('own').setAttribute('aria-pressed', String(!ui.a4));
    $('splitBox').hidden = m !== 'split';
    $('everyT').textContent = L.every; $('someT').textContent = L.some;
    $('ranges').disabled = !$('some').checked;
    $('go').textContent = L.go[m];
    const need = m === 'merge' ? 2 : 1;
    $('go').disabled = busy || usable().length < need || (m === 'split' && $('some').checked && !$('ranges').value.trim());
    $('error').hidden = !error; $('error').textContent = error; $('error').toggleAttribute('data-noreport', error !== L.err.other);
    $('done').hidden = !done;
    if (done) { $('doneText').textContent = L.done(done); $('show').textContent = L.show; }
  }

  function baseName() {
    const f = usable()[0];
    const stem = f ? f.name.replace(/\.[^.]+$/, '') : 'document';
    return ui.mode === 'merge' ? stem + ' +' + (usable().length - 1) : stem;
  }

  async function go() {
    const L = t();
    const paths = usable().map((f) => f.path);
    const rotations = usable().map((f) => f.rot || 0);
    busy = true; done = null; error = ''; paint();
    try {
      let r = null;
      if (ui.mode === 'images') r = await S.call('make_from_pictures', { paths, a4: ui.a4, small: ui.small, name: baseName(), rotations });
      else if (ui.mode === 'merge') r = await S.call('merge_pdfs', { paths, name: baseName(), rotations });
      else r = await S.call('split_pdf', { path: paths[0], ranges: $('some').checked ? $('ranges').value : '', rotation: rotations[0] });
      done = r;
    } catch (e) {
      const msg = String(e);
      if (msg === 'same') error = L.err.same;
      else if (msg.startsWith('range:')) error = L.err.range(msg.slice(6) || $('ranges').value);
      else error = L.err.other;
    }
    busy = false; paint();
  }

  $('modes').addEventListener('click', (e) => { const b = e.target.closest('button[data-mode]'); if (b) { ui.mode = b.dataset.mode; done = null; error = ''; paint(); } });
  $('pick').addEventListener('click', () => S.call('pick', { kind: kind(), many: ui.mode !== 'split' }).then(add).catch(() => {}));
  $('clear').addEventListener('click', () => { lists[ui.mode] = []; done = null; error = ''; paint(); });
  $('a4').addEventListener('click', () => { ui.a4 = true; keep(); paint(); });
  $('small').addEventListener('change', (e) => { ui.small = e.target.checked; keep(); paint(); });
  $('own').addEventListener('click', () => { ui.a4 = false; keep(); paint(); });
  ['every', 'some'].forEach((id) => $(id).addEventListener('change', () => { paint(); if (id === 'some') $('ranges').focus(); }));
  $('ranges').addEventListener('input', paint);
  $('go').addEventListener('click', go);
  $('show').addEventListener('click', () => { if (done) S.call('reveal', { path: done.path }).catch(() => {}); });
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; keep(); paint(); });

  if (S.T) {
    const drop = $('drop');
    S.T.event.listen('tauri://drag-enter', () => drop.classList.add('over'));
    S.T.event.listen('tauri://drag-leave', () => drop.classList.remove('over'));
    S.T.event.listen('tauri://drag-drop', (e) => {
      drop.classList.remove('over');
      if (busy) return;
      const paths = (e.payload && e.payload.paths) || [];
      S.call('describe_paths', { paths: ui.mode === 'split' ? paths.slice(0, 1) : paths, kind: kind() }).then(add).catch(() => {});
    });
  }

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (typeof s.a4 === 'boolean') ui.a4 = s.a4;
    ui.small = s.small === true;
    if (!S.T && location.search.includes('demo')) {
      const K = 1024;
      lists.images = [
        { path: '/x/IMG_2041.jpg', name: 'IMG_2041.jpg', size: 2400 * K, pages: 0, problem: '' },
        { path: '/x/IMG_2042.jpg', name: 'IMG_2042.jpg', size: 2310 * K, pages: 0, problem: '' },
        { path: '/x/σάρωση-ταυτότητας.png', name: 'σάρωση-ταυτότητας.png', size: 880 * K, pages: 0, problem: '' }
      ];
      lists.merge = [
        { path: '/x/Αίτηση.pdf', name: 'Αίτηση.pdf', size: 120 * K, pages: 2, problem: '' },
        { path: '/x/Βεβαίωση.pdf', name: 'Βεβαίωση.pdf', size: 310 * K, pages: 1, problem: '' },
        { path: '/x/Τράπεζα.pdf', name: 'Τράπεζα.pdf', size: 95 * K, pages: 3, problem: 'protected' }
      ];
      lists.split = [{ path: '/x/Σύμβαση.pdf', name: 'Σύμβαση.pdf', size: 1400 * K, pages: 14, problem: '' }];
      if (location.search.includes('merge')) ui.mode = 'merge';
      if (location.search.includes('split')) { ui.mode = 'split'; $('some').checked = true; $('ranges').value = '1-3, 9'; }
      if (location.search.includes('done')) done = { path: '/x/a.pdf', files: 1, pages: 3 };
    }
    paint();
  });
}
