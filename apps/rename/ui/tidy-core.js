// Soffitta tidy-core.js (MIT): tidy file names. Shared with orOS through
// Claude/Κοινό/shared/soffitta-oros/, so both give the same names.
// tidyName(stem, { caseMode: 'keep' | 'lower' | 'title', dashes, noAccents, greeklish })
// works on the name without its extension; the caller keeps the extension.
(function (root) {
  // Greek → Latin letters (greeklish), close to ELOT 743 (same rules as Soffitta Clean text).
  function greeklish(s) {
    const ONE = { α: 'a', β: 'v', γ: 'g', δ: 'd', ε: 'e', ζ: 'z', η: 'i', θ: 'th', ι: 'i', κ: 'k', λ: 'l', μ: 'm', ν: 'n', ξ: 'x', ο: 'o', π: 'p', ρ: 'r', σ: 's', ς: 's', τ: 't', υ: 'y', φ: 'f', χ: 'ch', ψ: 'ps', ω: 'o' };
    const VOICELESS = 'θκξπσςτφχψ';
    // Accents go, the diaeresis stays for now (αϋ is "ay", αυ is "av").
    const src = String(s == null ? '' : s).normalize('NFD').replace(/[\u0301\u0342\u0313\u0314]/g, '').normalize('NFC');
    const low = src.toLowerCase();
    let out = '';
    for (let i = 0; i < src.length;) {
      const a = low[i], b = low[i + 1] || '', c = low[i + 2] || '';
      let lat = null, n = 1;
      if (a === 'ο' && b === 'υ') { lat = 'ou'; n = 2; }
      else if ((a === 'α' || a === 'ε' || a === 'η') && b === 'υ') { lat = ONE[a] + (c === '' || VOICELESS.includes(c) || !/\p{L}/u.test(c) ? 'f' : 'v'); n = 2; }
      else if (a === 'γ' && 'γκξχ'.includes(b) && b) { lat = { γ: 'ng', κ: 'gk', ξ: 'nx', χ: 'nch' }[b]; n = 2; }
      else if (a === 'ϊ' || a === 'ΐ') lat = 'i';
      else if (a === 'ϋ' || a === 'ΰ') lat = 'y';
      else if (ONE[a]) lat = ONE[a];
      if (lat === null) { out += src[i]; i += 1; continue; }
      const piece = src.slice(i, i + n);
      const up = piece[0] !== low[i];
      if (up) {
        // ΘΕΜΑ → THEMA, Θέμα → Thema: all capitals when the next letter is a capital too.
        const next = src[i + n] || '';
        const allUp = piece.length > 1 ? piece === piece.toUpperCase() && piece[1] !== low[i + 1] : next !== '' && next !== next.toLowerCase();
        lat = allUp ? lat.toUpperCase() : lat[0].toUpperCase() + lat.slice(1);
      }
      out += lat;
      i += n;
    }
    return out;
  }

  function noAccents(s) {
    return String(s).normalize('NFD').replace(/\p{M}/gu, '').normalize('NFC');
  }

  function titleCase(s, loc) {
    return s.toLocaleLowerCase(loc).replace(/(^|[\s\-_.(\[])(\p{L})/gu, (m, sep, ch) => sep + ch.toLocaleUpperCase(loc));
  }

  function tidyName(stem, o) {
    const opt = o || {};
    const loc = 'el-GR';
    let s = String(stem == null ? '' : stem);
    if (opt.greeklish) s = greeklish(s);
    else if (opt.noAccents) s = noAccents(s);
    if (opt.caseMode === 'lower') s = s.toLocaleLowerCase(loc);
    else if (opt.caseMode === 'title') s = titleCase(s, loc);
    if (opt.dashes) s = s.replace(/[\s_]+/g, '-').replace(/-{2,}/g, '-').replace(/^-+|-+$/g, '');
    else s = s.replace(/\s{2,}/g, ' ');
    return s.trim();
  }

  root.SoffittaTidy = { tidyName, greeklish, noAccents };
})(typeof window !== 'undefined' ? window : globalThis);
