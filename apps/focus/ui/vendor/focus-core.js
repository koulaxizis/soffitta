/*
 * focus-core.js: a focus timer (Pomodoro-style) as plain state, shared by Soffitta Focus timer
 * and orOS. MIT, Christos Koulaxizis (soffitta.site). No timers inside: the caller passes `now`
 * (ms) and calls tick() about once a second, so it stays right after sleep or a busy machine.
 *
 *   const o = { focus: 25, short: 5, long: 15, every: 4, auto: false }   // minutes
 *   let s = FocusCore.create(o)
 *   FocusCore.start(s, now); FocusCore.pause(s, now); FocusCore.left(s, now) → ms
 *   FocusCore.tick(s, now, o) → the phase that just ended ('focus' | 'short' | 'long') or null
 *   FocusCore.skip(s, o); FocusCore.reset(o) → a new state
 *   s.phase: 'focus' | 'short' | 'long'; s.done: focus parts finished; s.running
 */
(function (root) {
  'use strict';
  var MIN = 60000;
  var LIMITS = { focus: [1, 180], short: [1, 60], long: [1, 120], every: [2, 12] };

  function clean(o) {
    var out = {};
    Object.keys(LIMITS).forEach(function (k) {
      var v = Math.round(Number(o && o[k]));
      var d = { focus: 25, short: 5, long: 15, every: 4 }[k];
      out[k] = isFinite(v) ? Math.min(LIMITS[k][1], Math.max(LIMITS[k][0], v)) : d;
    });
    out.auto = !!(o && o.auto);
    return out;
  }

  function length(phase, o) { return clean(o)[phase] * MIN; }

  function create(o) { return { phase: 'focus', done: 0, left: length('focus', o), endsAt: 0, running: false }; }

  function left(s, now) { return s.running ? Math.max(0, s.endsAt - now) : s.left; }

  function start(s, now) {
    if (s.running) return s;
    s.endsAt = now + s.left;
    s.running = true;
    return s;
  }

  function pause(s, now) {
    if (!s.running) return s;
    s.left = Math.max(0, s.endsAt - now);
    s.running = false;
    return s;
  }

  // Moves to the next part, stopped.
  function skip(s, o) {
    var c = clean(o);
    if (s.phase === 'focus') {
      s.done += 1;
      s.phase = s.done % c.every === 0 ? 'long' : 'short';
    } else {
      s.phase = 'focus';
    }
    s.left = length(s.phase, c);
    s.running = false;
    s.endsAt = 0;
    return s;
  }

  function tick(s, now, o) {
    if (!s.running || now < s.endsAt) return null;
    var ended = s.phase;
    skip(s, o);
    if (clean(o).auto) start(s, now);
    return ended;
  }

  function reset(o) { return create(o); }

  // How many dots of the round are filled (0..every).
  function round(s, o) {
    var every = clean(o).every;
    var n = s.done % every;
    if (n === 0 && s.done > 0 && s.phase === 'long') n = every;
    return { filled: n, of: every };
  }

  var FocusCore = { MIN: MIN, clean: clean, length: length, create: create, left: left, start: start, pause: pause, skip: skip, tick: tick, reset: reset, round: round };
  if (typeof module !== 'undefined' && module.exports) module.exports = FocusCore;
  else root.FocusCore = FocusCore;
})(typeof window !== 'undefined' ? window : this);
