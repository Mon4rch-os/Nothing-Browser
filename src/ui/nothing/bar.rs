//! The spine lying down: along the top or the bottom of the window. The same lights, side by side, and room for a name.
use crate::util::Within;
use super::*; use super::kit::cap; use super::tabs::*;
impl Ui {
    pub fn lying(&self) -> bool { matches!(self.s.s("tabsEdge"), "top" | "bottom") }
    pub fn at_bottom(&self) -> bool { self.s.s("tabsEdge") == "bottom" }
    /// How thick the strip is, whichever way it goes.
    pub fn thick(&self) -> f32 { self.s.n(if self.lying() { "barH" } else { "spineW" }) }
    /// Where the lying spine is; `out` slides it off the edge.
    pub fn bar_at(&self, float: bool, out: f32) -> R { let (h, m) = (self.thick(), self.s.n("frame").max(6.0)); let d = (h + 12.0) * out; if float { let y = if self.at_bottom() { self.h - h - 6.0 + d } else { 6.0 - d }; r(m, y, self.w - 2.0 * m, h) } else { r(m, if self.at_bottom() { self.h - h } else { 0.0 }, self.w - 2.0 * m, h) } }
    fn index_flip(&mut self) { if self.rail_docked() { return self.run("pinTabs"); } self.never("leave"); self.own.names = !self.own.names; self.redraw(); }

    pub fn bar(&mut self, q: R) {
        let z = self.z; self.drag_space(q, "bar"); let cy = q.cy(); let (mut x, mut end) = (q.x + 2.0, q.right() - 2.0); let lit = self.active_win; let right = self.s.s("barWin") != "left"; self.geo.flat = true;
        // window buttons, in the corner where the hand looks for them
        if self.s.s("winButtons") != "none" {
            let st = 24.0; let w = st * 3.0; let x0 = if right { end - w } else { x }; let all = r(x0 - 4.0, q.y, w + 8.0, q.h); let near = self.inside && all.has(self.mouse.0, self.mouse.1) || self.s.s("winButtons") == "signs"; let l = if right { [("min", "minus"), ("max", if self.win_max { "unzoom" } else { "zoom" }), ("close", "close")] } else { [("close", "close"), ("min", "minus"), ("max", if self.win_max { "unzoom" } else { "zoom" })] };
            for (n, (op, sg)) in l.into_iter().enumerate() { let b = r(x0 + st * n as f32, q.y, st, q.h); let i = id(("winbtn", op)); let hot = self.is_hot(i); let c = if hot && op == "close" { z.accent } else if hot { z.ink } else if near { z.dim } else { z.ink.a(if lit { 0.34 } else { 0.18 }) }; if near { self.g.sign(sg, b.cx(), cy, 1.6, c); } else { self.g.px_dot(b.cx(), cy, 5.0, c); } self.hit(b, i).on(move |u| u.win_do(op)); }
            if right { end -= w + 10.0; } else { x += w + 12.0; }
        }
        // the display, at the other end
        if self.s.b("glyphOn") {
            let d = self.glyph_size().min(q.h - 4.0); let g = if right { r(x, cy - d / 2.0, d, d) } else { r(end - d, cy - d / 2.0, d, d) }; self.glyph_turns(); if self.layer == BASE { self.chip = Some(g); } else { self.paint_glyph(g); } self.hit(g, id("glyph")).quiet().on(|u| u.glyph_press()).menu(|u| u.glyph_menu()).wheel(|u, d| u.glyph_wheel(d)); if right { x += d + 12.0; } else { end -= d + 12.0; }
            if self.own.word.1 > self.now { let s = self.own.word.0.to_uppercase(); let st = cap(9.0); let w = self.g.tw(&s, st); if right { self.g.text(&s, x, cy, w + 2.0, st, z.dim); x += w + 12.0; } else { self.g.text(&s, end - w, cy, w + 2.0, st, z.dim); end -= w + 12.0; } }
        } self.glyph_wake();
        // the names of all tabs, one press away
        if self.s.b("barIndex") { let b = r(end - 30.0, cy - 15.0, 30.0, 30.0); let i = id("bar-index"); let on = self.own.names || self.rail_docked(); if on || self.is_hot(i) { self.g.rr(b, self.cr(15.0), if on { z.pick } else { z.hover }); } self.g.sign("list", b.cx(), cy, 1.6, if on || self.is_hot(i) { z.ink } else { z.dim }); self.hit(b, i).tip("Index").on(|u| u.index_flip()).menu(|u| u.rail_menu()); end -= 38.0; }
        let t_ = self.cur().cloned().unwrap_or_default(); let page = !t_.url.is_empty();
        if page && self.s.b("spineNav") { for (c, s, tip) in [("back", "back", "Back"), ("fwd", "fwd", "Forward"), if t_.loading { ("stop", "close", "Stop") } else { ("reload", "reload", "Reload") }] { if c == "back" && !t_.back || c == "fwd" && !t_.fwd { continue; } let b = r(x, cy - 15.0, 26.0, 30.0); let i = id(("nav", c)); let k = if self.is_hot(i) { z.ink } else { z.dim }; self.g.sign(s, b.cx(), cy, 1.7, k); self.hit(b, i).tip(tip).on(move |u| u.run(c)); x += 27.0; } x += 6.0; }
        // the address
        self.geo.addr = None; if page && self.s.b("spineHost") { let h = parts(&t_.url).host.trim_start_matches("www.").to_uppercase(); let ls = cap(self.s.n("hostSize")); let lw = self.g.tw(&h, ls).min((q.w * 0.22).max(60.0)); if !h.is_empty() && end - x > lw + 220.0 { let i = id("host"); let bad = is_web(&t_.url) && !parts(&t_.url).secure; let b = r(x, cy - 15.0, lw + 20.0, 30.0); if self.is_hot(i) { self.g.rr(b, self.cr(15.0), z.hover); } if bad { self.g.px_dot(x + 4.0, cy, 5.0, z.accent); } self.g.text(&h, x + 10.0, cy, lw + 2.0, ls, if self.is_hot(i) { z.ink } else { z.dim }); self.geo.addr = Some(b); self.hit(b, i).tip(if bad { "This connection isn't private" } else { "" }).on(|u| u.run("address")).menu(|u| u.host_menu()); x += lw + 30.0; } }
        // pinned sites
        let favs = self.favs(); let ps = self.s.n("pinSize"); if !favs.is_empty() && self.s.s("pinCols") != "0" { let s = (ps + 13.0).min(q.h - 6.0); let n = favs.len().min(((end - x) * 0.35 / s) as usize); for i in favs.iter().take(n) { self.pinned(i, r(x, cy - s / 2.0, s, s), ps); x += s + 1.0; } if n > 0 { self.g.px_dot(x + 6.0, cy, 3.0, z.faint); x += 14.0; } }
        self.bar_tabs(r(x, q.y, (end - x).max(0.0), q.h));
    }
    fn bar_tabs(&mut self, q: R) {
        let z = self.z; self.geo.cells.clear(); let mut l = self.pins(); let np = l.len(); l.extend(self.loose()); let n = l.len(); let cy = q.cy(); let plus = if self.s.b("spinePlus") { 32.0 } else { 0.0 }; let room = (q.w - plus - if np > 0 && np < n { 14.0 } else { 0.0 }).max(20.0);
        let how = self.s.s("barTabs").to_string(); let gap = self.s.n("segGap").max(3.0); let names = how == "names"; let icons = how == "icons"; let title = self.s.b("barTitle") && !icons; let st = t(self.s.n("rowText").min(14.0)).w(500);
        let mut ws: Vec<f32> = l.iter().map(|i| { let on = *i == self.active; let nm = self.tab(i).map(|t| t.label()).unwrap_or_default(); if names { (self.g.tw(&nm, st) + 48.0).within(64.0, self.s.n("barMax")) } else if icons { 32.0 } else if on && title { (self.g.tw(&nm, st) + 26.0).within(self.s.n("segOn"), self.s.n("barMax")) } else if on { self.s.n("segOn") } else if self.s.s("spineTabs") == "dots" { self.s.n("segW") + 5.0 } else { self.s.n("segOff") } }).collect();
        let want: f32 = ws.iter().sum::<f32>() + gap * n.saturating_sub(1) as f32; let low = if names || icons { 26.0 } else { 5.0 };
        // too many: the others make room first, yours last
        if want > room { let mine: f32 = l.iter().zip(&ws).filter(|(i, _)| **i == self.active).map(|x| *x.1).sum(); let rest = want - mine - gap * n.saturating_sub(1) as f32; let left = room - mine - gap * n.saturating_sub(1) as f32; if rest > 0.0 { let k = (left / rest).clamp(0.0, 1.0); for (i, w) in l.iter().zip(ws.iter_mut()) { if *i != self.active { *w = (*w * k).max(low); } } } }
        let used: f32 = ws.iter().sum::<f32>() + gap * n.saturating_sub(1) as f32; let mut x = q.x + match self.s.s("barAt") { "mid" => ((q.w - used.min(room) - plus) / 2.0).max(0.0), "end" => (q.w - used.min(room) - plus).max(0.0), _ => 0.0 }; let drag = self.geo.drag.clone();
        for (k, i) in l.iter().enumerate() {
            if k == np && np > 0 { self.g.px_dot(x + 3.0, cy, 3.0, z.faint); x += 14.0; } let on = *i == self.active; let w = self.an(id(("bseg", i)), ws[k], ws[k] * 0.5); if x + w > q.right() - plus + 2.0 { break; } let b = r(x - gap / 2.0, q.y, w + gap, q.h); self.geo.cells.push((i.clone(), b)); let hi = id(("tab", i)); let hot = self.is_hot(hi) || drag.as_ref().is_some_and(|d| d.0 == *i); let t_ = self.tab(i).cloned().unwrap_or_default(); let nm = t_.label();
            if names || icons {
                let hh = (q.h - 12.0).min(34.0); let c = r(x, cy - hh / 2.0, w, hh); let rr = self.cr(hh / 2.0); if on { self.g.rr(c, rr, z.pick); } else if hot { self.g.rr(c, rr, z.hover); } let a = if on { 1.0 } else if t_.live && !t_.asleep { 0.78 } else { 0.5 }; let bare = icons || w < 58.0; let cx = if bare { c.cx() } else { c.x + 17.0 }; self.g.push(0.0, 0.0, 1.0, 0.0, 0.0, a); self.site_pic(&t_.url, &t_.icon, t_.private, cx, cy, 14.0, z.ink); self.g.pop();
                let xi = id(("bar-x", i)); let shut = !bare && w > 84.0 && (hot || self.is_hot(xi)); if !bare { self.g.text(&nm, c.x + 31.0, cy, c.w - 41.0 - if shut { 16.0 } else { 0.0 }, st, if on { z.ink } else { z.ink.a(0.72) }); } if t_.unread { self.g.px_dot(c.right() - 7.0, c.y + 7.0, 5.0, z.accent); } else if t_.audio && !t_.muted && !shut { self.g.px_dot(c.right() - 8.0, cy, 5.0, z.ink); }
                self.tab_hits(i, b, hi); if bare { if let Some(h) = self.hits[self.layer].last_mut() { h.tip = nm; } } if shut { let e = r(c.right() - 25.0, cy - 11.0, 22.0, 22.0); self.g.sign("close", e.cx(), cy, 1.4, if self.is_hot(xi) { z.ink } else { z.dim }); let a = i.clone(); self.hit(e, xi).on(move |u| u.close_tab(&a)); }
            } else {
                self.g.push(0.0, 0.0, 1.0, 0.0, 0.0, 1.0); let named = on && title; self.light(&t_, r(x, if named { cy + 9.0 } else { cy - 1.0 }, w, 2.0), on, hot); if named { self.g.clip(r(x - 1.0, q.y, w + 2.0, q.h)); self.g.text(&nm, x + 2.0, cy - 4.0, w - 2.0, st, z.ink); self.g.unclip(); } self.g.pop(); self.tab_hits(i, b, hi); if !named { if let Some(h) = self.hits[self.layer].last_mut() { h.tip = nm; } }
            }
            x += w + gap;
        }
        if plus > 0.0 && x + plus <= q.right() + 14.0 { let b = r(x, q.y, 28.0, q.h); let i = id("new-tab"); self.g.sign("plus", b.cx(), cy, 1.7, if self.is_hot(i) { z.ink } else { z.dim }); self.hit(b, i).on(|u| u.run("newTab")).mid(|u| u.mid_new()).menu(|u| u.rail_menu()); }
    }
    /// One tab as a lying light: `q` is its line.
    fn light(&mut self, t: &Tab, q: R, on: bool, hot: bool) {
        let z = self.z; let w0 = self.s.n("segW"); let h = if on || hot { w0 + 1.0 } else { w0 }; let dim = self.s.n("segDim") / 100.0; let mine = match self.s.s("segColor") { "accent" => z.accent, "site" => t.tint.map(|c| lively(c, z.dark)).unwrap_or(z.ink), _ => z.ink }; let c = if t.unread { z.accent } else if on { mine } else { z.ink.a(if hot { dim.max(0.8) } else if t.live && !t.asleep { dim } else { dim * 0.5 }) }; let b = r(q.x, q.cy() - h / 2.0, q.w, h); let rr = if self.round() > 0.2 { h / 2.0 } else { 0.0 };
        if t.audio && !t.muted && q.w >= 12.0 { let n = ((q.w + 2.0) / 7.0) as i32; let st = q.w / n as f32; for k in 0..n { self.g.px_dot(q.x + st * (k as f32 + 0.5), b.cy(), w0 + 1.0, c); } } else if t.loading && q.w >= 12.0 { let st = q.w / 3.0; for k in 0..3 { self.g.rr(r(q.x + st * k as f32 + 0.75, b.y, st - 1.5, h), rr, c.mul(1.0 - k as f32 * 0.28)); } } else { self.g.rr(b, rr, c); } if t.private && q.w > 10.0 { self.g.px_dot(q.cx(), b.y - 7.0, 3.0, z.dim); }
    }
}
