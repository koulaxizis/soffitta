// Soffitta Screenshot: take an area of the screen, mark it (arrow, box, blur), copy or save.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'Screenshot', other: 'ΕΛ', take: 'New screenshot', delay: 'Wait before taking it', now: 'At once',
      how: 'The screen freezes: drag over the area you want, or click for the whole screen. Esc cancels. On a Mac, allow “Screen Recording” once.',
      tools: { arrow: '↗ Arrow', box: '▭ Box', text: 'T Text', step: '① Steps', blur: '▦ Blur' }, typeHere: 'Type, then Enter', undo: '↶ Undo', again: 'New', save: 'Save PNG', copy: 'Copy',
      copied: 'Copied. Paste it into a message or document.', saved: 'Saved',
      auto: 'Copy it at once', autoDone: 'Copied at once. After marking it, press Copy again.',
      keyHint: 'Ctrl+Alt+S (Ctrl+Option+S on a Mac) takes a new screenshot from any program; for the whole screen, just click.',
      fail: 'The screen could not be read. On a Mac, allow Soffitta Snap in System Settings → Privacy & Security → Screen Recording, then try again.'
    },
    el: {
      title: 'Στιγμιότυπο', other: 'EN', take: 'Νέο στιγμιότυπο', delay: 'Αναμονή πριν τη λήψη', now: 'Αμέσως',
      how: 'Η οθόνη «παγώνει»: σύρε πάνω από την περιοχή που θέλεις ή κάνε κλικ για όλη την οθόνη. Το Esc ακυρώνει. Σε Mac, επίτρεψε μία φορά την «Εγγραφή οθόνης».',
      tools: { arrow: '↗ Βέλος', box: '▭ Πλαίσιο', text: 'T Κείμενο', step: '① Βήματα', blur: '▦ Θόλωμα' }, typeHere: 'Γράψε και πάτα Enter', undo: '↶ Αναίρεση', again: 'Νέο', save: 'Αποθήκευση PNG', copy: 'Αντιγραφή',
      copied: 'Αντιγράφηκε. Επικόλλησέ το σε μήνυμα ή έγγραφο.', saved: 'Αποθηκεύτηκε',
      auto: 'Αντιγραφή αμέσως', autoDone: 'Αντιγράφηκε αμέσως. Αν το σημειώσεις, πάτα ξανά Αντιγραφή.',
      keyHint: 'Με Ctrl+Alt+S (Ctrl+Option+S σε Mac) βγάζεις νέο στιγμιότυπο από οποιοδήποτε πρόγραμμα· για όλη την οθόνη, απλώς κάνε κλικ.',
      fail: 'Δεν διαβάστηκε η οθόνη. Σε Mac, επίτρεψε το Soffitta Snap στις Ρυθμίσεις συστήματος → Απόρρητο και ασφάλεια → Εγγραφή οθόνης και ξαναδοκίμασε.'
    }
  };
  const ui = { lang: S.lang, delay: 0, tool: 'arrow', color: '#e5312b', auto: true };
  const canvas = $('canvas');
  const base = document.createElement('canvas');
  let ops = [], draft = null, startPt = null, toastTimer = 0;
  const t = () => TEXT[ui.lang];
  const W = () => base.width, H = () => base.height;
  const line = () => Math.max(3, Math.round(Math.max(W(), H()) / 300));

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2400);
  }

  // ---- drawing ----
  function arrow(g, o) {
    const lw = line(), head = lw * 4.5;
    const a = Math.atan2(o.y2 - o.y1, o.x2 - o.x1);
    g.strokeStyle = g.fillStyle = o.c; g.lineWidth = lw; g.lineCap = 'round';
    g.beginPath(); g.moveTo(o.x1, o.y1);
    g.lineTo(o.x2 - Math.cos(a) * head * 0.8, o.y2 - Math.sin(a) * head * 0.8); g.stroke();
    g.beginPath(); g.moveTo(o.x2, o.y2);
    g.lineTo(o.x2 - head * Math.cos(a - 0.45), o.y2 - head * Math.sin(a - 0.45));
    g.lineTo(o.x2 - head * Math.cos(a + 0.45), o.y2 - head * Math.sin(a + 0.45));
    g.closePath(); g.fill();
  }
  function box(g, o) {
    g.strokeStyle = o.c; g.lineWidth = line(); g.lineJoin = 'round';
    g.strokeRect(o.x, o.y, o.w, o.h);
  }
  function blur(g, o) {
    const x = Math.max(0, Math.round(o.x)), y = Math.max(0, Math.round(o.y));
    const w = Math.min(W() - x, Math.round(o.w)), h = Math.min(H() - y, Math.round(o.h));
    if (w < 2 || h < 2) return;
    const k = Math.max(8, Math.round(Math.max(W(), H()) / 90));
    const d = g.getImageData(x, y, w, h), p = d.data;
    for (let by = 0; by < h; by += k) for (let bx = 0; bx < w; bx += k) {
      let r = 0, gg = 0, b = 0, n = 0;
      for (let yy = by; yy < Math.min(h, by + k); yy++) for (let xx = bx; xx < Math.min(w, bx + k); xx++) {
        const i = (yy * w + xx) * 4; r += p[i]; gg += p[i + 1]; b += p[i + 2]; n++;
      }
      g.fillStyle = 'rgb(' + (r / n | 0) + ',' + (gg / n | 0) + ',' + (b / n | 0) + ')';
      g.fillRect(x + bx, y + by, Math.min(k, w - bx), Math.min(k, h - by));
    }
  }
  // Text: bold, in the colour, with a light or dark edge so it reads on any background.
  const textSize = () => line() * 7;
  const dark = (c) => c === '#f2e94e';
  function text(g, o) {
    g.font = '700 ' + textSize() + 'px "IBM Plex Sans", system-ui, sans-serif';
    g.textBaseline = 'middle';
    g.lineJoin = 'round';
    g.lineWidth = Math.max(3, line() * 1.4);
    g.strokeStyle = dark(o.c) ? '#0b1a4a' : '#fff';
    g.strokeText(o.s, o.x, o.y);
    g.fillStyle = o.c;
    g.fillText(o.s, o.x, o.y);
  }
  // A numbered step: a filled circle with 1, 2, 3… in the order they were put.
  function step(g, o) {
    const r = line() * 5;
    g.beginPath(); g.arc(o.x, o.y, r, 0, Math.PI * 2);
    g.fillStyle = o.c; g.fill();
    g.lineWidth = Math.max(2, line() * 0.6); g.strokeStyle = '#fff'; g.stroke();
    g.fillStyle = dark(o.c) ? '#0b1a4a' : '#fff';
    g.font = '700 ' + Math.round(r * 1.15) + 'px "IBM Plex Sans", system-ui, sans-serif';
    g.textAlign = 'center'; g.textBaseline = 'middle';
    g.fillText(String(o.n), o.x, o.y + r * 0.05);
    g.textAlign = 'start';
  }
  const nextStep = () => ops.filter((o) => o.t === 'step').length + 1;

  // Typing a text: a small box over the picture, Enter puts it, Esc drops it.
  let typing = null;
  function startText(p, e) {
    endText(false);
    const st = $('stage'), sr = st.getBoundingClientRect();
    const inp = document.createElement('input');
    inp.className = 'typing'; inp.type = 'text'; inp.maxLength = 120; inp.placeholder = t().typeHere;
    inp.style.left = (e.clientX - sr.left + st.scrollLeft) + 'px';
    inp.style.top = (e.clientY - sr.top + st.scrollTop - 18) + 'px';
    inp.style.color = ui.color;
    st.append(inp);
    typing = { inp, x: p.x, y: p.y, c: ui.color };
    inp.addEventListener('keydown', (ev) => {
      if (ev.key === 'Enter') { ev.preventDefault(); endText(true); }
      else if (ev.key === 'Escape') { ev.preventDefault(); endText(false); }
      ev.stopPropagation();
    });
    inp.addEventListener('blur', () => endText(true));
    setTimeout(() => inp.focus(), 0);
  }
  function endText(keep) {
    if (!typing) return;
    const { inp, x, y, c } = typing;
    typing = null;
    const v = inp.value.trim();
    inp.remove();
    if (keep && v) ops.push({ t: 'text', x, y, s: v, c });
    render(); paint();
  }

  const rectOf = (a, b) => ({ x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x), h: Math.abs(a.y - b.y) });

  function render() {
    const g = canvas.getContext('2d', { willReadFrequently: true });
    g.drawImage(base, 0, 0);
    [...ops, ...(draft ? [draft] : [])].forEach((o) => {
      if (o.t === 'arrow') arrow(g, o); else if (o.t === 'box') box(g, o); else if (o.t === 'text') text(g, o); else if (o.t === 'step') step(g, o); else blur(g, o);
    });
  }

  function fit() {
    if (!W()) return;
    const st = $('stage');
    const k = Math.min(1, (st.clientWidth - 16) / W(), (st.clientHeight - 16) / H());
    canvas.style.width = Math.round(W() * k) + 'px';
    canvas.style.height = Math.round(H() * k) + 'px';
  }

  function pt(e) {
    const r = canvas.getBoundingClientRect();
    return { x: (e.clientX - r.left) * (W() / r.width), y: (e.clientY - r.top) * (H() / r.height) };
  }

  canvas.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    // Text and steps go where you click; the others are dragged.
    if (ui.tool === 'text') { e.preventDefault(); startText(pt(e), e); return; }
    if (ui.tool === 'step') { const p = pt(e); ops.push({ t: 'step', x: p.x, y: p.y, n: nextStep(), c: ui.color }); render(); paint(); return; }
    canvas.setPointerCapture(e.pointerId); startPt = pt(e); draft = null;
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!startPt) return;
    const p = pt(e);
    draft = ui.tool === 'arrow' ? { t: 'arrow', x1: startPt.x, y1: startPt.y, x2: p.x, y2: p.y, c: ui.color } : Object.assign({ t: ui.tool, c: ui.color }, rectOf(startPt, p));
    render();
  });
  canvas.addEventListener('pointerup', () => {
    if (draft) {
      const big = draft.t === 'arrow' ? Math.hypot(draft.x2 - draft.x1, draft.y2 - draft.y1) > 8 : draft.w > 4 && draft.h > 4;
      if (big) ops.push(draft);
    }
    draft = null; startPt = null; render(); paint();
  });

  // ---- output ----
  function png() {
    endText(true);
    render();
    return new Promise((res, rej) => canvas.toBlob((b) => (b ? b.arrayBuffer().then((a) => res(new Uint8Array(a))) : rej(new Error('no image'))), 'image/png'));
  }
  const stamp = () => { const d = new Date(), p = (n) => String(n).padStart(2, '0'); return 'screenshot ' + d.getFullYear() + '-' + p(d.getMonth() + 1) + '-' + p(d.getDate()) + ' ' + p(d.getHours()) + '-' + p(d.getMinutes()) + '-' + p(d.getSeconds()); };
  async function copy(note) { try { await S.call('copy_png', await png()); toast(typeof note === 'string' ? note : t().copied); } catch (e) { /* nothing to copy */ } }
  async function save() {
    try {
      const bytes = await png();
      const p = await S.T.core.invoke('save_png', bytes, { headers: { 'x-name': stamp() } });
      if (p) toast(t().saved);
    } catch (e) { /* cancelled */ }
  }

  function take() {
    $('error').hidden = true;
    S.call('grab_start', { delayMs: ui.delay * 1000, mode: 'snap' }).catch(() => { $('error').textContent = t().fail; $('error').hidden = false; });
  }

  function load() {
    return S.call('shot_frame').then((buf) => {
      const dv = new DataView(buf);
      const w = dv.getUint32(0, true), h = dv.getUint32(4, true);
      base.width = canvas.width = w; base.height = canvas.height = h;
      base.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(buf, 8, w * h * 4), w, h), 0, 0);
      endText(false);
      ops = []; draft = null;
      show(true);
      if (ui.auto) copy(t().autoDone);
    });
  }

  function show(editing) {
    $('start').hidden = editing;
    $('edit').hidden = !editing;
    paint();
    if (editing) { fit(); render(); }
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('take').textContent = L.take;
    $('delayLabel').textContent = L.delay;
    $('how').textContent = L.how;
    $('autoLabel').textContent = L.auto;
    $('auto').checked = ui.auto;
    $('keyHint').textContent = L.keyHint;
    $('delays').querySelectorAll('button').forEach((b) => { if (b.dataset.v === '0') b.textContent = L.now; b.setAttribute('aria-pressed', String(+b.dataset.v === ui.delay)); });
    $('tools').querySelectorAll('button').forEach((b) => { b.textContent = L.tools[b.dataset.tool]; b.setAttribute('aria-pressed', String(b.dataset.tool === ui.tool)); });
    $('colors').querySelectorAll('button').forEach((b) => { b.setAttribute('aria-pressed', String(b.dataset.c === ui.color)); b.title = b.dataset.c; b.setAttribute('aria-label', b.dataset.c); });
    $('colors').style.visibility = ui.tool === 'blur' ? 'hidden' : 'visible';
    $('undo').textContent = L.undo; $('undo').disabled = !ops.length;
    $('again').textContent = L.again; $('save').textContent = L.save; $('copy').textContent = L.copy;
    $('size').textContent = W() ? W() + ' × ' + H() : '';
  }

  const store = () => S.save({ lang: ui.lang, delay: ui.delay, tool: ui.tool, color: ui.color, auto: ui.auto });
  $('auto').addEventListener('change', (e) => { ui.auto = e.target.checked; store(); });
  $('take').addEventListener('click', take);
  $('again').addEventListener('click', take);
  $('delays').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { ui.delay = +b.dataset.v; store(); paint(); } });
  $('tools').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { endText(true); ui.tool = b.dataset.tool; store(); paint(); } });
  $('colors').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { ui.color = b.dataset.c; store(); paint(); } });
  $('undo').addEventListener('click', () => { ops.pop(); render(); paint(); });
  $('copy').addEventListener('click', copy);
  $('save').addEventListener('click', save);
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; store(); paint(); });
  addEventListener('resize', fit);
  addEventListener('keydown', (e) => {
    if ($('edit').hidden) return;
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key.toLowerCase() === 'c') { e.preventDefault(); copy(); }
    else if (mod && e.key.toLowerCase() === 's') { e.preventDefault(); save(); }
    else if (mod && e.key.toLowerCase() === 'z') { e.preventDefault(); ops.pop(); render(); paint(); }
  });
  if (S.T) {
    S.T.event.listen('shot', () => load().catch(() => {}));
    S.T.event.listen('hotkey', take);
  }

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if ([0, 3, 5, 10].includes(s.delay)) ui.delay = s.delay;
    if (['arrow', 'box', 'text', 'step', 'blur'].includes(s.tool)) ui.tool = s.tool;
    if (['#e5312b', '#f2e94e', '#1f4fd8'].includes(s.color)) ui.color = s.color;
    ui.auto = s.auto !== false;
    if (!S.T && location.search.includes('demo')) {
      // A drawn stand-in for a screenshot, for screenshots of the app itself.
      base.width = canvas.width = 1200; base.height = canvas.height = 700;
      const g = base.getContext('2d');
      g.fillStyle = '#f4f6fb'; g.fillRect(0, 0, 1200, 700);
      g.fillStyle = '#1f4fd8'; g.fillRect(0, 0, 1200, 70);
      g.fillStyle = '#fff'; g.font = 'bold 30px sans-serif'; g.fillText('Τιμολόγιο #2026-118', 40, 46);
      g.fillStyle = '#0b1a4a'; g.font = '26px sans-serif';
      ['Πελάτης: Μαρία Παπαδοπούλου', 'ΑΦΜ: 123456789', 'IBAN: GR16 0110 1250 0000 0001 2300 695', 'Σύνολο: 248,00 €'].forEach((s2, i) => g.fillText(s2, 60, 150 + i * 70));
      g.fillStyle = '#29a36a'; g.fillRect(820, 560, 300, 80); g.fillStyle = '#fff'; g.fillText('Πληρωμή', 900, 610);
      ops = [{ t: 'blur', x: 50, y: 185, w: 560, h: 120 }, { t: 'arrow', x1: 640, y1: 470, x2: 805, y2: 580, c: '#e5312b' }, { t: 'box', x: 810, y: 550, w: 320, h: 100, c: '#e5312b' },
        { t: 'step', x: 30, y: 430, n: 1, c: '#1f4fd8' }, { t: 'step', x: 790, y: 520, n: 2, c: '#1f4fd8' }, { t: 'text', x: 640, y: 440, s: 'Πάτα εδώ', c: '#e5312b' }];
      $('start').hidden = true; $('edit').hidden = false;
      paint(); fit(); render();
      return;
    }
    paint();
  });
}
