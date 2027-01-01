// Runs in extension pop-ups: tells the browser how big the content is, and points "the current tab" at the page you are on.
(() => {
  if (location.protocol !== "chrome-extension:" || top !== self || !window.chrome?.webview) return;
  const W = chrome.webview, post = (o) => W.postMessage(o);
  const page = new Promise((ok) => { const f = (e) => { if (e.data?.t === "tab") { W.removeEventListener("message", f); ok(e.data); } }; W.addEventListener("message", f); setTimeout(ok, 800, {}); });
  post({ t: "hello" });
  window.close = () => post({ t: "close" });

  const T = chrome.tabs;
  if (T?.query) {
    const ask = T.query.bind(T), self_ = () => new Promise((ok) => { try { const r = T.getCurrent(ok); r?.then?.(ok, () => ok()); } catch { ok(); } });
    const current = async () => {
      const [want, all, me] = await Promise.all([page, ask({}), self_()]), list = all.filter((t) => t.id !== me?.id && !(t.url || "").startsWith(location.origin));
      const same = (t) => want.url && (t.url === want.url || t.pendingUrl === want.url);
      const t = list.filter(same).sort((a, b) => (b.lastAccessed || 0) - (a.lastAccessed || 0))[0] || (want.title && list.find((t) => t.title === want.title)) || list.filter((t) => t.active).sort((a, b) => (b.lastAccessed || 0) - (a.lastAccessed || 0))[0];
      return t ? [{ ...t, active: true, highlighted: true, selected: true }] : [];
    };
    // the extension's background part asks the same question (see worker.js)
    const line = new BroadcastChannel("nothing-browser"), known = current(); line.addEventListener("message", async (e) => { if (e.data?.ask) line.postMessage({ page: (await known)[0]?.id ?? null }); });
    const both = (fn) => (o, cb) => { const p = fn(o || {}); if (typeof cb === "function") { p.then(cb); return; } return p; };
    const set = (k, v) => { try { Object.defineProperty(T, k, { value: v, configurable: true, writable: true }); } catch { try { T[k] = v; } catch { /* stays as it is */ } } };
    set("query", both(async (o) => (o.active || o.highlighted) && !o.url ? current() : (await ask(o)).filter((t) => !(t.url || "").startsWith(location.href))));
    set("create", both(async (o) => { post({ t: "open", url: new URL(o.url || "about:blank", location.href).href }); return {}; }));
  }
  const O = chrome.runtime;
  if (O?.openOptionsPage) { const m = O.getManifest(), p = m.options_ui?.page || m.options_page; const f = (cb) => { post({ t: "open", url: O.getURL(p) }); cb?.(); return Promise.resolve(); }; if (p) try { Object.defineProperty(O, "openOptionsPage", { value: f, configurable: true }); } catch { /* stays as it is */ } }

  // the size Chrome would give it: as wide as the content wants to be, then as tall as that makes it
  const sheet = new CSSStyleSheet(); let last = "", queued = false, turns = 0;
  const measure = () => {
    queued = false; const b = document.body, R = document.documentElement; if (!b) return; // R is not there yet when this script starts
    const keep = [...document.adoptedStyleSheets]; document.adoptedStyleSheets = [...keep, sheet];
    sheet.replaceSync("html{width:max-content!important;min-width:0!important;height:auto!important;min-height:0!important}");
    let w = Math.ceil(Math.max(R.getBoundingClientRect().width, b.getBoundingClientRect().width)); if (w < 60) w = Math.max(b.scrollWidth, 60); w = Math.min(w, 800);
    sheet.replaceSync(`html{width:${w}px!important;height:auto!important;min-height:0!important}`);
    const s = getComputedStyle(b); let h = Math.ceil(Math.max(R.offsetHeight, b.offsetHeight + parseFloat(s.marginTop) + parseFloat(s.marginBottom))); if (h < 30) h = Math.max(b.scrollHeight, 30);
    document.adoptedStyleSheets = keep; h = Math.min(h, 600);
    const k = w + "x" + h; if (k !== last && turns++ < 200) { last = k; post({ t: "size", w, h }); }
  };
  const soon = () => { if (!queued) { queued = true; setTimeout(measure, 30); } };
  addEventListener("DOMContentLoaded", () => { soon(); new ResizeObserver(soon).observe(document.body); new MutationObserver(soon).observe(document.body, { childList: true, subtree: true, attributes: true, characterData: true }); });
  addEventListener("load", soon);
})();
