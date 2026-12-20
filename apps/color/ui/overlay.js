// The frozen screen: pick a colour (mode=color) or drag a rectangle (mode=snap).
{
  const T = window.__TAURI__;
  const call = (cmd, args) => T.core.invoke(cmd, args);
  const q = new URLSearchParams(location.search);
  const mode = q.get('mode') === 'color' ? 'color' : 'snap';
  const el = (navigator.language || '').toLowerCase().startsWith('el') || q.get('lang') === 'el';
  const HINT = {
    color: el ? 'Κλικ ή Enter για να πάρεις το χρώμα · Βελάκια: ένα pixel τη φορά · Esc για ακύρωση' : 'Click or Enter to take the colour · Arrow keys: one pixel at a time · Esc to cancel',
    snap: el ? 'Σύρε για να διαλέξεις περιοχή · Κλικ για όλη την οθόνη · Esc για ακύρωση' : 'Drag to choose an area · Click for the whole screen · Esc to cancel'
  };
  const frame = document.getElementById('frame');
  const shade = document.getElementById('shade');
  const lens = document.getElementById('lens');
  const tag = document.getElementById('tag');
  document.getElementById('hint').textContent = HINT[mode];
  let W = 0, H = 0, px = null, drag = null, done = false;
  let last = null; // the pointer in window pixels, moved by the mouse or by the arrow keys

  const toImg = (e) => ({ x: Math.max(0, Math.min(W - 1, Math.floor(e.clientX * W / innerWidth))), y: Math.max(0, Math.min(H - 1, Math.floor(e.clientY * H / innerHeight))) });
  const hex = (r, g, b) => '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
  const at = (x, y) => { const i = (y * W + x) * 4; return [px[i], px[i + 1], px[i + 2]]; };

  function cancel() { if (!done) { done = true; call('grab_cancel').catch(() => {}); } }

  function place(node, e, w, h) {
    let x = e.clientX + 22, y = e.clientY + 22;
    if (x + w > innerWidth) x = e.clientX - w - 22;
    if (y + h > innerHeight) y = e.clientY - h - 22;
    node.style.left = x + 'px'; node.style.top = y + 'px';
  }

  function drawLens(e) {
    const p = toImg(e);
    const g = lens.getContext('2d');
    const n = 11, k = lens.width / n;
    g.imageSmoothingEnabled = false;
    g.fillStyle = '#000'; g.fillRect(0, 0, lens.width, lens.height);
    g.drawImage(frame, p.x - 5, p.y - 5, n, n, 0, 0, lens.width, lens.height);
    g.strokeStyle = '#fff'; g.lineWidth = 2; g.strokeRect(5 * k, 5 * k, k, k);
    g.strokeStyle = '#000'; g.lineWidth = 1; g.strokeRect(5 * k - 1, 5 * k - 1, k + 2, k + 2);
    lens.hidden = false; place(lens, e, 154, 154);
    const [r, gg, b] = at(p.x, p.y);
    tag.innerHTML = '';
    const sw = document.createElement('span'); sw.className = 'sw'; sw.style.background = hex(r, gg, b);
    tag.append(sw, document.createTextNode(hex(r, gg, b)));
    tag.hidden = false;
    const lx = parseFloat(lens.style.left), ly = parseFloat(lens.style.top);
    tag.style.left = lx + 'px'; tag.style.top = (ly + 160 > innerHeight - 30 ? ly - 34 : ly + 160) + 'px';
  }

  function rect(a, b) {
    return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(a.x - b.x) + 1, h: Math.abs(a.y - b.y) + 1 };
  }

  function drawShade(r) {
    const g = shade.getContext('2d');
    g.clearRect(0, 0, W, H);
    g.fillStyle = 'rgba(10,18,48,0.45)';
    g.fillRect(0, 0, W, H);
    if (!r) return;
    g.clearRect(r.x, r.y, r.w, r.h);
    g.strokeStyle = '#f2e94e'; g.lineWidth = Math.max(2, Math.round(W / innerWidth * 2));
    g.strokeRect(r.x + 0.5, r.y + 0.5, r.w - 1, r.h - 1);
  }

  function take(p) {
    if (done) return;
    done = true;
    const [r, g, b] = at(p.x, p.y);
    call('color_picked', { r, g, b }).catch(() => {});
  }

  // Colour mode: the arrow keys move one screen pixel (Shift: ten), Enter takes it.
  const KEYS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { cancel(); return; }
    if (mode !== 'color' || !px) return;
    if (!last) last = { clientX: innerWidth / 2, clientY: innerHeight / 2 };
    if (KEYS[e.key]) {
      e.preventDefault();
      const step = (e.shiftKey ? 10 : 1) * innerWidth / W;
      const [dx, dy] = KEYS[e.key];
      last = { clientX: Math.max(0, Math.min(innerWidth - 0.01, last.clientX + dx * step)), clientY: Math.max(0, Math.min(innerHeight - 0.01, last.clientY + dy * step)) };
      drawLens(last);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      take(toImg(last));
    }
  });
  addEventListener('contextmenu', (e) => { e.preventDefault(); cancel(); });
  addEventListener('blur', () => { /* stays until Esc or a choice */ });

  addEventListener('mousemove', (e) => {
    if (!px) return;
    if (mode === 'color') { last = { clientX: e.clientX, clientY: e.clientY }; drawLens(last); return; }
    if (drag) {
      const r = rect(drag, toImg(e));
      drawShade(r);
      tag.textContent = r.w + ' × ' + r.h; tag.hidden = false; place(tag, e, 110, 30);
    }
  });

  addEventListener('mousedown', (e) => {
    if (!px || e.button !== 0) return;
    if (mode === 'snap') { drag = toImg(e); drawShade(rect(drag, drag)); }
  });

  addEventListener('mouseup', (e) => {
    if (!px || e.button !== 0 || done) return;
    const p = toImg(e);
    if (mode === 'color') { take(p); return; }
    if (!drag) return;
    let r = rect(drag, p);
    drag = null;
    if (r.w < 6 || r.h < 6) r = { x: 0, y: 0, w: W, h: H };
    done = true;
    call('snap_crop', r).catch(() => {});
  });

  call('grab_frame').then((buf) => {
    const dv = new DataView(buf);
    W = dv.getUint32(0, true); H = dv.getUint32(4, true);
    px = new Uint8ClampedArray(buf, 8, W * H * 4);
    frame.width = shade.width = W; frame.height = shade.height = H;
    frame.getContext('2d').putImageData(new ImageData(px, W, H), 0, 0);
    if (mode === 'snap') drawShade(null);
    window.focus();
  }).catch(cancel);
}
