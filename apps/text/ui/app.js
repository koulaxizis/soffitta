// Soffitta Clean text. The tidying is text-core.js (vendor/, shared with orOS).
{
  const S = window.Soffitta, C = window.TextCore, $ = S.$;
  const TEXT = {
    en: {
      title: 'Clean text', other: 'ΕΛ', paste: 'Paste', copy: 'Copy', copied: 'Copied as plain text', undo: 'Undo', clear: 'Clear',
      ph: 'Paste or type text here. It loses its formatting; the buttons below tidy it up.',
      ops: { spaces: 'Extra spaces', joinLines: 'Join lines', noEmptyLines: 'Empty lines', noAccents: 'No accents', upper: 'CAPITALS', lower: 'small', title: 'Every Word', sentence: 'Sentence' },
      tips: {
        spaces: 'One space between words, no spaces at line ends, no piles of empty lines',
        joinLines: 'Joins lines broken in the middle of a sentence (text copied from a PDF or an email)',
        noEmptyLines: 'Removes empty lines', noAccents: 'Removes accents (ά → α, é → e)',
        upper: 'All capitals; Greek capitals without accents', lower: 'All small letters',
        title: 'A capital at the start of every word', sentence: 'A capital at the start of every sentence'
      },
      counts: (c) => c.chars + ' characters · ' + c.words + ' words · ' + c.lines + ' lines', empty: 'Nothing to copy yet'
    },
    el: {
      title: 'Καθαρό κείμενο', other: 'EN', paste: 'Επικόλληση', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε ως απλό κείμενο', undo: 'Αναίρεση', clear: 'Καθαρισμός',
      ph: 'Επικόλλησε ή γράψε κείμενο εδώ. Χάνει τη μορφοποίησή του, και τα κουμπιά από κάτω το συμμαζεύουν.',
      ops: { spaces: 'Περιττά κενά', joinLines: 'Ένωση γραμμών', noEmptyLines: 'Κενές γραμμές', noAccents: 'Χωρίς τόνους', upper: 'ΚΕΦΑΛΑΙΑ', lower: 'πεζά', title: 'Κάθε Λέξη', sentence: 'Πρόταση' },
      tips: {
        spaces: 'Ένα κενό ανάμεσα στις λέξεις, χωρίς κενά στο τέλος των γραμμών και χωρίς σωρό από κενές γραμμές',
        joinLines: 'Ενώνει γραμμές που κόπηκαν στη μέση της πρότασης (κείμενο από PDF ή email)',
        noEmptyLines: 'Σβήνει τις κενές γραμμές', noAccents: 'Βγάζει τους τόνους (ά → α, é → e)',
        upper: 'Όλα κεφαλαία· τα ελληνικά κεφαλαία χωρίς τόνους', lower: 'Όλα πεζά',
        title: 'Κεφαλαίο στην αρχή κάθε λέξης', sentence: 'Κεφαλαίο στην αρχή κάθε πρότασης'
      },
      counts: (c) => c.chars + ' χαρακτήρες · ' + c.words + ' λέξεις · ' + c.lines + ' γραμμές', empty: 'Δεν υπάρχει ακόμα κείμενο'
    }
  };
  const ui = { lang: S.lang };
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
    if (b && box.value) setText(C[b.dataset.op](box.value), true);
  });
  $('paste').addEventListener('click', () => {
    const put = (v) => { if (typeof v === 'string') setText(v, true); box.focus(); };
    S.call('paste').then(put, () => (navigator.clipboard ? navigator.clipboard.readText().then(put, () => {}) : null));
  });
  $('copy').addEventListener('click', () => {
    if (!box.value) { toast(t().empty); return; }
    const done = () => toast(t().copied);
    S.call('copy', { text: box.value }).then(done, () => S.copy(box.value).then(done));
  });
  $('undo').addEventListener('click', () => { if (history.length) { box.value = history.pop(); paint(); } });
  $('clear').addEventListener('click', () => setText('', true));
  box.addEventListener('input', paint);
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; S.save({ lang: ui.lang }); paint(); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (!S.T && location.search.includes('demo')) {
      box.value = 'Καλημέρα   σας,\nσας στέλνω το κείμενο που κόπηκε\nστη μέση από το PDF.   \n\n\n\nΤΟ ΔΕΥΤΕΡΟ  ΜΕΡΟΣ  είναι εδώ.';
    }
    paint();
  });
}
