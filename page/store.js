// Runs on chromewebstore.google.com: one button that adds the extension to this browser. Called again when the list of extensions changes.
((C) => {
  if (top !== self) return;
  const S = (window.__nbStore ||= { path: null }); S.have = C.have;
  const draw = () => {
    const id = /\/detail\/(?:[^/]+\/)?([a-p]{32})/.exec(location.pathname)?.[1], key = id + S.have.includes(id);
    if (S.path === key && (!id || document.getElementById("nb-add"))) return; S.path = key;
    document.getElementById("nb-add")?.remove(); if (!id || !document.body) return;
    const a = document.createElement("a"), got = S.have.includes(id); a.id = "nb-add"; a.textContent = got ? "Added to " + C.app : "Add to " + C.app; if (!got) a.href = C.add + id;
    // take the place of the store's own button, which can only add to Chrome; float in the corner if it isn't there
    const theirs = [...document.querySelectorAll("button")].filter((b) => /chrome|edge/i.test(b.textContent) && b.textContent.length < 60 && (b.style.display === "none" || b.getBoundingClientRect().width > 70));
    const css = { ...(theirs[0] ? { display: "inline-block", "white-space": "nowrap" } : { position: "fixed", right: "28px", top: "84px", "z-index": "2147483000", "box-shadow": "0 10px 30px -8px #0008" }), padding: "0 24px", height: "48px", "line-height": "48px", "border-radius": "24px", background: got ? "#8E8E93" : "#007AFF", color: "#fff", font: "600 15px/48px 'Segoe UI', sans-serif", "text-decoration": "none", cursor: got ? "default" : "pointer" };
    for (const [k, v] of Object.entries(css)) a.style.setProperty(k, v, "important");
    if (theirs[0]) { theirs[0].before(a); for (const b of theirs) b.style.setProperty("display", "none", "important"); } else document.body.append(a);
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) a.animate([{ opacity: 0, transform: "translateY(-14px)" }, { opacity: 1, transform: "none" }], { duration: 320, easing: "cubic-bezier(.2,.8,.2,1)" });
  };
  S.path = null; draw(); clearInterval(S.timer); S.timer = setInterval(draw, 400);
})
