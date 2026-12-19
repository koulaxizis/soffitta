// Soffitta Focus timer. The timing rules are focus-core.js (vendor/, shared with orOS); the
// alarm itself lives in Rust so it rings on time even with the window hidden.
{
  const S = window.Soffitta, F = window.FocusCore, $ = S.$;
  const TEXT = {
    en: {
      title: 'Focus timer', other: 'ΕΛ', phase: { focus: 'Focus', short: 'Short break', long: 'Long break' },
      start: 'Start', pause: 'Pause', resume: 'Continue', skip: 'Skip', reset: 'Reset',
      focus: 'Focus for', brk: 'Short break', auto: 'Start the next part by itself', sound: 'Sound at the end', paused: 'Paused',
      hint: { focus: 'Work on one thing. Close the window: it keeps counting in the tray.', short: 'Stand up, look away from the screen.', long: 'Well done. Take a longer break.' },
      long: (n) => 'Long break after ' + n + ' parts'
    },
    el: {
      title: 'Συγκέντρωση', other: 'EN', phase: { focus: 'Συγκέντρωση', short: 'Διάλειμμα', long: 'Μεγάλο διάλειμμα' },
      start: 'Έναρξη', pause: 'Παύση', resume: 'Συνέχεια', skip: 'Παράλειψη', reset: 'Επαναφορά',
      focus: 'Συγκέντρωση για', brk: 'Διάλειμμα', auto: 'Το επόμενο ξεκινά μόνο του', sound: 'Ήχος στο τέλος', paused: 'Σε παύση',
      hint: { focus: 'Δούλεψε σε ένα πράγμα. Κλείσε το παράθυρο: συνεχίζει να μετρά στο tray.', short: 'Σήκω, κοίτα μακριά από την οθόνη.', long: 'Μπράβο. Κάνε ένα μεγαλύτερο διάλειμμα.' },
      long: (n) => 'Μεγάλο διάλειμμα μετά από ' + n + ' γύρους'
    }
  };
  const ui = { lang: S.lang, focus: 25, short: 5, long: 15, every: 4, auto: false, sound: true };
  const opts = () => ({ focus: ui.focus, short: ui.short, long: ui.long, every: ui.every, auto: ui.auto });
  let s = F.create(opts());
  const t = () => TEXT[ui.lang];

  const mmss = (ms) => {
    const sec = Math.ceil(ms / 1000);
    return String(Math.floor(sec / 60)).padStart(2, '0') + ':' + String(sec % 60).padStart(2, '0');
  };

  function store() { S.save({ lang: ui.lang, focus: ui.focus, short: ui.short, auto: ui.auto, sound: ui.sound }); }

  function sync() {
    const L = t();
    S.call('set_alarm', { at: s.running ? s.endsAt : null, label: s.running ? L.phase[s.phase] : L.paused, lang: ui.lang }).catch(() => {});
  }

  function chime() {
    if (!ui.sound) return;
    try {
      const ctx = new (window.AudioContext || window.webkitAudioContext)();
      [0, 0.25, 0.5].forEach((d, i) => {
        const o = ctx.createOscillator(), g = ctx.createGain();
        o.frequency.value = [660, 880, 990][i];
        g.gain.setValueAtTime(0.0001, ctx.currentTime + d);
        g.gain.exponentialRampToValueAtTime(0.25, ctx.currentTime + d + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + d + 0.6);
        o.connect(g).connect(ctx.destination);
        o.start(ctx.currentTime + d); o.stop(ctx.currentTime + d + 0.65);
      });
      setTimeout(() => ctx.close(), 1500);
    } catch (e) { /* no sound device */ }
  }

  function paintTime() {
    const left = F.left(s, Date.now());
    $('big').textContent = mmss(left);
    document.title = s.running ? mmss(left) + ' · ' + t().phase[s.phase] : t().title;
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    const ph = $('phase');
    ph.textContent = L.phase[s.phase];
    ph.className = 'phase' + (s.phase === 'focus' ? '' : ' rest');
    const r = F.round(s, opts());
    $('dots').replaceChildren(...Array.from({ length: r.of }, (_, i) => { const d = document.createElement('i'); if (i < r.filled) d.className = 'on'; return d; }));
    $('dots').title = L.long(r.of);
    $('hint').textContent = L.hint[s.phase];
    const fresh = !s.running && s.left === F.length(s.phase, opts());
    $('go').textContent = s.running ? L.pause : (fresh ? L.start : L.resume);
    $('skip').textContent = L.skip;
    $('reset').textContent = L.reset;
    $('focusLabel').textContent = L.focus;
    $('breakLabel').textContent = L.brk;
    $('autoT').textContent = L.auto;
    $('soundT').textContent = L.sound;
    $('auto').checked = ui.auto;
    $('sound').checked = ui.sound;
    $('focusChips').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.v === ui.focus)));
    $('shortChips').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.v === ui.short)));
    paintTime();
  }

  function ended() {
    chime();
    sync();
    paint();
  }

  function check() {
    if (F.tick(s, Date.now(), opts())) ended();
    else paintTime();
  }

  // A new length applies at once to a part that has not started.
  function setLength(key, v) {
    const before = F.length(s.phase, opts());
    ui[key] = v;
    if (!s.running && s.left === before) s.left = F.length(s.phase, opts());
    store(); paint();
  }

  $('go').addEventListener('click', () => {
    if (s.running) F.pause(s, Date.now()); else F.start(s, Date.now());
    sync(); paint();
  });
  $('skip').addEventListener('click', () => { F.skip(s, opts()); sync(); paint(); });
  $('reset').addEventListener('click', () => { s = F.reset(opts()); sync(); paint(); });
  $('focusChips').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) setLength('focus', +b.dataset.v); });
  $('shortChips').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) setLength('short', +b.dataset.v); });
  $('auto').addEventListener('change', (e) => { ui.auto = e.target.checked; store(); });
  $('sound').addEventListener('change', (e) => { ui.sound = e.target.checked; store(); });
  $('lang').addEventListener('click', () => {
    ui.lang = ui.lang === 'el' ? 'en' : 'el';
    S.call('set_lang', { lang: ui.lang }).catch(() => {});
    store(); sync(); paint();
  });

  if (S.T) S.T.event.listen('due', check);
  setInterval(check, 1000);

  S.load().then((st) => {
    if (st.lang === 'el' || st.lang === 'en') ui.lang = st.lang;
    if ([15, 25, 45, 50].includes(st.focus)) ui.focus = st.focus;
    if ([5, 10, 15, 20].includes(st.short)) ui.short = st.short;
    ui.long = Math.max(15, ui.short * 3);
    if (typeof st.auto === 'boolean') ui.auto = st.auto;
    if (typeof st.sound === 'boolean') ui.sound = st.sound;
    s = F.create(opts());
    S.call('set_lang', { lang: ui.lang }).catch(() => {});
    if (!S.T && location.search.includes('demo')) {
      F.start(s, Date.now() - (7 * 60 + 18) * 1000); s.done = 2;
      if (location.search.includes('break')) { s = F.create(opts()); s.done = 3; s.phase = 'short'; s.left = 5 * 60000; }
    }
    sync(); paint();
  });
}
