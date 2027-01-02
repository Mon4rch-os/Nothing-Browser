//! There is no address field. You type, and the words appear across the page, as large as they fit.
use crate::util::Within;
use super::*; use super::kit::cap; use super::dots::*;
impl Ui {
    /// The list appears under a resting mouse; only a mouse that moves may pick from it.
    fn moved_since(&mut self) -> bool { let k = format!("{:?}", self.mouse); if self.last.get("omni-mouse") == Some(&k) { return false; } let first = !self.last.contains_key("omni-mouse"); self.last.insert("omni-mouse", k); !first }
    pub fn paint_omni(&mut self) {
        if !self.omni.on { if self.a.now(id("omni-in")).unwrap_or(0.0) > 0.0 { self.a.set(id("omni-in"), 0.0); } return; } let z = self.z; let kp = self.s.n("kPlate") / 100.0; let p = if kp > 0.0 { self.an(id("omni-in"), 1.0, 0.0).min(1.0) } else { 1.0 }; let q = self.page_rect(); self.omni.area = q; let rad = if self.win_full { 0.0 } else { self.s.n("radius") };
        let see = self.real_glass && self.s.s("glass") != "off"; if see { self.panes.push(Pane { r: q, rad, a: p }); } self.g.rr(q, rad, z.bg.a(if see { self.s.n("typeCover") / 100.0 } else { 0.965 } * p)); self.block(q, id("omni-back")).press(|u| u.close_omni(false));
        self.g.push(0.0, (1.0 - p) * 14.0 * kp, 1.0, 0.0, 0.0, p); let side = (q.w * 0.075).clamp(28.0, 110.0); let wide = q.w > 860.0 && q.h > 420.0 && self.s.b("typeFace"); let md = if wide { (q.w * 0.24).min(q.h * 0.40).min(300.0) } else { 0.0 }; let x = q.x + side; let w = q.w - 2.0 * side - if wide { md + 50.0 } else { 0.0 }; let top = q.y + (q.h * self.s.n("typeTop") / 100.0).within(34.0, q.h * 0.5);
        // what this is about
        let private = self.private || self.cur().is_some_and(|t| t.private) && !self.omni.new_tab; let head = if private { "PRIVATE" } else if self.omni.new_tab { "NEW TAB" } else { "GO TO" }; self.g.px_dot(x + 4.0, top - 22.0, 6.0, z.accent); self.g.text(head, x + 16.0, top - 22.0, 200.0, cap(10.5), z.dim);
        // the words
        let bh = (q.h * 0.115).clamp(44.0, 84.0).max((self.s.n("typeMax") * 9.0).min(q.h * 0.24)); let line = r(x, top, w, bh); self.big_line(line); let mut y = line.bottom() + (q.h * 0.05).clamp(16.0, 44.0);
        // what could be meant
        let l = self.omni.items.clone(); let foot = q.bottom() - 42.0; let rh = ((foot - y) / l.len().max(1) as f32).clamp(30.0, 44.0); let size = if rh > 37.0 { 17.0 } else { 14.5 };
        for (n, it) in l.iter().enumerate() {
            if y + rh > foot + 4.0 { break; } let b = r(x - 14.0, y, w + 28.0, rh); y += rh; let i = id(("sug", n)); let on = self.omni.sel == n as i32; let a = self.an(id(("sug-in", n)), if on { 1.0 } else { 0.0 }, 0.0).clamp(0.0, 1.0);
            if on { self.g.px_dot(x + 4.0, b.cy(), 8.0, z.accent); } else if self.s.b("typeNum") { self.g.text(&format!("{}", n + 1), x, b.cy(), 24.0, cap(11.0), z.faint); }
            let sw = if it.sub.is_empty() { 0.0 } else { let s = it.sub.to_uppercase(); self.g.tw(&s, cap(10.0)).min(w * 0.36) }; let ink = z.ink.a(0.62 + 0.38 * a); let st = t(size).w(if on { 500 } else { 400 }); self.g.text(&it.label, x + 26.0 + 4.0 * a, b.cy(), w - 26.0 - sw - 24.0, st, ink); if sw > 0.0 { let s = it.sub.to_uppercase(); self.g.text(&s, x + w - sw, b.cy(), sw + 2.0, cap(10.0), if on { z.dim } else { z.faint }); }
            self.hit(b, i).quiet().on(move |u| { let m = u.mods; u.omni_go(n as i32, m) }).mid(move |u| u.omni_go(n as i32, Mods { ctrl: true, ..Default::default() })).press(move |u| u.omni.sel = n as i32); if self.hot == i && self.omni.sel != n as i32 && self.down == 0 && self.moved_since() { self.omni.sel = n as i32; self.redraw(); }
        }
        // the same thing as a picture
        if wide { let c = (q.right() - side - md / 2.0, top + md / 2.0 - 18.0); let b = self.omni_face(); self.matrix(&b, c.0, c.1, md, z.ink, 0.07); }
        let mut hx = x; if self.s.b("typeKeys") { for (k, d) in [("ENTER", "OPEN"), ("CTRL ENTER", "OPEN BEHIND"), ("ALT 1-9", "PICK"), ("ESC", "BACK")] { let kw = self.g.tw(k, cap(9.5)); let dw = self.g.tw(d, cap(9.5)); if hx + kw + dw + 14.0 > q.right() - side { break; } self.g.text(k, hx, q.bottom() - 26.0, kw + 4.0, cap(9.5), z.dim); self.g.text(d, hx + kw + 9.0, q.bottom() - 26.0, dw + 4.0, cap(9.5), z.faint); hx += kw + dw + 34.0; } }
        self.g.pop();
    }
    /// The words being typed, in dots while they can be written that way.
    fn big_line(&mut self, q: R) {
        let z = self.z; let ghost = self.ghost(); let i = id("omni"); let f = self.field_bare(i, q, 8000); f.change = Some(Rc::new(|u, _| { u.omni.fresh = false; u.omni.sel = 0; u.refresh_omni(); })); f.keys = Some(Rc::new(|u, k| { if let Some(n) = k.strip_prefix("Alt+").and_then(|n| n.parse::<i32>().ok()).filter(|n| *n > 0 && (*n as usize) <= u.omni.items.len()) { u.omni_go(n - 1, Mods::default()); return true; } u.omni_key(k) })); f.blur = None;
        let (text, sel, caret, blink) = { let f = &self.fields[&i]; (f.text.clone(), f.sel(), f.caret, f.blink) }; let typed = text.clone(); let nth = |u: usize| { let mut n = 0; for (k, c) in typed.chars().enumerate() { if n >= u { return k; } n += c.len_utf16(); } typed.chars().count() }; let now = self.now; let lit = self.page_focus_blink(now, blink); let dots_ok = self.s.s("bigType") == "dots"; let k = self.g.k; let most = self.s.n("typeMax"); let upper = self.s.s("typeCase") == "upper"; let shape = self.s.s("typeCaret").to_string();
        if text.is_empty() { let own = self.s.s("typeWord").to_string(); let s: &str = if own.is_empty() { "Type anything" } else { &own }; let dots_ok = dots_ok && can(s); if dots_ok { let p = ((q.w / width(s) as f32).min(q.h / 7.0).min(most) * k).floor().max(2.0) / k; let y = q.cy() - 3.5 * p; if lit { self.g.px_dot(q.x + p, q.cy(), p * 2.4, z.accent); } self.dots(s, q.x + p * 4.0, y, p, z.ink.a(0.14)); } else { let st = t((q.h * 0.62).min(46.0)).w(300); self.g.text(s, q.x + 16.0, q.cy(), q.w, st, z.faint); if lit { self.g.dot(q.x + 4.0, q.cy(), 5.0, z.accent); } } return; }
        let (text, ghost) = if upper && text.to_uppercase().chars().count() == text.chars().count() { (text.to_uppercase(), ghost.to_uppercase()) } else { (text, ghost) }; let all = format!("{text}{ghost}"); let least = (3.0 / k).max(2.0); let wd = width(&all) + 3; let p = ((q.w / wd as f32).min(q.h / 9.0).min(most) * k).floor() / k;
        if dots_ok && can(&all) && p >= least { let y = q.cy() - 3.5 * p; if sel.0 != sel.1 { let (a, b) = (before(&text, nth(sel.0)), before(&text, nth(sel.1))); self.g.rr(r(q.x + a as f32 * p - p, y - 2.0 * p, (b - a) as f32 * p + p, 11.0 * p), 2.0 * p, z.ink.a(0.16)); } let w = self.dots(&text, q.x, y, p, z.ink); if !ghost.is_empty() { self.dots(&ghost, q.x + w + p, y, p, z.ink.a(0.24)); } if lit { let x = q.x + before(&text, nth(caret)) as f32 * p + if caret == 0 { -1.6 * p } else { 0.4 * p }; let e = ghost.is_empty(); match shape.as_str() { "bar" => for j in 0..9 { self.g.px_dot(x + if e { 0.4 * p } else { -0.4 * p }, y + (j as f32 - 0.5) * p, p * 0.7, z.accent); }, "line" => for j in 0..5 { self.g.px_dot(x + (j as f32 + 0.5) * p, y + 8.6 * p, p * 0.84, z.accent); }, _ => self.g.px_dot(x + if e { p } else { -0.4 * p }, y + 6.4 * p, p * if e { 2.2 } else { 1.5 }, z.accent) } } }
        else { // long addresses and other scripts
            let st = t((q.h * 0.5).min(34.0)).w(300); let (cx, _, _) = self.g.caret(&text, st, 0.0, caret); let tw = self.g.tw(&text, st); let sx = (cx - q.w + 24.0).max(0.0).min((tw - q.w + 24.0).max(0.0)); self.g.clip(q.pad(-6.0, -4.0)); if sel.0 != sel.1 { let (a, _, _) = self.g.caret(&text, st, 0.0, sel.0); let (b, _, _) = self.g.caret(&text, st, 0.0, sel.1); self.g.rr(r(q.x + a - sx - 3.0, q.cy() - st.size * 0.72, b - a + 6.0, st.size * 1.44), 8.0, z.ink.a(0.16)); } self.g.text(&text, q.x - sx, q.cy(), 100_000.0, st, z.ink); if !ghost.is_empty() { self.g.text(&ghost, q.x - sx + tw, q.cy(), 100_000.0, st, z.faint); } if lit { self.g.dot(q.x + cx - sx + 5.0, q.cy() + st.size * 0.42, 4.0, z.accent); } self.g.unclip(); }
    }
    /// The chosen line as a picture on the large display: the site's own icon, or a sign for what will happen.
    fn omni_face(&mut self) -> Buf {
        let it = if self.omni.sel >= 0 { self.omni.items.get(self.omni.sel as usize).cloned() } else { None }; let key = match &it { Some(i) => format!("{}|{}", i.icon, i.img.as_ref().map(|x| id(x)).unwrap_or(0)), None => "none".into() }; if self.own.face.0 != key {
            let mut b = Buf::new(25); let mut done = false; if let Some(im) = it.as_ref().and_then(|i| i.img.as_ref()) { if let Some(px) = im.split_once(',').map(|x| crate::util::unbase64(x.1)).and_then(|b| gfx::decode(&b, 64)) { b.picture(&px, self.z.dark); done = b.v.iter().any(|v| *v > 0.3); } } if !done { b = Buf::new(25); b.art_x(sign(alias(it.as_ref().map(|i| i.icon.as_str()).unwrap_or("search"))), 2, 0, 1.0); }
            let was = std::mem::replace(&mut self.own.face, (key, b, self.now, None)); self.own.face.3 = Some(Box::new(was.1)); }
        self.face_mix()
    }
    /// One large picture dissolving into the next.
    pub fn face_mix(&mut self) -> Buf {
        let (_, b, at, was) = &self.own.face; let p = if self.a.feel.on { ((self.now - at) / 260.0).clamp(0.0, 1.0) as f32 } else { 1.0 }; if p >= 1.0 { return b.clone(); } let mut o = b.clone(); if let Some(w) = was.as_ref().filter(|w| w.n == o.n) { for (i, v) in o.v.iter_mut().enumerate() { let h = ((i * 7919) % 97) as f32 / 97.0; let k = ((p * 1.6 - h * 0.6) * 1.6).clamp(0.0, 1.0); *v = w.v[i] + (*v - w.v[i]) * k; } } self.keep_going(); o
    }
}
