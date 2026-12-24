// Soffitta window: the same file in every tool (keep the copies identical).
// - Shows the window once the page has drawn itself (no white flash).
// - Ctrl + / Ctrl − / Ctrl 0: text size 80–150 %, kept for next time.
// - The theme button next to the language button: Automatic (the system's) → Light → Dark,
//   kept for next time.
// - Enter runs the visible [data-main] button, Esc the visible [data-esc] one,
//   unless the page already handled the key.
// - Under every visible error message: "Report a problem", which opens a new
//   GitHub issue in the browser with the tool, its version and the system. Only on click.
(() => {
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.reject(new Error('no app')));
  const STEPS = [0.8, 0.9, 1, 1.1, 1.25, 1.5];
  let zoom = 1;

  function apply() { document.documentElement.style.zoom = zoom === 1 ? '' : String(zoom); }

  // Theme button: one click goes to the next one; the icon shows the one in use.
  const THEMES = ['auto', 'light', 'dark'];
  const ICONS = {
    auto: '<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17z" fill="currentColor"/>',
    light: '<circle cx="12" cy="12" r="4.2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M5.3 18.7l1.6-1.6M17.1 6.9l1.6-1.6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>',
    dark: '<path d="M19.5 14.6A8 8 0 0 1 9.4 4.5a8 8 0 1 0 10.1 10.1z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>',
  };
  const themeWords = () => (document.documentElement.lang === 'el'
    ? { label: 'Θέμα', auto: 'Αυτόματο (όπως το σύστημα)', light: 'Φωτεινό', dark: 'Σκούρο' }
    : { label: 'Theme', auto: 'Automatic (like the system)', light: 'Light', dark: 'Dark' });
  let theme = 'auto';
  let themeBtn = null;
  let toastTimer = 0;

  function paintTheme() {
    if (!themeBtn) return;
    const w = themeWords();
    const text = w.label + ': ' + w[theme];
    if (themeBtn.dataset.t === text) return;
    themeBtn.dataset.t = text;
    themeBtn.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true">' + ICONS[theme] + '</svg>';
    themeBtn.title = text;
    themeBtn.setAttribute('aria-label', text);
  }

  function themeToast(text) {
    let el = document.querySelector('.win-toast');
    if (!el) {
      el = document.createElement('p');
      el.className = 'win-toast';
      el.setAttribute('role', 'status');
      document.body.append(el);
    }
    el.textContent = text;
    el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2000);
  }

  function themeButton() {
    const lang = document.getElementById('lang');
    if (!T || !lang || themeBtn) return;
    const box = document.createElement('div');
    box.className = 'win-hbtns';
    themeBtn = document.createElement('button');
    themeBtn.type = 'button';
    themeBtn.className = 'ghost win-theme';
    lang.before(box);
    box.append(themeBtn, lang);
    themeBtn.addEventListener('click', () => {
      theme = THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length];
      paintTheme();
      const w = themeWords();
      themeToast(w.label + ': ' + (theme === 'auto' ? w.auto.split(' (')[0] : w[theme]));
      call('win_theme', { theme }).then((t) => { if (THEMES.includes(t)) { theme = t; paintTheme(); } }).catch(() => {});
    });
    paintTheme();
  }

  function ready() {
    Promise.all([
      call('win_ready', { show: false }).then((z) => { zoom = STEPS.includes(z) ? z : 1; apply(); }).catch(() => {}),
      call('win_theme', {}).then((t) => { if (THEMES.includes(t)) { theme = t; paintTheme(); } }).catch(() => {}),
    ])
      .then(() => requestAnimationFrame(() => requestAnimationFrame(() => call('win_ready', { show: true }).catch(() => {}))));
  }

  function setZoom(next) {
    zoom = next;
    apply();
    call('win_zoom', { zoom }).catch(() => {});
  }

  const visible = (el) => !!el && !el.disabled && el.getClientRects().length > 0 && !el.closest('[hidden]');
  const pick = (sel) => [...document.querySelectorAll(sel)].filter(visible).pop();

  addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey) {
      const i = STEPS.indexOf(zoom);
      if (e.key === '+' || e.key === '=') { e.preventDefault(); setZoom(STEPS[Math.min(STEPS.length - 1, i + 1)]); return; }
      if (e.key === '-' || e.key === '_') { e.preventDefault(); setZoom(STEPS[Math.max(0, i - 1)]); return; }
      if (e.key === '0') { e.preventDefault(); setZoom(1); return; }
    }
    if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    const t = e.target;
    if (e.key === 'Escape') {
      const b = pick('[data-esc]');
      if (b) { e.preventDefault(); b.click(); }
      return;
    }
    if (e.key !== 'Enter' || e.shiftKey) return;
    // Buttons, links, lists, text areas and anything clickable keep their own Enter.
    if (t && t !== document.body && t.closest && t.closest('button, a, select, textarea, summary, [contenteditable], [role=button], [role=option], [tabindex], [data-noenter]')) return;
    if (t && t.matches && t.matches('input:not([type]), input[type=text], input[type=search], input[type=number], input[type=time], input[type=password]') === false && t.matches('input')) return;
    const b = pick('[data-main]');
    if (b) { e.preventDefault(); b.click(); }
  });

  // "Report a problem" under each error message.
  const words = () => (document.documentElement.lang === 'el'
    ? { link: 'Αναφορά προβλήματος', note: 'Ανοίγει μια νέα αναφορά στο GitHub με το εργαλείο, την έκδοση και το σύστημα. Τη διαβάζεις πριν τη στείλεις.' }
    : { link: 'Report a problem', note: 'Opens a new report on GitHub with the tool, its version and the system. You read it before you send it.' });

  function link(box) {
    let p = box.nextElementSibling;
    if (!p || !p.classList.contains('win-report')) {
      p = document.createElement('p');
      p.className = 'win-report';
      const a = document.createElement('button');
      a.type = 'button';
      a.className = 'win-report-link';
      a.addEventListener('click', () => call('report_problem', { message: box.textContent.trim() }).catch(() => {}));
      p.append(a);
      box.after(p);
    }
    const w = words();
    const a = p.firstChild;
    if (a.textContent !== w.link) { a.textContent = w.link; a.title = w.note; }
    const show = !!T && visible(box) && box.textContent.trim() !== '' && !box.hasAttribute('data-noreport');
    if (p.hidden === show) p.hidden = !show;
  }

  function sync() { document.querySelectorAll('.error').forEach(link); paintTheme(); }

  // Tools that take dropped files or folders say so while something is dragged over them.
  function drops() {
    if (!T || !document.body.hasAttribute('data-drop')) return;
    const on = (v) => () => document.body.classList.toggle('win-drop', v);
    T.event.listen('tauri://drag-enter', on(true));
    T.event.listen('tauri://drag-leave', on(false));
    T.event.listen('tauri://drag-drop', on(false));
  }

  function start() {
    themeButton();
    drops();
    sync();
    new MutationObserver(sync).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['hidden', 'class', 'data-noreport'] });
    new MutationObserver(sync).observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
    ready();
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
