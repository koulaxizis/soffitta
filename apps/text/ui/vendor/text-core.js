/*
 * text-core.js: tidy pasted text, shared by Soffitta Clean text and orOS.
 * MIT, Christos Koulaxizis (soffitta.site). Plain browser JS, no dependencies. Greek-aware.
 *
 *   TextCore.spaces(s)      one space between words, no spaces at line ends, at most one empty
 *                           line in a row; tabs, no-break and zero-width spaces cleaned up
 *   TextCore.joinLines(s)   joins lines broken inside a paragraph (copied from PDFs, emails);
 *                           empty lines stay as paragraph breaks; "exam-\nple" → "example"
 *   TextCore.noEmptyLines(s)
 *   TextCore.upper(s)       capitals; Greek capitals lose their accents (ά → Α, ΐ → Ϊ), as Greek
 *                           typesetting writes them
 *   TextCore.lower(s), TextCore.title(s), TextCore.sentence(s)
 *   TextCore.noAccents(s)   removes accents and other marks (ά → α, é → e)
 *   TextCore.counts(s)      { chars, words, lines }
 */
(function (root) {
  'use strict';
  var ZW = /[\u200B-\u200D\u2060\uFEFF]/g;
  var SP = /[ \t\u00A0\u2000-\u200A\u202F\u205F\u3000]+/g;
  var LETTER = /[\p{L}\p{N}]/u;

  function nl(s) { return String(s == null ? '' : s).replace(/\r\n?/g, '\n'); }

  function spaces(s) {
    return nl(s).replace(ZW, '').split('\n')
      .map(function (line) { return line.replace(SP, ' ').trim(); })
      .join('\n')
      .replace(/\n{3,}/g, '\n\n')
      .replace(/^\n+|\n+$/g, '');
  }

  function joinLines(s) {
    return nl(s).split(/\n[ \t]*\n/).map(function (para) {
      return para.split('\n').map(function (l) { return l.trim(); }).filter(Boolean)
        .reduce(function (acc, line) {
          if (!acc) return line;
          if (/[\p{Ll}]-$/u.test(acc) && /^[\p{Ll}]/u.test(line)) return acc.slice(0, -1) + line;
          return acc + ' ' + line;
        }, '');
    }).filter(function (p) { return p !== ''; }).join('\n\n');
  }

  function noEmptyLines(s) {
    return nl(s).split('\n').filter(function (l) { return l.trim() !== ''; }).join('\n');
  }

  // Greek capitals carry no accents; the diaeresis stays (ΐ → Ϊ, ΰ → Ϋ).
  function greekCaps(s) {
    return s.normalize('NFD')
      .replace(/([\u0391-\u03A9\u03AA\u03AB])\u0301/g, '$1')
      .replace(/([\u0391-\u03A9])\u0308\u0301/g, '$1\u0308')
      .replace(/([\u0391-\u03A9])\u0301\u0308/g, '$1\u0308')
      .normalize('NFC');
  }

  function upper(s) { return greekCaps(nl(s).toUpperCase()); }
  function lower(s) { return nl(s).toLowerCase(); }

  function capFirst(word) {
    var m = word.match(LETTER);
    if (!m) return word;
    var i = m.index;
    return word.slice(0, i) + word.charAt(i).toUpperCase() + word.slice(i + 1);
  }

  function title(s) {
    return nl(s).toLowerCase().split(/(\s+)/).map(function (w) { return /\s/.test(w) ? w : capFirst(w); }).join('');
  }

  // Lower case, then a capital at the start of every sentence and line.
  function sentence(s) {
    var t = nl(s).toLowerCase();
    var out = '', start = true;
    for (var i = 0; i < t.length; i++) {
      var ch = t[i];
      if (start && LETTER.test(ch)) { out += ch.toUpperCase(); start = false; continue; }
      out += ch;
      if (ch === '.' || ch === '!' || ch === '?' || ch === '\u037E' || ch === '\n') start = true;
    }
    return out;
  }

  function noAccents(s) { return nl(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '').normalize('NFC'); }

  function counts(s) {
    var t = nl(s);
    var words = t.split(/\s+/).filter(function (w) { return LETTER.test(w); }).length;
    return { chars: Array.from(t).length, words: words, lines: t === '' ? 0 : t.split('\n').length };
  }

  var TextCore = { spaces: spaces, joinLines: joinLines, noEmptyLines: noEmptyLines, upper: upper, lower: lower, title: title, sentence: sentence, noAccents: noAccents, counts: counts };
  if (typeof module !== 'undefined' && module.exports) module.exports = TextCore;
  else root.TextCore = TextCore;
})(typeof window !== 'undefined' ? window : this);
