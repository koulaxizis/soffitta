// Soffitta System info.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'System info', other: 'ΕΛ', copy: 'Copy for tech support', hide: 'Hide personal details (computer name, user name, addresses)', hidden: 'hidden', save: 'Save .txt', copied: 'Copied. Paste it in your message to tech support.', saved: 'Saved', saveFail: 'The file was not saved. Choose another folder, one that is not read-only, and try again.',
      note: 'Read from this computer only. Nothing is sent anywhere.',
      g: { pc: 'Computer', os: 'System', hw: 'Processor and memory', disks: 'Disks', net: 'Network (this computer’s addresses)', screens: 'Screens', bat: 'Battery' },
      charge: 'Charge now', charging: 'charging', onBattery: 'on battery', health: 'Health', healthV: (p) => p + '% of what it held new',
      cycles: 'Charge cycles', worn: 'worn: a new battery would last longer',
      name: 'Name', user: 'User', maker: 'Maker', model: 'Model', os: 'Operating system', version: 'Version', kernel: 'Kernel', arch: 'Type',
      uptime: 'On for', cpu: 'Processor', cores: (c, t) => c + ' cores · ' + t + ' threads', ram: 'Memory (RAM)', ramv: (f, t) => f + ' free of ' + t,
      free: (f, t) => f + ' free of ' + t, removable: 'removable', none: 'Not connected', main: 'main', at: 'Made on',
      up: (d, h, m) => (d ? d + ' d ' : '') + h + ' h ' + m + ' min'
    },
    el: {
      title: 'Πληροφορίες συστήματος', other: 'EN', copy: 'Αντιγραφή για τεχνικό', hide: 'Απόκρυψη προσωπικών (όνομα υπολογιστή, χρήστη, διευθύνσεις)', hidden: 'κρυμμένο', save: 'Αποθήκευση .txt', copied: 'Αντιγράφηκε. Επικόλλησέ το στο μήνυμα για την τεχνική υποστήριξη.', saved: 'Αποθηκεύτηκε', saveFail: 'Το αρχείο δεν αποθηκεύτηκε. Διάλεξε άλλον φάκελο, που να μην είναι μόνο για ανάγνωση, και ξαναδοκίμασε.',
      note: 'Διαβάζονται μόνο από αυτόν τον υπολογιστή. Τίποτα δεν στέλνεται πουθενά.',
      g: { pc: 'Υπολογιστής', os: 'Σύστημα', hw: 'Επεξεργαστής και μνήμη', disks: 'Δίσκοι', net: 'Δίκτυο (διευθύνσεις του υπολογιστή)', screens: 'Οθόνες', bat: 'Μπαταρία' },
      charge: 'Φόρτιση τώρα', charging: 'φορτίζει', onBattery: 'από μπαταρία', health: 'Υγεία', healthV: (p) => p + '% από όσο κρατούσε καινούργια',
      cycles: 'Κύκλοι φόρτισης', worn: 'φθαρμένη: μια καινούργια θα κρατούσε περισσότερο',
      name: 'Όνομα', user: 'Χρήστης', maker: 'Κατασκευαστής', model: 'Μοντέλο', os: 'Λειτουργικό', version: 'Έκδοση', kernel: 'Πυρήνας', arch: 'Τύπος',
      uptime: 'Ανοιχτός εδώ και', cpu: 'Επεξεργαστής', cores: (c, t) => c + ' πυρήνες · ' + t + ' νήματα', ram: 'Μνήμη (RAM)', ramv: (f, t) => f + ' ελεύθερα από ' + t,
      free: (f, t) => f + ' ελεύθερα από ' + t, removable: 'αφαιρούμενος', none: 'Χωρίς σύνδεση', main: 'κύρια', at: 'Στις',
      up: (d, h, m) => (d ? d + ' ημ. ' : '') + h + ' ώρ. ' + m + ' λεπ.'
    }
  };
  const ui = { lang: S.lang, hide: false };
  const store = () => S.save({ lang: ui.lang, hide: ui.hide });
  // With "Hide personal details", the computer name, the user name (also inside paths) and the
  // addresses are left out of the window, the copy and the saved file.
  function masked(d) {
    if (!ui.hide || !d) return d;
    const H = '[' + t().hidden + ']';
    const user = d.user || '';
    const scrub = (s) => (user && user.length > 1 ? String(s).split(user).join(H) : String(s));
    return Object.assign({}, d, {
      computer: H, user: H,
      disks: d.disks.map((k) => Object.assign({}, k, { mount: scrub(k.mount), name: scrub(k.name || '') })),
      addresses: d.addresses.map((a) => ({ adapter: a.adapter, ip: H, v6: a.v6 }))
    });
  }
  let data = null;
  let bat = null;   // the laptop battery, or null
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];
  const sz = (b) => S.size(b, ui.lang);

  // [{ title, rows: [[label, value, small?]] }]
  function groups() {
    const L = t(), d = masked(data);
    if (!d) return [];
    const up = Math.floor(d.uptime / 60);
    const out = [
      { title: L.g.pc, rows: [[L.name, d.computer], [L.user, d.user], [L.maker, d.maker], [L.model, d.model]] },
      { title: L.g.os, rows: [[L.os, d.os], [L.version, d.os_version], [L.kernel, d.kernel], [L.arch, d.arch], [L.uptime, L.up(Math.floor(up / 1440), Math.floor((up % 1440) / 60), up % 60)]] },
      { title: L.g.hw, rows: [[L.cpu, d.cpu, d.threads ? L.cores(d.cores || '?', d.threads) : ''], [L.ram, sz(d.ram_total), L.ramv(sz(d.ram_free), sz(d.ram_total))]] },
      { title: L.g.disks, rows: d.disks.map((k) => [k.mount, L.free(sz(k.free), sz(k.total)), [k.fs, k.removable ? L.removable : ''].filter(Boolean).join(' · ')]) },
      { title: L.g.net, rows: d.addresses.length ? d.addresses.map((a) => [a.adapter, a.ip]) : [['', L.none]] },
      { title: L.g.bat, rows: bat ? [
        [L.charge, bat.charge != null ? bat.charge + '%' : '', bat.charging == null ? '' : bat.charging ? L.charging : L.onBattery],
        [L.health, bat.health != null ? L.healthV(bat.health) : '', bat.health != null && bat.health < 80 ? L.worn : ''],
        [L.cycles, bat.cycles != null ? String(bat.cycles) : '']
      ] : [] },
      { title: L.g.screens, rows: d.screens.map((s, i) => [String(i + 1), s.width + ' × ' + s.height, ['×' + S.num(s.scale, ui.lang, s.scale % 1 ? 2 : 0), s.primary ? L.main : ''].filter(Boolean).join(' · ')]) }
    ];
    out.forEach((g) => { g.rows = g.rows.filter((r) => r[1]); });
    return out.filter((g) => g.rows.length);
  }

  function asText() {
    const L = t();
    const now = new Date();
    const pad = (n) => String(n).padStart(2, '0');
    const when = now.getFullYear() + '-' + pad(now.getMonth() + 1) + '-' + pad(now.getDate()) + ' ' + pad(now.getHours()) + ':' + pad(now.getMinutes());
    const lines = [L.title + ' · ' + L.at + ' ' + when];
    groups().forEach((g) => {
      lines.push('', g.title);
      g.rows.forEach((r) => lines.push('  ' + (r[0] ? r[0] + ': ' : '') + r[1] + (r[2] ? ' (' + r[2] + ')' : '')));
    });
    return lines.join('\n') + '\n';
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('copy').textContent = L.copy;
    $('save').textContent = L.save;
    $('note').textContent = L.note;
    $('hideT').textContent = L.hide;
    $('hide').checked = ui.hide;
    $('info').replaceChildren(...groups().map((g) => {
      const box = document.createElement('div');
      const h = document.createElement('h2'); h.textContent = g.title;
      const dl = document.createElement('dl');
      g.rows.forEach((r) => {
        const dt = document.createElement('dt'); dt.textContent = r[0];
        const dd = document.createElement('dd'); dd.textContent = r[1];
        if (r[2]) { const s = document.createElement('small'); s.textContent = r[2]; dd.append(s); }
        dl.append(dt, dd);
      });
      box.append(h, dl);
      return box;
    }));
  }

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 3000);
  }

  $('copy').addEventListener('click', () => S.copy(asText()).then(() => toast(t().copied)));
  $('save').addEventListener('click', () => {
    S.call('save_text', { text: asText(), name: 'system-info-' + ((!ui.hide && data && data.computer) || '') }).then((ok) => { $('error').hidden = true; if (ok) toast(t().saved); }).catch(() => { $('error').textContent = t().saveFail; $('error').hidden = false; });
  });
  $('hide').addEventListener('change', (e) => { ui.hide = e.target.checked; store(); paint(); });
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; store(); paint(); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    ui.hide = s.hide === true;
    paint();
    if (!S.T && location.search.includes('demo')) {
      const G = 1 << 30;
      data = {
        computer: 'GRAFEIO-PC', user: 'maria', os: 'Windows 11 Pro', os_version: '11 (26100)', kernel: '26100', arch: 'x86_64',
        maker: 'LENOVO', model: 'ThinkPad T14 Gen 3', cpu: 'Intel(R) Core(TM) i5-1245U', cores: 10, threads: 12,
        ram_total: 16 * G, ram_free: 7.4 * G, uptime: 3 * 86400 + 4 * 3600 + 12 * 60,
        disks: [{ mount: 'C:\\', name: '', fs: 'NTFS', total: 476 * G, free: 128 * G, removable: false }, { mount: 'D:\\', name: '', fs: 'exFAT', total: 58 * G, free: 41 * G, removable: true }],
        addresses: [{ adapter: 'Wi-Fi', ip: '192.168.1.34', v6: false }],
        screens: [{ width: 1920, height: 1200, scale: 1.25, primary: true }, { width: 2560, height: 1440, scale: 1, primary: false }]
      };
      bat = { charge: 83, charging: false, health: 91, cycles: 214 };
      paint();
      return;
    }
    S.call('info').then((d) => { data = d; paint(); }).catch(() => {});
    S.call('battery').then((b) => { bat = b || null; paint(); }).catch(() => {});
  });
  window.addEventListener('focus', () => {
    if (!S.T) return;
    S.call('info').then((d) => { data = d; paint(); }).catch(() => {});
    S.call('battery').then((b) => { bat = b || null; paint(); }).catch(() => {});
  });
}
