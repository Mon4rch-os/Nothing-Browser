//! How buttons, switches, menus and glass look here.
use crate::util::Within;
use super::*; use super::menu::{nice_key, row_h, Item};
pub fn row() -> f32 { 26.0 } pub const SEP: f32 = 11.0; pub const PAD: f32 = 5.0;
/// Things only this browser keeps in mind.
#[derive(Default)] pub struct Own;
impl Ui {
    pub fn takes(&mut self, _t: &str, _v: &Value) -> bool { false }
    pub fn ran_own(&mut self, _i: &str, _name: &str, _v: &Value) {}
    pub fn run_own(&mut self, _i: &str) {}
    pub fn menu_own(&self) -> Vec<menu::Item> { vec![] }
    pub fn page_extra(&self, _text: &str) -> Vec<menu::Item> { vec![] }
    pub fn file_extra(&self, _path: &str) -> Vec<menu::Item> { vec![] }
    pub fn suggest_own(&self, _q: &str, _lq: &str) -> Vec<(usize, omni::Sug)> { vec![] }
    pub fn started(&mut self) {}
    pub fn escape_own(&mut self) -> bool { false }
    pub fn counting(&self) -> bool { ["wTL", "wTR", "wBL", "wBR"].iter().any(|w| matches!(self.s.s(w), "count" | "timer")) }
    /// Where a card goes that belongs to `at`, if it isn't below it.
    pub fn pop_spot(&self, _at: R, _w: f32, _h: f32) -> Option<(f32, f32)> { None }
    pub fn got_mem(&mut self, _m: &Value) {}
    pub fn picked_own(&mut self, _what: &str, _p: &str) {}
    pub fn light_up(&mut self, _kind: u8) {}
    /// Something worth a sign has happened. Here the message alone says it.
    pub fn signal(&mut self, _icon: &str) {}
    /// Nothing small moves on its own here.
    pub fn paint_chip(&mut self) {}
    /// A see-through sheet with a soft shadow and a fine edge: menus, windows, cards.
    pub fn glass(&mut self, q: R, rad: f32, fill: C, a: f32, shadow: f32) {
        let sh = self.s.n("shadow") / 100.0; let al = self.g.alpha * a; let dark = self.z.dark;
        self.g.shadow(q, rad, 34.0 * shadow, 10.0 * shadow, (if dark { 0.30 } else { 0.16 }) * sh); self.g.shadow(q, rad, 5.0, 1.0, (if dark { 0.22 } else { 0.10 }) * sh);
        let see = self.real_glass && fill.a < 1.0 && self.s.s("glass") != "off";
        if see { self.panes.push(Pane { r: q, rad, a: al }); }
        let c = if see { fill } else { fill.a(1.0) };
        self.g.rr(q, rad, c);
        // light catches the upper edge, the way glass does
        let e = self.g.px(); if dark { self.g.line(q.inset(-e), rad + e, e, BLACK.a(0.55)); self.g.line(q, rad, e, WHITE.a(0.16)); } else { self.g.line(q.inset(-e), rad + e, e, BLACK.a(0.13)); self.g.line(q, rad, e, WHITE.a(0.5)); }
    }
    // ---------------------------------------------------------------- shared controls
    #[allow(clippy::too_many_arguments)]
    pub fn push_btn(&mut self, q: R, i: u64, l: &str, icon: &str, main: bool, ok: bool, f: impl Fn(&mut Ui) + 'static) { let z = self.z; let hot = ok && self.is_hot(i); let dn = self.is_down(i); let k = self.rad("kCtl", 7.0).min(q.h / 2.0); let (bg, ink) = if !ok { (z.fill.mul(0.6), z.faint) } else if main { (if dn { z.accent.mix(BLACK, 0.18) } else if hot { z.accent.mix(WHITE, 0.10) } else { z.accent }, z.on) } else { (if dn { z.fill.mul(2.0) } else if hot { z.fill.mul(1.5) } else { z.fill }, z.ink) }; self.g.rr(q, k, bg); self.g.line(q, k, self.g.px(), if main && ok { WHITE.a(0.18) } else { z.ink.a(0.10) }); let st = t(13.0).w(if main { 500 } else { 400 }); let has = icons::find(icon).is_some(); let tw = self.tw(l, st).min(q.w - 16.0); let iw = if has { 20.0 } else { 0.0 }; let x = q.cx() - (tw + iw) / 2.0; if has { self.g.icon(icon, x + 7.0, q.cy(), 14.0, 1.4, ink); } self.g.text(l, x + iw, q.cy(), tw + 2.0, st, ink); if ok { self.hit(q, i).on(f); } else { self.block(q, i); } }
    /// A button as wide as its words. Gives back its width.
    pub fn btn_w(&mut self, l: &str, icon: &str) -> f32 { self.tw(l, t(13.0).w(500)) + 26.0 + if icons::find(icon).is_some() { 20.0 } else { 0.0 } }
    pub fn switch_ctl(&mut self, x: f32, cy: f32, i: u64, on: bool, f: impl Fn(&mut Ui) + 'static) { let z = self.z; let p = self.an(i, if on { 1.0 } else { 0.0 }, if on { 1.0 } else { 0.0 }).clamp(-0.1, 1.1); let q = r(x, cy - 11.0, 38.0, 22.0); let k = 11.0f32.min(self.rad("kCtl", 11.0).max(4.0)); let off = z.ink.a(if z.dark { 0.20 } else { 0.16 }); self.g.rr(q, k, off.mix(if z.accent.lum() > 0.9 && z.dark { z.accent.a(0.85) } else { z.accent }, p)); let kw = if self.is_down(i) { 21.0 } else { 18.0 }; let kx = q.x + 2.0 + (q.w - 4.0 - kw) * p; let kn = r(kx, q.y + 2.0, kw, 18.0); let kk = (k - 2.0).max(2.0); self.g.shadow(kn, kk, 3.0, 1.0, 0.25); self.g.rr(kn, kk, if z.dark && z.accent.lum() > 0.9 && on { C::rgb(0x1C1C1E) } else { WHITE }); self.hit(q.inset(-3.0), i).on(f); }
    pub fn icon_btn(&mut self, q: R, i: u64, ic: &str, tip: &str, c: C, f: impl Fn(&mut Ui) + 'static) { self.hover_fill(q, self.rad("kCtl", 6.0).min(q.h / 2.0), self.is_hot(i), self.is_down(i)); let hot = self.is_hot(i); let c = if hot && c == self.z.dim { self.z.ink } else { c }; self.g.icon(ic, q.cx(), q.cy(), 14.0, 1.5, c); self.hit(q, i).tip(tip).on(f); }

    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, q: R, y: &mut f32, ic: &str, col: C, l: &str, hint: &str, room: f32) -> f32 { let z = self.z; let h = if hint.is_empty() { 38.0 } else { 46.0 }; let cy = *y + h / 2.0; if !ic.is_empty() { self.g.rr(r(q.x + 14.0, cy - 12.0, 24.0, 24.0), 6.0, col); self.g.icon(ic, q.x + 26.0, cy, 14.0, 1.5, WHITE); } let x = q.x + if ic.is_empty() { 16.0 } else { 48.0 }; let w = q.right() - x - 16.0 - room; if hint.is_empty() { self.g.text(l, x, cy, w, t(13.0), z.ink); } else { self.g.text(l, x, cy - 8.0, w, t(13.0), z.ink); self.g.text(hint, x, cy + 9.0, w, t(11.5), z.dim); } *y += h; cy }
    pub fn paint_menu(&mut self) {
        let Some(mut m) = self.menu.take() else { return }; let z = self.z; let st = t(13.0); let km = self.s.n("kMenu") / 100.0; let (w, h) = (self.w, self.h); let key = m.key;
        for n in 0..m.lv.len() {
            if !m.lv[n].placed {
                let mut tw: f32 = 0.0; let mut kw: f32 = 0.0; let mut ic = false; let l: Vec<Item> = m.lv[n].items.clone(); for i in &l { tw = tw.max(self.tw(&i.label, st)); if !i.key.is_empty() { kw = kw.max(self.tw(&nice_key(&i.key), t(12.0)) + 26.0); } if !i.kids.is_empty() { kw = kw.max(22.0); } ic |= !i.icon.is_empty() || i.img.is_some() || i.check || i.dot.is_some(); }
                let mw = (tw + kw + 26.0 + if ic { 26.0 } else { 0.0 } + 2.0 * PAD).clamp(150.0, 420.0); let full = l.iter().map(row_h).sum::<f32>() + 2.0 * PAD; let mh = full.min(h - 16.0); let v = &mut m.lv[n]; v.h = full; let (mut x, mut y) = v.at; let up = v.up || y + mh > h - 8.0 && n == 0 && y > h / 2.0; if n == 0 { if up { y -= mh; } if x + mw > w - 8.0 { x = if x - mw > 8.0 { x - mw } else { w - mw - 8.0 }; } } else if x + mw > w - 8.0 { x = v.owner.x - mw + 4.0; } v.up = up;
                v.r = r(x.within(8.0, (w - mw - 8.0).max(8.0)), y.within(8.0, (h - mh - 8.0).max(8.0)), mw, mh); v.placed = true;
            }
            let q = m.lv[n].r; let up = m.lv[n].up; let i = id((key, n)); let p = self.an(i, 1.0, if km > 0.0 { 0.0 } else { 1.0 }); let sc = 1.0 - (1.0 - p) * 0.07 * km; let al = (p * 1.6).clamp(0.0, 1.0); let (ox, oy) = (if n == 0 { m.lv[0].at.0.within(q.x, q.right()) } else { q.x }, if up { q.bottom() } else { q.y });
            self.g.push(0.0, 0.0, sc, ox, oy, al); let rad = self.rad("kMenuC", 11.0).min(18.0); let fill = z.menu;
            let sq = r(ox + (q.x - ox) * sc, oy + (q.y - oy) * sc, q.w * sc, q.h * sc); let np = self.panes.len(); self.glass(q, rad, fill, 1.0, 0.8); if self.panes.len() > np { self.panes[np].r = sq; }
            self.g.clip(q.inset(1.0)); let ic = m.lv[n].items.iter().any(|i| !i.icon.is_empty() || i.img.is_some() || i.check || i.dot.is_some()); let mut y = q.y + PAD - m.lv[n].scroll; let deeper = m.lv.len() > n + 1; let _ = deeper;
            for (k, it) in m.lv[n].items.iter().enumerate() {
                let rh = row_h(it); let q2 = r(q.x + PAD, y, q.w - 2.0 * PAD, rh); y += rh; if self.g.away(&q2) { continue; } if it.sep { self.g.rect(r(q2.x + 9.0, q2.cy() - 0.5, q2.w - 18.0, 1.0), z.line); continue; }
                let on = m.lv[n].sel == Some(k); if on { self.g.rr(q2, (rad - PAD).max(2.0), if it.danger { C::rgb(0xFF453A) } else { z.accent }); }
                let ink = if on { if it.danger { WHITE } else { z.on } } else if it.off { z.faint } else if it.danger { C::rgb(if z.dark { 0xFF6961 } else { 0xD70015 }) } else { z.ink }; let soft = if on { ink.a(0.8) } else { z.dim }; let mut x = q2.x + 9.0;
                if ic { let cx = x + 8.0; if it.check { self.g.icon("check", cx, q2.cy(), 14.0, 1.9, ink); } else if let Some(d) = it.dot { self.g.dot(cx, q2.cy(), 5.5, d); self.g.ring(cx, q2.cy(), 5.5, 0.8, z.ink.a(0.2)); } else if let Some(im) = &it.img { self.pic(im, r(cx - 8.0, q2.cy() - 8.0, 16.0, 16.0), 3.5, 1.0); } else if !it.icon.is_empty() { self.g.icon(&it.icon, cx, q2.cy(), 15.0, 1.35, if it.danger && !on { ink } else { soft }); } x += 26.0; }
                let mut end = q2.right() - 9.0; if !it.kids.is_empty() { self.g.icon("chevronright", end - 3.0, q2.cy(), 12.0, 1.6, soft); end -= 18.0; } else if !it.key.is_empty() { let k = nice_key(&it.key); let kw = self.tw(&k, t(12.0)); self.txt(&k, end - kw, q2.cy(), kw + 2.0, t(12.0), if on { ink.a(0.85) } else { z.faint }); end -= kw + 14.0; }
                self.txt(&it.label, x, q2.cy(), end - x, if it.head { t(11.5).w(600) } else { st }, if it.head { z.dim } else { ink });
                let hi = id((key, n, k)); if !it.off { self.hit(q2, hi).quiet().on(move |u| u.choose(n, k)); } else { self.block(q2, hi); }
            }
            self.g.unclip(); if m.lv[n].h > q.h + 1.0 { let c = z.ink.a(0.5); if m.lv[n].scroll > 0.5 { self.g.icon("chevronup", q.cx(), q.y + 8.0, 11.0, 1.8, c); } if m.lv[n].scroll < m.lv[n].h - q.h - 0.5 { self.g.icon("chevrondown", q.cx(), q.bottom() - 8.0, 11.0, 1.8, c); } }
            self.g.pop();
        }
        let _ = m.wide; if self.menu.is_none() { self.menu = Some(m); }
    }

}
