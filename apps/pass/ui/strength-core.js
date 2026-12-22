// Soffitta: how strong is a password someone already has? A rough, local estimate in bits.
// Nothing is sent or stored. Shared with orOS (Claude/Κοινό/shared/soffitta-oros/strength-core.js).
// MIT, Christos Koulaxizis.
//
//   StrengthCore.check(password, words?) → { bits, grade, hints: ['common'|'short'|'pattern'|'words'|'one'] }
//   StrengthCore.pin(n) → a random PIN of n digits (4–12) that is not 1111, 1234, 9876 and the like.
//
// A character costs log2(pool) bits, where pool is the kinds of characters used; the third of three
// that repeat (aaa) or run on (abc, 123, qwe) costs 1 bit; a dictionary word (from the
// list given, 4+ letters) costs about 13 bits as a whole; a well-known password costs almost nothing.
(function (root) {
  'use strict';
  var COMMON = ('123456 123456789 12345678 12345 1234567 1234567890 111111 000000 123123 654321 666666 121212 112233 ' +
    '7777777 123321 password password1 passw0rd p@ssw0rd qwerty qwerty123 qwertyuiop asdfgh asdfghjkl zxcvbnm 1q2w3e4r ' +
    '1qaz2wsx abc123 iloveyou admin admin123 welcome letmein monkey dragon football baseball master sunshine princess ' +
    'shadow superman batman trustno1 starwars hello hello123 freedom whatever qazwsx michael charlie secret login ' +
    'agapi agapi123 kalimera kalinixta xristos giorgos maria eleni ellada hellas olympiakos panathinaikos paok aek ' +
    'asdasd zaq12wsx').split(' ');
  var ROWS = ['qwertyuiop', 'asdfghjkl', 'zxcvbnm', 'abcdefghijklmnopqrstuvwxyz', '01234567890', 'αβγδεζηθικλμνξοπρστυφχψω'];
  var LEET = { '0': 'o', '1': 'i', '3': 'e', '4': 'a', '5': 's', '7': 't', '@': 'a', '$': 's', '!': 'i' };

  function pool(s) {
    var n = 0;
    if (/[a-z]/.test(s)) n += 26;
    if (/[A-Z]/.test(s)) n += 26;
    if (/[0-9]/.test(s)) n += 10;
    if (/[!-\/:-@\[-`{-~ ]/.test(s)) n += 33;
    if (/[^\x00-\x7f]/.test(s)) n += 48;
    return Math.max(n, 10);
  }
  // b follows a on a keyboard row or in the alphabet / digits, either way
  function runs(a, b) {
    a = a.toLowerCase(); b = b.toLowerCase();
    return ROWS.some(function (r) {
      var i = r.indexOf(a), j = r.indexOf(b);
      return i >= 0 && j >= 0 && Math.abs(i - j) === 1;
    });
  }
  function unleet(s) { return s.toLowerCase().replace(/[0134579@$!]/g, function (c) { return LEET[c] || c; }); }

  function check(pw, words) {
    pw = String(pw || '');
    var chars = Array.from(pw);
    if (!chars.length) return { bits: 0, grade: 'weak', hints: [] };
    var hints = [];
    var plain = unleet(pw).replace(/[^a-zα-ω0-9]+$/, '');
    if (COMMON.indexOf(pw.toLowerCase()) >= 0 || COMMON.indexOf(plain) >= 0 || COMMON.indexOf(plain.replace(/\d+$/, '')) >= 0) {
      return { bits: 6, grade: 'weak', hints: ['common'] };
    }
    var dict = null;
    if (words && words.length) {
      dict = Object.create(null);
      for (var w = 0; w < words.length; w++) if (words[w].length >= 4) dict[words[w]] = true;
    }
    var per = Math.log2(pool(pw));
    var bits = 0, i = 0, pattern = false, usedWords = 0;
    var low = unleet(pw);
    while (i < chars.length) {
      // the longest dictionary word starting here (4–12 letters)
      var hit = 0;
      if (dict) for (var L = Math.min(12, chars.length - i); L >= 4; L--) { if (dict[low.substr(i, L)]) { hit = L; break; } }
      if (hit) { bits += Math.log2(words.length) + 1; usedWords++; i += hit; continue; }
      // the third of three in a row that repeat (aaa) or run on (abc, 123, qwe)
      var a = chars[i - 2], b = chars[i - 1], c = chars[i];
      if (i > 1 && ((a === b && b === c) || (runs(a, b) && runs(b, c) && a !== c))) { bits += 1; pattern = true; }
      else bits += per;
      i++;
    }
    // a year or a date at the end is easy to guess
    if (/(19|20)\d\d$/.test(pw)) { bits -= 7; pattern = true; }
    // the usual shape: Word, then numbers or a symbol at the end (Summer!2024)
    if (/^[A-ZΑ-Ω]?[a-zα-ωά-ώ]{3,}[^a-zA-Zα-ωΑ-Ωά-ώ]{1,6}$/.test(pw)) { bits *= 0.7; pattern = true; }
    bits = Math.max(1, Math.floor(bits));
    if (chars.length < 12) hints.push('short');
    if (pattern) hints.push('pattern');
    if (usedWords && usedWords < 4 && bits < 65) hints.push('words');
    if (pool(pw) <= 26) hints.push('one');
    return { bits: bits, grade: bits < 45 ? 'weak' : bits < 65 ? 'fair' : bits < 90 ? 'good' : 'strong', hints: hints };
  }

  function randInt(n) {
    var c = root.crypto, buf = new Uint32Array(1), limit = Math.floor(4294967296 / n) * n;
    for (;;) { c.getRandomValues(buf); if (buf[0] < limit) return buf[0] % n; }
  }
  // An easy-to-guess PIN: all one digit, a straight run (1234, 9876) or two digits repeated (1212).
  function guessable(p) {
    if (/^(\d)\1+$/.test(p)) return true;
    var up = true, down = true;
    for (var i = 1; i < p.length; i++) {
      if ((+p[i]) !== (+p[i - 1] + 1) % 10) up = false;
      if ((+p[i]) !== (+p[i - 1] + 9) % 10) down = false;
    }
    if (up || down) return true;
    return /^(\d\d)\1+$/.test(p) || /^(19|20)\d\d$/.test(p);
  }
  function pin(n) {
    n = Math.min(12, Math.max(4, Math.round(Number(n) || 4)));
    for (;;) {
      var s = '';
      for (var i = 0; i < n; i++) s += randInt(10);
      if (!guessable(s)) return s;
    }
  }

  var api = { check: check, pin: pin, guessable: guessable };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.StrengthCore = api;
})(typeof window !== 'undefined' ? window : globalThis);
