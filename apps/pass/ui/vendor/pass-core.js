/*
 * pass-core.js: strong random passwords, shared by Soffitta Password generator and orOS.
 * MIT, Christos Koulaxizis (soffitta.site). Plain browser JS, no dependencies.
 *
 *   PassCore.make({ length: 16, lower: true, upper: true, digits: true, symbols: true, plain: false })
 *     → a password with at least one character from every chosen set (crypto.getRandomValues,
 *       rejection sampling: every character of a set is equally likely).
 *   PassCore.bits(opts) → strength in bits (length × log2 of the pool).
 *   PassCore.grade(bits) → 'weak' | 'fair' | 'good' | 'strong'.
 *   `plain: true` leaves out characters that are easy to mix up (I l 1 | O 0 o and the like).
 */
(function (root) {
  'use strict';
  var SETS = {
    lower: 'abcdefghijklmnopqrstuvwxyz',
    upper: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ',
    digits: '0123456789',
    symbols: '!#$%&*+-=?@^_~.,:;()[]{}/'
  };
  var LOOKALIKE = 'Il1|O0o`\'"';
  var MIN = 4, MAX = 128;

  function cryptoObj() {
    var c = (typeof globalThis !== 'undefined' && globalThis.crypto) || root.crypto;
    if (!c || !c.getRandomValues) throw new Error('No secure random source');
    return c;
  }

  // A uniform whole number in [0, n), without modulo bias.
  function randInt(n) {
    if (n < 1 || n > 0x100000000) throw new RangeError('bad range');
    var c = cryptoObj();
    var limit = Math.floor(0x100000000 / n) * n;
    var buf = new Uint32Array(1);
    for (;;) {
      c.getRandomValues(buf);
      if (buf[0] < limit) return buf[0] % n;
    }
  }

  function chosen(opts) {
    var o = opts || {};
    var out = [];
    ['lower', 'upper', 'digits', 'symbols'].forEach(function (k) {
      if (o[k]) {
        var s = SETS[k];
        if (o.plain) s = s.split('').filter(function (ch) { return LOOKALIKE.indexOf(ch) < 0; }).join('');
        out.push(s);
      }
    });
    return out;
  }

  function clampLength(n) {
    n = Math.round(Number(n));
    if (!isFinite(n)) n = 16;
    return Math.min(MAX, Math.max(MIN, n));
  }

  function make(opts) {
    var sets = chosen(opts);
    if (!sets.length) sets = chosen({ lower: true, upper: true, digits: true, plain: opts && opts.plain });
    var length = Math.max(clampLength(opts && opts.length), sets.length);
    var pool = sets.join('');
    var chars = sets.map(function (s) { return s[randInt(s.length)]; });
    while (chars.length < length) chars.push(pool[randInt(pool.length)]);
    for (var i = chars.length - 1; i > 0; i--) {
      var j = randInt(i + 1);
      var t = chars[i]; chars[i] = chars[j]; chars[j] = t;
    }
    return chars.join('');
  }

  function bits(opts) {
    var sets = chosen(opts);
    var pool = sets.join('').length;
    if (!pool) return 0;
    return Math.floor(clampLength(opts && opts.length) * Math.log2(pool));
  }

  function grade(b) {
    if (b < 45) return 'weak';
    if (b < 65) return 'fair';
    if (b < 90) return 'good';
    return 'strong';
  }

  var PassCore = { SETS: SETS, MIN: MIN, MAX: MAX, make: make, bits: bits, grade: grade, randInt: randInt };
  if (typeof module !== 'undefined' && module.exports) module.exports = PassCore;
  else root.PassCore = PassCore;
})(typeof window !== 'undefined' ? window : this);
