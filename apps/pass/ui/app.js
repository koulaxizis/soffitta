// Soffitta Password generator. The password comes from pass-core.js (vendor/, shared with orOS).
{
  const S = window.Soffitta, P = window.PassCore, $ = S.$;
  const TEXT = {
    en: {
      title: 'Password generator', other: 'ΕΛ', again: 'New', copy: 'Copy', copied: 'Copied · cleared in 30 s',
      len: 'Length', plain: 'No look-alikes (I l 1 O 0)', symbols: 'Symbols !#$%',
      grade: { weak: 'Weak', fair: 'Fair', good: 'Good', strong: 'Very strong' }, bits: 'bits',
      chars: 'Characters', words: 'Words (easier to remember)', nwords: 'Words', spice: 'With a capital and a number',
      note: 'Made on this computer and never stored. A copied password is cleared from the clipboard after 30 seconds and kept out of clipboard history.'
    },
    el: {
      title: 'Κωδικοί', other: 'EN', again: 'Νέος', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε · σβήνεται σε 30″',
      len: 'Μήκος', plain: 'Χωρίς όμοια (I l 1 O 0)', symbols: 'Σύμβολα !#$%',
      grade: { weak: 'Αδύναμος', fair: 'Μέτριος', good: 'Καλός', strong: 'Πολύ δυνατός' }, bits: 'bits',
      chars: 'Χαρακτήρες', words: 'Λέξεις (θυμάται πιο εύκολα)', nwords: 'Λέξεις', spice: 'Με ένα κεφαλαίο και έναν αριθμό',
      note: 'Φτιάχνεται σε αυτόν τον υπολογιστή και δεν αποθηκεύεται πουθενά. Όταν τον αντιγράψεις, σβήνεται από το πρόχειρο μετά από 30 δευτερόλεπτα και δεν μπαίνει στο ιστορικό του.'
    }
  };
  const ui = { lang: S.lang, mode: 'chars', length: 16, lower: true, upper: true, digits: true, symbols: true, plain: false, words: 6, spice: true };
  const WORDS = window.SoffittaWords || [];

  // Words mode: random words from the EFF list (7776 words, 12.9 bits each), joined with "-".
  // "With a capital and a number": one word starts with a capital and one digit is added after one word.
  function phrase() {
    const w = [];
    for (let i = 0; i < ui.words; i++) w.push(WORDS[P.randInt(WORDS.length)]);
    if (ui.spice) {
      const c = P.randInt(w.length);
      w[c] = w[c][0].toUpperCase() + w[c].slice(1);
      const d = P.randInt(w.length);
      w[d] = w[d] + P.randInt(10);
    }
    return w.join('-');
  }
  function phraseBits() {
    const n = ui.words;
    return Math.floor(n * Math.log2(WORDS.length) + (ui.spice ? 2 * Math.log2(n) + Math.log2(10) : 0));
  }
  const KEYS = ['lower', 'upper', 'digits', 'symbols', 'plain'];
  let pw = '';
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];

  function opts() { return { length: ui.length, lower: ui.lower, upper: ui.upper, digits: ui.digits, symbols: ui.symbols, plain: ui.plain }; }
  function store() { S.save({ lang: ui.lang, mode: ui.mode, words: ui.words, spice: ui.spice, length: ui.length, lower: ui.lower, upper: ui.upper, digits: ui.digits, symbols: ui.symbols, plain: ui.plain }); }

  function fresh() { pw = ui.mode === 'words' && WORDS.length ? phrase() : P.make(opts()); paint(); }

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
    const words = ui.mode === 'words';
    for (const x of document.querySelectorAll('[data-mode]')) { x.textContent = L[x.dataset.mode]; x.setAttribute('aria-checked', String(x.dataset.mode === ui.mode)); }
    $('lenBox').hidden = $('charsOpts').hidden = words;
    $('wordsBox').hidden = !words;
    $('nwordsLabel').textContent = L.nwords;
    $('nwords').value = ui.words; $('nwordsOut').textContent = ui.words;
    $('spiceT').textContent = L.spice; $('spice').checked = ui.spice;
    const b = words ? phraseBits() : P.bits(opts());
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
  for (const x of document.querySelectorAll('[data-mode]')) x.addEventListener('click', () => { ui.mode = x.dataset.mode; store(); fresh(); });
  $('nwords').addEventListener('input', (e) => { ui.words = +e.target.value; fresh(); });
  $('nwords').addEventListener('change', store);
  $('spice').addEventListener('change', (e) => { ui.spice = e.target.checked; store(); fresh(); });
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
    if (s.mode === 'chars' || s.mode === 'words') ui.mode = s.mode;
    if (Number.isFinite(s.words)) ui.words = Math.min(10, Math.max(4, Math.round(s.words)));
    if (typeof s.spice === 'boolean') ui.spice = s.spice;
    if (Number.isFinite(s.length)) ui.length = Math.min(64, Math.max(8, Math.round(s.length)));
    KEYS.forEach((k) => { if (typeof s[k] === 'boolean') ui[k] = s[k]; });
    if (!['lower', 'upper', 'digits', 'symbols'].some((x) => ui[x])) ui.lower = ui.upper = ui.digits = true;
    fresh();
  });
}
