// Soffitta Clean text. The tidying is text-core.js (vendor/, shared with orOS).
{
  const S = window.Soffitta, C = window.TextCore, $ = S.$;
  const TEXT = {
    en: {
      title: 'Clean text', other: 'ΕΛ', paste: 'Paste', copy: 'Copy', copied: 'Copied as plain text', undo: 'Undo', clear: 'Clear',
      ph: 'Paste or type text here, or drag in a .txt file. It loses its formatting; the buttons below tidy it up.',
      ops: { greeklish: 'Greeklish', noEmoji: 'No emoji', spaces: 'Extra spaces', joinLines: 'Join lines', noEmptyLines: 'Empty lines', noAccents: 'No accents', upper: 'CAPITALS', lower: 'small', title: 'Every Word', sentence: 'Sentence', sortLines: 'Sort A→Z', noRepeats: 'Repeated lines' },
      tips: {
        spaces: 'One space between words, no spaces at line ends, no piles of empty lines',
        joinLines: 'Joins lines broken in the middle of a sentence (text copied from a PDF or an email)',
        noEmoji: 'Removes emoji and other picture characters',
        greeklish: 'Greek letters to Latin ones (Καλημέρα → Kalimera), as in ELOT 743',
        noEmptyLines: 'Removes empty lines', noAccents: 'Removes accents (ά → α, é → e)',
        upper: 'All capitals; Greek capitals without accents', lower: 'All small letters',
        title: 'A capital at the start of every word', sentence: 'A capital at the start of every sentence',
        sortLines: 'Puts the lines in order, A to Z (2 before 10)', noRepeats: 'Keeps each line once, where it first appears'
      },
      find: 'Find', findPh: 'Find…', byPh: 'Replace with…', replace: 'Replace all', found: (n) => (n ? n + ' found' : 'Not found'), replaced: (n) => n + ' replaced',
      counts: (c) => c.chars + ' characters · ' + c.words + ' words · ' + c.lines + ' lines' + (c.words >= 200 ? ' · about ' + readMin(c.words) + ' min to read' : ''), empty: 'Nothing to copy yet', tooBig: 'This text is too long (over 5 MB). Paste a smaller part.', noPaste: 'Nothing could be pasted. Copy the text again in the other program, then press Paste.', notText: 'Only plain-text files open here (.txt, .md, .csv). For Word or PDF, copy the text from there and press Paste.', noCopy: 'It was not copied. Select the text in the box and press Ctrl+C.'
    },
    el: {
      title: 'Καθαρό κείμενο', other: 'EN', paste: 'Επικόλληση', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε ως απλό κείμενο', undo: 'Αναίρεση', clear: 'Καθαρισμός',
      ph: 'Επικόλλησε ή γράψε κείμενο εδώ, ή σύρε μέσα ένα αρχείο .txt. Χάνει τη μορφοποίησή του, και τα κουμπιά από κάτω το συμμαζεύουν.',
      ops: { greeklish: 'Greeklish', noEmoji: 'No emoji', spaces: 'Περιττά κενά', joinLines: 'Ένωση γραμμών', noEmptyLines: 'Κενές γραμμές', noAccents: 'Χωρίς τόνους', upper: 'ΚΕΦΑΛΑΙΑ', lower: 'πεζά', title: 'Κάθε Λέξη', sentence: 'Πρόταση', sortLines: 'Ταξινόμηση Α→Ω', noRepeats: 'Διπλές γραμμές' },
      tips: {
        spaces: 'Ένα κενό ανάμεσα στις λέξεις, χωρίς κενά στο τέλος των γραμμών και χωρίς σωρό από κενές γραμμές',
        joinLines: 'Ενώνει γραμμές που κόπηκαν στη μέση της πρότασης (κείμενο από PDF ή email)',
        noEmoji: 'Σβήνει τα emoji και άλλα σύμβολα-εικόνες',
        greeklish: 'Ελληνικά γράμματα σε λατινικά (Καλημέρα → Kalimera), όπως στο ΕΛΟΤ 743',
        noEmptyLines: 'Σβήνει τις κενές γραμμές', noAccents: 'Βγάζει τους τόνους (ά → α, é → e)',
        upper: 'Όλα κεφαλαία· τα ελληνικά κεφαλαία χωρίς τόνους', lower: 'Όλα πεζά',
        title: 'Κεφαλαίο στην αρχή κάθε λέξης', sentence: 'Κεφαλαίο στην αρχή κάθε πρότασης',
        sortLines: 'Βάζει τις γραμμές σε σειρά, Α ως Ω (το 2 πριν από το 10)', noRepeats: 'Κρατά κάθε γραμμή μία φορά, εκεί που πρωτοεμφανίζεται'
      },
      find: 'Εύρεση', findPh: 'Βρες…', byPh: 'Βάλε στη θέση του…', replace: 'Αλλαγή όλων', found: (n) => (n ? 'βρέθηκαν ' + n : 'δεν βρέθηκε'), replaced: (n) => 'Αντικαταστάθηκαν ' + n,
      counts: (c) => c.chars + ' χαρακτήρες · ' + c.words + ' λέξεις · ' + c.lines + ' γραμμές' + (c.words >= 200 ? ' · ανάγνωση περίπου ' + readMin(c.words) + '′' : ''), empty: 'Δεν υπάρχει ακόμα κείμενο', tooBig: 'Το κείμενο είναι πολύ μεγάλο (πάνω από 5 MB). Επικόλλησε ένα μικρότερο κομμάτι.', noPaste: 'Δεν επικολλήθηκε τίποτα. Αντίγραψε ξανά το κείμενο στο άλλο πρόγραμμα και πάτα Επικόλληση.', notText: 'Εδώ ανοίγουν μόνο αρχεία απλού κειμένου (.txt, .md, .csv). Για Word ή PDF, αντίγραψε το κείμενο από εκεί και πάτα Επικόλληση.', noCopy: 'Δεν αντιγράφηκε. Διάλεξε το κείμενο στο κουτί και πάτα Ctrl+C.'
    }
  };
  const ui = { lang: S.lang };
  // Greek → Latin letters (greeklish), close to ELOT 743: θ th, χ ch, ψ ps, ου ou, αυ av/af, γγ ng…
  function greeklish(s) {
    const ONE = { α: 'a', β: 'v', γ: 'g', δ: 'd', ε: 'e', ζ: 'z', η: 'i', θ: 'th', ι: 'i', κ: 'k', λ: 'l', μ: 'm', ν: 'n', ξ: 'x', ο: 'o', π: 'p', ρ: 'r', σ: 's', ς: 's', τ: 't', υ: 'y', φ: 'f', χ: 'ch', ψ: 'ps', ω: 'o' };
    const VOICELESS = 'θκξπσςτφχψ';
    // Accents go, the diaeresis stays for now (αϋ is "ay", αυ is "av").
    const src = String(s == null ? '' : s).normalize('NFD').replace(/[\u0301\u0342\u0313\u0314]/g, '').normalize('NFC');
    const low = src.toLowerCase();
    let out = '';
    for (let i = 0; i < src.length;) {
      const a = low[i], b = low[i + 1] || '', c = low[i + 2] || '';
      let lat = null, n = 1;
      if (a === 'ο' && b === 'υ') { lat = 'ou'; n = 2; }
      else if ((a === 'α' || a === 'ε' || a === 'η') && b === 'υ') { lat = ONE[a] + (c === '' || VOICELESS.includes(c) || !/\p{L}/u.test(c) ? 'f' : 'v'); n = 2; }
      else if (a === 'γ' && 'γκξχ'.includes(b) && b) { lat = { γ: 'ng', κ: 'gk', ξ: 'nx', χ: 'nch' }[b]; n = 2; }
      else if (a === 'ϊ' || a === 'ΐ') lat = 'i';
      else if (a === 'ϋ' || a === 'ΰ') lat = 'y';
      else if (ONE[a]) lat = ONE[a];
      if (lat === null) { out += src[i]; i += 1; continue; }
      const piece = src.slice(i, i + n);
      const up = piece[0] !== low[i];
      if (up) {
        // ΘΕΜΑ → THEMA, Θέμα → Thema: all capitals when the next letter is a capital too.
        const next = src[i + n] || '';
        const allUp = piece.length > 1 ? piece === piece.toUpperCase() && piece[1] !== low[i + 1] : next !== '' && next !== next.toLowerCase();
        lat = allUp ? lat.toUpperCase() : lat[0].toUpperCase() + lat.slice(1);
      }
      out += lat;
      i += n;
    }
    return out;
  }
  // Emoji and other picture characters go (with their joiners and skin tones; © ® ™ stay); spaces are tidied.
  const noEmoji = (s) => String(s == null ? '' : s).replace(/[\p{Extended_Pictographic}\u{1F3FB}-\u{1F3FF}\u{1F1E6}-\u{1F1FF}\uFE0F\u200D\u20E3]/gu, (m) => ('©®™'.includes(m) ? m : '')).replace(/[ \t]{2,}/g, ' ').replace(/[ \t]+$/gm, '');
  const LC = window.LinesCore;
  const OPS = Object.assign({}, C, { greeklish, noEmoji, sortLines: (v) => LC.sortLines(v, ui.lang === 'el' ? 'el' : 'en'), noRepeats: LC.noRepeats });
  let findOpen = false;
  // About 200 words a minute, for reading time.
  const readMin = (w) => Math.max(1, Math.round(w / 200));
  const history = [];
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];
  const box = $('text');

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('paste').textContent = L.paste;
    $('copy').textContent = L.copy;
    $('undo').textContent = L.undo;
    $('clear').textContent = L.clear;
    box.placeholder = L.ph;
    $('tools').querySelectorAll('button').forEach((b) => {
      b.textContent = L.ops[b.dataset.op];
      b.title = L.tips[b.dataset.op];
      b.disabled = !box.value;
    });
    $('findBtn').textContent = L.find;
    $('findBtn').setAttribute('aria-expanded', String(findOpen));
    $('findBox').hidden = !findOpen;
    $('find').placeholder = L.findPh; $('by').placeholder = L.byPh;
    $('replace').textContent = L.replace;
    const n = LC.count(box.value, $('find').value);
    $('found').textContent = $('find').value ? L.found(n) : '';
    $('replace').disabled = !n;
    $('undo').disabled = !history.length;
    $('clear').disabled = !box.value;
    $('counts').textContent = L.counts(C.counts(box.value));
  }

  function setText(v, remember) {
    if (v === box.value) return;
    if (remember) { history.push(box.value); if (history.length > 50) history.shift(); }
    box.value = v;
    paint();
  }

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2200);
  }

  $('tools').addEventListener('click', (e) => {
    const b = e.target.closest('button[data-op]');
    if (b && box.value && OPS[b.dataset.op]) setText(OPS[b.dataset.op](box.value), true);
  });
  $('paste').addEventListener('click', () => {
    const put = (v) => { $('error').hidden = true; if (typeof v === 'string') setText(v, true); box.focus(); };
    const no = (key) => { $('error').textContent = t()[key]; $('error').toggleAttribute('data-noreport', key !== 'noPaste'); $('error').hidden = false; };
    S.call('paste').then(put, (e) => (String(e) === 'too big' ? no('tooBig') : navigator.clipboard ? navigator.clipboard.readText().then(put, () => no('noPaste')) : no('noPaste')));
  });
  $('copy').addEventListener('click', () => {
    if (!box.value) { toast(t().empty); return; }
    const done = () => { $('error').hidden = true; toast(t().copied); };
    S.call('copy', { text: box.value }).then(done, () => S.copy(box.value).then(done, () => { $('error').textContent = t().noCopy; $('error').removeAttribute('data-noreport'); $('error').hidden = false; }));
  });
  S.T && S.T.event.listen('tauri://drag-drop', (e) => S.call('open_text', { paths: (e.payload && e.payload.paths) || [] }).then((v) => { $('error').hidden = true; setText(v, true); box.focus(); }, (err) => {
    $('error').textContent = String(err) === 'too big' ? t().tooBig : t().notText;
    $('error').setAttribute('data-noreport', ''); $('error').hidden = false;
  }));
  $('undo').addEventListener('click', () => { if (history.length) { box.value = history.pop(); paint(); } });
  $('clear').addEventListener('click', () => setText('', true));
  box.addEventListener('input', paint);
  $('findBtn').addEventListener('click', () => { findOpen = !findOpen; paint(); if (findOpen) $('find').focus(); });
  $('find').addEventListener('input', paint);
  const doReplace = () => {
    const r = LC.replaceAll(box.value, $('find').value, $('by').value);
    if (!r.n) return;
    setText(r.text, true);
    toast(t().replaced(r.n));
  };
  $('replace').addEventListener('click', doReplace);
  ['find', 'by'].forEach((id) => $(id).addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); doReplace(); } else if (e.key === 'Escape') { findOpen = false; paint(); box.focus(); } }));
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; S.save({ lang: ui.lang }); paint(); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (!S.T && location.search.includes('demo')) {
      box.value = 'Καλημέρα   σας,\nσας στέλνω το κείμενο που κόπηκε\nστη μέση από το PDF.   \n\n\n\nΤΟ ΔΕΥΤΕΡΟ  ΜΕΡΟΣ  είναι εδώ.';
    }
    paint();
  });
}
