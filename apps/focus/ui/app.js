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
      long: (n) => 'Long break after ' + n + ' parts',
      today: (n, m) => 'Today: ' + n + (n === 1 ? ' round' : ' rounds') + ' · ' + m, none: 'Today: no rounds yet',
      tones: { chime: 'Chime', bell: 'Bell', soft: 'Soft' }
    },
    el: {
      title: 'Συγκέντρωση', other: 'EN', phase: { focus: 'Συγκέντρωση', short: 'Διάλειμμα', long: 'Μεγάλο διάλειμμα' },
      start: 'Έναρξη', pause: 'Παύση', resume: 'Συνέχεια', skip: 'Παράλειψη', reset: 'Επαναφορά',
      focus: 'Συγκέντρωση για', brk: 'Διάλειμμα', auto: 'Το επόμενο ξεκινά μόνο του', sound: 'Ήχος στο τέλος', paused: 'Σε παύση',
      hint: { focus: 'Δούλεψε σε ένα πράγμα. Κλείσε το παράθυρο: συνεχίζει να μετρά στο tray.', short: 'Σήκω, κοίτα μακριά από την οθόνη.', long: 'Μπράβο. Κάνε ένα μεγαλύτερο διάλειμμα.' },
      long: (n) => 'Μεγάλο διάλειμμα μετά από ' + n + ' γύρους',
      today: (n, m) => 'Σήμερα: ' + n + (n === 1 ? ' κύκλος' : ' κύκλοι') + ' · ' + m, none: 'Σήμερα: κανένας κύκλος ακόμα',
      tones: { chime: 'Καμπανάκι', bell: 'Καμπάνα', soft: 'Απαλό' }
    }
  };
  const ui = { lang: S.lang, focus: 25, short: 5, long: 15, every: 4, auto: false, sound: true, tone: 'chime' };
  // Finished focus parts today: { day: 'YYYY-MM-DD', n, min }, kept in the settings file.
  let today = { day: '', n: 0, min: 0 };
  const dayKey = () => { const d = new Date(); return d.getFullYear() + '-' + String(d.getMonth() + 1).padStart(2, '0') + '-' + String(d.getDate()).padStart(2, '0'); };
  const todayNow = () => (today.day === dayKey() ? today : { day: dayKey(), n: 0, min: 0 });
  const opts = () => ({ focus: ui.focus, short: ui.short, long: ui.long, every: ui.every, auto: ui.auto });
  let s = F.create(opts());
  const t = () => TEXT[ui.lang];

  const mmss = (ms) => {
    const sec = Math.ceil(ms / 1000);
    return String(Math.floor(sec / 60)).padStart(2, '0') + ':' + String(sec % 60).padStart(2, '0');
  };

  function store() { S.save({ lang: ui.lang, focus: ui.focus, short: ui.short, auto: ui.auto, sound: ui.sound, tone: ui.tone, today }); }

  function sync() {
    const L = t();
    S.call('set_alarm', { at: s.running ? s.endsAt : null, label: s.running ? L.phase[s.phase] : L.paused, lang: ui.lang }).catch(() => {});
  }

  // Three short sounds, made here (no sound files): notes [Hz], their start [s], how long they ring.
  const TONES = {
    chime: { notes: [660, 880, 990], gap: 0.25, ring: 0.6, wave: 'sine', vol: 0.25 },
    bell: { notes: [523.25, 1046.5, 1568], gap: 0, ring: 2.2, wave: 'sine', vol: 0.18 },
    soft: { notes: [392, 523.25], gap: 0.35, ring: 0.9, wave: 'triangle', vol: 0.16 }
  };
  function chime(force) {
    if (!ui.sound && !force) return;
    const k = TONES[ui.tone] || TONES.chime;
    try {
      const ctx = new (window.AudioContext || window.webkitAudioContext)();
      k.notes.forEach((f, i) => {
        const d = i * k.gap, o = ctx.createOscillator(), g = ctx.createGain();
        o.type = k.wave;
        o.frequency.value = f;
        const v = k.gap ? k.vol : k.vol / (i + 1);
        g.gain.setValueAtTime(0.0001, ctx.currentTime + d);
        g.gain.exponentialRampToValueAtTime(v, ctx.currentTime + d + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + d + k.ring);
        o.connect(g).connect(ctx.destination);
        o.start(ctx.currentTime + d); o.stop(ctx.currentTime + d + k.ring + 0.05);
      });
      setTimeout(() => ctx.close(), (k.notes.length * k.gap + k.ring + 0.5) * 1000);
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
    $('tone').querySelectorAll('option').forEach((o) => { o.textContent = L.tones[o.value]; });
    $('tone').value = ui.tone;
    $('tone').disabled = !ui.sound;
    const d = todayNow();
    const mins = d.min >= 60 ? Math.floor(d.min / 60) + (ui.lang === 'el' ? ' ώρ. ' : ' h ') + (d.min % 60) + '′' : d.min + '′';
    $('today').textContent = d.n ? L.today(d.n, mins) : L.none;
    $('focusChips').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.v === ui.focus)));
    $('shortChips').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(+b.dataset.v === ui.short)));
    paintTime();
  }

  function ended(phase) {
    if (phase === 'focus') {
      const d = todayNow();
      today = { day: d.day, n: d.n + 1, min: d.min + ui.focus };
      store();
    }
    chime();
    sync();
    paint();
  }

  function check() {
    const phase = F.tick(s, Date.now(), opts());
    if (phase) ended(phase);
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
  $('sound').addEventListener('change', (e) => { ui.sound = e.target.checked; store(); paint(); });
  $('tone').addEventListener('change', (e) => { if (TONES[e.target.value]) { ui.tone = e.target.value; store(); chime(true); } });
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
    if (TONES[st.tone]) ui.tone = st.tone;
    const d = st.today;
    if (d && typeof d.day === 'string' && Number.isInteger(d.n) && Number.isInteger(d.min) && d.n >= 0 && d.min >= 0) today = { day: d.day, n: d.n, min: d.min };
    s = F.create(opts());
    S.call('set_lang', { lang: ui.lang }).catch(() => {});
    if (!S.T && location.search.includes('demo')) {
      F.start(s, Date.now() - (7 * 60 + 18) * 1000); s.done = 2;
      today = { day: dayKey(), n: 4, min: 100 };
      if (location.search.includes('break')) { s = F.create(opts()); s.done = 3; s.phase = 'short'; s.left = 5 * 60000; }
    }
    sync(); paint();
  });
}
