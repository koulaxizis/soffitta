// Soffitta Shutdown timer: UI logic. The timer runs here; the power action runs in Rust.
{
  const TEXT = {
    en: {
      title: 'Shutdown timer', other: 'ΕΛ', ask: 'In how many minutes?', unit: 'minutes',
      less: 'Fewer minutes', more: 'More minutes', start: 'Start', add5: '+5 minutes', cancel: 'Cancel',
      acts: { shutdown: 'Shut down', restart: 'Restart', sleep: 'Sleep' },
      runIn: (a) => a + ' in', at: 'At', hour: 'h', warn: (a, s) => a + ' in ' + s + ' seconds',
      failed: 'Could not run the action. Your system may need permission.'
    },
    el: {
      title: 'Κλείσιμο υπολογιστή', other: 'EN', ask: 'Σε πόσα λεπτά;', unit: 'λεπτά',
      less: 'Λιγότερα λεπτά', more: 'Περισσότερα λεπτά', start: 'Έναρξη', add5: '+5 λεπτά', cancel: 'Ακύρωση',
      acts: { shutdown: 'Κλείσιμο', restart: 'Επανεκκίνηση', sleep: 'Ύπνος' },
      runIn: (a) => a + ' σε', at: 'Στις', hour: 'ώρ.', warn: (a, s) => a + ' σε ' + s + ' δευτερόλεπτα',
      failed: 'Η ενέργεια δεν έγινε. Ίσως το σύστημα θέλει άδεια.'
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
    endsAt: 0, total: 1, timer: null, warned: false
  };
  // Portable: settings are kept in soffitta-shutdown.json next to the app.
  // A read-only folder just means nothing is remembered.
  const save = () => { call('save_settings', { json: JSON.stringify({ lang: st.lang, act: st.act, minutes: st.minutes }) }).catch(() => {}); };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (TEXT.en.acts[s.act]) st.act = s.act;
    if (Number.isInteger(s.minutes) && s.minutes >= 1 && s.minutes <= 600) st.minutes = s.minutes;
  }).catch(() => {});
  const pad = (n) => String(n).padStart(2, '0');
  const t = () => TEXT[st.lang];

  function paint() {
    const T = t();
    document.documentElement.lang = st.lang;
    document.title = T.title;
    $('title').textContent = T.title;
    $('lang').textContent = T.other;
    $('ask').textContent = T.ask;
    $('unit').textContent = T.unit;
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

  function setMinutes(m) { st.minutes = Math.min(600, Math.max(1, m)); save(); paint(); }

  function start() {
    $('error').hidden = true;
    st.total = st.minutes * 60000;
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
      stop();
      call('power', { action: act }).catch(() => { $('error').textContent = t().failed; $('error').hidden = false; });
      return;
    }
    paintRun();
  }

  for (const b of document.querySelectorAll('[data-act]')) b.addEventListener('click', () => { st.act = b.dataset.act; save(); paint(); });
  for (const b of document.querySelectorAll('[data-min]')) b.addEventListener('click', () => setMinutes(Number(b.dataset.min)));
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

  paint();
  load().then(paint);
}
