// Soffitta Keep awake: UI logic. The hold itself lives in Rust and ends with the app.
{
  const TEXT = {
    en: {
      title: 'Keep awake', other: 'ΕΛ', what: 'What stays on', screen: 'Screen and computer', system: 'Computer only',
      for: 'For how long', hour: 'h', loop: 'Until I stop it', start: 'Start', stop: 'Stop',
      runScreen: 'The screen stays on', runSystem: 'The computer stays awake', until: (t) => 'Until ' + t, forever: 'Until you stop it',
      noScreen: 'The computer stays awake, but this desktop may still turn the screen off.',
      failed: 'The computer did not accept the request to stay awake. Press Start again; if it keeps happening, change the sleep time in the system settings instead.',
      trayOn: 'Keep awake', trayOff: 'Stop keeping awake', open: 'Open', quit: 'Quit',
      onlyAC: 'Only while plugged in', paused: 'On battery: paused until it is plugged in again.',
      tipOff: 'Keep awake: off (click to turn on)', tipOn: (x) => 'Keep awake: on · ' + x, left: (x) => x + ' left'
    },
    el: {
      title: 'Μείνε ξύπνιος', other: 'EN', what: 'Τι μένει ανοιχτό', screen: 'Οθόνη και υπολογιστής', system: 'Μόνο ο υπολογιστής',
      for: 'Για πόσο', hour: 'ώρ.', loop: 'Μέχρι να το σταματήσω', start: 'Έναρξη', stop: 'Διακοπή',
      runScreen: 'Η οθόνη μένει ανοιχτή', runSystem: 'Ο υπολογιστής μένει ξύπνιος', until: (t) => 'Μέχρι τις ' + t, forever: 'Μέχρι να το σταματήσεις',
      noScreen: 'Ο υπολογιστής μένει ξύπνιος, αλλά εδώ η οθόνη μπορεί να σβήσει.',
      failed: 'Ο υπολογιστής δεν δέχτηκε να μείνει ξύπνιος. Πάτα ξανά Έναρξη· αν επιμένει, άλλαξε τον χρόνο ύπνου από τις ρυθμίσεις του συστήματος.',
      trayOn: 'Μείνε ξύπνιος', trayOff: 'Σταμάτα να μένεις ξύπνιος', open: 'Άνοιγμα', quit: 'Έξοδος',
      onlyAC: 'Μόνο όσο είναι στην πρίζα', paused: 'Σε μπαταρία: σε παύση μέχρι να μπει ξανά στην πρίζα.',
      tipOff: 'Μείνε ξύπνιος: κλειστό (κλικ για άνοιγμα)', tipOn: (x) => 'Μείνε ξύπνιος: ανοιχτό · ' + x, left: (x) => 'απομένουν ' + x
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(cmd === 'start' ? { screen_held: true } : null));
  const st = { lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en', mode: 'screen', minutes: 60, endsAt: 0, running: false, timer: null, screenHeld: true,
    onlyAC: false, paused: false, lastPower: 0, chain: null }; // chain: the Hub step this window runs, if any
  const t = () => TEXT[st.lang];
  const pad = (n) => String(n).padStart(2, '0');

  const save = () => call('save_settings', { json: JSON.stringify({ lang: st.lang, mode: st.mode, minutes: st.minutes, onlyAC: st.onlyAC }) }).catch(() => {});
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (s.mode === 'screen' || s.mode === 'system') st.mode = s.mode;
    if ([0, 30, 60, 120, 240].includes(s.minutes)) st.minutes = s.minutes;
    st.onlyAC = s.onlyAC === true;
  }).catch(() => {});

  // "Only while plugged in": every 20 s while running, let go on battery and hold again on power.
  function checkPower() {
    if (!st.running || Date.now() - st.lastPower < 20000) return;
    st.lastPower = Date.now();
    if (!st.onlyAC) { if (st.paused) resume(); return; }
    call('on_battery').then((battery) => {
      if (!st.running) return;
      if (battery === true && !st.paused) { call('stop'); st.paused = true; paint(); }
      else if (battery !== true && st.paused) resume();
    }).catch(() => {});
  }
  function resume() {
    call('start', { screen: st.mode === 'screen' }).then((r) => { st.screenHeld = !r || r.screen_held !== false; st.paused = false; paint(); }).catch(() => {});
  }

  // The tray mirrors the window: switch label, tooltip with the time left, short text by the icon.
  let lastTray = '';
  function paintTray() {
    const L = t();
    let tip = L.tipOff, short = '';
    if (st.running) {
      if (st.endsAt) {
        const m = Math.max(0, Math.ceil((st.endsAt - Date.now()) / 60000));
        const x = m >= 60 ? Math.floor(m / 60) + ':' + pad(m % 60) : m + '′';
        tip = L.tipOn(L.left(x)); short = x;
      } else { tip = L.tipOn(L.forever); short = '∞'; }
    }
    const args = { toggle: st.running ? L.trayOff : L.trayOn, tooltip: tip, short, open: L.open, quit: L.quit };
    const key = JSON.stringify(args);
    if (key !== lastTray) { lastTray = key; call('tray_state', args).catch(() => {}); }
  }

  function paint() {
    paintTray();
    const L = t();
    document.documentElement.lang = st.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('whatLabel').textContent = L.what;
    $('forLabel').textContent = L.for;
    $('start').textContent = L.start;
    $('stop').textContent = L.stop;
    $('onlyAC').checked = st.onlyAC;
    $('onlyACLabel').textContent = L.onlyAC;
    for (const b of document.querySelectorAll('[data-mode]')) { b.textContent = L[b.dataset.mode]; b.setAttribute('aria-checked', String(b.dataset.mode === st.mode)); }
    for (const b of document.querySelectorAll('[data-min]')) {
      const m = Number(b.dataset.min);
      b.textContent = m === 0 ? L.loop : (m >= 60 ? m / 60 + ' ' + L.hour : m + '′');
      b.setAttribute('aria-pressed', String(m === st.minutes));
    }
    $('setup').hidden = st.running;
    $('run').hidden = !st.running;
    if (st.running) {
      $('runText').textContent = st.mode === 'screen' ? L.runScreen : L.runSystem;
      if (st.endsAt) {
        const e = new Date(st.endsAt);
        const s = Math.max(0, Math.ceil((st.endsAt - Date.now()) / 1000));
        $('left').textContent = (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad(Math.floor((s % 3600) / 60)) + ':' + pad(s % 60);
        $('left').title = L.until(pad(e.getHours()) + ':' + pad(e.getMinutes()));
      } else {
        $('left').textContent = L.forever;
        $('left').style.fontSize = '20px';
      }
      $('note').hidden = st.screenHeld && !st.paused;
      $('note').textContent = st.paused ? L.paused : L.noScreen;
    }
  }

  function start() {
    $('error').hidden = true;
    call('start', { screen: st.mode === 'screen' }).then((r) => {
      st.screenHeld = !r || r.screen_held !== false;
      st.running = true;
      st.paused = false;
      st.lastPower = 0;
      st.endsAt = st.minutes ? Date.now() + st.minutes * 60000 : 0;
      $('left').style.fontSize = '';
      st.timer = setInterval(() => {
        if (st.endsAt && Date.now() >= st.endsAt) { if (st.chain) { call('stop'); window.SoffittaChain.done(''); } else stop(); } else { checkPower(); paint(); }
      }, 1000);
      checkPower();
      paint();
      $('stop').focus();
    }).catch(() => { $('error').textContent = t().failed; $('error').hidden = false; if (st.chain) window.SoffittaChain.fail('hold refused'); });
  }

  function stop() {
    if (st.chain) { call('stop'); window.SoffittaChain.fail('stopped'); return; }
    clearInterval(st.timer);
    call('stop');
    st.running = false;
    st.paused = false;
    paint();
    $('start').focus();
  }

  for (const b of document.querySelectorAll('[data-mode]')) b.addEventListener('click', () => { st.mode = b.dataset.mode; save(); paint(); });
  for (const b of document.querySelectorAll('[data-min]')) b.addEventListener('click', () => { st.minutes = Number(b.dataset.min); save(); paint(); });
  $('onlyAC').addEventListener('change', () => { st.onlyAC = $('onlyAC').checked; st.lastPower = 0; save(); paint(); });
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('start').addEventListener('click', start);
  $('stop').addEventListener('click', stop);
  if (T && T.event) T.event.listen('tray-toggle', () => { if (st.running) stop(); else start(); });

  // A step of a Hub chain: {minutes}. Keeps awake that long with what is chosen here (screen or
  // computer only); Stop stops the whole chain.
  function runChain(step) {
    const m = step.params.minutes;
    if (!Number.isInteger(m) || m < 1 || m > 1440) { window.SoffittaChain.fail('bad step'); return; }
    st.chain = step;
    st.minutes = m;
    window.SoffittaChain.bar(step);
    start();
  }

  paint();
  load().then(paint).then(() => window.SoffittaChain.get()).then((step) => { if (step) runChain(step); });
}
