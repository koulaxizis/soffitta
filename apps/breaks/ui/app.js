// Soffitta Break reminder: settings window and the timer loop. The timing rules are orOS's
// breaks-core.js (vendor/, unchanged); Rust reports every 10 s whether the computer is in use.
{
  const B = window.OrosBreaks;
  const TEXT = {
    en: {
      title: 'Break reminder', other: 'ΕΛ',
      eyes: 'Rest your eyes (20-20-20)', eyesDesc: 'Every 20 minutes: look at something about 6 metres away for 20 seconds.',
      stand: 'Stand up', standDesc: 'Every so often: stand up, stretch and walk a little.',
      off: 'Off', in: (m) => (m <= 0 ? 'Now' : 'In ' + m + ' min of use'),
      how: 'Only the time you use the computer counts. A minute away rests your eyes; five minutes away count as standing up.',
      tray: 'It keeps running next to the clock (in the tray). Closing this window does not stop it.',
      test: 'Show one now', quit: 'Quit',
      pause: 'Pause for 1 hour', resume: 'Resume reminders', pausedTill: (x) => 'Paused until ' + x,
      autoQuiet: 'Also paused by itself while a video, a presentation or a game is full screen.',
      only: 'Only', weekdays: 'Mon–Fri', from: 'from', to: 'to', outside: 'Outside working hours now: no reminders.'
    },
    el: {
      title: 'Υπενθύμιση διαλείμματος', other: 'EN',
      eyes: 'Ξεκούρασε τα μάτια (20-20-20)', eyesDesc: 'Κάθε 20 λεπτά: κοίτα κάτι περίπου 6 μέτρα μακριά για 20 δευτερόλεπτα.',
      stand: 'Σηκώσου λίγο', standDesc: 'Κάθε τόσο: σηκώσου, τεντώσου και περπάτα λίγο.',
      off: 'Κλειστό', in: (m) => (m <= 0 ? 'Τώρα' : 'Σε ' + m + ' λεπτά χρήσης'),
      how: 'Μετράει μόνο ο χρόνος που χρησιμοποιείς τον υπολογιστή. Ένα λεπτό μακριά ξεκουράζει τα μάτια· πέντε λεπτά μετράνε για σήκωμα.',
      tray: 'Μένει δίπλα στο ρολόι, στο πλαίσιο συστήματος. Το κλείσιμο του παραθύρου δεν το σταματά.',
      test: 'Δείξε μία τώρα', quit: 'Έξοδος',
      pause: 'Παύση για 1 ώρα', resume: 'Συνέχεια υπενθυμίσεων', pausedTill: (x) => 'Σε παύση μέχρι τις ' + x,
      autoQuiet: 'Σταματά και μόνο του όσο ένα βίντεο, μια παρουσίαση ή ένα παιχνίδι είναι σε πλήρη οθόνη.',
      only: 'Μόνο', weekdays: 'Δευ–Παρ', from: 'από', to: 'έως', outside: 'Τώρα είναι εκτός ωραρίου: καμία υπενθύμιση.'
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(cmd === 'samples' ? { samples: [], quiet: false } : null));
  const ui = { lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en', pauseUntil: 0,
    hours: { on: false, from: '09:00', to: '18:00', weekdays: true } };
  const HHMM = /^([01]\d|2[0-3]):[0-5]\d$/;
  const mins = (hhmm) => Number(hhmm.slice(0, 2)) * 60 + Number(hhmm.slice(3));
  // Working hours: reminders and the count only inside them (an overnight span such as 22:00–06:00 works too).
  function inHours(ms) {
    const h = ui.hours;
    if (!h.on) return true;
    const d = new Date(ms);
    const day = d.getDay();
    const m = d.getHours() * 60 + d.getMinutes();
    const a = mins(h.from), b = mins(h.to);
    if (a === b) return !h.weekdays || (day >= 1 && day <= 5);
    const inside = a < b ? m >= a && m < b : m >= a || m < b;
    // for an overnight span the weekday is the day it started on
    const startDay = a < b || m >= a ? day : (day + 6) % 7;
    return inside && (!h.weekdays || (startDay >= 1 && startDay <= 5));
  }
  function cleanHours(v) {
    v = v && typeof v === 'object' ? v : {};
    return {
      on: v.on === true,
      from: HHMM.test(v.from) ? v.from : '09:00',
      to: HHMM.test(v.to) ? v.to : '18:00',
      weekdays: v.weekdays !== false
    };
  }
  const PAUSE = 60 * 60000;
  const paused = () => ui.pauseUntil > Date.now();
  const pad = (n) => String(n).padStart(2, '0');
  let st = B.clean({});
  let shown = '';          // the kind on the card now, '' = none
  let trial = false;       // the card came from "Show one now": it stays until answered
  let savedAt = 0;
  const t = () => TEXT[ui.lang];

  const save = () => {
    savedAt = Date.now();
    return call('save_settings', { json: JSON.stringify({ lang: ui.lang, breaks: st, pauseUntil: ui.pauseUntil, hours: ui.hours }) }).catch(() => {});
  };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    st = B.clean(s.breaks);
    ui.hours = cleanHours(s.hours);
    if (Number.isFinite(s.pauseUntil) && s.pauseUntil > Date.now() && s.pauseUntil < Date.now() + PAUSE + 60000) ui.pauseUntil = s.pauseUntil;
  }).catch(() => {});

  let lastPauseLabel = '';
  function paintPause() {
    const L = t();
    const p = paused();
    const label = p ? L.resume : L.pause;
    $('pause').textContent = label;
    $('pauseBox').classList.toggle('on', p);
    const e = new Date(ui.pauseUntil);
    $('pauseText').textContent = p ? L.pausedTill(pad(e.getHours()) + ':' + pad(e.getMinutes())) : '';
    if (label !== lastPauseLabel) { lastPauseLabel = label; call('set_pause_label', { text: label }).catch(() => {}); }
  }
  function togglePause() {
    ui.pauseUntil = paused() ? 0 : Date.now() + PAUSE;
    if (paused()) hide();
    save();
    paint();
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('eyesName').textContent = L.eyes;
    $('eyesDesc').textContent = L.eyesDesc;
    $('standName').textContent = L.stand;
    $('standDesc').textContent = L.standDesc;
    $('how').textContent = L.how + ' ' + L.autoQuiet;
    paintPause();
    $('tray').textContent = L.tray;
    $('test').textContent = L.test;
    $('quit').textContent = L.quit;
    $('hoursOnly').textContent = L.only;
    $('weekdaysText').textContent = L.weekdays;
    $('hFrom').setAttribute('aria-label', L.from);
    $('hTo').setAttribute('aria-label', L.to);
    $('hoursOn').checked = ui.hours.on;
    $('weekdays').checked = ui.hours.weekdays;
    if (document.activeElement !== $('hFrom')) $('hFrom').value = ui.hours.from;
    if (document.activeElement !== $('hTo')) $('hTo').value = ui.hours.to;
    $('hoursBox').classList.toggle('on', ui.hours.on);
    let off = $('hoursOff');
    if (!inHours(Date.now()) && (st.eyes || st.stand)) {
      if (!off) { off = document.createElement('span'); off.id = 'hoursOff'; off.className = 'off'; $('hoursBox').appendChild(off); }
      off.textContent = L.outside;
    } else if (off) off.remove();
    $('eyes').checked = st.eyes;
    $('stand').checked = st.stand;
    $('eyesBox').classList.toggle('on', st.eyes);
    $('standBox').classList.toggle('on', st.stand);
    const left = B.left(st);
    $('eyesWhen').textContent = left.eyes < 0 ? L.off : L.in(left.eyes);
    $('standWhen').textContent = left.stand < 0 ? L.off : L.in(left.stand);
    for (const b of document.querySelectorAll('[data-every]')) {
      b.setAttribute('aria-pressed', String(Number(b.dataset.every) === st.every));
      b.disabled = !st.stand;
    }
  }

  function show(kind) {
    if (shown) return;
    shown = kind;
    call('show_card', { kind, lang: ui.lang, every: st.every }).catch(() => { shown = ''; trial = false; });
  }
  function hide() {
    if (!shown) return;
    shown = ''; trial = false;
    call('hide_card').catch(() => {});
  }

  // Feed every sample to the core, then show, keep or hide the card.
  function tick() {
    return call('samples').then((r) => {
      // outside working hours nothing counts, like time away
      for (const [now, active] of r.samples) st = B.step(st, now, active && inHours(now));
      const kind = B.due(st);
      if (trial) { if (r.quiet) hide(); }
      else if (r.quiet || paused() || !inHours(Date.now()) || !kind) hide();
      else show(kind);
      if (Date.now() - savedAt > 5 * 60000) save();
      paint();
    }).catch(() => {});
  }

  function change(patch) {
    st = B.set(st, patch);
    if (!B.due(st)) hide();
    save();
    paint();
  }

  $('eyes').addEventListener('change', (e) => change({ eyes: e.target.checked }));
  $('stand').addEventListener('change', (e) => change({ stand: e.target.checked }));
  $('every').addEventListener('click', (e) => {
    const b = e.target.closest('[data-every]');
    if (b) change({ every: Number(b.dataset.every) });
  });
  $('lang').addEventListener('click', () => {
    ui.lang = ui.lang === 'el' ? 'en' : 'el';
    call('set_lang', { lang: ui.lang }).catch(() => {});
    save();
    paint();
  });
  $('test').addEventListener('click', () => { if (shown) return; trial = true; show(st.stand && !st.eyes ? 'stand' : 'eyes'); });
  $('pause').addEventListener('click', togglePause);
  const setHours = (patch) => { ui.hours = cleanHours({ ...ui.hours, ...patch }); if (!inHours(Date.now())) hide(); save(); paint(); };
  $('hoursOn').addEventListener('change', (e) => setHours({ on: e.target.checked }));
  $('weekdays').addEventListener('change', (e) => setHours({ weekdays: e.target.checked }));
  $('hFrom').addEventListener('change', (e) => { if (HHMM.test(e.target.value)) setHours({ from: e.target.value }); });
  $('hTo').addEventListener('change', (e) => { if (HHMM.test(e.target.value)) setHours({ to: e.target.value }); });
  $('quit').addEventListener('click', () => save().then(() => call('quit')));

  if (T) {
    T.event.listen('answer', (e) => {
      const { kind, what } = e.payload || {};
      st = B.answer(st, kind, what);
      shown = ''; trial = false;
      save();
      paint();
    });
    T.event.listen('card-closed', () => { shown = ''; trial = false; });
    T.event.listen('tray-pause', togglePause);
  }

  load().then(() => {
    call('set_lang', { lang: ui.lang }).catch(() => {});
    paint();
    tick();
    setInterval(tick, 15000);
  });
}
