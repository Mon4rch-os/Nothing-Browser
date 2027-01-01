/* Runs inside web pages. Clears their backgrounds so the glass shows through, keeps text readable on it,
   and makes pages flow. The app calls this with a config; calling it again updates or undoes everything.
   C: { g: css for every frame, on, css: hand-made style or "", smart, guard, frost, veil, fluid, dark, ms } */
(function (C) {
  "use strict";
  const W = window, D = document, KEY = "__nb";
  let S = W[KEY];
  if (!S) { S = {}; try { Object.defineProperty(W, KEY, { value: S, enumerable: false, configurable: true }); } catch { return; } }
  // at start-up a copy made before the styles were loaded can run after the newer one: the newer one stays
  if (S.v > C.v || (C.k && S.k === C.k)) return; S.k = C.k; S.v = C.v;
  S.stop?.(); S.stop = null;
  const put = (name, css) => {
    try {
      const had = S[name], others = D.adoptedStyleSheets.filter((x) => x !== had);
      if (!css) { if (had) D.adoptedStyleSheets = others; S[name] = null; return; }
      const sh = had || new CSSStyleSheet(); sh.replaceSync(css); S[name] = sh; D.adoptedStyleSheets = [...others, sh];
    } catch { /* not a normal document */ }
  };
  put("base", C.g);
  let top = true; try { top = W.top === W; } catch { top = false; }
  if (!top || !/^https?:$/.test(location.protocol)) return;

  /* ---------- flow ---------- */
  const ms = C.ms;
  put("flow", C.fluid && ms ? `:where(a,button,input,textarea,select,summary,[role="button"],[role="tab"],[role="menuitem"]){transition:color ${ms * .18}s,background-color ${ms * .18}s,border-color ${ms * .18}s,box-shadow ${ms * .18}s,opacity ${ms * .18}s}` : "");
  if (C.fluid && ms && !S.faded) put("fade", `@keyframes nbzIn{from{opacity:0}}html{animation:nbzIn ${ms * .3}s cubic-bezier(.2,.7,.2,1)}`);
  S.faded = true;
  const glide = (e) => { const a = e.target.closest?.('a[href*="#"]'); if (!a || a.pathname !== location.pathname || a.host !== location.host || a.hash.length < 2) return; const r = D.documentElement; r.style.scrollBehavior = "smooth"; setTimeout(() => (r.style.scrollBehavior = ""), 900); };
  if (C.fluid && ms) D.addEventListener("click", glide, true);
  const undo = [() => D.removeEventListener("click", glide, true)];
  S.stop = () => undo.forEach((f) => f());

  put("site", C.on ? C.css : "");
  if (!C.on || (!C.css && !C.smart)) { put("glass", ""); put("root", ""); clearMarks(); return; }

  /* ---------- colour reading (any CSS colour, via a 1px canvas) ---------- */
  const cx = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true }), seen = new Map();
  const rgba = (c) => { let v = seen.get(c); if (!v) { cx.clearRect(0, 0, 1, 1); cx.fillStyle = "#000"; cx.fillStyle = c; cx.fillRect(0, 0, 1, 1); const p = cx.getImageData(0, 0, 1, 1).data; v = [p[0], p[1], p[2], p[3] / 255]; if (seen.size > 800) seen.clear(); seen.set(c, v); } return v; };
  const lum = (c) => (.2126 * c[0] + .7152 * c[1] + .0722 * c[2]) / 255, sat = (c) => Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2]);
  const NONE = "rgba(0, 0, 0, 0)";
  function clearMarks() { S.tried = new WeakSet(); S.a = 0; for (const e of D.querySelectorAll("[data-nbz]")) { if (e.dataset.nbz === "p") e.style.removeProperty("background-color"); e.removeAttribute("data-nbz"); e.style.removeProperty("--nbz"); } }

  /* ---------- the root: see-through, with a veil only where the text needs one ---------- */
  const root = (c) => put("root", `:is(#nbz#nbz,html:root){background:${c}!important;transition:background-color ${ms * .35}s}`);
  // text that sits on its own solid background looks after itself
  const own = (el) => { for (let e = el, n = 0; e && e !== D.body && e !== D.documentElement && n < 14; e = e.parentElement, n++) { if (e.dataset?.nbz === "x") continue; if (e.dataset?.nbz === "p") return true; const s = getComputedStyle(e); if (s.backgroundImage !== "none" || (s.backgroundColor !== NONE && rgba(s.backgroundColor)[3] > .6)) return true; } return false; };
  function guard() {
    if (!D.body) return;
    const L = [], E = [], H = innerHeight, t0 = performance.now(); let n = 0;
    for (const e of D.querySelectorAll("p,h1,h2,h3,li,a,span,td,label,yt-formatted-string,div")) {
      if (++n > 2500 || L.length > 70 || ((n & 15) === 0 && performance.now() - t0 > 14)) break;
      let t = false; for (const k of e.childNodes) if (k.nodeType === 3 && k.data.trim().length > 2) { t = true; break; }
      if (!t) continue; const b = e.getBoundingClientRect(); if (b.width < 4 || b.bottom < 0 || b.top > H) continue;
      const c = rgba(getComputedStyle(e).color); if (c[3] < .3 || sat(c) > 90 || own(e)) continue; L.push(lum(c)); E.push([e, lum(c)]);
    }
    if (!L.length) L.push(lum(rgba(getComputedStyle(D.body).color)));
    L.sort((a, b) => a - b); const m = L[L.length >> 1], ink = m < .5;
    // the page changed between dark and light text (a theme switch, or an extension like Dark Reader): start over
    if (S.ink != null && S.ink !== ink && (S.flips = (S.flips || 0) + 1) < 20) { S.ink = ink; clearMarks(); S.page = null; whole = true; return work(); } S.ink = ink;
    const col = S.page && Math.abs(lum(S.page) - m) > .4 ? S.page : m < .5 ? [250, 250, 250] : [16, 16, 16];
    // the veil is just strong enough to keep the usual text readable over the least helpful glass there could be
    S.col = col; const p = lum(col), side = Math.sign(p - m) || 1, full = (p - m) * side, want = Math.min(.5, full * .85);
    const need = (t, w) => { const h = (C.back[side > 0 ? 0 : 1] - t) * side, f = (p - t) * side; return h < w && f > w ? (w - h) / (f - h) : 0; };
    // quieter text (dates, captions) gets a say too, just a smaller one
    const quiet = L[Math.floor((L.length - 1) * (side > 0 ? .8 : .2))];
    const a = Math.max(C.veil, C.guard ? Math.min(.92, Math.max(need(m, want), need(quiet, .25))) : 0, S.a || 0); S.a = a; // never thins out again while you read, so the page doesn't flicker
    root(a > .005 ? `rgba(${col[0]},${col[1]},${col[2]},${+a.toFixed(3)})` : "transparent");
    if (C.css && C.guard) { const lo = C.back[0] * (1 - a) + p * a, hi = C.back[1] * (1 - a) + p * a; rescue(E.filter(([e, l]) => !S.tried.has(e) && (l > .5 ? l - hi < .28 : lo - l < .12)).map((x) => x[0])); bars(); }
  }
  // a hand-made style can clear a section whose text only worked on its own colour: give that section its colour back, thinned
  function rescue(list) {
    if (!list.length) return; const still = new CSSStyleSheet(); still.replaceSync(":is(#nbz#nbz,*){transition:none!important}");
    const before = [...D.adoptedStyleSheets], found = new Map();
    D.adoptedStyleSheets = [...before.filter((x) => x !== S.site), still];
    try {
    for (const e of list) {
      S.tried.add(e); const t = lum(rgba(getComputedStyle(e).color));
      for (let x = e, n = 0; x && x !== D.body && x !== D.documentElement && n < 14; x = x.parentElement, n++) { const s = getComputedStyle(x), c = rgba(s.backgroundColor); if (c[3] > .5 || s.backgroundImage !== "none") { const bg = c[3] > .5 ? c : t > .5 ? [20, 20, 20] : [250, 250, 250]; if (Math.abs(lum(bg) - t) > .25) found.set(x, `rgb(${bg[0]},${bg[1]},${bg[2]})`); break; } }
    }
    D.adoptedStyleSheets = [...before, still];
    for (const [x, c] of found) { if (x.hasAttribute("data-nbz")) continue; x.setAttribute("data-nbz", "p"); x.style.setProperty("--nbz", c); x.style.setProperty("background-color", "color-mix(in srgb,var(--nbz) 80%,transparent)", "important"); }
    void D.body.offsetHeight;
    } finally { D.adoptedStyleSheets = before; }
  }
  // hand-made styles leave bars clear, so what scrolls under them would show through: those firm up as well
  function bars() {
    const w = innerWidth, h = innerHeight;
    for (const fx of [.12, .5, .88]) for (const at of D.elementsFromPoint(w * fx, 14)) for (let x = at, n = 0; x && x !== D.body && x !== D.documentElement && n < 12; x = x.parentElement, n++) {
      const s = getComputedStyle(x); if (s.position !== "fixed" && s.position !== "sticky") continue;
      const b = x.getBoundingClientRect(); if (b.width < w * .4 || b.height > h * .3 || b.height < 20 || x.hasAttribute("data-nbz") || x.parentElement?.closest('[data-nbz="b"]')) break;
      const ink = [...x.querySelectorAll("a,button,span,h1,yt-icon")].slice(0, 60).map((e) => rgba(getComputedStyle(e).color)).filter((q) => q[3] > .5 && sat(q) < 60).map(lum).sort((p, q) => p - q), dark = ink.length ? ink[ink.length >> 1] > .5 : lum(S.col || [250, 250, 250]) < .5;
      const c = S.col && lum(S.col) < .5 === dark ? S.col : dark ? [20, 20, 20] : [250, 250, 250]; x.style.setProperty("--nbz", `rgb(${c[0]},${c[1]},${c[2]})`); x.setAttribute("data-nbz", "b"); break;
    }
  }

  /* ---------- sites nobody has styled: find the backgrounds and thin them out ---------- */
  const SKIP = /^(BUTTON|INPUT|TEXTAREA|SELECT|OPTION|CODE|KBD|MARK|IMG|VIDEO|CANVAS|IFRAME|PICTURE|EMBED|OBJECT|SCRIPT|STYLE|HEAD|LINK|META|svg|path)$/;
  function look(el, vw, vh) {
    if (el.hasAttribute("data-nbz") || SKIP.test(el.tagName) || el.ownerSVGElement) return null;
    const s = getComputedStyle(el), bg = s.backgroundColor; if (bg === NONE || s.backgroundImage !== "none") return null;
    const c = rgba(bg); if (c[3] < .1) return null;
    const r = el.getBoundingClientRect(); if (r.width < 24 || r.height < 12) return null;
    const isRoot = el === D.body || el === D.documentElement;
    if (isRoot) { if (c[3] > .5 && (el === D.body || !S.page)) S.page = c; return ["x", bg]; }
    const base = S.page || [255, 255, 255], near = Math.abs(lum(c) - lum(base)) < .2 && sat(c) < 46; if (!near) return null;
    const over = s.position === "fixed" || s.position === "sticky", pop = over || (s.position === "absolute" && +s.zIndex > 0) || /dialog|menu|listbox/.test(el.getAttribute("role") || "");
    if (over && r.width >= vw * .4 && r.height < vh * .5) return [C.frost ? "f" : "s", bg];
    if (over && r.height > vh * .6 && r.width < vw * .4) return ["t", bg]; // a side column: nothing slides under it
    if (pop && r.width < vw * .9) return [C.frost ? "m" : "s", bg];
    const same = Math.abs(c[0] - base[0]) + Math.abs(c[1] - base[1]) + Math.abs(c[2] - base[2]) < 15;
    if (same || (r.width >= vw * .55 && r.height >= vh * .3)) return ["x", bg];
    return r.width >= 110 && r.height >= 40 ? ["t", bg] : null;
  }
  const now = () => performance.now(), busy = () => { try { return !!navigator.scheduling?.isInputPending?.(); } catch { return false; } };
  let job = 0, running = false, cost = 0; undo.push(() => { job++; });
  // one slice of the search, then the page gets its turn: clicks and typing never wait for us
  function scan(list, done) {
    const mine = ++job; let i = 0, n = 0; running = true;
    const slice = () => {
      if (mine !== job) return; const t0 = now(), vw = innerWidth, vh = innerHeight, hits = [], room = i ? 7 : 16;
      while (i < list.length && n < 7000) { const el = list[i++]; if (el.nodeType !== 1 || !el.isConnected) continue; const h = look(el, vw, vh); if (h) hits.push([el, h]); if ((++n & 31) === 0 && (now() - t0 > room || busy())) break; }
      write(hits); cost += now() - t0;
      if (i < list.length && n < 7000) setTimeout(slice, 12); else { running = false; done(); }
    };
    slice();
  }
  function write(hits) {
    // write after reading everything, so the page is only laid out once
    for (const [el, [k, bg]] of hits) {
      let kind = k;
      // a blurred box would trap fixed things inside it, so those are only tinted
      if (k === "m") { let i = 0; for (const x of el.getElementsByTagName("*")) { if (++i > 250) break; if (getComputedStyle(x).position === "fixed") { kind = "s"; break; } } }
      el.style.setProperty("--nbz", bg); el.setAttribute("data-nbz", kind);
    }
  }
  const all = () => [D.documentElement, ...D.getElementsByTagName("*")];
  const T = `transition:background-color ${ms * .35}s`;
  if (C.css) { put("glass", C.frost ? `:is(#nbz#nbz,[data-nbz="b"]){${T}}:is(#nbz#nbz,html[data-nbzdown] [data-nbz="b"]){background-color:color-mix(in srgb,var(--nbz) 94%,transparent)!important}` : ""); clearMarks(); } else put("glass", `:is(#nbz#nbz,[data-nbz="x"]){background-color:transparent!important;${T}}:is(#nbz#nbz,[data-nbz="t"]){background-color:color-mix(in srgb,var(--nbz) 38%,transparent)!important;${T}}:is(#nbz#nbz,[data-nbz="s"]){background-color:color-mix(in srgb,var(--nbz) 90%,transparent)!important}:is(#nbz#nbz,[data-nbz="m"]){background-color:color-mix(in srgb,var(--nbz) 93%,transparent)!important;backdrop-filter:blur(22px) saturate(1.5)!important}:is(#nbz#nbz,[data-nbz="f"]){background-color:color-mix(in srgb,var(--nbz) 12%,transparent)!important;${T}}:is(#nbz#nbz,html[data-nbzdown] [data-nbz="f"]){background-color:color-mix(in srgb,var(--nbz) 94%,transparent)!important}`);
  if (C.css) root("transparent");

  var timer = 0, fresh = new Set(), whole = true;
  const work = () => {
    timer = 0; if (!D.body) return later(30); if (running && !whole) return later(150); cost = 0;
    const end = () => { const t0 = now(); guard(); cost += now() - t0; };
    if (C.css) { whole = false; fresh.clear(); return end(); }
    let l; if (whole) l = all(); else { const u = new Set(); for (const e of fresh) if (e.isConnected && u.size < 6000) { u.add(e); for (const x of e.getElementsByTagName("*")) u.add(x); } l = [...u]; }
    whole = false; fresh.clear(); scan(l, end);
  };
  // the more a page costs us, the longer we leave it alone
  const later = (t) => { if (!timer) timer = setTimeout(() => (W.requestIdleCallback ? requestIdleCallback(work, { timeout: 600 }) : work()), Math.max(t, Math.min(4000, cost * 8))); };
  const mo = new MutationObserver((ms_) => {
    let any = false; const sheet = (e) => /^(STYLE|LINK)$/.test(e.tagName);
    for (const m of ms_) {
      if (m.type === "childList" && ([...m.removedNodes].some(sheet) || [...m.addedNodes].some(sheet))) later(350);
      if (m.type === "attributes") { if (m.target !== D.body && m.target !== D.documentElement) continue; clearMarks(); S.page = null; whole = any = true; }
      else for (const e of m.addedNodes) if (e.nodeType === 1 && !SKIP.test(e.tagName)) { any = true; if (fresh.size < 400) fresh.add(e); else whole = true; }
    }
    if (any) later(whole ? 60 : 280);
  });
  // Chromium lays a blur over see-through pages without hiding what is under it, so bars are clear at the top and firm up once the page moves
  const down = (e) => { const t = e?.target, r = D.documentElement, x = !t || t === D ? D.scrollingElement || r : t; if (x !== r && x !== D.body && x.clientHeight < innerHeight * .5) return; const on = x.scrollTop > 6; if (on && !r.hasAttribute("data-nbzdown") && C.css && C.frost) bars(); r.toggleAttribute("data-nbzdown", on); if (on && C.guard) later(500); };
  D.addEventListener("scroll", down, { capture: true, passive: true }); undo.push(() => { D.removeEventListener("scroll", down, true); D.documentElement.removeAttribute("data-nbzdown"); });
  const begin = () => { if (!D.body) return requestAnimationFrame(begin); S.page = null; S.ink = null; clearMarks(); work(); const f = ["class", "data-theme", "data-color-mode", "theme", "dark"]; mo.observe(D.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: f }); };
  const again = () => { whole = true; later(10); };
  if (D.readyState === "loading") { D.addEventListener("DOMContentLoaded", begin, { once: true }); undo.push(() => D.removeEventListener("DOMContentLoaded", begin)); } else begin();
  W.addEventListener("load", again, { once: true });
  const settle = [900, 2500].map((t) => setTimeout(() => later(10), t)); undo.push(() => settle.forEach(clearTimeout)); // look again once the sites' own fades are over
  undo.push(() => { mo.disconnect(); clearTimeout(timer); W.removeEventListener("load", again); });
})
