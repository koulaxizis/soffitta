// Soffitta Shutdown timer: UI logic. The timer runs here; the power action runs in Rust.
{
  const TEXT = {
    en: {
      title: 'Shutdown timer', other: 'ΕΛ', ask: 'In how many minutes?', unit: 'minutes',
      less: 'Fewer minutes', more: 'More minutes', start: 'Start', add5: '+5 minutes', cancel: 'Cancel',
      acts: { shutdown: 'Shut down', restart: 'Restart', sleep: 'Sleep' },
      runIn: (a) => a + ' in', at: 'At', atBtn: 'At…', askAt: 'At what time?', hour: 'h', warn: (a, s) => a + ' in ' + s + ' seconds',
      failed: 'Your computer did not accept the command. Close open programs and press Start again; if it keeps happening, use the system menu instead.'
    },
    el: {
      title: 'Κλείσιμο υπολογιστή', other: 'EN', ask: 'Σε πόσα λεπτά;', unit: 'λεπτά',
      less: 'Λιγότερα λεπτά', more: 'Περισσότερα λεπτά', start: 'Έναρξη', add5: '+5 λεπτά', cancel: 'Ακύρωση',
      acts: { shutdown: 'Κλείσιμο', restart: 'Επανεκκίνηση', sleep: 'Ύπνος' },
      runIn: (a) => a + ' σε', at: 'Στις', atBtn: 'Στις…', askAt: 'Τι ώρα;', hour: 'ώρ.', warn: (a, s) => a + ' σε ' + s + ' δευτερόλεπτα',
      failed: 'Ο υπολογιστής δεν δέχτηκε την εντολή. Κλείσε τα ανοιχτά προγράμματα και πάτα ξανά Έναρξη· αν επιμένει, κάν’ το από το μενού του συστήματος.'
    }
  };
  const ARC = 691;
  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__ && window.__TAURI__.core;
  const call = (cmd, args) => (tauri ? tauri.invoke(cmd, args) : Promise.resolve(console.log('[preview]', cmd, args)));

  const st = {
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    act: 'shutdown',
    minutes: 30,
    mode: 'min', at: '23:30', // 'min' = in N minutes, 'at' = at a clock time
    endsAt: 0, total: 1, timer: null, warned: false,
    chain: null, powering: false // chain: the Hub step this window runs, if any
  };
  // Portable: settings are kept in soffitta-shutdown.json next to the app.
  // A read-only folder just means nothing is remembered.
  const save = () => { call('save_settings', { json: JSON.stringify({ lang: st.lang, act: st.act, minutes: st.minutes, mode: st.mode, at: st.at }) }).catch(() => {}); };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (TEXT.en.acts[s.act]) st.act = s.act;
    if (Number.isInteger(s.minutes) && s.minutes >= 1 && s.minutes <= 600) st.minutes = s.minutes;
    if (s.mode === 'min' || s.mode === 'at') st.mode = s.mode;
    if (typeof s.at === 'string' && /^([01]\d|2[0-3]):[0-5]\d$/.test(s.at)) st.at = s.at;
  }).catch(() => {});
  const pad = (n) => String(n).padStart(2, '0');
  const t = () => TEXT[st.lang];

  function paint() {
    const T = t();
    document.documentElement.lang = st.lang;
    document.title = T.title;
    $('title').textContent = T.title;
    $('lang').textContent = T.other;
    const at = st.mode === 'at';
    $('ask').textContent = at ? T.askAt : T.ask;
    $('unit').textContent = T.unit;
    $('stepper').hidden = at;
    $('unit').hidden = at;
    $('atTime').hidden = !at;
    if ($('atTime').value !== st.at) $('atTime').value = st.at;
    $('atBtn').textContent = T.atBtn;
    $('atBtn').setAttribute('aria-pressed', String(at));
    $('minus').setAttribute('aria-label', T.less);
    $('plus').setAttribute('aria-label', T.more);
    $('start').textContent = T.start;
    $('add5').textContent = T.add5;
    $('cancel').textContent = T.cancel;
    $('minutes').textContent = st.minutes;
    for (const b of document.querySelectorAll('[data-act]')) {
      b.textContent = T.acts[b.dataset.act];
      b.setAttribute('aria-checked', String(b.dataset.act === st.act));
    }
    for (const b of document.querySelectorAll('[data-min]')) {
      const m = Number(b.dataset.min);
      b.textContent = m >= 60 ? m / 60 + ' ' + T.hour : m + '′';
    }
    if (st.timer) paintRun();
  }

  function paintRun() {
    const T = t();
    const ms = Math.max(0, st.endsAt - Date.now());
    const s = Math.ceil(ms / 1000);
    $('left').textContent = (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad(Math.floor((s % 3600) / 60)) + ':' + pad(s % 60);
    const end = new Date(st.endsAt);
    $('ends').textContent = T.at + ' ' + pad(end.getHours()) + ':' + pad(end.getMinutes());
    $('runline').textContent = T.runIn(T.acts[st.act]);
    if (st.warned) $('warntext').textContent = T.warn(T.acts[st.act], s);
    $('warncancel').textContent = T.cancel;
    $('arc').style.strokeDashoffset = String(Math.round(ARC * (1 - ms / st.total)));
  }

  function setMinutes(m) { st.minutes = Math.min(600, Math.max(1, m)); st.mode = 'min'; save(); paint(); }

  // The next time the clock shows HH:MM: today, or tomorrow if that is less than a minute away.
  function nextAt(hhmm) {
    const [h, m] = hhmm.split(':').map(Number);
    const d = new Date();
    d.setHours(h, m, 0, 0);
    if (d.getTime() - Date.now() < 60000) d.setDate(d.getDate() + 1);
    return d.getTime();
  }

  function start() {
    $('error').hidden = true;
    st.total = st.mode === 'at' ? nextAt(st.at) - Date.now() : st.minutes * 60000;
    st.endsAt = Date.now() + st.total;
    st.warned = false;
    $('warn').hidden = true;
    $('setup').hidden = true;
    $('run').hidden = false;
    st.timer = setInterval(tick, 500);
    paintRun();
    $('cancel').focus();
  }

  function stop() {
    clearInterval(st.timer);
    call('release_front').catch(() => {});
    st.timer = null;
    if (st.chain && !st.powering) { window.SoffittaChain.fail('cancelled'); return; }
    $('run').hidden = true;
    $('setup').hidden = false;
    $('start').focus();
  }

  function tick() {
    const ms = st.endsAt - Date.now();
    if (ms <= 60000 && !st.warned) {
      st.warned = true;
      $('warn').hidden = false;
      call('bring_to_front').catch(() => {});
      $('warncancel').focus();
    }
    if (ms <= 0) {
      const act = st.act;
      st.powering = true;
      stop();
      call('power', { action: act })
        .then(() => { if (st.chain) window.SoffittaChain.done(TEXT.en.acts[act]); })
        .catch(() => { $('error').textContent = t().failed; $('error').hidden = false; if (st.chain) window.SoffittaChain.fail('power command failed'); })
        .then(() => { st.powering = false; });
      return;
    }
    paintRun();
  }

  for (const b of document.querySelectorAll('[data-act]')) b.addEventListener('click', () => { st.act = b.dataset.act; save(); paint(); });
  for (const b of document.querySelectorAll('[data-min]')) b.addEventListener('click', () => setMinutes(Number(b.dataset.min)));
  $('atBtn').addEventListener('click', () => { st.mode = st.mode === 'at' ? 'min' : 'at'; save(); paint(); if (st.mode === 'at') $('atTime').focus(); });
  $('atTime').addEventListener('input', () => { if (/^\d\d:\d\d$/.test($('atTime').value)) { st.at = $('atTime').value; save(); } });
  $('minus').addEventListener('click', () => setMinutes(st.minutes - 5));
  $('plus').addEventListener('click', () => setMinutes(st.minutes + 5));
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('start').addEventListener('click', start);
  $('cancel').addEventListener('click', stop);
  $('warncancel').addEventListener('click', stop);
  $('add5').addEventListener('click', () => {
    st.endsAt += 300000; st.total += 300000;
    if (st.endsAt - Date.now() > 60000) { st.warned = false; $('warn').hidden = true; call('release_front').catch(() => {}); }
    paintRun();
  });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.timer) stop(); });

  // A step of a Hub chain: {action, minutes}. The countdown starts at once and can be cancelled
  // as always; cancelling stops the whole chain.
  function runChain(step) {
    const p = step.params;
    if (!TEXT.en.acts[p.action] || !Number.isInteger(p.minutes) || p.minutes < 1 || p.minutes > 600) {
      window.SoffittaChain.fail('bad step');
      return;
    }
    st.chain = step;
    st.act = p.action;
    st.minutes = p.minutes;
    st.mode = 'min';
    window.SoffittaChain.bar(step);
    paint();
    start();
  }

  paint();
  load().then(paint).then(() => window.SoffittaChain.get()).then((step) => { if (step) runChain(step); });
}
