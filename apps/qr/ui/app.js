// Soffitta QR code.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'QR code', other: 'ΕΛ', text: 'Text or link', wifi: 'Wi‑Fi', textLabel: 'Text or link',
      ph: 'https://… or any text', ssid: 'Network name', wpass: 'Password', sec: 'Security', open: 'None',
      hidden: 'Hidden network', copy: 'Copy', copied: 'Copied as a picture', saved: 'Saved', saveFail: 'The picture was not saved. Choose another folder, one that is not read-only, and try again.', copyFail: 'The picture was not copied. Try again, or use PNG to save it instead.',
      hint: 'Point a phone camera at it.', wifiHint: 'Point a phone camera at it to join the network.',
      empty: 'Type something to make a code.', long: 'Too long for a QR code. Shorten the text.',
      card: 'Contact', cname: 'Name', cphone: 'Phone', cmail: 'Email', corg: 'Company (if any)',
      cardHint: 'Point a phone camera at it to save the contact.',
      print: '🖨 Print a Wi‑Fi card (A6)', read: 'Read a QR code from a picture… (or drag it here)', readOk: 'Read from the picture', readNone: 'No QR code found in that picture. Try a sharper one, where the code is larger and straight.',
      pcHint: 'Point your phone camera at the code to join.', pcNoPass: '(no password)'
    },
    el: {
      title: 'QR', other: 'EN', text: 'Κείμενο ή link', wifi: 'Wi‑Fi', textLabel: 'Κείμενο ή link',
      ph: 'https://… ή οποιοδήποτε κείμενο', ssid: 'Όνομα δικτύου', wpass: 'Κωδικός', sec: 'Ασφάλεια', open: 'Καμία',
      hidden: 'Κρυφό δίκτυο', copy: 'Αντιγραφή', copied: 'Αντιγράφηκε ως εικόνα', saved: 'Αποθηκεύτηκε', saveFail: 'Η εικόνα δεν αποθηκεύτηκε. Διάλεξε άλλον φάκελο, που να μην είναι μόνο για ανάγνωση, και ξαναδοκίμασε.', copyFail: 'Η εικόνα δεν αντιγράφηκε. Ξαναδοκίμασε, ή πάτα PNG για να την αποθηκεύσεις.',
      hint: 'Στόχευσε με την κάμερα του κινητού.', wifiHint: 'Στόχευσε με την κάμερα του κινητού για να συνδεθεί στο δίκτυο.',
      empty: 'Γράψε κάτι για να φτιαχτεί ο κωδικός.', long: 'Πολύ μεγάλο για QR. Κάνε το κείμενο πιο σύντομο.',
      card: 'Επαφή', cname: 'Όνομα', cphone: 'Τηλέφωνο', cmail: 'Email', corg: 'Εταιρεία (αν υπάρχει)',
      cardHint: 'Στόχευσε με την κάμερα του κινητού για να αποθηκευτεί η επαφή.',
      print: '🖨 Εκτύπωση καρτέλας Wi‑Fi (A6)', read: 'Διάβασε QR από εικόνα… (ή σύρε την εδώ)', readOk: 'Διαβάστηκε από την εικόνα', readNone: 'Δεν βρέθηκε κωδικός QR σε αυτή την εικόνα. Δοκίμασε μια πιο καθαρή, με τον κωδικό μεγαλύτερο και ίσιο.',
      pcHint: 'Στόχευσε τον κωδικό με την κάμερα του κινητού για να συνδεθείς.', pcNoPass: '(χωρίς κωδικό)'
    }
  };
  const ui = { lang: S.lang, mode: 'text', sec: 'WPA' };
  let current = null; // { width, modules } or null
  let state = 'empty'; // 'ok' | 'empty' | 'long'
  let toastTimer = 0, seq = 0;
  const t = () => TEXT[ui.lang];

  // Wi‑Fi join text (the format phones read): special characters get a backslash.
  const esc = (s) => s.replace(/([\\;,:"])/g, '\\$1');
  // Contact: a vCard 3.0, which phone cameras offer to save as a new contact.
  const vesc = (s) => s.replace(/([\\;,])/g, '\\$1').replace(/\r?\n/g, ' ');
  function vcard() {
    const v = (id) => $(id).value.trim();
    if (!v('cname') && !v('cphone') && !v('cmail')) return '';
    const lines = ['BEGIN:VCARD', 'VERSION:3.0', 'FN:' + vesc(v('cname')), 'N:' + vesc(v('cname')) + ';;;;'];
    if (v('corg')) lines.push('ORG:' + vesc(v('corg')));
    if (v('cphone')) lines.push('TEL;TYPE=CELL:' + v('cphone').replace(/[^0-9+()#* -]/g, ''));
    if (v('cmail')) lines.push('EMAIL:' + vesc(v('cmail')));
    lines.push('END:VCARD');
    return lines.join('\r\n');
  }
  function payload() {
    if (ui.mode === 'text') return $('text').value.trim();
    if (ui.mode === 'card') return vcard();
    const ssid = $('ssid').value;
    if (!ssid) return '';
    const pass = ui.sec === 'nopass' ? '' : $('wpass').value;
    return 'WIFI:T:' + ui.sec + ';S:' + esc(ssid) + ';' + (pass ? 'P:' + esc(pass) + ';' : '') + ($('hidden').checked ? 'H:true;' : '') + ';';
  }
  function fileName() {
    if (ui.mode === 'wifi') return 'wifi-' + $('ssid').value;
    if (ui.mode === 'card') return 'contact-' + ($('cname').value.trim() || 'qr');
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
    $('cardBox').hidden = ui.mode !== 'card';
    ['cname', 'cphone', 'cmail', 'corg'].forEach((id) => { $(id + 'Label').textContent = L[id]; });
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
    $('hint').textContent = state === 'ok' ? (ui.mode === 'wifi' ? L.wifiHint : ui.mode === 'card' ? L.cardHint : L.hint) : (state === 'long' ? L.long : L.empty);
    ['png', 'svg', 'copy'].forEach((id) => { $(id).disabled = state !== 'ok'; });
    $('printBtn').hidden = ui.mode !== 'wifi';
    $('printBtn').disabled = state !== 'ok';
    $('printBtn').textContent = L.print;
    $('readBtn').textContent = L.read;
    draw();
  }

  // A sharp copy of the code for paper.
  function codeImage() {
    if (!current) return '';
    const n = current.width + 8, k = 12, cv = document.createElement('canvas');
    cv.width = cv.height = n * k;
    const g = cv.getContext('2d');
    g.fillStyle = '#fff'; g.fillRect(0, 0, cv.width, cv.height); g.fillStyle = '#000';
    for (let y = 0; y < current.width; y++) for (let x = 0; x < current.width; x++) {
      if (current.modules[y * current.width + x] === '1') g.fillRect((x + 4) * k, (y + 4) * k, k, k);
    }
    return cv.toDataURL('image/png');
  }
  function printCard() {
    const L = t();
    $('pcCode').src = codeImage();
    $('pcNetL').textContent = L.ssid; $('pcNet').textContent = $('ssid').value;
    $('pcPassL').textContent = L.wpass;
    $('pcPass').textContent = ui.sec === 'nopass' || !$('wpass').value ? L.pcNoPass : $('wpass').value;
    $('pcHint').textContent = L.pcHint;
    S.call('print_card').catch(() => window.print());
  }

  // What a code says goes back into the matching form: Wi‑Fi, contact or plain text.
  const unesc = (v) => v.replace(/\\(.)/g, '$1');
  function wifiField(text, key) {
    const m = new RegExp('(?:^WIFI:|;)' + key + ':((?:\\\\.|[^;])*)').exec(text);
    return m ? unesc(m[1]) : '';
  }
  function fill(text) {
    if (/^WIFI:/i.test(text)) {
      ui.mode = 'wifi';
      $('ssid').value = wifiField(text, 'S');
      $('wpass').value = wifiField(text, 'P');
      const sec = wifiField(text, 'T').toUpperCase();
      ui.sec = sec === 'WEP' ? 'WEP' : sec === 'NOPASS' || (!sec && !$('wpass').value) ? 'nopass' : 'WPA';
      $('hidden').checked = /(^WIFI:|;)H:true/i.test(text);
    } else if (/^BEGIN:VCARD/i.test(text)) {
      ui.mode = 'card';
      const get = (k) => { const m = new RegExp('^' + k + '[^:\\r\\n]*:(.*)$', 'im').exec(text); return m ? unesc(m[1].trim()) : ''; };
      $('cname').value = get('FN') || get('N').replace(/;+/g, ' ').trim();
      $('cphone').value = get('TEL'); $('cmail').value = get('EMAIL'); $('corg').value = get('ORG');
    } else {
      ui.mode = 'text';
      $('text').value = text;
    }
    refresh();
  }

  function fail(text) { $('error').textContent = text; $('error').hidden = false; }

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
  ['text', 'ssid', 'wpass', 'cname', 'cphone', 'cmail', 'corg'].forEach((id) => $(id).addEventListener('input', refresh));
  $('hidden').addEventListener('change', refresh);
  ['png', 'svg'].forEach((kind) => $(kind).addEventListener('click', () => {
    $('error').hidden = true;
    S.call('save', { text: payload(), kind, name: fileName() }).then((p) => { if (p) toast(t().saved); }).catch(() => fail(t().saveFail));
  }));
  $('copy').addEventListener('click', () => S.call('copy_image', { text: payload() }).then(() => { $('error').hidden = true; toast(t().copied); }).catch(() => fail(t().copyFail)));
  $('printBtn').addEventListener('click', printCard);
  $('readBtn').addEventListener('click', () => S.call('read_qr').then((text) => {
    if (typeof text !== 'string') return;
    fill(text); toast(t().readOk);
  }).catch(() => toast(t().readNone)));
  S.T && S.T.event.listen('tauri://drag-drop', (e) => S.call('read_dropped', { paths: (e.payload && e.payload.paths) || [] }).then((text) => { fill(text); toast(t().readOk); }).catch(() => toast(t().readNone)));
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
      if (location.search.includes('card')) { ui.mode = 'card'; $('cname').value = 'Μαρία Παπαδοπούλου'; $('cphone').value = '+30 690 000 0000'; $('cmail').value = 'maria@example.com'; }
      if (location.search.includes('wifi')) { ui.mode = 'wifi'; $('ssid').value = 'Σπίτι 5G'; $('wpass').value = 'kalimera-2026'; }
    }
    paint();
  });
}
