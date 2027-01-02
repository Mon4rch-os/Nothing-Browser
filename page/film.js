/* Runs in the page you are looking at, only while pages are see-through: says where its videos are, so they can stay solid.
   Answers when that changes. Nothing is sent anywhere; the browser asks and gets a list of rectangles. */
((was) => {
  const W = window, D = document, KEY = "__nb";
  let S = W[KEY]; if (!S) { S = {}; try { Object.defineProperty(W, KEY, { value: S, enumerable: false, configurable: true }); } catch { return "[]"; } }
  if (!S.film) {
    const PLAYER = /^https:\/\/([\w-]+\.)*(youtube(-nocookie)?\.com\/embed|player\.vimeo\.com|player\.twitch\.tv|clips\.twitch\.tv\/embed|(geo\.)?dailymotion\.com|streamable\.com|player\.bilibili\.com|rumble\.com\/embed|open\.spotify\.com\/embed)/;
    let sig = "", wait = null, raf = 0, left = 0;
    const read = () => {
      const out = [], w = innerWidth, h = innerHeight, k = devicePixelRatio;
      for (const e of D.querySelectorAll("video,iframe")) {
        if (e.tagName === "VIDEO" ? e.readyState < 2 || !e.videoWidth : !PLAYER.test(e.src)) continue;
        let b = e.getBoundingClientRect(), l = Math.max(b.left, 0), t = Math.max(b.top, 0), r = Math.min(b.right, w), o = Math.min(b.bottom, h), rad = 0;
        if (b.width < 120 || b.height < 60 || r - l < 24 || o - t < 24) continue;
        if (e.checkVisibility && !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
        // what the page cuts off around it is not part of the picture
        for (let p = e, n = 0; p && p !== D.body && n < 14; p = p.parentElement, n++) {
          const s = getComputedStyle(p); if (p !== e && s.overflowX === "visible" && s.overflowY === "visible") continue;
          if (p !== e) { const c = p.getBoundingClientRect(); l = Math.max(l, c.left); t = Math.max(t, c.top); r = Math.min(r, c.right); o = Math.min(o, c.bottom); }
          const q = p === e ? b : p.getBoundingClientRect(); if (Math.abs(q.width - b.width) < 6) rad = Math.max(rad, parseFloat(s.borderTopLeftRadius) || 0);
        }
        if (r - l < 24 || o - t < 24) continue;
        out.push([Math.round(l * k), Math.round(t * k), Math.round((r - l) * k), Math.round((o - t) * k), // a protected film may not be copied: the whole page turns solid instead
          e.mediaKeys ? -1 : Math.round(Math.min(rad, 60) * k)]);
        if (out.length > 5) break;
      }
      return JSON.stringify(out);
    };
    const look = () => { let n = "[]"; try { n = read(); } catch { /* a page in between */ } if (n !== sig) { sig = n; const f = wait; wait = null; f?.(n); } };
    const step = () => { raf = 0; look(); if (--left > 0) raf = requestAnimationFrame(step); };
    const soon = () => { left = 24; if (!raf) raf = requestAnimationFrame(step); };
    for (const e of ["scroll", "playing", "loadeddata", "emptied", "transitionend", "fullscreenchange", "click", "yt-navigate-finish"]) D.addEventListener(e, soon, { capture: true, passive: true });
    addEventListener("resize", soon, { passive: true });
    setInterval(() => { if (!D.hidden) look(); }, 600);
    S.film = (was) => new Promise((ok) => { look(); if (sig !== was) return ok(sig); wait?.(sig); wait = ok; setTimeout(() => { if (wait === ok) { wait = null; ok(sig); } }, 25000); });
  }
  return S.film(was);
})
