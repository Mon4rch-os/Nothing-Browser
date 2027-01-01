// Added in front of an extension's own background script by Nothing Browser. While the extension's pop-up is open,
// "the current tab" means the page you are on, not the pop-up itself.
(() => {
  // goodbye pages would open in a bare window of the engine's own, outside the browser
  const R = globalThis.chrome?.runtime; try { if (R?.setUninstallURL) Object.defineProperty(R, "setUninstallURL", { value: (u, cb) => { if (typeof cb === "function") { cb(); return; } return Promise.resolve(); }, configurable: true }); } catch { /* stays as it is */ }
  const T = globalThis.chrome?.tabs; if (!T?.query || !globalThis.BroadcastChannel) return;
  const raw = T.query.bind(T), line = new BroadcastChannel("nothing-browser");
  const page = () => new Promise((ok) => { const f = (e) => { if (e.data && "page" in e.data) { line.removeEventListener("message", f); ok(e.data.page); } }; line.addEventListener("message", f); line.postMessage({ ask: 1 }); setTimeout(() => { line.removeEventListener("message", f); ok(null); }, 600); });
  const query = async (o) => {
    if ((o.active || o.highlighted) && !o.url && (await clients.matchAll({ includeUncontrolled: true, type: "window" })).length) {
      const id = await page(); if (id != null) try { return [{ ...(await T.get(id)), active: true, highlighted: true }]; } catch { /* closed meanwhile */ }
    }
    return raw(o);
  };
  const f = (o, cb) => { const p = query(o || {}); if (typeof cb === "function") { p.then(cb); return; } return p; };
  try { Object.defineProperty(T, "query", { value: f, configurable: true, writable: true }); } catch { /* stays as it is */ }
})();
