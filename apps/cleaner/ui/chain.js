// Soffitta chain step: the same file in every tool that can be a step of a Hub chain
// (keep the copies identical). See src-tauri/src/chain.rs.
// SoffittaChain.get() gives the step ({name, lang, params}) or null when the tool was opened by hand.
// done(summary) ends the step and the Hub goes on; fail(summary) ends it and the chain stops.
// bar(step) shows a thin strip at the top: which chain this is, and a "Stop chain" button.
window.SoffittaChain = (() => {
  const T = window.__TAURI__;
  const call = (cmd, args) => (T ? T.core.invoke(cmd, args) : Promise.resolve(null));
  const TEXT = {
    el: { part: (n) => 'Βήμα της αλυσίδας «' + n + '»', stop: 'Διακοπή αλυσίδας' },
    en: { part: (n) => 'Step of the chain “' + n + '”', stop: 'Stop chain' }
  };
  let ended = false;
  const end = (ok, stop, summary) => {
    if (ended) return Promise.resolve();
    ended = true;
    return call('chain_done', { ok, stop, summary: String(summary || '') }).catch(() => {});
  };
  return {
    get: () => call('chain_step').then((s) => (s && typeof s === 'object' && s.params ? s : null)).catch(() => null),
    done: (summary) => end(true, false, summary),
    fail: (summary) => end(false, true, summary),
    bar(step) {
      let el = document.getElementById('chainBar');
      const paint = () => {
        const t = TEXT[document.documentElement.lang === 'en' ? 'en' : 'el'];
        el.querySelector('span').textContent = t.part(step.name || '…');
        el.querySelector('button').textContent = t.stop;
      };
      if (!el) {
        el = document.createElement('div');
        el.id = 'chainBar';
        el.className = 'chain-bar';
        el.innerHTML = '<span></span><button type="button" class="chain-stop"></button>';
        el.querySelector('button').addEventListener('click', () => end(false, true, 'stopped'));
        const main = document.querySelector('main') || document.body;
        main.insertBefore(el, main.firstChild);
        // Follows the tool's language button.
        new MutationObserver(paint).observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
      }
      paint();
    }
  };
})();
