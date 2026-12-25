// Soffitta Auto-clicker: UI logic. Clicking runs in Rust; an F key (F6 unless changed) starts and stops it from anywhere.
{
  const TEXT = {
    en: {
      title: 'Auto-clicker', other: 'ΕΛ', every: 'Every', sec: 'seconds', button: 'Button', left: 'Left', right: 'Right',
      double: 'Double click', reps: 'How many times', loop: 'Until I stop it', count: 'A set number',
      where: 'Where', pointer: 'Where the pointer is', point: 'A fixed point', pick: 'Pick a point',
      picking: (n) => 'Move the pointer there… ' + n, picked: (x, y) => 'Point ' + x + ', ' + y + ' (pick again)',
      start: 'Start', hint: 'Esc always stops it.', hotkeyLabel: 'Start and stop from anywhere:', stop: (k) => 'Stop (' + k + ' or Esc)', busy: (k) => k + ' is taken by another program; pick another key or use the buttons.', remain: (n) => n.toLocaleString('en-GB') + ' left',
      startsIn: 'Starts in', clicks: 'Clicks', failed: 'The click did not happen. On a Mac, allow Soffitta Auto-clicker in System Settings → Privacy & Security → Accessibility, then press Start again.'
    },
    el: {
      title: 'Αυτόματο κλικ', other: 'EN', every: 'Κάθε', sec: 'δευτερόλεπτα', button: 'Κουμπί', left: 'Αριστερό', right: 'Δεξί',
      double: 'Διπλό κλικ', reps: 'Πόσες φορές', loop: 'Μέχρι να το σταματήσω', count: 'Συγκεκριμένες',
      where: 'Πού', pointer: 'Όπου είναι ο δείκτης', point: 'Σταθερό σημείο', pick: 'Διάλεξε σημείο',
      picking: (n) => 'Πήγαινε τον δείκτη εκεί… ' + n, picked: (x, y) => 'Σημείο ' + x + ', ' + y + ' (ξανά)',
      start: 'Έναρξη', hint: 'Το Esc το σταματά πάντα.', hotkeyLabel: 'Έναρξη και σταμάτημα από παντού:', stop: (k) => 'Σταμάτημα (' + k + ' ή Esc)', busy: (k) => 'Το ' + k + ' το έχει άλλο πρόγραμμα· διάλεξε άλλο πλήκτρο ή χρησιμοποίησε τα κουμπιά.', remain: (n) => 'απομένουν ' + n.toLocaleString('el-GR'),
      startsIn: 'Ξεκινά σε', clicks: 'Κλικ', failed: 'Το κλικ δεν έγινε. Σε Mac, επίτρεψε το Soffitta Auto-clicker στις Ρυθμίσεις συστήματος → Απόρρητο και ασφάλεια → Προσβασιμότητα και πάτα ξανά Έναρξη.'
    }
  };
  const DELAY = 3000;
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(console.log('[preview]', cmd, args)));
  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    seconds: 1, button: 'left', double: false, rep: 'loop', count: 100, where: 'pointer', point: null,
    running: false, clicks: 0, countdown: 0, picking: 0, timer: null,
    hotkey: 'F6', hotkeyFree: true, since: 0, clock: null,
    chain: null, chainEnd: 0, chainTimeUp: false // chain: the Hub step this window runs, if any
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
    call('save_settings', { json: JSON.stringify({ lang: st.lang, seconds: st.seconds, button: st.button, double: st.double, rep: st.rep, count: st.count, where: st.where, point: st.point, hotkey: st.hotkey }) }).catch(() => {});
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
    if (FKEYS.includes(s.hotkey)) st.hotkey = s.hotkey;
  }).catch(() => {});
  const FKEYS = ['F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12'];
  const useHotkey = () => call('set_hotkey', { key: st.hotkey }).then((ok) => { st.hotkeyFree = ok !== false; paint(); }).catch(() => {});
  const pad = (n) => String(n).padStart(2, '0');
  const clock = (ms) => { const s = Math.floor(ms / 1000); return (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad(Math.floor((s % 3600) / 60)) + ':' + pad(s % 60); };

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
    $('hotkeyLabel').textContent = L.hotkeyLabel;
    $('hotkey').value = st.hotkey;
    $('hotkeyBusy').hidden = st.hotkeyFree;
    $('hotkeyBusy').textContent = L.busy(st.hotkey);
    $('stop').textContent = L.stop(st.hotkey);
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
    // While clicking: the time it has run, and how many are left when a number was set.
    const live = st.running && st.countdown === 0 && st.since > 0;
    $('elapsed').hidden = !live;
    if (live) {
      const left = st.rep === 'count' ? Math.max(0, Math.round(st.count) - st.clicks) : -1;
      $('elapsed').textContent = clock(Date.now() - st.since) + (left >= 0 ? ' · ' + L.remain(left) : '');
    }
  }

  // The running clock: starts with the first event of a run, stops when it ends.
  function follow(running) {
    if (running && !st.clock) { st.since = Date.now(); st.clock = setInterval(paint, 500); }
    if (!running && st.clock) { clearInterval(st.clock); st.clock = null; st.since = 0; }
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
    if (st.chain) { call('stop'); window.SoffittaChain.fail('stopped'); return; }
    clearInterval(st.timer);
    st.countdown = 0;
    call('stop');
    st.running = false;
    follow(false);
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
      follow(s.running);
      if (s.running || s.clicks) st.clicks = s.clicks;
      if (!s.running) { clearInterval(st.timer); st.countdown = 0; }
      if (s.error) { $('error').textContent = t().failed; $('error').hidden = false; }
      paint();
      if (st.chain && !s.running) chainEnded(s);
    });
  }

  for (const k of FKEYS) { const o = document.createElement('option'); o.value = k; o.textContent = k; $('hotkey').append(o); }
  $('hotkey').addEventListener('change', () => { if (FKEYS.includes($('hotkey').value)) { st.hotkey = $('hotkey').value; save(); useHotkey(); paint(); } });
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

  // A step of a Hub chain: {minutes}. Clicks with the settings already chosen here, for that long
  // (or fewer, when a number of clicks was set and is reached). Stop, F6 or Esc stop the whole chain.
  function runChain(step) {
    const m = step.params.minutes;
    if (!Number.isInteger(m) || m < 1 || m > 600) { window.SoffittaChain.fail('bad step'); return; }
    if (st.where === 'point' && !st.point) { window.SoffittaChain.fail('no point picked'); return; }
    st.chain = step;
    window.SoffittaChain.bar(step);
    st.chainEnd = Date.now() + DELAY + m * 60000;
    start();
    setInterval(() => {
      if (!st.chainTimeUp && Date.now() >= st.chainEnd) { st.chainTimeUp = true; call('stop'); }
    }, 1000);
  }

  // The run is over: time up or the set number reached is "done"; anything else stops the chain.
  function chainEnded(s) {
    if (s.error) window.SoffittaChain.fail(s.error);
    else if (st.chainTimeUp || (st.rep === 'count' && st.clicks >= Math.round(st.count))) window.SoffittaChain.done('clicks:' + st.clicks);
    else window.SoffittaChain.fail('stopped');
  }

  paint();
  load().then(() => { push(); useHotkey(); paint(); })
    .then(() => window.SoffittaChain.get()).then((step) => { if (step) runChain(step); });
}
