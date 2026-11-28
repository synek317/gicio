// What the clips show on top of gicio: a mouse pointer (headless Chrome draws none), a ring where it
// clicks, and captions. Nothing here takes pointer events.
(() => {
  const css = `
    #demo-cursor { position: fixed; left: 0; top: 0; width: 26px; height: 26px; z-index: 2147483647; pointer-events: none;
      transform: translate(-100px, -100px); transition: scale .08s; filter: drop-shadow(0 1px 2px rgba(0,0,0,.5)); }
    #demo-cursor.down { scale: .86; }
    .demo-ring { position: fixed; z-index: 2147483646; pointer-events: none; width: 34px; height: 34px; margin: -17px 0 0 -17px;
      border-radius: 50%; border: 2px solid #5aa9ff; animation: demo-ring .45s ease-out forwards; }
    @keyframes demo-ring { from { opacity: .9; scale: .3 } to { opacity: 0; scale: 1.4 } }
    #demo-caption { position: fixed; left: 50%; bottom: 46px; z-index: 2147483645; pointer-events: none; max-width: 70%;
      translate: -50% 0; padding: 12px 22px; border-radius: 12px; background: rgba(13,17,23,.92); color: #f0f3f6;
      border: 1px solid rgba(90,169,255,.55); box-shadow: 0 10px 30px rgba(0,0,0,.45);
      font: 600 19px/1.35 -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; text-align: center;
      opacity: 0; transition: opacity .3s, translate .3s; }
    #demo-caption.on { opacity: 1; translate: -50% -6px; }
    #demo-caption small { display: block; font-weight: 400; font-size: 15px; color: #9aa7b4; margin-top: 3px; }
  `;
  const arrow = `<svg viewBox="0 0 26 26" width="26" height="26"><path d="M3 2 L3 21 L8 16.5 L11.5 24 L14.5 22.6 L11 15.2 L17.5 15.2 Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/></svg>`;

  let pos = { x: -100, y: -100 };
  let gliding = false;

  function mount() {
    const style = document.createElement('style');
    style.textContent = css;
    document.head.append(style);
    const cursor = Object.assign(document.createElement('div'), { id: 'demo-cursor', innerHTML: arrow });
    const caption = Object.assign(document.createElement('div'), { id: 'demo-caption' });
    document.body.append(caption, cursor);

    // The tip of the arrow sits at the pointer.
    const place = (x, y) => {
      pos = { x, y };
      cursor.style.transform = `translate(${x - 3}px, ${y - 2}px)`;
    };
    const at = (e) => !gliding && place(e.clientX, e.clientY);
    window.addEventListener('mousemove', at, true);

    // The pointer glides on the page's own frames, not mouse events sent one by one, so it moves
    // as smoothly as the screen is drawn.
    window.__demoGlide = (x, y, ms) =>
      new Promise((done) => {
        const from = { ...pos };
        const start = performance.now();
        const ease = (t) => (t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2);
        gliding = true;
        const frame = (now) => {
          const t = Math.min(1, (now - start) / ms);
          place(from.x + (x - from.x) * ease(t), from.y + (y - from.y) * ease(t));
          if (t < 1) requestAnimationFrame(frame);
          else {
            gliding = false;
            done();
          }
        };
        requestAnimationFrame(frame);
      });
    window.addEventListener('mousedown', (e) => {
      at(e);
      cursor.classList.add('down');
      const ring = Object.assign(document.createElement('div'), { className: 'demo-ring' });
      Object.assign(ring.style, { left: `${e.clientX}px`, top: `${e.clientY}px` });
      document.body.append(ring);
      setTimeout(() => ring.remove(), 600);
    }, true);
    window.addEventListener('mouseup', () => cursor.classList.remove('down'), true);
  }

  const esc = (t) => t.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]);

  /** Shows a caption (with an optional smaller second line), or hides it with `null`. */
  window.__demoCaption = (text, detail = '') => {
    const el = document.getElementById('demo-caption');
    if (!text) return el.classList.remove('on');
    el.innerHTML = esc(text) + (detail ? `<small>${esc(detail)}</small>` : '');
    el.classList.add('on');
  };


  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', mount);
  else mount();
})();
