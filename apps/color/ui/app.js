// Soffitta Colour picker.
{
  const S = window.Soffitta, $ = S.$;
  const TEXT = {
    en: {
      title: 'Colour picker', other: 'ΕΛ', pick: 'Take a colour from the screen', recent: 'Recent', shades: 'Darker · lighter (click to copy)', copy: 'Copy', copied: (v) => 'Copied ' + v,
      note: 'The screen is frozen while you choose: move over it with the magnifier and click (or use the arrow keys for one pixel at a time, then Enter). Esc cancels. On a Mac, allow “Screen Recording” once.',
      contrast: (w, b) => 'Contrast as text: on white ' + w + ', on black ' + b + '. 4.5:1 or more reads well.',
      none: 'No colour yet', fail: 'The screen could not be read. On a Mac, allow Soffitta Color in System Settings → Privacy & Security → Screen Recording, then try again.'
    },
    el: {
      title: 'Χρώμα από την οθόνη', other: 'EN', pick: 'Πάρε χρώμα από την οθόνη', recent: 'Πρόσφατα', shades: 'Πιο σκούρο · πιο ανοιχτό (κλικ για αντιγραφή)', copy: 'Αντιγραφή', copied: (v) => 'Αντιγράφηκε ' + v,
      note: 'Η οθόνη «παγώνει» όσο διαλέγεις: πέρνα από πάνω με τον μεγεθυντικό φακό και κάνε κλικ (ή μετακινήσου ένα pixel τη φορά με τα βελάκια και πάτα Enter). Το Esc ακυρώνει. Σε Mac, επίτρεψε μία φορά την «Εγγραφή οθόνης».',
      contrast: (w, b) => 'Αντίθεση ως κείμενο: σε λευκό ' + w + ', σε μαύρο ' + b + '. Από 4,5:1 και πάνω διαβάζεται καλά.',
      none: 'Κανένα χρώμα ακόμα', fail: 'Δεν διαβάστηκε η οθόνη. Σε Mac, επίτρεψε το Soffitta Color στις Ρυθμίσεις συστήματος → Απόρρητο και ασφάλεια → Εγγραφή οθόνης και ξαναδοκίμασε.'
    }
  };
  const ui = { lang: S.lang, recent: [] };
  let cur = null; // [r, g, b]
  let toastTimer = 0;
  const t = () => TEXT[ui.lang];

  const hex = (c) => '#' + c.map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
  const rgb = (c) => 'rgb(' + c.join(', ') + ')';
  function hsl(c) {
    const [r, g, b] = c.map((v) => v / 255);
    const max = Math.max(r, g, b), min = Math.min(r, g, b), l = (max + min) / 2;
    let h = 0, s = 0;
    if (max !== min) {
      const d = max - min;
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
      h *= 60;
    }
    return 'hsl(' + Math.round(h) + ', ' + Math.round(s * 100) + '%, ' + Math.round(l * 100) + '%)';
  }
  // WCAG 2 contrast ratio against white and black.
  function lum(c) {
    const [r, g, b] = c.map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  const ratio = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  // Five shades: two darker (mixed with black), the colour, two lighter (mixed with white).
  const shades = (c) => [-0.4, -0.2, 0, 0.2, 0.4].map((k) => c.map((v) => Math.round(k < 0 ? v * (1 + k) : v + (255 - v) * k)));
  const fromHex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));

  function toast(text) {
    const el = $('toast');
    el.textContent = text; el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.hidden = true; }, 2200);
  }
  const copy = (v) => S.copy(v).then(() => toast(t().copied(v)));
  const store = () => S.save({ lang: ui.lang, recent: ui.recent });

  function paint() {
    const L = t();
    document.documentElement.lang = ui.lang;
    document.title = L.title;
    $('title').textContent = L.title;
    $('lang').textContent = L.other;
    $('pick').textContent = L.pick;
    $('recentLabel').textContent = L.recent;
    $('note').textContent = L.note;
    $('swatch').style.background = cur ? hex(cur) : 'repeating-conic-gradient(var(--line) 0 25%, transparent 0 50%) 0 0/20px 20px';
    $('swatchText').textContent = cur ? hex(cur) : L.none;
    const rows = cur ? [['HEX', hex(cur)], ['RGB', rgb(cur)], ['HSL', hsl(cur)]] : [];
    $('codes').replaceChildren(...rows.flatMap(([k, v]) => {
      const dt = document.createElement('dt'); dt.textContent = k;
      const dd = document.createElement('dd'); dd.textContent = v;
      const b = document.createElement('button'); b.type = 'button'; b.className = 'link'; b.textContent = L.copy;
      b.addEventListener('click', () => copy(v));
      return [dt, dd, b];
    }));
    $('shadesBox').hidden = !cur;
    $('shadesLabel').textContent = L.shades;
    $('shades').replaceChildren(...(cur ? shades(cur) : []).map((c, i) => {
      const h = hex(c);
      const b = document.createElement('button'); b.type = 'button'; b.style.background = h; b.title = h;
      b.setAttribute('aria-label', L.copy + ' ' + h);
      if (i === 2) b.className = 'here';
      const sp = document.createElement('span'); sp.textContent = h;
      sp.style.color = lum(c) > 0.35 ? '#0b1a4a' : '#fff';
      b.append(sp);
      b.addEventListener('click', () => copy(h));
      return b;
    }));
    $('contrast').hidden = !cur;
    if (cur) {
      const L1 = lum(cur), fmt = (r) => S.num(r, ui.lang, 1) + ':1';
      const w = ratio(L1, 1), b = ratio(L1, 0);
      $('onWhite').style.color = $('onBlack').style.color = hex(cur);
      $('onWhite').style.background = '#fff';
      $('onBlack').style.background = '#000';
      $('onWhite').title = fmt(w); $('onBlack').title = fmt(b);
      $('contrastText').textContent = L.contrast(fmt(w), fmt(b));
    }
    $('recentBox').hidden = !ui.recent.length;
    $('recent').replaceChildren(...ui.recent.map((h) => {
      const b = document.createElement('button'); b.type = 'button'; b.style.background = h; b.title = h; b.setAttribute('aria-label', h);
      b.setAttribute('aria-pressed', String(!!cur && hex(cur) === h));
      b.addEventListener('click', () => { cur = fromHex(h); paint(); });
      return b;
    }));
  }

  function got(c) {
    cur = c;
    const h = hex(c);
    ui.recent = [h, ...ui.recent.filter((x) => x !== h)].slice(0, 12);
    store(); paint();
    copy(h);
  }

  $('pick').addEventListener('click', () => {
    $('error').hidden = true;
    S.call('grab_start', { delayMs: 0, mode: 'color' }).catch(() => { $('error').textContent = t().fail; $('error').hidden = false; });
  });
  $('lang').addEventListener('click', () => { ui.lang = ui.lang === 'el' ? 'en' : 'el'; store(); paint(); });
  if (S.T) S.T.event.listen('picked', (e) => { const p = e.payload || {}; got([p.r | 0, p.g | 0, p.b | 0]); });

  S.load().then((s) => {
    if (s.lang === 'el' || s.lang === 'en') ui.lang = s.lang;
    if (Array.isArray(s.recent)) ui.recent = s.recent.filter((h) => /^#[0-9A-F]{6}$/.test(h)).slice(0, 12);
    if (!S.T && location.search.includes('demo')) {
      ui.recent = ['#1F4FD8', '#F2E94E', '#0B1A4A', '#E4572E', '#29A36A', '#F5F5F0', '#8E44AD'];
      cur = [31, 79, 216];
    }
    paint();
  });
}
