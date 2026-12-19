// Soffitta: what every tool's window shares (language, portable settings, copy).
window.Soffitta = (() => {
  const T = window.__TAURI__;
  const $ = (id) => document.getElementById(id);
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.reject(new Error('no app')));
  const lang = (navigator.language || 'en').toLowerCase().startsWith('el') ? 'el' : 'en';
  const load = () => call('load_settings').then((t) => (t ? JSON.parse(t) : {})).catch(() => ({}));
  const save = (obj) => call('save_settings', { json: JSON.stringify(obj) }).catch(() => {});
  function copy(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).catch(() => fallback(text));
    }
    return Promise.resolve(fallback(text));
  }
  function fallback(text) {
    const ta = document.createElement('textarea');
    ta.value = text; document.body.append(ta); ta.select();
    try { document.execCommand('copy'); } catch (e) { /* nothing to do */ }
    ta.remove();
  }
  const num = (n, l, d = 0) => {
    const s = Number(n).toFixed(d);
    return l === 'el' ? s.replace('.', ',') : s;
  };
  const size = (b, l) => {
    const u = ['B', 'KB', 'MB', 'GB', 'TB'];
    let i = 0, v = b;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return num(v, l, i && v < 10 ? 1 : 0) + ' ' + u[i];
  };
  return { T, $, call, lang, load, save, copy, size, num };
})();
