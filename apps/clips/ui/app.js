// Soffitta Clipboard history. The list itself lives in Rust (memory only).
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'Clipboard history', other: 'ΕΛ', search: 'Search…', pause: 'Pause', clear: 'Clear all', keep: (n) => 'Keep ' + n,
      empty: 'Copy some text in any app and it appears here.', none: 'Nothing matches.',
      copied: 'Copied. Paste it with Ctrl+V (⌘V on a Mac).',
      note: 'Ctrl+Alt+V opens this window; then 1–9 pick a text straight away (Alt+1–9 while you search). Kept in memory only: nothing is saved, and the list is gone when you quit. Closing the window keeps it in the tray.',
      ago: (m) => m < 1 ? 'just now' : m < 60 ? m + ' min ago' : Math.floor(m / 60) + ' h ago', remove: 'Remove',
      pin: 'Pin to the top (kept next time too)', unpin: 'Unpin', pinned: 'Pinned', pinFull: 'Up to 20 pinned texts, of up to 4000 characters each.',
      pinNote: 'Pinned texts are the only ones saved (in the settings file next to the app).'
    },
    el: {
      title: 'Ιστορικό πρόχειρου', other: 'EN', search: 'Αναζήτηση…', pause: 'Παύση', clear: 'Άδειασμα', keep: (n) => 'Κράτα ' + n,
      empty: 'Αντίγραψε κείμενο σε οποιαδήποτε εφαρμογή και θα εμφανιστεί εδώ.', none: 'Δεν βρέθηκε κάτι.',
      copied: 'Αντιγράφηκε. Κάνε επικόλληση με Ctrl+V (⌘V σε Mac).',
      note: 'Με Ctrl+Alt+V ανοίγει αυτό το παράθυρο· μετά τα πλήκτρα 1–9 διαλέγουν αμέσως ένα κείμενο (Alt+1–9 όσο ψάχνεις). Κρατιέται μόνο στη μνήμη: τίποτα δεν αποθηκεύεται και η λίστα χάνεται όταν κλείσεις την εφαρμογή. Αν κλείσεις το παράθυρο, μένει στο tray.',
      ago: (m) => m < 1 ? 'τώρα' : m < 60 ? 'πριν ' + m + '′' : 'πριν ' + Math.floor(m / 60) + ' ώρ.', remove: 'Αφαίρεση',
      pin: 'Καρφίτσωμα στην κορυφή (μένει και την επόμενη φορά)', unpin: 'Ξεκαρφίτσωμα', pinned: 'Καρφιτσωμένο', pinFull: 'Έως 20 καρφιτσωμένα κείμενα, έως 4000 χαρακτήρες το καθένα.',
      pinNote: 'Μόνο τα καρφιτσωμένα αποθηκεύονται (στο αρχείο ρυθμίσεων δίπλα στην εφαρμογή).'
    }
  };
  const ui = { lang: S.lang, max: 50, pins: [] };
  let pinsReady = false; // true once the saved pins are back in the list
  const store = () => S.save({ lang: ui.lang, max: ui.max, pins: ui.pins });
  let view = { items: [], paused: false, max: 50 };
  let sel = 0;
  let summoned = false;
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];

  const shown = () => {
    const q = $('q').value.trim().toLowerCase();
    return q ? view.items.filter((e) => e.text.toLowerCase().includes(q)) : view.items;
  };

  // The pinned texts are saved, so they come back next time; nothing else is.
  function refresh() {
    return S.call('list').then((v) => {
      view = v;
      const pins = v.items.filter((e) => e.pinned).map((e) => e.text);
      if (pinsReady && JSON.stringify(pins) !== JSON.stringify(ui.pins)) { ui.pins = pins; store(); }
      paint();
    }).catch(() => {});
  }

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2200);
  }

  function use(e) {
    S.call('use_entry', { id: e.id }).then(() => {
      toast(t().copied);
      if (summoned) { summoned = false; setTimeout(() => S.call('hide').catch(() => {}), 500); }
      $('q').value = ''; sel = 0;
      refresh();
    }).catch(() => S.copy(e.text).then(() => toast(t().copied)));
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('q').placeholder = L.search;
    $('pauseT').textContent = L.pause;
    $('pause').checked = view.paused;
    $('clear').textContent = L.clear;
    $('note').textContent = L.note + ' ' + L.pinNote;
    $('max').querySelectorAll('option').forEach((o) => { o.textContent = L.keep(o.value); });
    $('max').value = String(ui.max);
    const list = shown();
    if (sel >= list.length) sel = Math.max(0, list.length - 1);
    const now = Date.now();
    $('list').replaceChildren(...list.map((e, i) => {
      const li = document.createElement('li');
      li.className = (i === sel ? 'sel ' : '') + (e.pinned ? 'pinned' : '');
      const b = document.createElement('button'); b.type = 'button'; b.className = 'use';
      const tx = document.createElement('span'); tx.className = 't'; tx.textContent = e.text.length > 600 ? e.text.slice(0, 600) + '…' : e.text;
      const w = document.createElement('span'); w.className = 'w'; w.textContent = e.pinned ? L.pinned : L.ago(Math.floor((now - e.at) / 60000));
      if (i < 9) { const k = document.createElement('span'); k.className = 'k'; k.textContent = String(i + 1); k.setAttribute('aria-hidden', 'true'); b.append(k); }
      b.append(tx, w);
      b.addEventListener('click', () => use(e));
      const x = document.createElement('button'); x.type = 'button'; x.className = 'x'; x.textContent = '×'; x.title = L.remove; x.setAttribute('aria-label', L.remove);
      x.addEventListener('click', () => S.call('remove', { id: e.id }).then(refresh).catch(() => {}));
      const p = document.createElement('button'); p.type = 'button'; p.className = 'pin';
      p.textContent = e.pinned ? '★' : '☆'; p.title = e.pinned ? L.unpin : L.pin;
      p.setAttribute('aria-label', p.title); p.setAttribute('aria-pressed', String(!!e.pinned));
      p.addEventListener('click', () => S.call('pin', { id: e.id, on: !e.pinned }).then(refresh).catch(() => toast(t().pinFull)));
      li.append(b, p, x);
      return li;
    }));
    $('empty').hidden = list.length > 0;
    $('empty').textContent = view.items.length ? L.none : L.empty;
    $('clear').disabled = !view.items.length;
  }

  $('q').addEventListener('input', () => { sel = 0; paint(); });
  $('q').addEventListener('keydown', (ev) => {
    const list = shown();
    // 1–9 pick straight away while the search is empty; Alt+1–9 always do.
    const digit = /^Digit[1-9]$/.test(ev.code) ? Number(ev.code.slice(5)) : /^[1-9]$/.test(ev.key) ? Number(ev.key) : 0;
    if (digit && !ev.ctrlKey && !ev.metaKey && (ev.altKey || !$('q').value) && list[digit - 1]) {
      ev.preventDefault(); sel = digit - 1; use(list[digit - 1]); return;
    }
    if (ev.key === 'ArrowDown') { sel = Math.min(list.length - 1, sel + 1); paint(); ev.preventDefault(); }
    else if (ev.key === 'ArrowUp') { sel = Math.max(0, sel - 1); paint(); ev.preventDefault(); }
    else if (ev.key === 'Enter' && list[sel]) { use(list[sel]); }
    else if (ev.key === 'Escape') { S.call('hide').catch(() => {}); }
  });
  $('pause').addEventListener('change', (e) => S.call('set_paused', { paused: e.target.checked }).then(refresh).catch(() => {}));
  $('max').addEventListener('change', (e) => {
    ui.max = +e.target.value;
    S.call('set_max', { max: ui.max }).then(refresh).catch(() => {});
    store();
  });
  $('clear').addEventListener('click', () => S.call('clear').then(refresh).catch(() => {}));
  $('lang').addEventListener('click', () => {
    ui.lang = ui.lang === 'el' ? 'en' : 'el';
    S.call('set_lang', { lang: ui.lang }).catch(() => {});
    store(); paint();
  });

  if (S.T) {
    S.T.event.listen('changed', refresh);
    S.T.event.listen('summoned', () => { summoned = true; $('q').value = ''; sel = 0; refresh(); $('q').focus(); });
  }
  window.addEventListener('focus', refresh);
  setInterval(() => { if (document.hasFocus()) paint(); }, 30000);

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if ([25, 50, 100].includes(s.max)) ui.max = s.max;
    if (Array.isArray(s.pins)) ui.pins = s.pins.filter((x) => typeof x === 'string').slice(0, 20);
    const restored = S.call('restore_pins', { texts: ui.pins }).catch(() => {}).then(() => { pinsReady = true; });
    S.call('set_lang', { lang: ui.lang }).catch(() => {});
    S.call('set_max', { max: ui.max }).catch(() => {});
    if (!S.T && location.search.includes('demo')) {
      const n = Date.now();
      view.items = [
        { id: 6, text: 'Με εκτίμηση,\nΜαρία Παπαδοπούλου', at: n - 9e6, pinned: true },
        { id: 5, text: 'Παρακαλώ στείλτε μου το τιμολόγιο έως την Παρασκευή.', at: n - 20000 },
        { id: 4, text: 'https://soffitta.site/', at: n - 4 * 60000 },
        { id: 3, text: 'ΑΦΜ 123456789', at: n - 12 * 60000 },
        { id: 2, text: 'Οδός Ερμού 25, 105 63 Αθήνα\nΤηλ. 210 1234567', at: n - 50 * 60000 },
        { id: 1, text: 'GR16 0110 1250 0000 0001 2300 695', at: n - 130 * 60000 }
      ];
    }
    paint();
    restored.then(refresh);
    $('q').focus();
  });
}
