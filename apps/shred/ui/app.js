// Soffitta Secure delete. Shows what was chosen first; deletes only the ticked items, after a
// second confirmation.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'Secure delete', other: 'ΕΛ', drop: 'Drop files or folders here', files: 'Choose files', folder: 'Choose a folder',
      trash: '🗑 Empty the Trash for good…', trashEmpty: 'The Trash is empty.',
      trashAccess: 'The system did not let the app look in the Trash. On a Mac, allow Soffitta Shred in System Settings → Privacy & Security → Full Disk Access.',
      trashAdded: (n) => n + (n === 1 ? ' item' : ' items') + ' from the Trash are in the list. Untick what you want to keep.',
      clear: 'Clear list', sum: (n, s) => n + (n === 1 ? ' file' : ' files') + ' · ' + s, filesIn: (n) => n + (n === 1 ? ' file' : ' files'),
      del: (n) => 'Delete forever' + (n ? ' (' + n + ')' : ''), no: 'Cancel', yes: 'Yes, delete forever',
      confirm: (n, s) => n + (n === 1 ? ' file' : ' files') + ' (' + s + ') will be overwritten and deleted. They do not go to the trash and cannot be brought back.',
      run: (n, name) => n + ' deleted · ' + name, stop: 'Stop',
      done: (n) => n + (n === 1 ? ' file was' : ' files were') + ' deleted for good.', stopped: (n) => 'Stopped. ' + n + ' deleted; the rest were not touched.',
      failed: (n) => n + ' could not be deleted (in use or no permission).',
      why: { system: 'System folder: not allowed', home: 'Your home folder: not allowed', big: 'Over 50,000 files: not allowed', missing: 'Not found' },
      disk: {
        flash: 'On an SSD, a USB stick or a memory card: here deleting for good is not 100% certain, because the disk itself may keep old copies of the data. For that, use disk encryption (BitLocker, FileVault).',
        unknown: 'The kind of disk could not be told. If it is an SSD, a USB stick or a memory card, deleting for good is not 100% certain there; disk encryption (BitLocker, FileVault) is the safe way.',
        hdd: 'On a hard disk (with a spinning platter): overwriting works there.'
      },
      note: 'Each file is overwritten with random data and then deleted, so undelete tools cannot bring it back. On SSDs, USB sticks and memory cards an old copy may still survive inside the disk; for those, disk encryption (BitLocker, FileVault) is the safe way.'
    },
    el: {
      title: 'Οριστική διαγραφή', other: 'EN', drop: 'Ρίξε εδώ αρχεία ή φακέλους', files: 'Διάλεξε αρχεία', folder: 'Διάλεξε φάκελο',
      trash: '🗑 Άδειασε τον Κάδο οριστικά…', trashEmpty: 'Ο Κάδος είναι άδειος.',
      trashAccess: 'Το σύστημα δεν άφησε την εφαρμογή να δει μέσα στον Κάδο. Σε Mac, επίτρεψε το Soffitta Shred στις Ρυθμίσεις συστήματος → Απόρρητο και ασφάλεια → Πλήρης πρόσβαση στον δίσκο.',
      trashAdded: (n) => (n === 1 ? '1 στοιχείο' : n + ' στοιχεία') + ' από τον Κάδο είναι στη λίστα. Ξετσέκαρε ό,τι θέλεις να μείνει.',
      clear: 'Άδειασμα λίστας', sum: (n, s) => n + (n === 1 ? ' αρχείο' : ' αρχεία') + ' · ' + s, filesIn: (n) => n + (n === 1 ? ' αρχείο' : ' αρχεία'),
      del: (n) => 'Διαγραφή για πάντα' + (n ? ' (' + n + ')' : ''), no: 'Άκυρο', yes: 'Ναι, διαγραφή για πάντα',
      confirm: (n, s) => (n === 1 ? 'Το αρχείο' : 'Τα ' + n + ' αρχεία') + ' (' + s + ') θα γραφτούν από πάνω και θα σβηστούν. Δεν πάνε στον κάδο και δεν γυρίζουν πίσω.',
      run: (n, name) => n + ' σβήστηκαν · ' + name, stop: 'Διακοπή',
      done: (n) => (n === 1 ? 'Σβήστηκε οριστικά 1 αρχείο.' : 'Σβήστηκαν οριστικά ' + n + ' αρχεία.'), stopped: (n) => 'Σταμάτησε. Σβήστηκαν ' + n + '· τα υπόλοιπα δεν πειράχτηκαν.',
      failed: (n) => n + ' δεν σβήστηκαν (είναι ανοιχτά ή δεν υπάρχει άδεια).',
      why: { system: 'Φάκελος συστήματος: δεν επιτρέπεται', home: 'Ο προσωπικός σου φάκελος: δεν επιτρέπεται', big: 'Πάνω από 50.000 αρχεία: δεν επιτρέπεται', missing: 'Δεν βρέθηκε' },
      disk: {
        flash: 'Είναι σε SSD, USB ή κάρτα μνήμης: εκεί η οριστική διαγραφή δεν είναι 100% εγγυημένη, γιατί ο ίδιος ο δίσκος μπορεί να κρατά παλιά αντίγραφα των δεδομένων. Για αυτό, χρησιμοποίησε κρυπτογράφηση δίσκου (BitLocker, FileVault).',
        unknown: 'Δεν φαίνεται τι δίσκος είναι. Αν είναι SSD, USB ή κάρτα μνήμης, εκεί η οριστική διαγραφή δεν είναι 100% εγγυημένη· ο ασφαλής τρόπος είναι η κρυπτογράφηση δίσκου (BitLocker, FileVault).',
        hdd: 'Είναι σε σκληρό δίσκο (με πλατό που γυρίζει): εκεί η εγγραφή από πάνω δουλεύει.'
      },
      note: 'Κάθε αρχείο γράφεται από πάνω με τυχαία δεδομένα και μετά σβήνεται, ώστε να μη γυρίζει πίσω με προγράμματα ανάκτησης. Σε SSD, USB και κάρτες μνήμης μπορεί να μείνει παλιό αντίγραφο μέσα στον δίσκο· εκεί ο ασφαλής τρόπος είναι η κρυπτογράφηση δίσκου (BitLocker, FileVault).'
    }
  };
  const ui = { lang: S.lang };
  let items = [];           // from Rust, plus .on
  let phase = 'list';       // list | confirm | run | done
  let result = null;
  let disk = '';            // 'flash' | 'unknown' | 'hdd' for the ticked items, '' = none yet
  let diskSeq = 0;
  function checkDisk() {
    const paths = chosen().map((i) => i.path);
    const my = ++diskSeq;
    if (!paths.length) { disk = ''; paint(); return; }
    S.call('disk_kind', { paths }).then((k) => { if (my === diskSeq) { disk = k; paint(); } }, () => { if (my === diskSeq) { disk = 'unknown'; paint(); } });
  }
  const t = () => TEXT[ui.lang];
  const sz = (b) => S.size(b, ui.lang);
  const chosen = () => items.filter((i) => i.on && !i.refused);
  const count = () => chosen().reduce((a, i) => a + i.files, 0);
  const bytes = () => chosen().reduce((a, i) => a + i.size, 0);

  function add(list) {
    const have = new Set(items.map((i) => i.path));
    (list || []).forEach((i) => { if (!have.has(i.path)) { i.on = !i.refused; items.push(i); } });
    phase = 'list'; result = null;
    paint();
    checkDisk();
  }

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('dropText').textContent = L.drop;
    $('pickFiles').textContent = L.files;
    $('pickFolder').textContent = L.folder;
    $('clear').textContent = L.clear;
    $('trash').textContent = L.trash;
    $('trash').disabled = phase === 'run';
    $('note').textContent = L.note;
    $('listBox').hidden = !items.length;
    $('sum').textContent = L.sum(count(), sz(bytes()));
    $('items').replaceChildren(...items.map((it, idx) => {
      const li = document.createElement('li');
      if (!it.on) li.className = 'off';
      const lab = document.createElement('label');
      lab.className = 'check';
      const cb = document.createElement('input'); cb.type = 'checkbox'; cb.checked = it.on; cb.disabled = !!it.refused || phase === 'run';
      cb.addEventListener('change', () => { items[idx].on = cb.checked; if (phase === 'confirm') phase = 'list'; paint(); checkDisk(); });
      const box = document.createElement('span'); box.className = 'box';
      const n = document.createElement('span'); n.className = 'n'; n.textContent = (it.dir ? '📁 ' : '') + it.name;
      const p = document.createElement('small'); p.textContent = it.path; n.append(p);
      const s = document.createElement('span'); s.className = 's';
      if (it.refused) { s.classList.add('no'); s.textContent = L.why[it.refused] || it.refused; } else s.textContent = it.dir ? L.filesIn(it.files) + ' · ' + sz(it.size) : sz(it.size);
      lab.append(cb, box, n, s); li.append(lab);
      return li;
    }));
    $('del').textContent = L.del(count());
    $('del').disabled = !count();
    $('go').hidden = phase !== 'list';
    $('confirm').hidden = phase !== 'confirm';
    $('confirmText').textContent = L.confirm(count(), sz(bytes()));
    const warn = disk && count() && phase !== 'done';
    $('diskWarn').hidden = !warn || phase === 'confirm';
    $('diskWarn').className = 'diskwarn' + (disk === 'hdd' ? ' ok' : '');
    $('diskWarn').textContent = warn ? L.disk[disk] || L.disk.unknown : '';
    $('confirmDisk').hidden = !warn || disk === 'hdd';
    $('confirmDisk').textContent = warn ? L.disk[disk] || L.disk.unknown : '';
    $('no').textContent = L.no;
    $('yes').textContent = L.yes;
    $('run').hidden = phase !== 'run';
    $('stop').textContent = L.stop;
    $('pickFiles').disabled = $('pickFolder').disabled = phase === 'run';
    const d = $('done');
    d.hidden = phase !== 'done' || !result;
    if (result) d.textContent = (result.stopped ? L.stopped(result.files) : L.done(result.files)) + (result.failed.length ? ' ' + L.failed(result.failed.length) : '');
  }

  async function start() {
    const paths = chosen().map((i) => i.path);
    phase = 'run';
    $('barFill').style.width = '0%';
    $('runText').textContent = '';
    paint();
    try {
      result = await S.call('shred', { paths });
    } catch (e) {
      result = { files: 0, failed: paths, stopped: false };
    }
    // What is gone leaves the list; what is left stays, unticked.
    const left = await S.call('describe_paths', { paths: items.map((i) => i.path) }).catch(() => []);
    items = left.filter((i) => i.refused !== 'missing').map((i) => Object.assign(i, { on: false }));
    phase = 'done';
    paint();
  }

  $('pickFiles').addEventListener('click', () => S.call('pick', { folder: false }).then(add).catch(() => {}));
  $('pickFolder').addEventListener('click', () => S.call('pick', { folder: true }).then(add).catch(() => {}));
  // The Trash: listed first like any other choice; nothing goes until it is ticked and confirmed.
  const trashMsg = (text) => { $('trashMsg').textContent = text; $('trashMsg').hidden = !text; };
  $('trash').addEventListener('click', () => S.call('trash_items').then((list) => {
    const usable = (list || []).filter((i) => !i.refused);
    if (!usable.length) { trashMsg(t().trashEmpty); return; }
    add(usable);
    trashMsg(t().trashAdded(usable.length));
  }, (e) => trashMsg(String(e).includes('access') ? t().trashAccess : t().trashEmpty)));
  $('clear').addEventListener('click', () => { items = []; phase = 'list'; result = null; disk = ''; paint(); });
  $('del').addEventListener('click', () => {
    trashMsg(''); if (count()) { phase = 'confirm'; paint(); $('no').focus(); } });
  $('no').addEventListener('click', () => { phase = 'list'; paint(); });
  $('yes').addEventListener('click', start);
  $('stop').addEventListener('click', () => S.call('stop').catch(() => {}));
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; S.save({ lang: ui.lang }); paint(); });

  if (S.T) {
    const drop = $('drop');
    S.T.event.listen('tauri://drag-enter', () => drop.classList.add('over'));
    S.T.event.listen('tauri://drag-leave', () => drop.classList.remove('over'));
    S.T.event.listen('tauri://drag-drop', (e) => {
      drop.classList.remove('over');
      if (phase === 'run') return;
      S.call('describe_paths', { paths: (e.payload && e.payload.paths) || [] }).then(add).catch(() => {});
    });
    S.T.event.listen('progress', (e) => {
      const p = e.payload || {};
      $('barFill').style.width = (p.total ? Math.min(100, Math.floor((p.done / p.total) * 100)) : 100) + '%';
      $('runText').textContent = t().run(p.files, p.name || '');
    });
  }

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (!S.T && location.search.includes('demo')) {
      const M = 1 << 20;
      items = [
        { path: 'C:\\Users\\maria\\Documents\\Φορολογικά 2025.pdf', name: 'Φορολογικά 2025.pdf', dir: false, files: 1, size: 2.4 * M, refused: '', on: true },
        { path: 'C:\\Users\\maria\\Desktop\\Παλιές σαρώσεις', name: 'Παλιές σαρώσεις', dir: true, files: 38, size: 212 * M, refused: '', on: true },
        { path: 'C:\\Users\\maria\\Desktop\\λίστα.txt', name: 'λίστα.txt', dir: false, files: 1, size: 3100, refused: '', on: false },
        { path: 'C:\\Users\\maria', name: 'maria', dir: true, files: 0, size: 0, refused: 'home', on: false }
      ];
      disk = location.search.includes('hdd') ? 'hdd' : 'flash';
      if (location.search.includes('confirm')) phase = 'confirm';
    }
    paint();
  });
}
