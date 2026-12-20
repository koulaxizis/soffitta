// Soffitta Auto-clicker: UI logic. Clicking runs in Rust; F6 starts and stops it from anywhere.
{
  const TEXT = {
    en: {
      title: 'Auto-clicker', other: 'ΕΛ', every: 'Every', sec: 'seconds', button: 'Button', left: 'Left', right: 'Right',
      double: 'Double click', reps: 'How many times', loop: 'Until I stop it', count: 'A set number',
      where: 'Where', pointer: 'Where the pointer is', point: 'A fixed point', pick: 'Pick a point',
      picking: (n) => 'Move the pointer there… ' + n, picked: (x, y) => 'Point ' + x + ', ' + y + ' (pick again)',
      start: 'Start', hint: 'F6 starts and stops it from anywhere. Esc always stops it.', stop: 'Stop (F6 or Esc)',
      startsIn: 'Starts in', clicks: 'Clicks', failed: 'Could not click. On macOS allow it in Privacy & Security → Accessibility.'
    },
    el: {
      title: 'Αυτόματο κλικ', other: 'EN', every: 'Κάθε', sec: 'δευτερόλεπτα', button: 'Κουμπί', left: 'Αριστερό', right: 'Δεξί',
      double: 'Διπλό κλικ', reps: 'Πόσες φορές', loop: 'Μέχρι να το σταματήσω', count: 'Συγκεκριμένες',
      where: 'Πού', pointer: 'Όπου είναι ο δείκτης', point: 'Σταθερό σημείο', pick: 'Διάλεξε σημείο',
      picking: (n) => 'Πήγαινε τον δείκτη εκεί… ' + n, picked: (x, y) => 'Σημείο ' + x + ', ' + y + ' (ξανά)',
      start: 'Έναρξη', hint: 'F6: έναρξη και σταμάτημα από παντού. Το Esc το σταματά πάντα.', stop: 'Σταμάτημα (F6 ή Esc)',
      startsIn: 'Ξεκινά σε', clicks: 'Κλικ', failed: 'Το κλικ δεν έγινε. Σε macOS δώσε άδεια στο Απόρρητο και ασφάλεια → Προσβασιμότητα.'
    }
  };
  const DELAY = 3000;
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(console.log('[preview]', cmd, args)));
  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    seconds: 1, button: 'left', double: false, rep: 'loop', count: 100, where: 'pointer', point: null,
    running: false, clicks: 0, countdown: 0, picking: 0, timer: null
  };
  const t = () => TEXT[st.lang];
  const num = (v, lo, hi, d) => { const n = Number(String(v).replace(',', '.')); return Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : d; };

  const config = () => ({
    intervalMs: Math.round(st.seconds * 1000), button: st.button, double: st.double,
    count: st.rep === 'count' ? Math.round(st.count) : 0, point: st.where === 'point' ? st.point : null
  });
  const push = () => call('set_config', { config: config() }).catch(() => {});
  const save = () => {
    push();
    call('save_settings', { json: JSON.stringify({ lang: st.lang, seconds: st.seconds, button: st.button, double: st.double, rep: st.rep, count: st.count, where: st.where, point: st.point }) }).catch(() => {});
  };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    st.seconds = num(s.seconds, 0.02, 3600, 1);
    if (s.button === 'left' || s.button === 'right') st.button = s.button;
    st.double = s.double === true;
    if (s.rep === 'loop' || s.rep === 'count') st.rep = s.rep;
    st.count = Math.round(num(s.count, 1, 1000000, 100));
    if (s.where === 'pointer' || s.where === 'point') st.where = s.where;
    if (Array.isArray(s.point) && s.point.length === 2 && s.point.every(Number.isInteger)) st.point = s.point;
    if (!st.point) st.where = 'pointer';
  }).catch(() => {});

  function paint() {
    const L = t();
    document.documentElement.lang = st.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('everyLabel').textContent = L.every;
    $('secUnit').textContent = L.sec;
    $('btnLabel').textContent = L.button;
    $('doubleLabel').textContent = L.double;
    $('repLabel').textContent = L.reps;
    $('whereLabel').textContent = L.where;
    $('start').textContent = L.start;
    $('hint').textContent = L.hint;
    $('stop').textContent = L.stop;
    if (document.activeElement !== $('seconds')) $('seconds').value = st.seconds;
    if (document.activeElement !== $('count')) $('count').value = st.count;
    $('double').checked = st.double;
    for (const b of document.querySelectorAll('[data-sec]')) b.textContent = Number(b.dataset.sec).toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB');
    for (const b of document.querySelectorAll('[data-btn]')) { b.textContent = L[b.dataset.btn]; b.setAttribute('aria-checked', String(b.dataset.btn === st.button)); }
    for (const b of document.querySelectorAll('[data-rep]')) { b.textContent = L[b.dataset.rep]; b.setAttribute('aria-checked', String(b.dataset.rep === st.rep)); }
    for (const b of document.querySelectorAll('[data-where]')) { b.textContent = L[b.dataset.where]; b.setAttribute('aria-checked', String(b.dataset.where === st.where)); }
    $('count').hidden = st.rep !== 'count';
    $('pick').hidden = st.where !== 'point';
    $('pick').disabled = st.picking > 0;
    $('pick').textContent = st.picking > 0 ? L.picking(st.picking) : (st.point ? L.picked(st.point[0], st.point[1]) : L.pick);
    $('start').disabled = st.where === 'point' && !st.point;
    const run = st.running || st.countdown > 0;
    $('setup').hidden = run;
    $('run').hidden = !run;
    $('status').textContent = st.countdown > 0 ? L.startsIn : L.clicks;
    $('big').textContent = st.countdown > 0 ? st.countdown : st.clicks.toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB');
  }

  function countdown(seconds, onTick, onEnd) {
    let n = seconds;
    onTick(n);
    const id = setInterval(() => { n -= 1; if (n <= 0) { clearInterval(id); onEnd(); } else onTick(n); }, 1000);
    return id;
  }

  function start() {
    $('error').hidden = true;
    push().then(() => call('start', { delayMs: DELAY }));
    st.clicks = 0;
    st.timer = countdown(DELAY / 1000, (n) => { st.countdown = n; paint(); }, () => { st.countdown = 0; paint(); });
    $('stop').focus();
  }

  function stop() {
    clearInterval(st.timer);
    st.countdown = 0;
    call('stop');
    st.running = false;
    paint();
    $('start').focus();
  }

  function pick() {
    st.picking = 3;
    paint();
    call('pick_point', { delayMs: 3000 }).then((p) => { if (Array.isArray(p)) st.point = p; save(); })
      .catch(() => { $('error').textContent = t().failed; $('error').hidden = false; })
      .finally(() => { st.picking = 0; paint(); });
    countdown(3, (n) => { if (st.picking) { st.picking = n; paint(); } }, () => {});
  }

  if (T && T.event) {
    T.event.listen('clicker', (e) => {
      const s = e.payload;
      st.running = s.running;
      if (s.running || s.clicks) st.clicks = s.clicks;
      if (!s.running) { clearInterval(st.timer); st.countdown = 0; }
      if (s.error) { $('error').textContent = t().failed; $('error').hidden = false; }
      paint();
    });
  }

  $('seconds').addEventListener('change', () => { st.seconds = num($('seconds').value, 0.02, 3600, 1); save(); paint(); });
  $('count').addEventListener('change', () => { st.count = Math.round(num($('count').value, 1, 1000000, 100)); save(); paint(); });
  $('double').addEventListener('change', () => { st.double = $('double').checked; save(); });
  for (const b of document.querySelectorAll('[data-sec]')) b.addEventListener('click', () => { st.seconds = Number(b.dataset.sec); save(); paint(); });
  for (const b of document.querySelectorAll('[data-btn]')) b.addEventListener('click', () => { st.button = b.dataset.btn; save(); paint(); });
  for (const b of document.querySelectorAll('[data-rep]')) b.addEventListener('click', () => { st.rep = b.dataset.rep; save(); paint(); });
  for (const b of document.querySelectorAll('[data-where]')) b.addEventListener('click', () => { st.where = b.dataset.where; save(); paint(); });
  $('pick').addEventListener('click', pick);
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('start').addEventListener('click', start);
  $('stop').addEventListener('click', stop);
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && (st.running || st.countdown)) stop(); });

  paint();
  load().then(() => { push(); paint(); });
}
