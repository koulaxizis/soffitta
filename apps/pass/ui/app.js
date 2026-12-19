// Soffitta Password generator. The password comes from pass-core.js (vendor/, shared with orOS).
{
  const S = window.Soffitta, P = window.PassCore, $ = S.$;
  const TEXT = {
    en: {
      title: 'Password generator', other: 'ΕΛ', again: 'New', copy: 'Copy', copied: 'Copied · cleared in 30 s',
      len: 'Length', plain: 'No look-alikes (I l 1 O 0)', symbols: 'Symbols !#$%',
      grade: { weak: 'Weak', fair: 'Fair', good: 'Good', strong: 'Very strong' }, bits: 'bits',
      note: 'Made on this computer and never stored. A copied password is cleared from the clipboard after 30 seconds and kept out of clipboard history.'
    },
    el: {
      title: 'Κωδικοί', other: 'EN', again: 'Νέος', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε · σβήνεται σε 30″',
      len: 'Μήκος', plain: 'Χωρίς όμοια (I l 1 O 0)', symbols: 'Σύμβολα !#$%',
      grade: { weak: 'Αδύναμος', fair: 'Μέτριος', good: 'Καλός', strong: 'Πολύ δυνατός' }, bits: 'bits',
      note: 'Φτιάχνεται σε αυτόν τον υπολογιστή και δεν αποθηκεύεται πουθενά. Όταν τον αντιγράψεις, σβήνεται από το πρόχειρο μετά από 30 δευτερόλεπτα και δεν μπαίνει στο ιστορικό του.'
    }
  };
  const ui = { lang: S.lang, length: 16, lower: true, upper: true, digits: true, symbols: true, plain: false };
  const KEYS = ['lower', 'upper', 'digits', 'symbols', 'plain'];
  let pw = '';
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];

  function opts() { return { length: ui.length, lower: ui.lower, upper: ui.upper, digits: ui.digits, symbols: ui.symbols, plain: ui.plain }; }
  function store() { S.save({ lang: ui.lang, length: ui.length, lower: ui.lower, upper: ui.upper, digits: ui.digits, symbols: ui.symbols, plain: ui.plain }); }

  function fresh() { pw = P.make(opts()); paint(); }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('again').textContent = '↻ ' + L.again;
    $('copy').textContent = L.copy;
    $('lenLabel').textContent = L.len;
    $('len').value = ui.length;
    $('lenOut').textContent = ui.length;
    $('symbolsT').textContent = L.symbols;
    $('plainT').textContent = L.plain;
    KEYS.forEach((k) => { $(k).checked = ui[k]; });
    $('note').textContent = L.note;
    $('pw').textContent = pw;
    const b = P.bits(opts());
    const g = P.grade(b);
    const m = $('meter');
    m.className = g;
    m.style.width = Math.min(100, Math.round((b / 128) * 100)) + '%';
    $('grade').textContent = L.grade[g] + ' · ' + b + ' ' + L.bits;
  }

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2500);
  }

  $('again').addEventListener('click', fresh);
  $('copy').addEventListener('click', () => {
    const done = () => toast(t().copied);
    S.call('copy_secret', { text: pw }).then(done, () => S.copy(pw).then(done));
  });
  $('len').addEventListener('input', (e) => { ui.length = +e.target.value; fresh(); });
  $('len').addEventListener('change', store);
  KEYS.forEach((k) => $(k).addEventListener('change', (e) => {
    ui[k] = e.target.checked;
    if (!['lower', 'upper', 'digits', 'symbols'].some((x) => ui[x])) { ui[k] = true; }
    store(); fresh();
  }));
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; store(); paint(); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (Number.isFinite(s.length)) ui.length = Math.min(64, Math.max(8, Math.round(s.length)));
    KEYS.forEach((k) => { if (typeof s[k] === 'boolean') ui[k] = s[k]; });
    if (!['lower', 'upper', 'digits', 'symbols'].some((x) => ui[x])) ui.lower = ui.upper = ui.digits = true;
    fresh();
  });
}
