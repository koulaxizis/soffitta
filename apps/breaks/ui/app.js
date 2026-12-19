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
      test: 'Show one now', quit: 'Quit'
    },
    el: {
      title: 'Υπενθύμιση διαλείμματος', other: 'EN',
      eyes: 'Ξεκούρασε τα μάτια (20-20-20)', eyesDesc: 'Κάθε 20 λεπτά: κοίτα κάτι περίπου 6 μέτρα μακριά για 20 δευτερόλεπτα.',
      stand: 'Σηκώσου λίγο', standDesc: 'Κάθε τόσο: σηκώσου, τεντώσου και περπάτα λίγο.',
      off: 'Κλειστό', in: (m) => (m <= 0 ? 'Τώρα' : 'Σε ' + m + ' λεπτά χρήσης'),
      how: 'Μετράει μόνο ο χρόνος που χρησιμοποιείς τον υπολογιστή. Ένα λεπτό μακριά ξεκουράζει τα μάτια· πέντε λεπτά μετράνε για σήκωμα.',
      tray: 'Μένει δίπλα στο ρολόι, στο πλαίσιο συστήματος. Το κλείσιμο του παραθύρου δεν το σταματά.',
      test: 'Δείξε μία τώρα', quit: 'Έξοδος'
    }
  };
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(cmd === 'samples' ? { samples: [], quiet: false } : null));
  const ui = { lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en' };
  let st = B.clean({});
  let shown = '';          // the kind on the card now, '' = none
  let savedAt = 0;
  const t = () => TEXT[ui.lang];

  const save = () => {
    savedAt = Date.now();
    return call('save_settings', { json: JSON.stringify({ lang: ui.lang, breaks: st }) }).catch(() => {});
  };
  const load = () => call('load_settings').then((text) => {
    if (!text) return;
    const s = JSON.parse(text);
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    st = B.clean(s.breaks);
  }).catch(() => {});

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
    $('how').textContent = L.how;
    $('tray').textContent = L.tray;
    $('test').textContent = L.test;
    $('quit').textContent = L.quit;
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
    call('show_card', { kind, lang: ui.lang, every: st.every }).catch(() => { shown = ''; });
  }
  function hide() {
    if (!shown) return;
    shown = '';
    call('hide_card').catch(() => {});
  }

  // Feed every sample to the core, then show, keep or hide the card.
  function tick() {
    return call('samples').then((r) => {
      for (const [now, active] of r.samples) st = B.step(st, now, active);
      const kind = B.due(st);
      if (r.quiet || !kind) hide();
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
  $('test').addEventListener('click', () => show(st.stand && !st.eyes ? 'stand' : 'eyes'));
  $('quit').addEventListener('click', () => save().then(() => call('quit')));

  if (T) {
    T.event.listen('answer', (e) => {
      const { kind, what } = e.payload || {};
      st = B.answer(st, kind, what);
      shown = '';
      save();
      paint();
    });
    T.event.listen('card-closed', () => { shown = ''; });
  }

  load().then(() => {
    call('set_lang', { lang: ui.lang }).catch(() => {});
    paint();
    tick();
    setInterval(tick, 15000);
  });
}
