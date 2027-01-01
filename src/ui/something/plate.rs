//! The address panel and the list of suggestions.
use crate::util::Within;
use super::*; use super::omni::*;
impl Ui {
    // ---------------------------------------------------------------- drawing
    /// The rows under the field. Gives back how tall they are.
    pub fn sug_rows(&mut self, q: R, rowh: f32, size: f32) {
        let l = self.omni.items.clone(); let z = self.z; let mut y = q.y; let k = self.rad("kMenuC", 9.0).min(14.0);
        for (n, it) in l.iter().enumerate() {
            let b = r(q.x, y, q.w, rowh); y += rowh; if b.y > q.bottom() { break; } let i = id(("sug", n)); let on = self.omni.sel == n as i32; if on { self.g.rr(b, k, z.accent); } let ink = if on { z.on } else { z.ink }; let soft = if on { z.on.a(0.75) } else { z.dim };
            let cx = b.x + 21.0; match &it.img { Some(im) => { self.pic(im, r(cx - 8.0, b.cy() - 8.0, 16.0, 16.0), 3.5, 1.0); } None => self.g.icon(&it.icon, cx, b.cy(), 16.0, 1.45, soft) }
            let st = t(size); let sw = if it.sub.is_empty() { 0.0 } else { self.tw(&it.sub, t(size - 1.5)).min(b.w * 0.42) }; let lw = b.w - 42.0 - sw - 26.0; self.txt(&it.label, b.x + 40.0, b.cy(), lw, st, ink); if sw > 0.0 { self.txt(&it.sub, b.right() - 12.0 - sw, b.cy(), sw + 2.0, t(size - 1.5), soft); }
            self.hit(b, i).quiet().on(move |u| { let m = u.mods; u.omni_go(n as i32, m) }).mid(move |u| u.omni_go(n as i32, Mods { ctrl: true, ..Default::default() })).press(move |u| u.omni.sel = n as i32); if self.hot == i && self.omni.sel != n as i32 && self.down == 0 && self.moved_since(i) { self.omni.sel = n as i32; self.redraw(); }
        }
    }
    /// The list appears under a resting mouse; only a mouse that moves may pick from it.
    fn moved_since(&mut self, _i: u64) -> bool { let k = format!("{:?}", self.mouse); if self.last.get("omni-mouse") == Some(&k) { return false; } let first = !self.last.contains_key("omni-mouse"); self.last.insert("omni-mouse", k); !first }
    pub fn omni_input(&mut self, q: R, size: f32, ph: &str, align: u8) { let g = self.ghost(); let i = id("omni"); let st = T { align, ..t(size) }; let f = self.field(i, q, "", field::Fs { ph, t: st, multi: false, boxed: false, pad: 0.0, ghost: &g, max: 8000 }); f.change = Some(Rc::new(|u, _| { u.omni.fresh = false; u.omni.sel = 0; u.refresh_omni(); })); f.keys = Some(Rc::new(|u, k| u.omni_key(k))); f.blur = None; }
    pub fn paint_omni(&mut self) {
        if self.omni.on && self.omni.place == Place::Home { self.paint_home_list(); } let ro = self.a.now(id("omni-in")).unwrap_or(0.0); if !self.omni.on || self.omni.place == Place::Home { if ro > 0.0 { self.a.set(id("omni-in"), 0.0); } return; }
        let z = self.z; let p = self.an(id("omni-in"), 1.0, 0.0); let n = self.omni.items.len() as f32; let ph = if self.omni.new_tab { "Open in a new tab" } else { "Search or type an address" };
        if self.omni.place == Place::Over {
            let q = self.page_rect(); let w = (q.w - 60.0).clamp(280.0, 660.0); let (fh, rh) = (54.0, 38.0); let show = if n > 0.0 { n * rh + 15.0 } else { 0.0 }; let hh = self.an(id("omni-h"), fh + show, fh + show).within(fh, self.h - 40.0); let b = r(q.cx() - w / 2.0, (q.y + q.h * 0.17).min(self.h - hh - 20.0).max(q.y + 16.0), w, hh); self.omni.area = b;
            self.block(r(0.0, 0.0, self.w, self.h), id("omni-back")); self.g.push(0.0, (1.0 - p) * -10.0, 0.97 + 0.03 * p, b.cx(), b.y, (p * 1.5).min(1.0)); let rad = self.rad("kBox", 16.0).min(27.0); self.glass(b, rad, z.panel, 1.0, 1.4); self.block(b, id("omni-box"));
            self.g.clip(b); self.g.icon("search", b.x + 27.0, b.y + fh / 2.0, 20.0, 1.7, z.dim); self.omni_input(r(b.x + 50.0, b.y + 8.0, b.w - 66.0, fh - 16.0), 19.0, ph, 0); if n > 0.0 { self.g.rect(r(b.x + 14.0, b.y + fh, b.w - 28.0, 1.0), z.line); self.sug_rows(r(b.x + 7.0, b.y + fh + 8.0, b.w - 14.0, n * rh), rh, 13.5); } self.g.unclip(); self.g.pop();
        } else {
            let Some(a) = self.addr_rect() else { return self.close_omni(false) }; let top = self.top(); let w = if top { a.w.max(420.0) } else { a.w.max(440.0) }.min(self.w - 20.0); let fh = a.h.max(32.0) + 4.0; let rh = 32.0; let list = if self.omni.fresh { 0.0 } else { n * rh + 11.0 }; let x = if top { a.cx() - w / 2.0 } else if self.s.s("tabsEdge") == "left" { a.x - 2.0 } else { a.right() - w + 2.0 }.within(8.0, (self.w - w - 8.0).max(8.0)); let grow = self.an(id("omni-w"), 1.0, 0.0); let w0 = a.w + (w - a.w) * p.min(1.0); let _ = grow; let up = top && self.s.s("barEdge") == "bottom"; let hh = fh + list; let b = r(if top { a.cx() - w0 / 2.0 } else { x }, if up { a.bottom() + 2.0 - hh } else { a.y - 2.0 }, w0, hh); self.omni.area = b;
            let rad = (self.rad("kAddr", 8.0)).min(fh / 2.0).max(8.0).min(14.0); self.glass(b, rad, z.panel, 1.0, 1.0); self.block(b, id("omni-box")); let fy = if up { b.bottom() - fh } else { b.y }; let f = r(b.x, fy, b.w, fh); self.g.line(f.inset(1.5), rad, 2.0, z.accent.a(0.55)); self.g.clip(b); self.g.icon("search", f.x + 17.0, f.cy(), 14.0, 1.6, z.dim); self.omni_input(r(f.x + 32.0, f.y, f.w - 44.0, f.h), 13.5, ph, 0); if list > 0.0 { let ly = if up { b.y + 5.0 } else { f.bottom() + 5.0 }; self.sug_rows(r(b.x + 5.0, ly, b.w - 10.0, n * rh), rh, 13.0); } self.g.unclip();
        }
    }
}
