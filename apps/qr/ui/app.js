// Soffitta QR code.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'QR code', other: 'ΕΛ', text: 'Text or link', wifi: 'Wi‑Fi', textLabel: 'Text or link',
      ph: 'https://… or any text', ssid: 'Network name', wpass: 'Password', sec: 'Security', open: 'None',
      hidden: 'Hidden network', copy: 'Copy', copied: 'Copied as a picture', saved: 'Saved',
      hint: 'Point a phone camera at it.', wifiHint: 'Point a phone camera at it to join the network.',
      empty: 'Type something to make a code.', long: 'Too long for a QR code. Shorten the text.'
    },
    el: {
      title: 'QR', other: 'EN', text: 'Κείμενο ή link', wifi: 'Wi‑Fi', textLabel: 'Κείμενο ή link',
      ph: 'https://… ή οποιοδήποτε κείμενο', ssid: 'Όνομα δικτύου', wpass: 'Κωδικός', sec: 'Ασφάλεια', open: 'Καμία',
      hidden: 'Κρυφό δίκτυο', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε ως εικόνα', saved: 'Αποθηκεύτηκε',
      hint: 'Στόχευσε με την κάμερα του κινητού.', wifiHint: 'Στόχευσε με την κάμερα του κινητού για να συνδεθεί στο δίκτυο.',
      empty: 'Γράψε κάτι για να φτιαχτεί ο κωδικός.', long: 'Πολύ μεγάλο για QR. Κάνε το κείμενο πιο σύντομο.'
    }
  };
  const ui = { lang: S.lang, mode: 'text', sec: 'WPA' };
  let current = null; // { width, modules } or null
  let state = 'empty'; // 'ok' | 'empty' | 'long'
  let toastTimer = 0, seq = 0;
  const t = () => TEXT[ui.lang];

  // Wi‑Fi join text (the format phones read): special characters get a backslash.
  const esc = (s) => s.replace(/([\\;,:"])/g, '\\$1');
  function payload() {
    if (ui.mode === 'text') return $('text').value.trim();
    const ssid = $('ssid').value;
    if (!ssid) return '';
    const pass = ui.sec === 'nopass' ? '' : $('wpass').value;
    return 'WIFI:T:' + ui.sec + ';S:' + esc(ssid) + ';' + (pass ? 'P:' + esc(pass) + ';' : '') + ($('hidden').checked ? 'H:true;' : '') + ';';
  }
  function fileName() {
    if (ui.mode === 'wifi') return 'wifi-' + $('ssid').value;
    const v = $('text').value.trim().replace(/^https?:\/\//, '').replace(/[^\p{L}\p{N}._-]+/gu, '-');
    return 'qr-' + v.slice(0, 40);
  }

  function draw() {
    const cv = $('canvas'), g = cv.getContext('2d');
    g.fillStyle = '#fff'; g.fillRect(0, 0, cv.width, cv.height);
    if (!current) return;
    const n = current.width + 8;
    const k = cv.width / n;
    g.fillStyle = '#000';
    for (let y = 0; y < current.width; y++) {
      for (let x = 0; x < current.width; x++) {
        if (current.modules[y * current.width + x] === '1') g.fillRect(Math.floor((x + 4) * k), Math.floor((y + 4) * k), Math.ceil(k), Math.ceil(k));
      }
    }
  }

  function refresh() {
    const text = payload();
    const my = ++seq;
    if (!text) { current = null; state = 'empty'; paint(); return; }
    S.call('preview', { text }).then((p) => { if (my === seq) { current = p; state = 'ok'; paint(); } },
      (e) => { if (my === seq) { current = null; state = String(e).includes('long') ? 'long' : (S.T ? 'long' : 'empty'); paint(); } });
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('modes').querySelectorAll('button').forEach((b) => {
      b.textContent = L[b.dataset.mode];
      b.setAttribute('aria-checked', String(b.dataset.mode === ui.mode));
    });
    $('textBox').hidden = ui.mode !== 'text';
    $('wifiBox').hidden = ui.mode !== 'wifi';
    $('textLabel').textContent = L.textLabel;
    $('text').placeholder = L.ph;
    $('ssidLabel').textContent = L.ssid;
    $('wpassLabel').textContent = L.wpass;
    $('secLabel').textContent = L.sec;
    $('openBtn').textContent = L.open;
    $('secs').querySelectorAll('button').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.sec === ui.sec)));
    $('wpass').disabled = ui.sec === 'nopass';
    $('hiddenT').textContent = L.hidden;
    $('copy').textContent = L.copy;
    $('hint').textContent = state === 'ok' ? (ui.mode === 'wifi' ? L.wifiHint : L.hint) : (state === 'long' ? L.long : L.empty);
    ['png', 'svg', 'copy'].forEach((id) => { $(id).disabled = state !== 'ok'; });
    draw();
  }

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2200);
  }

  $('modes').addEventListener('click', (e) => {
    const b = e.target.closest('button[data-mode]');
    if (!b) return;
    ui.mode = b.dataset.mode; refresh();
  });
  $('secs').addEventListener('click', (e) => {
    const b = e.target.closest('button[data-sec]');
    if (!b) return;
    ui.sec = b.dataset.sec; refresh();
  });
  ['text', 'ssid', 'wpass'].forEach((id) => $(id).addEventListener('input', refresh));
  $('hidden').addEventListener('change', refresh);
  ['png', 'svg'].forEach((kind) => $(kind).addEventListener('click', () => {
    S.call('save', { text: payload(), kind, name: fileName() }).then((p) => { if (p) toast(t().saved); }).catch(() => {});
  }));
  $('copy').addEventListener('click', () => S.call('copy_image', { text: payload() }).then(() => toast(t().copied)).catch(() => {}));
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; S.save({ lang: ui.lang }); paint(); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (!S.T && location.search.includes('demo')) {
      // A fixed sample code for screenshots without the app.
      const w = 25, m = [];
      for (let y = 0; y < w; y++) for (let x = 0; x < w; x++) {
        const f = (a, b) => x >= a && x < a + 7 && y >= b && y < b + 7 && (x === a || x === a + 6 || y === b || y === b + 6 || (x >= a + 2 && x <= a + 4 && y >= b + 2 && y <= b + 4));
        const inF = (a, b) => x >= a - 1 && x <= a + 7 && y >= b - 1 && y <= b + 7;
        m.push(f(0, 0) || f(18, 0) || f(0, 18) ? '1' : (inF(0, 0) || inF(18, 0) || inF(0, 18) ? '0' : ((x * 7 + y * 13 + x * y) % 3 === 0 ? '1' : '0')));
      }
      current = { width: w, modules: m.join('') }; state = 'ok';
      $('text').value = 'https://soffitta.site/';
      if (location.search.includes('wifi')) { ui.mode = 'wifi'; $('ssid').value = 'Σπίτι 5G'; $('wpass').value = 'kalimera-2026'; }
    }
    paint();
  });
}
