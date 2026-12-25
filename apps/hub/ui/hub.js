// Soffitta Hub: the page. It shows the catalog, and asks Rust (src-tauri) to download, check,
// open and remove. Everything from the catalog is put on the page as text, never as HTML.
{
  const TEXT = {
    en: {
      other: 'ΕΛ', settings: 'Settings', back: '← Back',
      sub: (n) => n + ' small tools · free · nothing to install',
      all: 'All', mine: 'Mine', updates: 'Updates', search: 'Search…',
      get: 'Download', update: 'Update', open: 'Open', remove: 'Remove', folder: 'Folder',
      waiting: 'Waiting…', checking: 'Checking…',
      nUpdates: (n) => n === 1 ? '1 update is ready.' : n + ' updates are ready.',
      updateAll: 'Update all',
      unknown: 'installed', notYet: '—',
      none: 'Nothing here.',
      noNet: 'No connection to soffitta.site. Showing the last list.',
      noNetEmpty: 'Could not load the list of tools. Check the internet connection.',
      retry: 'Try again', checkNow: 'Check now',
      checked: (t) => 'Checked ' + t, never: 'Not checked yet',
      folderLine: (p) => 'Folder: ' + p,
      sha: 'Each file is checked with SHA-256 before it is kept.',
      installed: (v) => 'Installed ' + v, latest: (v, d) => 'Latest ' + v + (d ? ' (' + d + ')' : ''),
      whatsNew: 'What changed', isNew: 'new',
      size: 'Size', ownSettings: 'Its settings', stay: 'stay as they are',
      verify: 'Check', verified: '✓ SHA-256 matches', notChecked: 'checked on download',
      downloading: 'Downloading', of: 'of', thenCheck: 'then the SHA-256 check',
      updateTo: (v) => 'Update to ' + v, getV: (v) => 'Download ' + v,
      reopen: (n) => n + ' is updated. If it was open, close it and open it again.',
      got: (n) => n + ' is ready.',
      failSha: 'The SHA-256 check failed, so the file was deleted. Please try again.',
      fail: 'The download did not finish. Check the connection and try again.',
      askRemove: (n) => 'Remove ' + n + '? Its settings file stays.',
      cancel: 'Cancel', removed: (n) => n + ' was removed.',
      source: 'Source code',
      sFolder: 'Tools folder', sFolderNote: 'Tools already downloaded stay where they are.',
      change: 'Change', openFolder: 'Open',
      sCheck: 'Look for updates when the Hub opens',
      sCheckNote: 'Reads only the tool list from soffitta.site. Sends nothing about you.',
      sShortcut: 'Desktop shortcut', sShortcutNote: 'For every tool you download',
      sLang: 'Language', langName: 'English',
      theme: 'Theme', themes: { auto: 'Automatic (like the system)', light: 'Light', dark: 'Dark' },
      sHub: (v) => 'Soffitta Hub ' + v,
      hubLatest: 'This is the latest version.',
      hubNew: (v) => 'Soffitta Hub ' + v + ' is out.',
      hubUpdate: 'Update the Hub', hubManual: 'Download it from soffitta.site.',
      hubReady: 'The new Hub is in place.', restart: 'Restart',
      privacy: 'No account, no tracking. Files come only from github.com/koulaxizis/soffitta.',
      chains: 'Chains', newChain: '+ New chain', editChain: 'Edit', startChain: '▶ Start', saveChain: 'Save',
      chainsNote: 'A chain runs its steps one after the other while the Hub stays open. Anything that deletes files always asks first.',
      noChains: 'No chains yet. A chain runs tools one after the other, for example: clean up, then sleep.',
      chainName: 'Name', defName: 'New chain', delChain: 'Delete chain', askDelChain: (n) => 'Delete the chain “' + n + '”? The tools stay as they are.',
      addStep: '+ Add a step', pickStep: 'Pick a step', wait: 'Wait', forMin: 'For', minutes: 'minutes', inMin: 'in',
      upStep: 'Move up', downStep: 'Move down', delStep: 'Remove step',
      cleanerBefore: 'Before deleting: shows the list and waits for your OK.',
      backupNote: 'Runs the backup set up in Simple backup.',
      clickerNote: 'With the settings chosen in the tool. Esc or F6 stops the whole chain.',
      awakeNote: 'With what is chosen in the tool (screen, or computer only).',
      lastOnly: 'Shutting down, restarting or sleep ends the chain, so it is always the last step.',
      cats: { temp: 'Temporary files', thumbs: 'Thumbnails', trash: 'Trash', crash: 'Crash reports', logs: 'Old logs', shader: 'Graphics caches', browser: 'Browser cache' },
      acts: { shutdown: 'Shut down', restart: 'Restart', sleep: 'Sleep' },
      notInstalled: 'Not downloaded yet', needsVer: (v) => 'Needs version ' + v + ' or newer',
      cantStart: 'First download or update the tools marked in the chain.', saveErr: 'The chain could not be saved. Check its name and steps.',
      needName: 'Give the chain a name.', needSteps: 'Add at least one step.',
      stopChain: '■ Stop', pending: 'Waiting', nowCleaner: 'Waiting for your OK in the Junk cleaner window', nowWork: 'Running…',
      stepDone: 'Done', freed: (s) => 'Freed ' + s, copiedN: (n) => n + ' files copied', problems: ' · with problems', clicksN: (n) => n + ' clicks',
      skippedStep: 'Skipped', stoppedStep: 'Stopped', failedStep: 'Failed', notRun: 'Did not run', of2: 'of',
      whyNotSetUp: 'Set up the backup in Simple backup first.', whyNoPoint: 'Pick a point in Auto-clicker first.',
      whyOpen: 'The tool could not be opened.', whyBad: 'The tool did not accept this step. Update it from the Hub.',
      runNote: 'If a step fails, the chain stops there and says why. It does not go on to the next steps.',
      chainDone: 'The chain is finished.', chainStopped: 'The chain stopped.', closeRun: 'Close',
      runningNote: (n) => 'The chain “' + n + '” is running.', showRun: 'Show'
    },
    el: {
      other: 'EN', settings: 'Ρυθμίσεις', back: '← Πίσω',
      sub: (n) => n + ' μικρά εργαλεία · δωρεάν · χωρίς εγκατάσταση',
      all: 'Όλα', mine: 'Τα δικά μου', updates: 'Ενημερώσεις', search: 'Αναζήτηση…',
      get: 'Λήψη', update: 'Ενημέρωση', open: 'Άνοιγμα', remove: 'Αφαίρεση', folder: 'Φάκελος',
      waiting: 'Σε αναμονή…', checking: 'Έλεγχος…',
      nUpdates: (n) => n === 1 ? 'Υπάρχει 1 ενημέρωση.' : 'Υπάρχουν ' + n + ' ενημερώσεις.',
      updateAll: 'Ενημέρωση όλων',
      unknown: 'εγκατεστημένο', notYet: '—',
      none: 'Τίποτα εδώ.',
      noNet: 'Δεν υπάρχει σύνδεση με το soffitta.site. Δείχνω την τελευταία λίστα.',
      noNetEmpty: 'Η λίστα των εργαλείων δεν φόρτωσε. Έλεγξε τη σύνδεση στο ίντερνετ.',
      retry: 'Ξανά', checkNow: 'Έλεγχος τώρα',
      checked: (t) => 'Έλεγχος: ' + t, never: 'Δεν έγινε έλεγχος ακόμα',
      folderLine: (p) => 'Φάκελος: ' + p,
      sha: 'Κάθε αρχείο ελέγχεται με SHA-256 πριν μπει.',
      installed: (v) => 'Εγκατεστημένη ' + v, latest: (v, d) => 'Νέα ' + v + (d ? ' (' + d + ')' : ''),
      whatsNew: 'Τι άλλαξε', isNew: 'νέο',
      size: 'Μέγεθος', ownSettings: 'Οι ρυθμίσεις του', stay: 'μένουν ως έχουν',
      verify: 'Επαλήθευση', verified: '✓ Το SHA-256 ταιριάζει', notChecked: 'γίνεται στη λήψη',
      downloading: 'Λήψη', of: 'από', thenCheck: 'μετά ο έλεγχος SHA-256',
      updateTo: (v) => 'Ενημέρωση σε ' + v, getV: (v) => 'Λήψη ' + v,
      reopen: (n) => 'Το «' + n + '» ενημερώθηκε. Αν ήταν ανοιχτό, κλείσ’ το και άνοιξέ το ξανά.',
      got: (n) => 'Το «' + n + '» είναι έτοιμο.',
      failSha: 'Ο έλεγχος SHA-256 απέτυχε και το αρχείο σβήστηκε. Δοκίμασε ξανά.',
      fail: 'Η λήψη δεν ολοκληρώθηκε. Έλεγξε τη σύνδεση και δοκίμασε ξανά.',
      askRemove: (n) => 'Να αφαιρεθεί το «' + n + '»; Το αρχείο ρυθμίσεών του μένει.',
      cancel: 'Άκυρο', removed: (n) => 'Το «' + n + '» αφαιρέθηκε.',
      source: 'Κώδικας',
      sFolder: 'Φάκελος εργαλείων', sFolderNote: 'Όσα έχεις ήδη κατεβάσει μένουν εκεί που είναι.',
      change: 'Αλλαγή', openFolder: 'Άνοιγμα',
      sCheck: 'Έλεγχος για ενημερώσεις όταν ανοίγει το Hub',
      sCheckNote: 'Διαβάζει μόνο τη λίστα του soffitta.site. Δεν στέλνει τίποτα για σένα.',
      sShortcut: 'Συντόμευση στην επιφάνεια εργασίας', sShortcutNote: 'Για κάθε εργαλείο που κατεβάζεις',
      sLang: 'Γλώσσα', langName: 'Ελληνικά',
      theme: 'Θέμα', themes: { auto: 'Αυτόματο (όπως το σύστημα)', light: 'Φωτεινό', dark: 'Σκούρο' },
      sHub: (v) => 'Soffitta Hub ' + v,
      hubLatest: 'Είναι η τελευταία έκδοση.',
      hubNew: (v) => 'Βγήκε το Soffitta Hub ' + v + '.',
      hubUpdate: 'Ενημέρωση του Hub', hubManual: 'Κατέβασέ το από το soffitta.site.',
      hubReady: 'Το νέο Hub μπήκε στη θέση του.', restart: 'Επανεκκίνηση',
      privacy: 'Χωρίς λογαριασμό, χωρίς παρακολούθηση. Τα αρχεία έρχονται μόνο από το github.com/koulaxizis/soffitta.',
      chains: 'Αλυσίδες', newChain: '+ Νέα αλυσίδα', editChain: 'Επεξεργασία', startChain: '▶ Έναρξη', saveChain: 'Αποθήκευση',
      chainsNote: 'Μια αλυσίδα τρέχει τα βήματά της με τη σειρά, όσο το Hub μένει ανοιχτό. Ό,τι σβήνει αρχεία ρωτά πάντα πρώτα.',
      noChains: 'Δεν έχεις αλυσίδες ακόμα. Μια αλυσίδα τρέχει εργαλεία το ένα μετά το άλλο, π.χ. καθαρισμός και μετά ύπνος.',
      chainName: 'Όνομα', defName: 'Νέα αλυσίδα', delChain: 'Διαγραφή αλυσίδας', askDelChain: (n) => 'Να διαγραφεί η αλυσίδα «' + n + '»; Τα εργαλεία μένουν ως έχουν.',
      addStep: '+ Προσθήκη βήματος', pickStep: 'Διάλεξε βήμα', wait: 'Αναμονή', forMin: 'Για', minutes: 'λεπτά', inMin: 'σε',
      upStep: 'Πάνω', downStep: 'Κάτω', delStep: 'Αφαίρεση βήματος',
      cleanerBefore: 'Πριν σβήσει: δείχνει τη λίστα και περιμένει το OK σου.',
      backupNote: 'Τρέχει το backup που έχεις ρυθμίσει στο Απλό backup.',
      clickerNote: 'Με τις ρυθμίσεις που έχει ήδη το εργαλείο. Το Esc ή το F6 σταματά όλη την αλυσίδα.',
      awakeNote: 'Με ό,τι έχεις διαλέξει στο εργαλείο (οθόνη ή μόνο ο υπολογιστής).',
      lastOnly: 'Το κλείσιμο, η επανεκκίνηση και ο ύπνος τελειώνουν την αλυσίδα, γι’ αυτό μπαίνουν πάντα τελευταία.',
      cats: { temp: 'Προσωρινά', thumbs: 'Μικρογραφίες', trash: 'Κάδος', crash: 'Αναφορές σφαλμάτων', logs: 'Παλιά logs', shader: 'Cache γραφικών', browser: 'Cache περιηγητή' },
      acts: { shutdown: 'Κλείσιμο', restart: 'Επανεκκίνηση', sleep: 'Ύπνος' },
      notInstalled: 'Δεν έχει κατέβει ακόμα', needsVer: (v) => 'Θέλει έκδοση ' + v + ' ή νεότερη',
      cantStart: 'Κατέβασε ή ενημέρωσε πρώτα τα εργαλεία που σημειώνονται στην αλυσίδα.', saveErr: 'Η αλυσίδα δεν αποθηκεύτηκε. Έλεγξε το όνομα και τα βήματα.',
      needName: 'Δώσε ένα όνομα στην αλυσίδα.', needSteps: 'Πρόσθεσε τουλάχιστον ένα βήμα.',
      stopChain: '■ Διακοπή', pending: 'Περιμένει', nowCleaner: 'Περιμένει το OK σου στο παράθυρο του Καθαρισμού', nowWork: 'Σε εξέλιξη…',
      stepDone: 'Έγινε', freed: (s) => 'Ελευθερώθηκαν ' + s, copiedN: (n) => n + ' αρχεία αντιγράφηκαν', problems: ' · με προβλήματα', clicksN: (n) => n + ' κλικ',
      skippedStep: 'Παραλείφθηκε', stoppedStep: 'Σταμάτησε', failedStep: 'Απέτυχε', notRun: 'Δεν έτρεξε', of2: 'από',
      whyNotSetUp: 'Ρύθμισε πρώτα το backup στο Απλό backup.', whyNoPoint: 'Διάλεξε πρώτα σημείο στο Αυτόματο κλικ.',
      whyOpen: 'Το εργαλείο δεν άνοιξε.', whyBad: 'Το εργαλείο δεν δέχτηκε το βήμα. Ενημέρωσέ το από το Hub.',
      runNote: 'Αν ένα βήμα αποτύχει, η αλυσίδα σταματά εκεί και δείχνει το γιατί. Δεν συνεχίζει στα επόμενα.',
      chainDone: 'Η αλυσίδα ολοκληρώθηκε.', chainStopped: 'Η αλυσίδα σταμάτησε.', closeRun: 'Κλείσιμο',
      runningNote: (n) => 'Τρέχει η αλυσίδα «' + n + '».', showRun: 'Προβολή'
    }
  };

  const $ = (id) => document.getElementById(id);
  const tauri = window.__TAURI__ && window.__TAURI__.core;
  const call = (cmd, args) => (tauri ? tauri.invoke(cmd, args) : (window.HUB_PREVIEW ? window.HUB_PREVIEW(cmd, args) : Promise.reject(new Error('no backend'))));
  const listen = (ev, fn) => (window.__TAURI__ && window.__TAURI__.event ? window.__TAURI__.event.listen(ev, fn) : (window.HUB_LISTEN ? window.HUB_LISTEN(ev, fn) : null));

  const st = {
    theme: 'auto',
    lang: (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en',
    settings: { checkOnStart: true, shortcuts: false },
    catalog: null, state: null, offline: false, checkedAt: 0, loading: true,
    view: 'list', filter: 'all', query: '',
    queue: [], busy: null, progress: {}, errors: {}, notice: null, askRemove: null, verified: {},
    hub: { busy: false, ready: false, error: '' },
    chains: [], edit: null, run: null, chainErr: '', askDelChain: false, picking: false
  };
  const t = () => TEXT[st.lang];

  // ------------------------------------------------------------ helpers

  const el = (tag, props, ...kids) => {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v == null || v === false) continue;
      if (k === 'class') n.className = v;
      else if (k === 'text') n.textContent = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else n.setAttribute(k, v === true ? '' : v);
    }
    for (const c of kids.flat()) if (c != null && c !== false) n.append(c);
    return n;
  };
  const btn = (label, cls, fn, extra) => el('button', Object.assign({ type: 'button', class: 'btn ' + (cls || ''), text: label, onclick: (e) => { e.stopPropagation(); fn(); } }, extra || {}));
  const vkey = (v) => String(v || '0.0.0').split('.').map((x) => parseInt(x, 10) || 0);
  const newer = (a, b) => { const x = vkey(a), y = vkey(b); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i]; return false; };
  const mb = (n) => (n / 1048576).toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB', { maximumFractionDigits: 1 }) + ' MB';
  const date = (d) => { if (!d) return ''; const [y, m, dd] = d.split('-'); return st.lang === 'el' ? `${+dd}/${+m}/${y}` : d; };
  const name = (tool) => (tool.name && (tool.name[st.lang] || tool.name.en)) || tool.id;
  const desc = (tool) => (tool.desc && (tool.desc[st.lang] || tool.desc.en)) || '';
  const icon = (tool, big) => el('img', { class: 'ic' + (big ? ' big' : ''), alt: '', src: 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(tool.icon || '') });
  const os = () => (st.state && st.state.os) || 'windows';
  const fileOf = (tool) => tool.files && tool.files[os()];
  const labelOf = (tool) => { const f = fileOf(tool); const m = f && /^Soffitta-([A-Za-z0-9]+)-\d+\.\d+\.\d+-/.exec(f.name); return m ? m[1] : ''; };
  const tools = () => ((st.catalog && st.catalog.tools) || []).filter((x) => fileOf(x));
  const inst = (tool) => st.state && st.state.installed[tool.id];
  const needsUpdate = (tool) => { const i = inst(tool); return !!i && (i.version == null || newer(tool.version, i.version)); };

  // Inline **bold**, *italic* and `code` from the changelog, after escaping everything.
  const md = (s) => {
    const frag = document.createDocumentFragment();
    const re = /(\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`)/g;
    let last = 0, m;
    while ((m = re.exec(s))) {
      if (m.index > last) frag.append(s.slice(last, m.index));
      const tok = m[0];
      if (tok.startsWith('**')) frag.append(el('b', { text: tok.slice(2, -2) }));
      else if (tok.startsWith('`')) frag.append(el('code', { text: tok.slice(1, -1) }));
      else frag.append(el('i', { text: tok.slice(1, -1) }));
      last = m.index + tok.length;
    }
    if (last < s.length) frag.append(s.slice(last));
    return frag;
  };

  // Errors and notices are kept as keys, so they follow a language change.
  const errKey = (e) => (String(e).includes('sha256') ? 'failSha' : 'fail');
  const errText = (k) => (k === 'failSha' || k === 'fail' ? t()[k] : String(k));
  const noticeText = () => (st.notice ? t()[st.notice.key](st.notice.name) : '');

  // ------------------------------------------------------------ data

  const saveSettings = () => call('save_settings', { lang: st.lang, checkOnStart: st.settings.checkOnStart, shortcuts: st.settings.shortcuts }).catch(() => {});

  async function refreshState() {
    const pairs = ((st.catalog && st.catalog.tools) || []).map((x) => [x.id, labelOf(x)]);
    try { st.state = await call('state', { tools: pairs }); } catch (e) { /* keep the old one */ }
  }

  function useCatalog(text) {
    try { const c = JSON.parse(text); if (c && Array.isArray(c.tools)) { st.catalog = c; return true; } } catch (e) { /* ignore */ }
    return false;
  }

  async function check() {
    st.loading = true; render();
    try {
      useCatalog(await call('fetch_catalog'));
      st.offline = false; st.checkedAt = Date.now();
    } catch (e) {
      st.offline = true;
    }
    st.loading = false;
    await refreshState();
    render();
  }

  // ------------------------------------------------------------ actions

  function enqueue(tool) {
    if (st.busy === tool.id || st.queue.includes(tool.id)) return;
    delete st.errors[tool.id];
    st.queue.push(tool.id);
    st.notice = null;
    pump();
    render();
  }

  async function pump() {
    if (st.busy || !st.queue.length) return;
    const id = st.queue.shift();
    const tool = tools().find((x) => x.id === id);
    if (!tool) return pump();
    const wasInstalled = !!inst(tool);
    st.busy = id; st.progress[id] = { done: 0, total: fileOf(tool).size };
    render();
    try {
      const f = fileOf(tool);
      await call('install', { id, version: tool.version, file: { name: f.name, size: f.size, sha256: f.sha256 }, title: name(tool) });
      st.verified[id] = true;
      st.notice = { key: wasInstalled ? 'reopen' : 'got', name: name(tool) };
    } catch (e) {
      st.errors[id] = errKey(e);
    }
    st.busy = null; delete st.progress[id];
    await refreshState();
    render();
    pump();
  }

  async function launch(tool) {
    try { await call('launch', { id: tool.id, label: labelOf(tool) }); } catch (e) { st.errors[tool.id] = String(e); render(); }
  }

  async function remove(tool) {
    st.askRemove = null;
    try {
      await call('remove', { id: tool.id, label: labelOf(tool) });
      st.notice = { key: 'removed', name: name(tool) };
      delete st.verified[tool.id];
    } catch (e) { st.errors[tool.id] = String(e); }
    await refreshState();
    render();
  }

  async function hubUpdate() {
    const h = st.catalog.hub, f = h.files[os()];
    st.hub = { busy: true, ready: false, error: '' }; render();
    try {
      await call('self_update', { version: h.version, file: { name: f.name, size: f.size, sha256: f.sha256 } });
      st.hub = { busy: false, ready: true, error: '' };
    } catch (e) { st.hub = { busy: false, ready: false, error: errKey(e) }; }
    render();
  }

  listen('hub-progress', (ev) => {
    const p = ev.payload || {};
    if (p.id === 'hub') { st.hub.done = p.done; st.hub.total = p.total; }
    else st.progress[p.id] = { done: p.done, total: p.total };
    paintProgress();
  });

  // ------------------------------------------------------------ views

  function actionButtons(tool, wide) {
    const i = inst(tool), T = t();
    const out = [];
    if (st.busy === tool.id) {
      const p = st.progress[tool.id] || { done: 0, total: 1 };
      out.push(btn(Math.floor((100 * p.done) / Math.max(1, p.total)) + '%', 'pri', () => {}, { disabled: true, 'data-pct': tool.id }));
    } else if (st.queue.includes(tool.id)) {
      out.push(btn(T.waiting, '', () => {}, { disabled: true }));
    } else if (!i) {
      out.push(btn(wide ? T.getV(tool.version) : T.get, 'pri', () => enqueue(tool)));
    } else if (needsUpdate(tool)) {
      out.push(btn(wide ? T.updateTo(tool.version) : T.update, 'pri', () => enqueue(tool)));
    } else if (!wide) {
      out.push(el('span', { class: 'slot' }));
    }
    if (!wide) out.push(i ? btn(T.open, '', () => launch(tool)) : el('span', { class: 'slot' }));
    return out;
  }

  function versionCell(tool) {
    const i = inst(tool);
    if (!i) return el('div', { class: 'ver', text: t().notYet });
    if (needsUpdate(tool)) return el('div', { class: 'ver' }, el('span', { class: 'up', text: (i.version || '?') + ' → ' + tool.version }));
    return el('div', { class: 'ver', text: i.version + ' ✓' });
  }

  function listView() {
    const T = t(), all = tools();
    const mine = all.filter(inst), ups = all.filter(needsUpdate);
    const q = st.query.trim().toLowerCase();
    let shown = st.filter === 'mine' ? mine : st.filter === 'updates' ? ups : all;
    if (q) shown = shown.filter((x) => (name(x) + ' ' + desc(x) + ' ' + (x.name && x.name.en)).toLowerCase().includes(q));
    const parts = [];

    const h = st.catalog && st.catalog.hub;
    if (h && st.state && h.files && h.files[os()] && newer(h.version, st.state.hubVersion)) {
      parts.push(hubNote(h));
    }
    if (st.offline) parts.push(el('div', { class: 'note' }, el('p', { text: all.length ? T.noNet : T.noNetEmpty }), btn(T.retry, '', check)));
    if (ups.length) {
      const pending = ups.filter((x) => st.busy !== x.id && !st.queue.includes(x.id));
      parts.push(el('div', { class: 'note' }, el('p', {}, el('b', { text: T.nUpdates(ups.length) })),
        pending.length ? btn(T.updateAll, 'ink', () => pending.forEach(enqueue)) : null));
    }
    if (st.notice) parts.push(el('div', { class: 'note info' }, el('p', { text: noticeText() }), btn('×', '', () => { st.notice = null; render(); }, { 'aria-label': T.cancel })));
    if (st.run && !st.run.over) parts.push(el('div', { class: 'note info' }, el('p', { text: T.runningNote(st.run.chain.name) }), btn(T.showRun, 'pri', () => go('run'))));

    const tab = (key, label, n) => el('button', { type: 'button', class: 'tab', 'aria-pressed': String(st.filter === key), text: label + ' ' + n, onclick: () => { st.filter = key; render(); } });
    const search = el('input', { class: 'search', type: 'search', placeholder: T.search, value: st.query, 'aria-label': T.search });
    search.addEventListener('input', () => { st.query = search.value; renderList(); });
    const chainsTab = st.filter === 'chains';
    parts.push(el('div', { class: 'bar' }, tab('all', T.all, all.length), tab('mine', T.mine, mine.length), tab('updates', T.updates, ups.length), tab('chains', T.chains, st.chains.length), chainsTab ? null : search));
    if (chainsTab) { renderList = () => {}; return parts.concat(chainsList()); }

    const list = el('div', { class: 'list', id: 'list' });
    const fill = (items) => {
      list.replaceChildren();
      if (!items.length) { list.append(el('p', { class: 'empty muted', text: st.loading && !all.length ? T.checking : T.none })); return; }
      for (const tool of items) {
        const row = el('div', { class: 'row', tabindex: '0', role: 'button', 'data-id': tool.id, onclick: () => go('tool:' + tool.id), onkeydown: (e) => { if (e.key === 'Enter') go('tool:' + tool.id); } },
          icon(tool), el('div', { class: 't' }, el('b', { text: name(tool) }), el('span', { text: desc(tool) }), st.errors[tool.id] ? el('div', { class: 'err', text: errText(st.errors[tool.id]) }) : null),
          versionCell(tool), el('div', { class: 'acts' }, actionButtons(tool, false)));
        list.append(row);
      }
    };
    fill(shown);
    renderList = () => {
      const qq = st.query.trim().toLowerCase();
      let s2 = st.filter === 'mine' ? all.filter(inst) : st.filter === 'updates' ? all.filter(needsUpdate) : all;
      if (qq) s2 = s2.filter((x) => (name(x) + ' ' + desc(x) + ' ' + (x.name && x.name.en)).toLowerCase().includes(qq));
      fill(s2);
    };
    parts.push(list);
    return parts;
  }
  let renderList = () => {};

  function hubNote(h) {
    const T = t();
    if (st.hub.ready) return el('div', { class: 'note' }, el('p', { text: T.hubReady }), btn(T.restart, 'ink', () => call('restart').catch(() => {})));
    const p = el('p', {}, el('b', { text: T.hubNew(h.version) }), ' ', st.state.canSelfUpdate ? '' : T.hubManual);
    if (st.hub.error) p.append(el('div', { class: 'err', text: errText(st.hub.error) }));
    let b = null;
    if (st.state.canSelfUpdate) {
      b = st.hub.busy ? btn(Math.floor((100 * (st.hub.done || 0)) / Math.max(1, st.hub.total || 1)) + '%', 'ink', () => {}, { disabled: true, 'data-pct': 'hub' }) : btn(T.hubUpdate, 'ink', hubUpdate);
    }
    return el('div', { class: 'note' }, p, b);
  }

  function toolView(id) {
    const T = t(), tool = tools().find((x) => x.id === id);
    if (!tool) { st.view = 'list'; return listView(); }
    const i = inst(tool), f = fileOf(tool);
    const sub = [];
    if (i) sub.push(T.installed(i.version || '?'));
    if (!i || needsUpdate(tool)) sub.push(T.latest(tool.version, date(tool.date)));
    const head = el('div', { class: 'head' }, btn(T.back, '', () => go('list')), icon(tool, true),
      el('div', { class: 'grow' }, el('h2', { text: name(tool) }), el('p', { class: 'k', text: sub.join(' · ') || (i.version + ' ✓') })),
      el('div', { class: 'btns' }, actionButtons(tool, true)));

    const cl = el('div', { class: 'box cl' }, el('h3', { text: T.whatsNew }));
    const en = (tool.changelog && tool.changelog.en) || [];
    const loc = (tool.changelog && tool.changelog[st.lang]) || [];
    for (const entry of en) {
      const own = loc.find((x) => x.version === entry.version) || entry;
      const fresh = i && i.version && newer(entry.version, i.version);
      cl.append(el('h3', {}, entry.version + (entry.date ? ' · ' + date(entry.date) : '') + ' ', fresh ? el('span', { class: 'up', text: T.isNew }) : null));
      cl.append(el('ul', {}, own.items.map((x) => el('li', {}, md(x)))));
    }

    const side = el('div', { class: 'side' });
    if (st.busy === tool.id) {
      const p = st.progress[tool.id] || { done: 0, total: f.size };
      side.append(el('div', { class: 'box' }, el('div', { class: 'k', text: T.downloading }),
        el('div', { class: 'prog' }, el('i', { 'data-bar': tool.id, style: null })),
        el('div', { class: 'k', 'data-txt': tool.id, text: mb(p.done) + ' ' + T.of + ' ' + mb(p.total) + ' · ' + T.thenCheck })));
    }
    if (st.errors[tool.id]) side.append(el('div', { class: 'note' }, el('p', { class: 'err', text: errText(st.errors[tool.id]) })));
    if (st.askRemove === tool.id) {
      side.append(el('div', { class: 'note' }, el('div', {}, el('p', { text: T.askRemove(name(tool)) }),
        el('div', { class: 'btns', style: null }, btn(T.remove, 'ink', () => remove(tool)), btn(T.cancel, '', () => { st.askRemove = null; render(); })))));
    }
    side.append(el('div', { class: 'box' },
      el('div', { class: 'k', text: T.size }), el('div', { class: 'kv', text: mb(f.size) }),
      el('div', { class: 'k', text: T.ownSettings }), el('div', { class: 'kv', text: T.stay }),
      el('div', { class: 'k', text: T.verify }), el('div', { class: 'kv' }, st.verified[tool.id] ? el('span', { class: 'okc', text: T.verified }) : T.notChecked),
      i ? el('div', { class: 'btns' }, btn(T.open, '', () => launch(tool)), btn(T.folder, '', () => call('open_folder').catch(() => {})),
        btn(T.remove, '', () => { st.askRemove = tool.id; render(); }, { disabled: st.busy === tool.id })) : null));

    return [head, el('div', { class: 'det' }, el('div', { class: 'main' }, el('p', { text: desc(tool) }), cl), side)];
  }

  function settingsView() {
    const T = t(), s = st.settings;
    const sw = (on, fn, label) => el('button', { type: 'button', class: 'switch', role: 'switch', 'aria-checked': String(on), 'aria-label': label, onclick: fn });
    const h = st.catalog && st.catalog.hub;
    const hubNewer = h && st.state && h.files && h.files[os()] && newer(h.version, st.state.hubVersion);
    return [
      el('div', { class: 'head' }, btn(T.back, '', () => go('list')), el('h2', { text: T.settings })),
      el('div', { class: 'set' },
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sFolder }), el('div', { class: 'k path', text: (st.state && st.state.toolsDir) || '' }), el('div', { class: 'k', text: T.sFolderNote })),
          el('div', { class: 'btns' }, btn(T.openFolder, '', () => call('open_folder').catch(() => {})), btn(T.change, '', async () => {
            try { const p = await call('pick_folder'); if (p) { await refreshState(); render(); } } catch (e) { /* ignore */ }
          }))),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sCheck }), el('div', { class: 'k', text: T.sCheckNote })),
          sw(s.checkOnStart, () => { s.checkOnStart = !s.checkOnStart; saveSettings(); render(); }, T.sCheck)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sShortcut }), el('div', { class: 'k', text: T.sShortcutNote })),
          sw(s.shortcuts, async () => {
            s.shortcuts = !s.shortcuts; await saveSettings(); render();
            for (const tool of tools().filter(inst)) {
              await call('shortcut', { id: tool.id, label: labelOf(tool), title: name(tool), on: s.shortcuts }).catch(() => {});
            }
          }, T.sShortcut)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sLang })), btn(TEXT[st.lang === 'el' ? 'en' : 'el'].langName, '', toggleLang)),
        el('div', { class: 'r' }, el('div', {}, el('b', { text: T.sHub((st.state && st.state.hubVersion) || '') }),
          el('div', { class: 'k', text: hubNewer ? T.hubNew(h.version) : T.hubLatest })), btn(T.checkNow, '', check)),
        el('p', { class: 'k', text: T.privacy, style: null })),
      hubNewer ? hubNote(h) : null
    ];
  }

  // ------------------------------------------------------------ chains
  // A chain runs its steps one after the other. Rust (chains.rs) checks every chain before it is
  // saved and opens each tool for its step; the tools need the version given in CHAIN_MIN.

  const CHAIN_MIN = { cleaner: '1.4.0', backup: '1.4.0', clicker: '1.4.0', awake: '1.4.0', shutdown: '1.4.0' };
  const STEP_KINDS = ['cleaner', 'backup', 'clicker', 'awake', 'wait', 'shutdown'];
  const CAT_IDS = ['temp', 'thumbs', 'trash', 'crash', 'logs', 'shader', 'browser'];
  const MAX_MIN = { clicker: 600, awake: 1440, wait: 1440, shutdown: 600 };
  const newStep = (kind) => ({
    cleaner: { tool: 'cleaner', ids: ['temp', 'thumbs', 'crash'] }, backup: { tool: 'backup' },
    clicker: { tool: 'clicker', minutes: 10 }, awake: { tool: 'awake', minutes: 60 },
    wait: { tool: 'wait', minutes: 30 }, shutdown: { tool: 'shutdown', action: 'sleep', minutes: 60 }
  })[kind];
  const toolById = (id) => ((st.catalog && st.catalog.tools) || []).find((x) => x.id === id && fileOf(x));
  const stepName = (s) => (s.tool === 'wait' ? t().wait : (toolById(s.tool) ? name(toolById(s.tool)) : s.tool));
  const stepIcon = (s) => (s.tool !== 'wait' && toolById(s.tool) ? icon(toolById(s.tool)) : el('span', { class: 'ic glyph', 'aria-hidden': 'true', text: '⏳' }));
  const stepLabel = (s) => {
    const T = t();
    if (s.tool === 'shutdown') return T.acts[s.action] + ' ' + T.inMin + ' ' + s.minutes + '′';
    return stepName(s) + (s.minutes ? ' ' + s.minutes + '′' : '');
  };
  // 'ok', 'missing' or 'old' (the tool has no chain support yet).
  const stepReady = (s) => {
    if (s.tool === 'wait') return 'ok';
    const tool = toolById(s.tool), i = tool && inst(tool);
    if (!i) return 'missing';
    return i.version && !newer(CHAIN_MIN[s.tool], i.version) ? 'ok' : 'old';
  };
  const bytes = (n) => {
    const u = ['B', 'KB', 'MB', 'GB', 'TB']; let i = 0;
    while (n >= 1000 && i < u.length - 1) { n /= 1024; i++; }
    return n.toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB', { maximumFractionDigits: i >= 3 ? 1 : 0 }) + ' ' + u[i];
  };
  const clockText = (ms) => { const s = Math.max(0, Math.ceil(ms / 1000)); const p = (n) => String(n).padStart(2, '0'); return (s >= 3600 ? Math.floor(s / 3600) + ':' : '') + p(Math.floor((s % 3600) / 60)) + ':' + p(s % 60); };

  // What a finished step says, from the tool's short answer.
  function outcomeText(st1) {
    const T = t(), m = String(st1.summary || '');
    if (st1.status === 'done') {
      let r;
      if ((r = /^bytes:(\d+)$/.exec(m))) return T.freed(bytes(Number(r[1])));
      if ((r = /^files:(\d+)(:problems)?$/.exec(m))) return T.copiedN(Number(r[1]).toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB')) + (r[2] ? T.problems : '');
      if ((r = /^clicks:(\d+)$/.exec(m))) return T.clicksN(Number(r[1]).toLocaleString(st.lang === 'el' ? 'el-GR' : 'en-GB'));
      return m === 'skipped' ? T.skippedStep : T.stepDone;
    }
    if (st1.status === 'stop') return T.stoppedStep;
    if (st1.status === 'fail') {
      const why = { 'not set up': T.whyNotSetUp, 'no point picked': T.whyNoPoint, open: T.whyOpen, 'bad step': T.whyBad }[m];
      return T.failedStep + ': ' + (why || m);
    }
    return st1.status === 'skip' ? T.notRun : T.pending;
  }

  const loadChains = () => call('get_chains').then((l) => { st.chains = Array.isArray(l) ? l : []; }).catch(() => {});

  function chainsList() {
    const T = t(), parts = [];
    if (st.chainErr) parts.push(el('div', { class: 'note' }, el('p', { class: 'err', text: st.chainErr })));
    const list = el('div', { class: 'list' });
    if (!st.chains.length) list.append(el('p', { class: 'empty muted', text: T.noChains }));
    st.chains.forEach((c, i) => {
      const first = c.steps[0];
      list.append(el('div', { class: 'row chain' }, stepIcon(first),
        el('div', { class: 't' }, el('b', { text: c.name }), el('span', { text: c.steps.map(stepLabel).join(' → ') })),
        el('div', { class: 'acts' }, btn(T.editChain, '', () => editChain(i)),
          btn(T.startChain, 'pri', () => startChain(i), { disabled: !!(st.run && !st.run.over) }))));
    });
    parts.push(list);
    parts.push(btn(T.newChain, 'add', () => editChain(-1)));
    parts.push(el('div', { class: 'note' }, el('p', { class: 'small', text: T.chainsNote })));
    return parts;
  }

  function editChain(i) {
    const c = i >= 0 ? st.chains[i] : { name: t().defName, steps: [] };
    st.edit = { i, name: c.name, steps: JSON.parse(JSON.stringify(c.steps)) };
    st.chainErr = ''; st.askDelChain = false; st.picking = i < 0;
    go('edit');
  }

  async function saveChains(list) {
    try {
      st.chains = await call('save_chains', { list });
      st.chainErr = '';
      return true;
    } catch (e) { st.chainErr = t().saveErr; return false; }
  }

  async function saveEdit() {
    const T = t(), e = st.edit;
    const nm = e.name.trim();
    if (!nm) { st.chainErr = T.needName; render(); return; }
    if (!e.steps.length) { st.chainErr = T.needSteps; render(); return; }
    const list = st.chains.slice();
    const c = { name: nm, steps: e.steps };
    if (e.i >= 0) list[e.i] = c; else list.push(c);
    if (await saveChains(list)) { st.edit = null; st.filter = 'chains'; go('list'); } else render();
  }

  async function deleteEdit() {
    const list = st.chains.filter((_, k) => k !== st.edit.i);
    if (await saveChains(list)) { st.edit = null; st.filter = 'chains'; go('list'); } else render();
  }

  function minutesInput(s) {
    const T = t();
    const inp = el('input', { type: 'number', class: 'min', min: '1', max: String(MAX_MIN[s.tool]), step: '1', value: String(s.minutes), 'aria-label': T.minutes });
    inp.addEventListener('change', () => {
      const n = Math.round(Number(inp.value));
      s.minutes = Number.isFinite(n) ? Math.min(MAX_MIN[s.tool], Math.max(1, n)) : s.minutes;
      inp.value = String(s.minutes);
    });
    return inp;
  }

  function stepOptions(s) {
    const T = t();
    const chip = (label, on, fn) => el('button', { type: 'button', class: 'chip', 'aria-pressed': String(on), text: label, onclick: () => { fn(); render(); } });
    switch (s.tool) {
      case 'cleaner':
        return [el('div', { class: 'opt' }, CAT_IDS.map((id) => chip(T.cats[id], s.ids.includes(id), () => {
          if (s.ids.includes(id)) { if (s.ids.length > 1) s.ids = s.ids.filter((x) => x !== id); } else s.ids.push(id);
        }))), el('div', { class: 'opt k', text: T.cleanerBefore })];
      case 'backup': return [el('div', { class: 'opt k', text: T.backupNote })];
      case 'clicker': return [el('div', { class: 'opt' }, T.forMin, ' ', minutesInput(s), ' ', T.minutes), el('div', { class: 'opt k', text: T.clickerNote })];
      case 'awake': return [el('div', { class: 'opt' }, T.forMin, ' ', minutesInput(s), ' ', T.minutes), el('div', { class: 'opt k', text: T.awakeNote })];
      case 'wait': return [el('div', { class: 'opt' }, T.forMin, ' ', minutesInput(s), ' ', T.minutes)];
      case 'shutdown':
        return [el('div', { class: 'opt' }, ['shutdown', 'restart', 'sleep'].map((a) => chip(T.acts[a], s.action === a, () => { s.action = a; })),
          ' ', T.inMin, ' ', minutesInput(s), ' ', T.minutes), el('div', { class: 'opt k', text: T.lastOnly })];
      default: return [];
    }
  }

  function readyLine(s) {
    const T = t(), r = stepReady(s), tool = toolById(s.tool);
    if (r === 'ok' || !tool) return null;
    const busy = st.busy === tool.id || st.queue.includes(tool.id);
    return el('div', { class: 'opt warnline' }, el('span', { text: r === 'missing' ? T.notInstalled : T.needsVer(CHAIN_MIN[s.tool]) }),
      busy ? el('span', { class: 'k', text: st.busy === tool.id ? T.downloading + '…' : T.waiting }) :
        (r === 'missing' || newer(tool.version, (inst(tool) || {}).version) ? btn(r === 'missing' ? T.get : T.update, 'pri sm', () => enqueue(tool)) : null));
  }

  function editView() {
    const T = t(), e = st.edit;
    if (!e) { st.view = 'list'; return listView(); }
    const nameIn = el('input', { class: 'search name', type: 'text', value: e.name, maxlength: '60', 'aria-label': T.chainName });
    nameIn.addEventListener('input', () => { e.name = nameIn.value; });
    const parts = [el('div', { class: 'head' }, btn(T.back, '', () => { st.edit = null; st.filter = 'chains'; go('list'); }), nameIn, btn(T.saveChain, 'pri', saveEdit))];
    if (st.chainErr) parts.push(el('div', { class: 'note' }, el('p', { class: 'err', text: st.chainErr })));
    e.steps.forEach((s, k) => {
      if (k) parts.push(el('div', { class: 'arrow', 'aria-hidden': 'true', text: '↓' }));
      const move = (d) => { const j = k + d; [e.steps[k], e.steps[j]] = [e.steps[j], e.steps[k]]; render(); };
      const lastShut = e.steps[e.steps.length - 1].tool === 'shutdown';
      parts.push(el('div', { class: 'step' },
        el('div', { class: 'sh' }, el('span', { class: 'num', text: String(k + 1) }), stepIcon(s), el('b', { class: 'grow', text: stepName(s) }),
          btn('↑', 'sq', () => move(-1), { disabled: k === 0 || s.tool === 'shutdown', 'aria-label': T.upStep }),
          btn('↓', 'sq', () => move(1), { disabled: k === e.steps.length - 1 || (lastShut && k === e.steps.length - 2), 'aria-label': T.downStep }),
          btn('✕', 'sq', () => { e.steps.splice(k, 1); render(); }, { 'aria-label': T.delStep })),
        stepOptions(s), readyLine(s)));
    });
    const hasShut = e.steps.some((s) => s.tool === 'shutdown');
    if (e.steps.length < 12) {
      if (!st.picking) parts.push(btn(T.addStep, 'add', () => { st.picking = true; render(); }));
      else {
        parts.push(el('div', { class: 'box' }, el('div', { class: 'k', text: T.pickStep }),
          el('div', { class: 'opt' }, STEP_KINDS.map((kind) => {
            const s = newStep(kind);
            return btn(stepName(s), 'chipbtn', () => {
              if (hasShut) e.steps.splice(e.steps.length - 1, 0, s); else e.steps.push(s);
              st.picking = false; render();
            }, { disabled: kind === 'shutdown' && hasShut });
          }))));
      }
    }
    if (e.i >= 0) {
      parts.push(st.askDelChain
        ? el('div', { class: 'note' }, el('p', { text: T.askDelChain(e.name) }), btn(T.delChain, 'ink', deleteEdit), btn(T.cancel, '', () => { st.askDelChain = false; render(); }))
        : el('div', {}, btn(T.delChain, '', () => { st.askDelChain = true; render(); })));
    }
    return parts;
  }

  async function startChain(i) {
    const T = t(), chain = st.chains[i];
    if (!chain || (st.run && !st.run.over)) return;
    if (chain.steps.some((s) => stepReady(s) !== 'ok')) { st.chainErr = T.cantStart; editChain(i); st.chainErr = T.cantStart; render(); return; }
    st.chainErr = '';
    const run = st.run = { chain, states: chain.steps.map(() => ({ status: 'pending' })), over: false, stopping: false, cancelWait: null };
    go('run');
    for (let k = 0; k < chain.steps.length; k++) {
      const s = chain.steps[k], S = run.states[k];
      if (run.stopping) break;
      S.status = 'now'; S.startedAt = Date.now(); S.total = s.minutes ? s.minutes * 60000 : 0;
      render();
      let out;
      try {
        if (s.tool === 'wait') {
          out = await new Promise((res) => {
            const id = setTimeout(() => res({ ok: true, stop: false, summary: '' }), S.total);
            run.cancelWait = () => { clearTimeout(id); res({ ok: false, stop: true, summary: 'stopped' }); };
          });
          run.cancelWait = null;
        } else {
          out = await call('run_step', { id: s.tool, label: labelOf(toolById(s.tool)), name: chain.name, lang: st.lang, step: s });
        }
      } catch (e) { out = { ok: false, stop: true, summary: 'open' }; }
      S.summary = out.summary;
      if (out.ok) { S.status = 'done'; render(); continue; }
      S.status = run.stopping || ['stopped', 'cancelled', 'closed'].includes(out.summary) ? 'stop' : 'fail';
      break;
    }
    run.states.forEach((x) => { if (x.status === 'pending') x.status = 'skip'; });
    run.over = true;
    render();
  }

  function stopChain() {
    const run = st.run;
    if (!run || run.over) return;
    run.stopping = true;
    if (run.cancelWait) run.cancelWait();
    call('stop_step').catch(() => {});
    render();
  }

  function runView() {
    const T = t(), run = st.run;
    if (!run) { st.view = 'list'; return listView(); }
    const parts = [el('div', { class: 'head' }, btn(T.back, '', () => go('list')), el('h2', { class: 'grow', text: run.chain.name }),
      run.over ? btn(T.closeRun, '', () => { st.run = null; st.filter = 'chains'; go('list'); }) : btn(T.stopChain, 'ink big', stopChain, { disabled: run.stopping }))];
    run.chain.steps.forEach((s, k) => {
      const S = run.states[k];
      if (k) parts.push(el('div', { class: 'arrow', 'aria-hidden': 'true', text: '↓' }));
      let right;
      if (S.status === 'now') {
        right = S.total
          ? el('span', {}, el('b', { 'data-left': String(k), text: clockText(S.total - (Date.now() - S.startedAt)) }), ' ', el('span', { class: 'k', text: T.of2 + ' ' + clockText(S.total) }))
          : el('span', { class: 'k', text: s.tool === 'cleaner' ? T.nowCleaner : T.nowWork });
      } else right = el('span', { class: S.status === 'fail' ? 'err' : 'k', text: outcomeText(S) });
      const mark = S.status === 'done' ? '✓' : S.status === 'fail' ? '✕' : S.status === 'stop' ? '■' : String(k + 1);
      parts.push(el('div', { class: 'step st-' + S.status },
        el('div', { class: 'sh' }, el('span', { class: 'num', text: mark }), stepIcon(s), el('b', { class: 'grow', text: stepLabel(s) }), right),
        S.status === 'now' && S.total ? el('div', { class: 'prog' }, el('i', { 'data-run': String(k) })) : null));
    });
    if (run.over) {
      const ok = run.states.every((x) => x.status === 'done');
      parts.push(el('div', { class: 'note info' }, el('p', {}, el('b', { text: ok ? T.chainDone : T.chainStopped }))));
    } else parts.push(el('div', { class: 'note' }, el('p', { class: 'small', text: T.runNote })));
    return parts;
  }

  // The running step's clock, every second, without redrawing the page.
  setInterval(() => {
    const run = st.run;
    if (!run || run.over || st.view !== 'run') return;
    run.states.forEach((S, k) => {
      if (S.status !== 'now' || !S.total) return;
      const left = S.total - (Date.now() - S.startedAt);
      document.querySelectorAll(`[data-left="${k}"]`).forEach((b) => { b.textContent = clockText(left); });
      document.querySelectorAll(`[data-run="${k}"]`).forEach((b) => { b.style.width = Math.min(100, Math.max(0, 100 * (1 - left / S.total))).toFixed(1) + '%'; });
    });
  }, 1000);

  function paintProgress() {
    for (const [id, p] of Object.entries(st.progress)) {
      const pct = Math.floor((100 * p.done) / Math.max(1, p.total));
      document.querySelectorAll(`[data-pct="${id}"]`).forEach((b) => { b.textContent = pct + '%'; });
      document.querySelectorAll(`[data-bar="${id}"]`).forEach((b) => { b.style.width = pct + '%'; });
      document.querySelectorAll(`[data-txt="${id}"]`).forEach((b) => { b.textContent = mb(p.done) + ' ' + t().of + ' ' + mb(p.total) + ' · ' + t().thenCheck; });
    }
    if (st.hub.busy) {
      const pct = Math.floor((100 * (st.hub.done || 0)) / Math.max(1, st.hub.total || 1));
      document.querySelectorAll('[data-pct="hub"]').forEach((b) => { b.textContent = pct + '%'; });
    }
  }

  function go(view) {
    st.view = view; st.askRemove = null;
    render();
    window.scrollTo(0, 0);
  }

  // Theme button: Automatic (the system's) → Light → Dark; the icon shows the one in use.
  const THEMES = ['auto', 'light', 'dark'];
  const ICONS = {
    auto: '<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17z" fill="currentColor"/>',
    light: '<circle cx="12" cy="12" r="4.2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M5.3 18.7l1.6-1.6M17.1 6.9l1.6-1.6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>',
    dark: '<path d="M19.5 14.6A8 8 0 0 1 9.4 4.5a8 8 0 1 0 10.1 10.1z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>',
  };

  function paintTheme() {
    const T = t(), b = $('theme'), text = T.theme + ': ' + T.themes[st.theme];
    if (b.dataset.t === text) return;
    b.dataset.t = text;
    b.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true">' + ICONS[st.theme] + '</svg>';
    b.title = text;
    b.setAttribute('aria-label', text);
  }

  function nextTheme() {
    st.theme = THEMES[(THEMES.indexOf(st.theme) + 1) % THEMES.length];
    paintTheme();
    call('set_theme', { theme: st.theme }).catch(() => {});
  }

  function toggleLang() {
    st.lang = st.lang === 'el' ? 'en' : 'el';
    saveSettings();
    render();
  }

  function render() {
    const T = t();
    document.documentElement.lang = st.lang;
    $('lang').textContent = T.other;
    $('lang').setAttribute('aria-label', TEXT[st.lang === 'el' ? 'en' : 'el'].langName);
    paintTheme();
    $('toSettings').textContent = T.settings;
    $('toSettings').hidden = st.view === 'settings';
    $('sub').textContent = T.sub(tools().length || 20);
    const focusSearch = document.activeElement && document.activeElement.classList.contains('search');
    const v = st.view === 'settings' ? settingsView() : st.view === 'edit' ? editView() : st.view === 'run' ? runView() : st.view.startsWith('tool:') ? toolView(st.view.slice(5)) : listView();
    $('view').replaceChildren(...v.filter(Boolean));
    if (focusSearch) { const s = document.querySelector('.search'); if (s) { s.focus(); s.setSelectionRange(s.value.length, s.value.length); } }
    paintProgress();
    const left = st.state ? T.folderLine(st.state.toolsDir) + ' · ' + T.sha : T.sha;
    const when = st.checkedAt ? T.checked(new Date(st.checkedAt).toLocaleTimeString(st.lang === 'el' ? 'el-GR' : 'en-GB', { hour: '2-digit', minute: '2-digit' })) : T.never;
    $('foot').replaceChildren(el('span', { text: left }), el('span', {}, st.loading ? T.checking : when, ' · ', el('button', { type: 'button', class: 'link', text: T.checkNow, onclick: check })));
  }

  $('lang').addEventListener('click', toggleLang);
  $('theme').addEventListener('click', nextTheme);
  $('toSettings').addEventListener('click', () => go('settings'));
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && st.view !== 'list') go('list'); });

  (async () => {
    try {
      const s = await call('get_settings');
      if (s) {
        if (s.lang === 'el' || s.lang === 'en') st.lang = s.lang;
        st.settings.checkOnStart = s.checkOnStart !== false;
        st.settings.shortcuts = !!s.shortcuts;
        if (THEMES.includes(s.theme)) st.theme = s.theme;
      }
    } catch (e) { /* defaults */ }
    try { const c = await call('cached_catalog'); if (c) useCatalog(c); } catch (e) { /* none */ }
    await loadChains();
    await refreshState();
    st.loading = st.settings.checkOnStart;
    render();
    if (st.settings.checkOnStart || !st.catalog) await check();
    else { st.loading = false; render(); }
  })();
}
