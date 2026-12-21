// Soffitta Clean text: sort lines, drop repeated lines, find and replace. No DOM, shared with
// orOS (Claude/Κοινό/shared/soffitta-oros/lines-core.js). MIT, Christos Koulaxizis.
//
//   LinesCore.sortLines(text, lang?)  lines A→Z (Greek and other letters in their own order,
//                                     2 before 10), empty lines dropped
//   LinesCore.noRepeats(text)         each line once, where it first appears (case and the spaces
//                                     around it do not count); empty lines stay
//   LinesCore.count(text, find)       how many times `find` is in the text (any case)
//   LinesCore.replaceAll(text, find, by) → { text, n }   plain text, any case
(function (root) {
  'use strict';
  function nl(s) { return String(s == null ? '' : s).replace(/\r\n?/g, '\n'); }
  function sortLines(s, lang) {
    var coll = new Intl.Collator(lang || undefined, { numeric: true, sensitivity: 'base' });
    return nl(s).split('\n').filter(function (l) { return l.trim() !== ''; }).sort(coll.compare).join('\n');
  }
  function noRepeats(s) {
    var seen = Object.create(null);
    return nl(s).split('\n').filter(function (l) {
      var k = l.trim().toLocaleLowerCase();
      if (k === '') return true;
      if (seen[k]) return false;
      seen[k] = true;
      return true;
    }).join('\n');
  }
  function escape(s) { return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'); }
  function count(s, find) {
    if (!find) return 0;
    var m = nl(s).match(new RegExp(escape(nl(find)), 'giu'));
    return m ? m.length : 0;
  }
  function replaceAll(s, find, by) {
    if (!find) return { text: nl(s), n: 0 };
    var n = 0;
    var text = nl(s).replace(new RegExp(escape(nl(find)), 'giu'), function () { n++; return nl(by); });
    return { text: text, n: n };
  }
  var api = { sortLines: sortLines, noRepeats: noRepeats, count: count, replaceAll: replaceAll };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.LinesCore = api;
})(typeof window !== 'undefined' ? window : globalThis);
