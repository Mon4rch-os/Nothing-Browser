//! Buttons, switches, menus and glass, drawn the Nothing way: plain shapes, plain words, no pictures where a word will do.
use crate::util::Within;
use super::*; use super::menu::{nice_key, row_h};
thread_local! { static ROW_: std::cell::Cell<f32> = const { std::cell::Cell::new(34.0) }; }
pub fn set_row(h: f32) { ROW_.set(h); } pub fn row() -> f32 { ROW_.get() } pub const SEP: f32 = 13.0; pub const PAD: f32 = 7.0;
/// Things only this browser keeps in mind.
#[derive(Default)]
pub struct Own { pub names: bool, pub changed: bool, pub heads: Vec<(String, f32)>, pub mates: Vec<crate::family::Mate>, pub gl: glyph::Glyph, pub edit: bool, pub held: Option<home::Held>, pub tray: bool, pub light: (f64, u8), pub mem: Value, pub mem_at: f64, pub spent_at: f64, pub turned: f64, pub word: (String, f64), pub paint: usize, pub pen: f32, pub face: (String, dots::Buf, f64, Option<Box<dots::Buf>>) }
/// Small capitals of the typewriter face, for names of things.
pub fn cap(size: f32) -> T { T { space: size * look::CAPS.get().max(0.0005), ..t(size).f(MONO).w(500) } }

impl Ui {
    pub fn started(&mut self) { if !cfg!(test) { self.later("family", 1500.0, |u| u.find_mates()); } }
    pub fn counting(&self) -> bool { self.has_widget("count") && self.count_text().0.contains(':') }
    /// Cards that belong to the spine or the index open beside it, where the page is.
    pub fn pop_spot(&self, at: R, w: f32, h: f32) -> Option<(f32, f32)> { let g = if self.geo.index.w > 0.0 && self.geo.index.has(at.cx(), at.cy()) { self.geo.index } else { self.geo.spine }; if g.w <= 0.0 || !g.inset(-2.0).has(at.cx(), at.cy()) { return None; } if self.lying() && g.w > g.h { return Some(((at.cx() - w / 2.0).within(10.0, (self.w - w - 10.0).max(10.0)), if self.at_bottom() { g.y - h - 6.0 } else { g.bottom() + 6.0 })); } Some((if self.at_left() { g.right() + 10.0 } else { g.x - w - 10.0 }.within(8.0, (self.w - w - 8.0).max(8.0)), (at.cy() - h / 2.0).within(10.0, (self.h - h - 10.0).max(10.0)))) }
    pub fn got_mem(&mut self, m: &Value) { if self.own.mem != *m { self.own.mem = m.clone(); if self.has_widget("memory") { self.dirty[BASE] = true; } } }
    /// A photo for a widget. It is copied, so it stays when the original goes.
    pub fn picked_own(&mut self, what: &str, p: &str) { if let Some(i) = what.strip_prefix("mate:") { let mut v = self.s.val("famPaths").clone(); if !v.is_object() { v = json!({}); } v[i] = json!(p); self.set("famPaths", v); return self.find_mates(); } if what != "wphoto" { return; } let e = p.rsplit('.').next().unwrap_or("jpg").to_lowercase(); let to = crate::util::data_dir().join(format!("widget-{}.{e}", uid())); if std::fs::copy(p, &to).is_err() { return self.toast("That picture couldn't be read", "camera"); } let n = self.own.paint; let old = self.widgets().get(n).map(|w| sv(&w.v, "path").to_string()).unwrap_or_default(); if old.contains("widget-") { let _ = std::fs::remove_file(&old); } self.own_v(n, "path", json!(to.to_string_lossy())); }
    /// Something worth a sign has happened: the round display shows it.
    pub fn signal(&mut self, icon: &str) { self.light_up(3); let n = self.now; if !self.s.b("glyphSay") { return; } self.own.gl.flash = Some((icon.to_string(), n + 1700.0)); self.glyph_soon(); }
    pub fn paint_chip(&mut self) { let Some(q) = self.chip else { return }; self.paint_glyph(r(0.0, 0.0, q.w, q.h)); }
    /// A see-through sheet. What lies higher is lighter; there is hardly a shadow.
    pub fn glass(&mut self, q: R, rad: f32, fill: C, a: f32, deep: f32) {
        let z = self.z; let a = a * self.g.alpha.min(1.0); let see = self.real_glass && self.s.s("glass") != "off" && self.layer == OVER; let on_pane = see && self.panes.iter().any(|p| { let c = p.r.cut(&q); c.w > 8.0 && c.h > 8.0 }); let fill = if on_pane { fill.a(fill.a.max(0.97)) } else { fill }; /* words under it would show through: nothing blurs them */ if see { self.panes.push(Pane { r: q, rad, a: a.min(1.0) }); }
        self.g.shadow(q, rad, 26.0 * deep.min(1.4), 8.0, (if z.dark { 0.42 } else { 0.16 } * self.s.n("shadow") / 100.0).min(1.0)); self.g.rr(q, rad, if see { fill } else { fill.a(1.0) }); if self.lit() { self.rim(q, rad, 1.0); } else { self.g.line(q, rad, self.g.px(), z.ink.a(if z.dark { 0.09 } else { 0.07 })); }
    }
    pub fn hover_fill(&mut self, q: R, rad: f32, hot: bool, down: bool) { if !hot { return; } let c = if down { self.z.fill.mul(1.6) } else { self.z.hover }; self.g.rr(q, rad.max(self.cr(q.h / 2.0).min(14.0)), c); }

    // ---------------------------------------------------------------- controls
    /// A pill with a word in it. The one that matters is filled.
    #[allow(clippy::too_many_arguments)]
    pub fn push_btn(&mut self, q: R, i: u64, l: &str, _icon: &str, main: bool, ok: bool, f: impl Fn(&mut Ui) + 'static) {
        let z = self.z; let hot = ok && self.is_hot(i); let dn = self.is_down(i); let k = self.cr(q.h / 2.0); let bad = main && z.accent == C::rgb(0xFF453A); let full = if bad { C::rgb(look::RED) } else { z.ink };
        let (bg, ink) = if !ok { (z.fill.mul(0.5), z.faint) } else if main { (full.a(if dn { 0.78 } else if hot { 0.90 } else { 1.0 }), if bad { WHITE } else { z.bg }) } else { (if dn { z.fill.mul(2.0) } else if hot { z.fill.mul(1.6) } else { z.fill }, z.ink) };
        self.g.rr(q, k, bg); self.g.text(l, q.x + 6.0, q.cy(), q.w - 12.0, t(12.5).w(500).center(), ink); if ok { self.hit(q, i).on(f); } else { self.block(q, i); }
    }
    pub fn btn_w(&mut self, l: &str, _icon: &str) -> f32 { self.tw(l, t(12.5).w(500)) + 32.0 }
    pub fn switch_ctl(&mut self, x: f32, cy: f32, i: u64, on: bool, f: impl Fn(&mut Ui) + 'static) {
        let z = self.z; let to = if on { 1.0 } else { 0.0 }; let p = self.an(i, to, to).clamp(-0.1, 1.1); let q = r(x, cy - 11.0, 38.0, 22.0); self.g.rr(q, self.cr(11.0), z.fill.mul(1.3).mix(z.ink, p)); let d = 14.0 + if self.is_down(i) { 2.0 } else { 0.0 }; let c = z.ink.a(0.75).mix(z.bg.a(1.0), p); let kx = q.x + 11.0 + 16.0 * p; if self.round() > 0.3 { self.g.dot(kx, cy, d / 2.0, c); } else { self.g.rr(r(kx - d / 2.0, cy - d / 2.0, d, d), self.cr(7.0), c); } self.hit(q.inset(-3.0), i).on(f);
    }
    pub fn icon_btn(&mut self, q: R, i: u64, ic: &str, tip: &str, c: C, f: impl Fn(&mut Ui) + 'static) { let hot = self.is_hot(i); self.hover_fill(q, self.cr(q.h / 2.0), hot, self.is_down(i)); let c = if hot && c == self.z.dim { self.z.ink } else { c }; self.g.sign(ic, q.cx(), q.cy(), 1.7, c); self.hit(q, i).tip(tip).on(f); }
    /// A button that opens a list.
    pub fn pop_btn(&mut self, q: R, i: u64, l: &str, f: impl Fn(&mut Ui) + 'static) { let z = self.z; let hot = self.is_hot(i); self.g.rr(q, self.cr(q.h / 2.0), if hot { z.fill.mul(1.6) } else { z.fill }); self.g.text(l, q.x + 13.0, q.cy(), q.w - 36.0, t(12.5).w(500), z.ink); for n in 0..3 { self.g.px_dot(q.right() - 13.0, q.cy() + (n as f32 - 1.0) * 4.0, 2.0, z.dim); } self.hit(q, i).on(f); }
    /// One of a few: words side by side, the chosen one filled.
    pub fn seg_ctl(&mut self, q: R, i: u64, l: &[(&str, &str)], v: &str, f: rows::OnStr) {
        let z = self.z; let k = self.cr(q.h / 2.0); self.g.rr(q, k, z.fill.mul(0.75)); let st = t(12.0).w(500); let ws: Vec<f32> = l.iter().map(|x| self.g.tw(x.1, st) + 22.0).collect(); let tot: f32 = ws.iter().sum(); let k2 = q.w / tot.max(1.0); let ws: Vec<f32> = ws.iter().map(|w| w * k2).collect(); let n = l.iter().position(|x| x.0 == v).unwrap_or(0); let x0: f32 = ws[..n].iter().sum();
        let sx = self.an(id((i, "x")), x0, x0); let sw = self.an(id((i, "w")), ws[n], ws[n]); self.g.rr(r(q.x + sx, q.y, sw, q.h), k, z.ink); let mut x = q.x;
        for (m, (a, n2)) in l.iter().enumerate() { let b = r(x, q.y, ws[m], q.h); x += ws[m]; let hi = id((i, m)); let c = if m == n { z.bg.a(1.0) } else if self.is_hot(hi) { z.ink } else { z.dim }; self.g.text(n2, b.x + 2.0, b.cy(), b.w - 4.0, st.center(), c); let (f, a) = (f.clone(), a.to_string()); self.hit(b, hi).on(move |u| f(u, &a)); }
    }
    /// A row of dots that light up. The last one is red.
    #[allow(clippy::too_many_arguments)]
    pub fn dot_slider(&mut self, tr: R, i: u64, p: f32, f: impl Fn(&mut Ui, f32) + 'static) -> &mut Hit { let z = self.z; let n = ((tr.w / 7.0) as i32).max(5); let on = (p * (n - 1) as f32).round() as i32; for m in 0..n { let x = tr.x + tr.w * m as f32 / (n - 1) as f32; let here = m == on; let near = if self.down == i { (1.0 - (m - on).abs() as f32 / 3.0).max(0.0) } else { 0.0 }; self.g.px_dot(x, tr.cy(), if here { 9.0 } else { 3.0 + near * 2.0 }, if here { z.accent } else if m < on { z.ink } else { z.ink.a(0.22) }); } let f = Rc::new(f); self.hit(tr.pad(-9.0, 0.0), i).quiet().press(move |u| { let at = { let f = f.clone(); move |u: &mut Ui| { let p = ((u.mouse.0 - tr.x) / tr.w).clamp(0.0, 1.0); f(u, p); } }; at(u); u.grab(0.0, move |u, _, _| at(u), |_| {}); }) }
    /// One line of a card: what it is on the left, room for its control on the right.
    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, q: R, y: &mut f32, _ic: &str, _col: C, l: &str, hint: &str, room: f32) -> f32 { let z = self.z; let h = if hint.is_empty() { 40.0 } else { 50.0 }; let cy = *y + h / 2.0; let x = q.x + 20.0; let w = q.w - 40.0 - room; if hint.is_empty() { self.g.text(l, x, cy, w, t(13.0), z.ink); } else { self.g.text(l, x, cy - 9.0, w, t(13.0), z.ink); self.g.text(hint, x, cy + 9.0, w, t(11.5), z.dim); } *y += h; cy }

    // ---------------------------------------------------------------- menus
    /// The first few entries that have a sign of their own and no list behind them: they become a row of round buttons.
    fn menu_head(&self, l: &[menu::Item]) -> usize { if self.s.s("menuStyle") != "deck" { return 0; } let n = l.iter().take_while(|i| !i.sep && i.kids.is_empty() && !i.check && i.img.is_none() && i.dot.is_none() && dots::is_sign(&i.icon)).count(); if n < 3 || l.len() <= n { return 0; } n.min(5) }
    /// Where everything in a menu goes, and how large that makes it.
    fn menu_plan(&mut self, l: &[menu::Item]) -> (Vec<R>, f32, f32) {
        let style = self.s.s("menuStyle").to_string(); let st = t(self.s.n("menuText")); let ks = cap(10.0); let keys = self.s.b("menuKeys"); let pic = l.iter().any(|i| i.img.is_some() || i.dot.is_some()); let signs = self.s.b("menuSigns") && style != "plain" || pic; let (mut tw, mut kw) = (0.0f32, 0.0f32); let hd = self.menu_head(l);
        for i in &l[hd..] { let s = if style == "index" { t(self.s.n("menuText") + 3.0) } else { st }; tw = tw.max(self.tw(&i.label, s)); if keys && !i.key.is_empty() { let k = nice_key(&i.key).to_uppercase(); kw = kw.max(self.g.tw(&k, ks) + 26.0); } if !i.kids.is_empty() || i.check { kw = kw.max(24.0); } }
        let mw = (tw + kw + 28.0 + if signs || style == "index" { 28.0 } else { 0.0 } + 2.0 * PAD).max(if hd > 0 { hd as f32 * 46.0 + 2.0 * PAD } else { 0.0 }).clamp(self.s.n("menuWide").max(168.0), 460.0); let iw = mw - 2.0 * PAD; let mut o = vec![]; let mut y = PAD;
        if style == "tiles" && l.iter().filter(|i| !i.sep).count() >= 6 && !pic {
            // short names become tiles, three in a row; long ones and lists keep a line
            let w3 = iw / 3.0; let ts = t(11.5); let small: Vec<bool> = l.iter().map(|i| !i.sep && !i.head && i.kids.is_empty() && dots::is_sign(&i.icon) && self.g.tw(&i.label, ts) < w3 - 10.0).collect(); let mut n = 0; while n < l.len() { if small[n] { let run = small[n..].iter().take_while(|x| **x).count(); if run < 3 { for _ in 0..run { let h = row_h(&l[n]); o.push(r(PAD, y, iw, h)); y += h; n += 1; } continue; } let cols = run.min(3); let w = iw / cols as f32; for k in 0..run { o.push(r(PAD + (k % cols) as f32 * w, y + (k / cols) as f32 * 58.0, w, 58.0)); } y += run.div_ceil(cols) as f32 * 58.0; n += run; } else { let h = row_h(&l[n]); o.push(r(PAD, y, iw, h)); y += h; n += 1; } } return (o, mw, y + PAD);
        }
        if hd > 0 { let w = iw / hd as f32; for k in 0..hd { o.push(r(PAD + k as f32 * w, y, w, 46.0)); } y += 64.0; }
        for i in &l[hd..] { let h = if style == "index" && !i.sep { row() + 4.0 } else { row_h(i) }; o.push(r(PAD, y, iw, h)); y += h; } (o, mw, y + PAD)
    }
    pub fn paint_menu(&mut self) {
        let Some(mut m) = self.menu.take() else { return }; let mut z = self.z;
        // the clearer the menu, the more of a page shows through it, so the quiet parts have to speak up
        let see = if self.glass_now() == "off" { 0.0 } else { ((88.0 - self.s.n("menuAlpha")) / 44.0).clamp(0.0, 1.0) }; if see > 0.0 { let up = |c: C, to: f32| z.ink.a((c.a + (to - c.a) * see).max(c.a)); (z.dim, z.faint) = (up(z.dim, 0.9), up(z.faint, 0.66)); }
        let style = self.s.s("menuStyle").to_string(); let st = t(self.s.n("menuText")); let (w, h) = (self.w, self.h); let key = m.key; let ks = cap(10.0); let mark = self.s.s("menuMark").to_string();
        for n in 0..m.lv.len() {
            if !m.lv[n].placed {
                let l = m.lv[n].items.clone(); let (spots, mw, full) = self.menu_plan(&l); let mw = mw.min(w - 16.0); let mh = full.min(h - 16.0); let v = &mut m.lv[n]; v.h = full; v.spots = spots; let (mut x, mut y) = v.at; let up = v.up || y + mh > h - 8.0 && n == 0 && y > h / 2.0; if n == 0 { if up { y -= mh; } if x + mw > w - 8.0 { x = if x - mw > 8.0 { x - mw } else { w - mw - 8.0 }; } } else if x + mw > w - 8.0 { x = v.owner.x - mw + 2.0; } v.up = up;
                v.r = r(x.within(8.0, (w - mw - 8.0).max(8.0)), y.within(8.0, (h - mh - 8.0).max(8.0)), mw, mh); v.placed = true;
            }
            let q = m.lv[n].r; let up = m.lv[n].up; let km = (self.s.n("kMenu") / 100.0).min(3.0); let p = if km > 0.0 { self.an(id((key, n)), 1.0, 0.0) } else { 1.0 }; let hh = q.h * (1.0 - 0.18 * km.min(2.0) * (1.0 - p.min(1.0))); let b = if up { r(q.x, q.bottom() - hh, q.w, hh) } else { r(q.x, q.y, q.w, hh) }; let rad = self.cr(24.0).min(hh / 2.0); self.g.push(0.0, 0.0, 1.0, 0.0, 0.0, (p * 1.5).clamp(0.0, 1.0)); self.glass(b, rad, z.menu, 1.0, 1.0);
            self.g.clip(b.inset(1.0)); let hd = self.menu_head(&m.lv[n].items); let pic = m.lv[n].items.iter().any(|i| i.img.is_some() || i.dot.is_some()); let signs = self.s.b("menuSigns") && style != "plain"; let sc = m.lv[n].scroll; let mut nth = 0;
            for (k, it) in m.lv[n].items.iter().enumerate() {
                let s = m.lv[n].spot(k); let q2 = s.to(q.x, q.y - sc); if !it.sep && !it.head { nth += 1; } if self.g.away(&q2) { continue; } if it.sep { if !(hd > 0 && k == hd) { self.g.rect(r(q2.x + 14.0, q2.cy() - 0.5, q2.w - 28.0, 1.0), z.line); } continue; }
                let on = m.lv[n].sel == Some(k); let ink = if it.off { z.faint } else if it.danger { z.accent.mix(z.ink, 0.12) } else { z.ink }; let hi = id((key, n, k)); let icon = dots::is_sign(&it.icon); let dim = if it.off { z.faint } else if it.danger { ink } else if on { z.ink } else { z.dim };
                if k < hd { let d = 36.0; let c = q2.center(d, d); if see > 0.0 { self.g.rr(c, self.cr(d / 2.0), z.bg.a(0.34 * see)); } self.g.rr(c, self.cr(d / 2.0), if on && !it.off { z.ink } else { z.fill.mul(0.8) }); self.g.sign(&it.icon, c.cx(), c.cy(), 1.8, if on && !it.off { z.bg.a(1.0) } else { ink }); if !it.off { self.hit(q2, hi).quiet().tip(it.label.clone()).on(move |u| u.choose(n, k)); } else { self.block(q2, hi); } continue; }
                if s.w < q.w - 2.0 * PAD - 2.0 || s.h > 50.0 { if on { self.g.rr(q2.inset(2.0), self.cr(18.0), z.pick); } self.g.sign(&it.icon, q2.cx(), q2.y + 21.0, 1.9, dim); let s2 = if it.label.is_empty() { String::new() } else { it.label.clone() }; self.g.text(&s2, q2.x + 3.0, q2.y + 43.0, q2.w - 6.0, t(11.5).center(), ink); if it.check { self.g.px_dot(q2.right() - 12.0, q2.y + 12.0, 6.0, z.accent); } if !it.off { self.hit(q2, hi).quiet().on(move |u| u.choose(n, k)); } else { self.block(q2, hi); } continue; }
                if on { match mark.as_str() { "dot" => self.g.px_dot(q2.x + 5.0, q2.cy(), 6.0, z.accent), "line" => self.g.rr(r(q2.x + 14.0, q2.bottom() - 4.0, q2.w - 28.0, 1.5), 0.7, z.ink), "ink" => self.g.rr(q2, (rad - PAD).max(0.0).min(q2.h / 2.0), z.ink), _ => self.g.rr(q2, (rad - PAD).max(0.0).min(q2.h / 2.0), z.pick) } } let inv = on && mark == "ink" && !it.off; let (ink, dim) = if inv { (z.bg.a(1.0), z.bg.a(0.75)) } else { (ink, dim) }; let mut x = q2.x + 14.0;
                if it.head { let l = it.label.to_uppercase(); self.g.text(&l, x, q2.cy(), q2.right() - 14.0 - x, cap(10.0), z.dim); self.block(q2, hi); continue; }
                if style == "index" { self.g.text(&format!("{nth:02}"), x, q2.cy(), 24.0, cap(9.5), if inv { dim } else { z.faint }); x += 30.0; } else if pic || signs { let cx = x + 6.0; if let Some(d) = it.dot { self.g.dot(cx, q2.cy(), 5.0, d); } else if let Some(im) = &it.img { let grey = self.icon_style() != "original"; self.pic_(im, r(cx - 8.0, q2.cy() - 8.0, 16.0, 16.0), 4.0, 1.0, grey, 96); } else if signs && icon { self.g.sign(&it.icon, cx, q2.cy(), 1.45, dim); } x += 28.0; }
                let mut end = q2.right() - 14.0; if !it.kids.is_empty() { self.g.sign("fwd", end - 3.0, q2.cy(), 1.3, if inv { dim } else { z.dim }); end -= 18.0; } else if it.check { self.g.px_dot(end - 3.0, q2.cy(), 7.0, if inv { dim } else { z.accent }); end -= 16.0; } else if !it.key.is_empty() && self.s.b("menuKeys") { let k = nice_key(&it.key).to_uppercase(); let kw = self.g.tw(&k, ks); self.g.text(&k, end - kw, q2.cy(), kw + 2.0, ks, if inv { dim } else { z.faint }); end -= kw + 14.0; }
                self.txt(&it.label, x, q2.cy(), end - x, if style == "index" { t(self.s.n("menuText") + 3.0).w(if on { 500 } else { 400 }) } else { st }, ink); if !it.off { self.hit(q2, hi).quiet().on(move |u| u.choose(n, k)); } else { self.block(q2, hi); }
            }
            if hd > 0 { let s = m.lv[n].sel.filter(|s| *s < hd).map(|s| m.lv[n].items[s].label.clone()).unwrap_or_default(); let y = q.y - sc + PAD + 53.0; if !s.is_empty() { self.g.text(&s.to_uppercase(), q.x + 12.0, y, q.w - 24.0, cap(9.5).center(), z.ink); } else { for i in 0..5 { self.g.px_dot(q.cx() + (i as f32 - 2.0) * 6.0, y, 2.0, z.faint); } } }
            self.g.unclip(); if m.lv[n].h > q.h + 1.0 { if m.lv[n].scroll > 0.5 { self.g.sign("up", q.cx(), q.y + 9.0, 1.2, z.dim); } if m.lv[n].scroll < m.lv[n].h - q.h - 0.5 { self.g.sign("down", q.cx(), q.bottom() - 9.0, 1.2, z.dim); } }
            self.g.pop();
        }
        if self.menu.is_none() { self.menu = Some(m); }
    }
}
