/* Reader: finds the article on a page and shows it on a clean sheet. Runs inside the page, when you ask for it.
   C: { op: "test" | "open" | "close", font, ui, size, width, line, theme, bg, ink, accent, dark } */
(function (C) {
  "use strict";
  const D = document, KEY = "__nbReader", old = window[KEY];
  if (C.op === "close" || (C.op === "open" && old)) { old?.close(); return "closed"; }
  const BAD = /comment|meta|footer|foot-|sidebar|share|social|promo|related|recommend|newsletter|subscribe|sponsor|advert|\bads?\b|popup|cookie|banner|breadcrumb|pagination|toolbar|menu|nav\b/i, GOOD = /article|body|content|entry|main|post|story|text|page/i;
  const score = new Map(), len = (e) => e.textContent.trim().length;
  // paragraphs vote for the box they are in
  for (const p of D.querySelectorAll("p, pre, blockquote, td > div, section > div:not(:has(div))")) {
    const n = len(p); if (n < 60 || p.closest("nav, aside, footer, form, [aria-hidden=true], dialog") || !p.offsetParent) continue;
    const link = [...p.querySelectorAll("a")].reduce((a, x) => a + len(x), 0) / n; if (link > .5) continue;
    const v = (1 + (p.textContent.match(/[,;、，]/g) || []).length + Math.min(3, n / 100)) * (1 - link);
    let e = p.parentElement; for (const k of [1, .5, .25]) { if (!e || e === D.documentElement) break; score.set(e, (score.get(e) || 0) + v * k); e = e.parentElement; }
  }
  let best = null, top = 0; for (const [e, v] of score) { const id = e.id + " " + (typeof e.className === "string" ? e.className : ""), q = v * (BAD.test(id) && !GOOD.test(id) ? .3 : GOOD.test(id) ? 1.25 : 1) * (e.tagName === "ARTICLE" ? 1.5 : e === D.body ? .5 : 1); if (q > top) { top = q; best = e; } }
  const ok = best && top > 18 && len(best) > 700;
  if (C.op === "test") return !!ok;
  if (!best || top < 6) return "none";
  const KEEP = { P: 1, H1: 1, H2: 1, H3: 1, H4: 1, H5: 1, H6: 1, UL: 1, OL: 1, LI: 1, BLOCKQUOTE: 1, PRE: 1, CODE: 1, EM: 1, I: 1, STRONG: 1, B: 1, A: 1, IMG: 1, FIGURE: 1, FIGCAPTION: 1, TABLE: 1, THEAD: 1, TBODY: 1, TR: 1, TH: 1, TD: 1, BR: 1, HR: 1, SUP: 1, SUB: 1, KBD: 1, S: 1, DL: 1, DT: 1, DD: 1, MARK: 1, SMALL: 1 };
  // only plain text parts are copied over, never scripts, styles or handlers
  const copy = (n) => {
    if (n.nodeType === 3) return D.createTextNode(n.nodeValue); if (n.nodeType !== 1) return null; const t = n.tagName;
    if (/^(SCRIPT|STYLE|NOSCRIPT|IFRAME|FORM|BUTTON|INPUT|SELECT|TEXTAREA|NAV|ASIDE|FOOTER|SVG|VIDEO|AUDIO|CANVAS|DIALOG|TEMPLATE)$/i.test(t) || n.hidden || n.getAttribute("aria-hidden") === "true") return null;
    const id = n.id + " " + (typeof n.className === "string" ? n.className : ""); if (n !== best && BAD.test(id) && !GOOD.test(id) && len(n) < 1500) return null; const cs = getComputedStyle(n); if (cs.display === "none" || cs.visibility === "hidden") return null;
    let el; if (t === "IMG") { const src = n.currentSrc || n.src; if (!src || !/^(https?|data:image)/.test(src) || (n.naturalWidth && n.naturalWidth < 90)) return null; el = D.createElement("img"); el.src = src; el.alt = n.alt || ""; el.loading = "lazy"; return el; }
    el = KEEP[t] ? D.createElement(t) : D.createDocumentFragment(); if (t === "A" && /^(https?|mailto):/.test(n.href)) el.href = n.href; if (t === "TD" || t === "TH") { if (n.colSpan > 1) el.colSpan = n.colSpan; if (n.rowSpan > 1) el.rowSpan = n.rowSpan; }
    const block = !KEEP[t] && /^(block|flex|grid|list-item)/.test(cs.display); for (const c of n.childNodes) { const k = copy(c); if (k) el.append(k); }
    if (block && [...el.childNodes].some((c) => c.nodeType === 3 && c.nodeValue.trim())) { const p = D.createElement("p"); p.append(el); return p; }
    return el;
  };
  const host = D.createElement("nb-reader"), root = host.attachShadow({ mode: "closed" }), sheet = new CSSStyleSheet();
  const paper = { light: ["#ffffff", "#1b1b1b"], paper: ["#f4ecd8", "#3a3126"], dark: ["#101010", "#d6d6d6"], match: [C.bg, C.ink] }[C.theme] || [C.bg, C.ink];
  const face = { serif: 'Charter, "Iowan Old Style", Georgia, Cambria, serif', sans: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif', mono: '"Cascadia Code", Consolas, monospace', ui: (C.ui ? `"${String(C.ui).replace(/["\\;{}]/g, "")}", ` : "") + '"Segoe UI", system-ui, sans-serif' }[C.font] || "serif";
  sheet.replaceSync(`:host{all:initial;position:fixed;inset:0;z-index:2147483647;display:block}
.p{position:absolute;inset:0;overflow:auto;background:${paper[0]};color:${paper[1]};font:${+C.size}px/${+C.line} ${face};overscroll-behavior:contain;animation:in .25s ease-out;scrollbar-width:thin}@keyframes in{from{opacity:0}}
.a{max-width:${+C.width}px;margin:0 auto;padding:72px 28px 140px;box-sizing:border-box;overflow-wrap:break-word}h1.t{font-size:1.9em;line-height:1.2;margin:0 0 .35em;text-wrap:balance}.m{opacity:.6;font-size:.78em;margin-bottom:2.2em}
h1,h2,h3,h4{line-height:1.3;margin:1.7em 0 .5em}h1,h2{font-size:1.35em}h3{font-size:1.15em}p,ul,ol,blockquote,pre,figure,table,dl{margin:0 0 1.15em}a{color:${C.accent};text-decoration-thickness:1px;text-underline-offset:3px}
img{max-width:100%;height:auto;border-radius:6px;display:block;margin:1.4em auto}figcaption,small{opacity:.65;font-size:.8em}blockquote{margin-left:0;padding-left:1.1em;border-left:3px solid ${C.accent};opacity:.9}pre{overflow:auto;padding:1em;border-radius:8px;background:color-mix(in srgb,${paper[1]} 8%,transparent)}pre,code,kbd{font-family:"Cascadia Code",Consolas,monospace;font-size:.86em}
table{border-collapse:collapse;display:block;overflow:auto;font-size:.88em}td,th{border-bottom:1px solid color-mix(in srgb,${paper[1]} 18%,transparent);padding:.45em .8em .45em 0;text-align:left;vertical-align:top}hr{border:0;border-top:1px solid color-mix(in srgb,${paper[1]} 18%,transparent);margin:2em 0}::selection{background:${C.accent};color:#fff}
.b{position:fixed;left:0;top:0;height:3px;background:${C.accent};width:0}`);
  root.adoptedStyleSheets = [sheet]; const el = (t, c, x) => { const e = D.createElement(t); if (c) e.className = c; if (x) e.textContent = x; return e; };
  const meta = (n) => D.querySelector(`meta[property="${n}"],meta[name="${n}"]`)?.content?.trim() || "", title = D.querySelector("h1")?.textContent.trim() || meta("og:title") || D.title, words = best.textContent.trim().split(/\s+/).length, by = meta("author") || meta("article:author");
  const pg = el("div", "p"), art = el("div", "a"), bar = el("div", "b"), body = copy(best) || D.createDocumentFragment(); art.append(el("h1", "t", title), el("div", "m", [meta("og:site_name") || location.host.replace(/^www\./, ""), /^https?:/.test(by) ? "" : by.slice(0, 80), Math.max(1, Math.round(words / 230)) + " min"].filter(Boolean).join(" · ")), body);
  const first = art.querySelectorAll("h1, h2")[1]; if (first && first.textContent.trim() === title) first.remove(); for (const p of art.querySelectorAll("p, li, figure")) if (!p.textContent.trim() && !p.querySelector("img")) p.remove();
  pg.append(art, bar); root.append(pg); pg.tabIndex = -1; pg.addEventListener("scroll", () => { bar.style.width = pg.scrollTop / Math.max(1, pg.scrollHeight - pg.clientHeight) * 100 + "%"; }, { passive: true });
  const was = D.documentElement.style.overflow; D.documentElement.style.overflow = "hidden"; D.documentElement.append(host); pg.focus({ preventScroll: true });
  const S = { close() { host.remove(); D.documentElement.style.overflow = was; try { delete window[KEY]; } catch { window[KEY] = null; } } }; Object.defineProperty(window, KEY, { value: S, configurable: true, writable: true, enumerable: false });
  return "open";
})
