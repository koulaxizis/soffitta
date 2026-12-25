// Soffitta Shutdown timer: UI logic. The timer runs here; the power action runs in Rust.
{
  const TEXT = {
    en: {
      title: 'Shutdown timer', other: 'ΕΛ', ask: 'In how many minutes?', unit: 'minutes',
      less: 'Fewer minutes', more: 'More minutes', start: 'Start', add5: '+5 minutes', cancel: 'Cancel',
      acts: { shutdown: 'Shut down', restart: 'Restart', sleep: 'Sleep' },
      runIn: (a) => a + ' in', at: 'At', atBtn: 'At…', askAt: 'At what time?', hour: 'h', warn: (a, s) => a + ' in ' + s + ' seconds',
      failed: 'Your computer did not accept the command. Close open programs and press Start again; if it keeps happening, use the system menu instead.',
      wakeLabel: 'Wake at', wakeChip: (d, h) => 'Wakes ' + d + ' at ' + h, wakePlan: (d, h) => 'It will wake ' + d + ' at ' + h + '.', today: 'today', tomorrow: 'tomorrow',
      wakeYes: 'Leave the app open. Wake timers must be allowed in Power Options.',
      wakeAdmin: 'At Start, the system asks for an admin password in its own window. The app never sees it.',
      wakeNo: 'This computer does not accept a wake time from apps.',
      wakeFailed: 'The wake time was not set. Press Start again, or turn the switch off to sleep without waking.',
      wokeTitle: 'Good morning', woke: (h) => 'Your computer woke at ' + h + '. Whatever was running carries on.', ok: 'OK'
    },
    el: {
      title: 'Κλείσιμο υπολογιστή', other: 'EN', ask: 'Σε πόσα λεπτά;', unit: 'λεπτά',
      less: 'Λιγότερα λεπτά', more: 'Περισσότερα λεπτά', start: 'Έναρξη', add5: '+5 λεπτά', cancel: 'Ακύρωση',
      acts: { shutdown: 'Κλείσιμο', restart: 'Επανεκκίνηση', sleep: 'Ύπνος' },
      runIn: (a) => a + ' σε', at: 'Στις', atBtn: 'Στις…', askAt: 'Τι ώρα;', hour: 'ώρ.', warn: (a, s) => a + ' σε ' + s + ' δευτερόλεπτα',
      failed: 'Ο υπολογιστής δεν δέχτηκε την εντολή. Κλείσε τα ανοιχτά προγράμματα και πάτα ξανά Έναρξη· αν επιμένει, κάν’ το από το μενού του συστήματος.',
      wakeLabel: 'Ξύπνα στις', wakeChip: (d, h) => 'Ξύπνημα ' + d + ' στις ' + h, wakePlan: (d, h) => 'Θα ξυπνήσει ' + d + ' στις ' + h + '.', today: 'σήμερα', tomorrow: 'αύριο',
      wakeYes: 'Άφησε την εφαρμογή ανοιχτή. Θέλει ενεργά τα «χρονόμετρα αφύπνισης» στις Επιλογές ενέργειας.',
      wakeAdmin: 'Στην Έναρξη το σύστημα ζητά κωδικό διαχειριστή, στο δικό του παράθυρο. Η εφαρμογή δεν τον βλέπει.',
      wakeNo: 'Αυτός ο υπολογιστής δεν δέχεται ώρα αφύπνισης από εφαρμογές.',
      wakeFailed: 'Το ξύπνημα δεν ρυθμίστηκε. Πάτα ξανά Έναρξη, ή κλείσε τον διακόπτη για ύπνο χωρίς ξύπνημα.',
      wokeTitle: 'Καλημέρα', woke: (h) => 'Ο υπολογιστής ξύπνησε στις ' + h + '. Ό,τι έτρεχε συνεχίζει κανονικά.', ok: 'Εντάξει'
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
    chain: null, powering: false, // chain: the Hub step this window runs, if any
    wake: false, wakeAt: '07:00', // "Wake at…", only with Sleep
    support: null, // 'yes' | 'admin' | 'no', from the computer
    armed: 0, // the wake time that is set, in ms; 0 = none
    waiting: null, busy: false
  };
  const HHMM = /^([01]\d|2[0-3]):[0-5]\d$/;
  // Portable: settings are kept in soffitta-shutdown.json next to the app.
  // A read-only folder just means nothing is remembered.
  const save = () => { call('save_settings', { json: JSON.stringify({ lang: st.lang, act: st.act, minutes: st.minutes, mode: st.mode, at: st.at, wake: st.wake, wakeAt: st.wakeAt }) }).catch(() => {}); };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
    if (TEXT.en.acts[s.act]) st.act = s.act;
    if (Number.isInteger(s.minutes) && s.minutes >= 1 && s.minutes <= 600) st.minutes = s.minutes;
    if (s.mode === 'min' || s.mode === 'at') st.mode = s.mode;
    if (typeof s.at === 'string' && HHMM.test(s.at)) st.at = s.at;
    if (typeof s.wake === 'boolean') st.wake = s.wake;
    if (typeof s.wakeAt === 'string' && HHMM.test(s.wakeAt)) st.wakeAt = s.wakeAt;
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
    paintWake();
    $('wokeTitle').textContent = T.wokeTitle;
    $('wokeOk').textContent = T.ok;
    if (st.timer) paintRun();
  }

  function paintWake() {
    const T = t();
    const no = st.support === 'no';
    $('wakeRow').hidden = st.act !== 'sleep';
    $('wakeLabel').textContent = T.wakeLabel;
    $('wakeOn').checked = st.wake && !no;
    $('wakeOn').disabled = no;
    $('wakeTime').disabled = no || !st.wake;
    $('wakeRow').classList.toggle('off', no);
    if ($('wakeTime').value !== st.wakeAt) $('wakeTime').value = st.wakeAt;
    const how = st.support === 'yes' ? T.wakeYes : st.support === 'admin' ? T.wakeAdmin : '';
    // Say when it will really wake, so a time too close to the sleep is not a silent "tomorrow".
    const plan = st.wake && !no ? T.wakePlan(dayWord(wakeAfter(Date.now() + sleepIn())), st.wakeAt) + ' ' : '';
    const hint = no ? T.wakeNo : !st.wake ? '' : plan + how;
    $('wakeHint').textContent = hint;
    $('wakeHint').hidden = st.act !== 'sleep' || !hint;
  }

  const sleepIn = () => (st.mode === 'at' ? nextAt(st.at) - Date.now() : st.minutes * 60000);
  function dayWord(ms) {
    const a = new Date(); a.setHours(0, 0, 0, 0);
    const b = new Date(ms); b.setHours(0, 0, 0, 0);
    return Math.round((b - a) / 86400000) === 0 ? t().today : t().tomorrow;
  }
  const clock = (ms) => { const d = new Date(ms); return pad(d.getHours()) + ':' + pad(d.getMinutes()); };

  // The first time the clock shows the wake time, at least one minute after the computer sleeps.
  function wakeAfter(sleepAt) {
    const [h, m] = st.wakeAt.split(':').map(Number);
    const d = new Date(sleepAt);
    d.setHours(h, m, 0, 0);
    while (d.getTime() - sleepAt < 60000) d.setDate(d.getDate() + 1);
    return d.getTime();
  }

  // A Hub chain step runs without a wake: it says nothing about one.
  const wakeWanted = () => !st.chain && st.act === 'sleep' && st.wake && st.support !== 'no';

  function paintRun() {
    const T = t();
    const ms = Math.max(0, st.endsAt - Date.now());
    const s = Math.ceil(ms / 1000);
    $('left').textContent = (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + pad(Math.floor((s % 3600) / 60)) + ':' + pad(s % 60);
    const end = new Date(st.endsAt);
    $('ends').textContent = T.at + ' ' + pad(end.getHours()) + ':' + pad(end.getMinutes());
    $('runline').textContent = T.runIn(T.acts[st.act]);
    $('wakeChip').hidden = !st.armed;
    if (st.armed) $('wakeChip').textContent = T.wakeChip(dayWord(st.armed), clock(st.armed));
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

  function fail(text) { $('error').textContent = text; $('error').hidden = false; }

  async function start() {
    if (st.busy) return;
    $('error').hidden = true;
    const total = sleepIn();
    if (st.armed) { call('wake_disarm').catch(() => {}); } // an earlier wake that is no longer wanted
    clearInterval(st.waiting);
    st.waiting = null;
    st.armed = 0;
    if (wakeWanted()) {
      // Set the wake time now, while the person is here: on macOS and Linux
      // the system asks for a password, which nobody could type at sleep time.
      const at = wakeAfter(Date.now() + total);
      const d = new Date(at);
      st.busy = true;
      $('start').disabled = true;
      try {
        await call('wake_arm', { epoch: Math.floor(at / 1000), year: d.getFullYear(), month: d.getMonth() + 1, day: d.getDate(), hour: d.getHours(), minute: d.getMinutes() });
        st.armed = at;
      } catch (e) {
        fail(t().wakeFailed);
        return;
      } finally {
        st.busy = false;
        $('start').disabled = false;
      }
    }
    st.total = total;
    st.endsAt = Date.now() + st.total;
    st.warned = false;
    $('warn').hidden = true;
    $('setup').hidden = true;
    $('run').hidden = false;
    st.timer = setInterval(tick, 500);
    paintRun();
    $('cancel').focus();
  }

  // Cancel: also take the wake time back.
  function cancel() {
    if (st.armed) { st.armed = 0; call('wake_disarm').catch(() => {}); }
    stop();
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
      const armed = st.armed;
      st.powering = true;
      stop();
      if (armed) waitForWake(armed);
      call('power', { action: act })
        .then(() => { if (st.chain) window.SoffittaChain.done(TEXT.en.acts[act]); })
        .catch(() => {
          fail(t().failed);
          if (armed) { clearInterval(st.waiting); st.waiting = null; st.armed = 0; call('wake_disarm').catch(() => {}); }
          if (st.chain) window.SoffittaChain.fail('power command failed');
        })
        .then(() => { st.powering = false; });
      return;
    }
    paintRun();
  }

  // After the sleep: on Windows the app hears "woke"; elsewhere the clock tells.
  function waitForWake(at) {
    clearInterval(st.waiting);
    st.waiting = setInterval(() => { if (Date.now() >= at - 5000) showWoke(); }, 2000);
  }

  function showWoke() {
    if (!st.armed) return;
    const at = st.armed;
    st.armed = 0;
    clearInterval(st.waiting);
    st.waiting = null;
    call('wake_keep_awake').catch(() => {});
    call('bring_to_front').then(() => call('release_front')).catch(() => {});
    $('wokeText').textContent = t().woke(clock(at));
    $('setup').hidden = true;
    $('run').hidden = true;
    $('woke').hidden = false;
    $('wokeOk').focus();
  }

  $('wokeOk').addEventListener('click', () => { $('woke').hidden = true; $('setup').hidden = false; $('start').focus(); });
  $('wakeOn').addEventListener('change', () => { st.wake = $('wakeOn').checked; save(); paint(); });
  $('wakeTime').addEventListener('input', () => { if (HHMM.test($('wakeTime').value)) { st.wakeAt = $('wakeTime').value; save(); } });
  const ev = window.__TAURI__ && window.__TAURI__.event;
  if (ev) ev.listen('woke', showWoke);

  for (const b of document.querySelectorAll('[data-act]')) b.addEventListener('click', () => { st.act = b.dataset.act; save(); paint(); });
  for (const b of document.querySelectorAll('[data-min]')) b.addEventListener('click', () => setMinutes(Number(b.dataset.min)));
  $('atBtn').addEventListener('click', () => { st.mode = st.mode === 'at' ? 'min' : 'at'; save(); paint(); if (st.mode === 'at') $('atTime').focus(); });
  $('atTime').addEventListener('input', () => { if (/^\d\d:\d\d$/.test($('atTime').value)) { st.at = $('atTime').value; save(); } });
  $('minus').addEventListener('click', () => setMinutes(st.minutes - 5));
  $('plus').addEventListener('click', () => setMinutes(st.minutes + 5));
  $('lang').addEventListener('click', () => { st.lang = st.lang === 'el' ? 'en' : 'el'; save(); paint(); });
  $('start').addEventListener('click', start);
  $('cancel').addEventListener('click', cancel);
  $('warncancel').addEventListener('click', cancel);
  $('add5').addEventListener('click', () => {
    // The sleep cannot move past the wake time.
    if (st.armed && st.endsAt + 300000 > st.armed - 60000) return;
    st.endsAt += 300000; st.total += 300000;
    if (st.endsAt - Date.now() > 60000) { st.warned = false; $('warn').hidden = true; call('release_front').catch(() => {}); }
    paintRun();
  });
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.timer) cancel(); });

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
  setInterval(() => { if (!$('setup').hidden) paintWake(); }, 15000); // keep "today/tomorrow" true
  call('wake_support').then((v) => { if (v === 'yes' || v === 'admin' || v === 'no') { st.support = v; paint(); } }).catch(() => {});
}
