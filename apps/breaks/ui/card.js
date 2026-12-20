// Soffitta Break reminder: the small card. It answers through Rust, which tells the main window.
{
  const q = new URLSearchParams(location.search);
  const kind = q.get('k') === 'stand' ? 'stand' : 'eyes';
  const lang = q.get('l') === 'el' ? 'el' : 'en';
  const every = [30, 45, 60].includes(Number(q.get('m'))) ? Number(q.get('m')) : 45;
  const TEXT = {
    en: {
      eyes: 'Rest your eyes', eyesText: 'Look at something about 6 metres away for 20 seconds.',
      stand: 'Time to stand up', standText: (m) => m + ' min at the screen. Stand up, stretch and walk a little.',
      start: 'Start, 20 s', done: 'Done', already: 'Done already', later: 'In 5 min', skip: 'Skip', look: 'Look far away…'
    },
    el: {
      eyes: 'Ξεκούρασε τα μάτια', eyesText: 'Κοίτα κάτι περίπου 6 μέτρα μακριά για 20 δευτερόλεπτα.',
      stand: 'Ώρα να σηκωθείς', standText: (m) => m + ' λεπτά στην οθόνη. Σηκώσου, τεντώσου και περπάτα λίγο.',
      start: 'Ξεκίνα, 20″', done: 'Έγινε', already: 'Έγινε ήδη', later: 'Σε 5′', skip: 'Παράλειψη', look: 'Κοίτα μακριά…'
    }
  };
  const L = TEXT[lang];
  const $ = (id) => document.getElementById(id);
  const T = window.__TAURI__;
  let sent = false;
  const answer = (what) => {
    if (sent) return;
    sent = true;
    if (T) T.core.invoke('answer', { kind, what }).catch(() => { sent = false; });
  };
  const btn = (label, what, cls) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = label;
    if (cls) b.className = cls;
    b.addEventListener('click', typeof what === 'function' ? what : () => answer(what));
    return b;
  };

  document.documentElement.lang = lang;
  document.title = kind === 'eyes' ? L.eyes : L.stand;
  $('h').textContent = kind === 'eyes' ? L.eyes : L.stand;
  $('p').textContent = kind === 'eyes' ? L.eyesText : L.standText(every);
  const row = $('btns');

  function countdown() {
    let s = 20;
    $('p').hidden = true;
    $('count').hidden = false;
    $('look').textContent = L.look;
    $('secs').textContent = String(s);
    row.replaceChildren(btn(L.already, 'done'));
    row.className = 'btns one';
    const timer = setInterval(() => {
      s -= 1;
      $('secs').textContent = String(Math.max(0, s));
      if (s <= 0) { clearInterval(timer); answer('done'); }
    }, 1000);
  }

  if (kind === 'eyes') row.append(btn(L.start, countdown, 'go'), btn(L.later, 'later'), btn(L.skip, 'skip'));
  else row.append(btn(L.done, 'done', 'go'), btn(L.later, 'later'), btn(L.skip, 'skip'));
}
