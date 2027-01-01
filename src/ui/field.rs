//! Text fields: caret, selection, clipboard, undo. One line or many.
use crate::util::Within;
use super::*;
pub type OnText = Rc<dyn Fn(&mut Ui, &str)>;
#[derive(Clone, Default)]
pub struct Field { pub text: String, pub caret: usize, pub mark: usize, pub sx: f32, pub multi: bool, pub change: Option<OnText>, pub enter: Option<OnText>, pub blur: Option<OnText>, pub keys: Option<Rc<dyn Fn(&mut Ui, &str) -> bool>>, st: Option<T>, area: R, undo: Vec<(String, usize)>, redo: Vec<(String, usize)>, last_edit: f64, pub blink: f64, max: usize, pub dirty: bool }
/// How a field looks.
#[derive(Clone, Copy)]
pub struct Fs<'a> { pub ph: &'a str, pub t: T, pub multi: bool, pub boxed: bool, pub pad: f32, pub ghost: &'a str, pub max: usize }
pub fn fs(ph: &str) -> Fs<'_> { Fs { ph, t: gfx::t(13.0), multi: false, boxed: true, pad: 9.0, ghost: "", max: 100_000 } }

// positions count UTF-16 units, the way Windows' text layout does
fn byte(s: &str, u: usize) -> usize { let mut n = 0; for (i, c) in s.char_indices() { if n >= u { return i; } n += c.len_utf16(); } s.len() }
fn len(s: &str) -> usize { s.encode_utf16().count() }
fn left(s: &str, u: usize) -> usize { let b = byte(s, u); s[..b].chars().next_back().map(|c| u - c.len_utf16().min(u)).unwrap_or(0) }
fn right(s: &str, u: usize) -> usize { let b = byte(s, u); s[b..].chars().next().map(|c| u + c.len_utf16()).unwrap_or(u) }
fn word_left(s: &str, u: usize) -> usize { let b = byte(s, u); let c: Vec<char> = s[..b].chars().collect(); let mut i = c.len(); while i > 0 && !c[i - 1].is_alphanumeric() { i -= 1; } while i > 0 && c[i - 1].is_alphanumeric() { i -= 1; } c[..i].iter().map(|c| c.len_utf16()).sum() }
fn word_right(s: &str, u: usize) -> usize { let b = byte(s, u); let c: Vec<char> = s[b..].chars().collect(); let mut i = 0; while i < c.len() && !c[i].is_alphanumeric() { i += 1; } while i < c.len() && c[i].is_alphanumeric() { i += 1; } u + c[..i].iter().map(|c| c.len_utf16()).sum::<usize>() }

impl Field {
    pub fn sel(&self) -> (usize, usize) { (self.caret.min(self.mark), self.caret.max(self.mark)) }
    pub fn picked(&self) -> String { let (a, b) = self.sel(); self.text[byte(&self.text, a)..byte(&self.text, b)].into() }
    fn put(&mut self, ins: &str, now: f64) {
        let (a, b) = self.sel(); let ins: String = if self.multi { ins.replace("\r\n", "\n").replace('\r', "\n") } else { ins.replace("\r\n", " ").replace(['\n', '\r', '\t'], " ") };
        let room = self.max.saturating_sub(len(&self.text) - (b - a)); let ins: String = { let mut n = 0; ins.chars().take_while(|c| { n += c.len_utf16(); n <= room }).collect() };
        if now - self.last_edit > 700.0 || a != b || ins.chars().count() != 1 { self.undo.push((self.text.clone(), self.caret)); if self.undo.len() > 100 { self.undo.remove(0); } } self.redo.clear(); self.last_edit = now;
        let (x, y) = (byte(&self.text, a), byte(&self.text, b)); self.text.replace_range(x..y, &ins); self.caret = a + len(&ins); self.mark = self.caret; self.blink = now; self.dirty = true;
    }
    pub fn all(&mut self) { self.mark = 0; self.caret = len(&self.text); }
    pub fn set(&mut self, s: &str) { if self.text != s { self.text = s.into(); self.caret = len(s); self.mark = self.caret; self.undo.clear(); self.redo.clear(); self.sx = 0.0; } self.dirty = false; }
}
impl Ui {
    pub fn field_text(&self, i: u64) -> String { self.fields.get(&i).map(|f| f.text.clone()).unwrap_or_default() }
    pub fn field_at(&self, i: u64, x: f32, y: f32) -> bool { self.fields.get(&i).is_some_and(|f| f.area.has(x, y)) }
    /// Give a field the keyboard. With `all`, what is in it is selected.
    pub fn focus_field(&mut self, i: u64, all: bool) { if self.focus != Some(i) { self.blur(); } let n = self.now; let f = self.fields.entry(i).or_default(); if f.max == 0 { f.max = 100_000; } if all { f.all(); } else { f.caret = len(&f.text); f.mark = f.caret; } f.blink = n; self.focus = Some(i); self.focus_ui(); self.redraw(); }
    pub fn blur(&mut self) { let Some(i) = self.focus.take() else { return }; if let Some(f) = self.fields.get(&i).cloned() { if f.dirty { if let Some(b) = f.blur { b(self, &f.text); } if let Some(f) = self.fields.get_mut(&i) { f.dirty = false; } } } self.redraw(); }
    fn changed(&mut self, i: u64) { if let Some(f) = self.fields.get(&i) { if let (Some(c), t) = (f.change.clone(), f.text.clone()) { c(self, &t); } } }
    pub fn field_insert(&mut self, i: u64, s: &str) { if s == " " { self.sfx("space"); } else if s != "\n" && s.chars().count() == 1 { self.sfx("key"); } let n = self.now; if let Some(f) = self.fields.get_mut(&i) { f.put(s, n); self.changed(i); self.redraw(); } }
    /// Draws a field and keeps it working. While it isn't being typed in, it shows `val`.
    pub fn field(&mut self, i: u64, q: R, val: &str, o: Fs) -> &mut Field {
        let on = self.focus == Some(i); let now = self.now; let st = self.st(if o.multi { o.t.wrap() } else { o.t }); let z = self.z; let k = self.rad("kCtl", 8.0).min(q.h / 2.0);
        if o.boxed { let c = if z.dark { BLACK.a(0.22) } else { WHITE.a(0.75) }; self.g.rr(q, k, c); if on { self.g.line(q.inset(-2.5), k + 2.5, 3.0, z.accent.a(0.45)); } self.g.line(q, k, self.g.px(), z.ink.a(if z.dark { 0.14 } else { 0.18 })); }
        let area = q.pad(o.pad, if o.multi { 7.0 } else { 0.0 }); let w = area.w;
        { let f = self.fields.entry(i).or_insert_with(|| Field { text: val.into(), ..Default::default() }); if !on { f.set(val); } f.multi = o.multi; f.st = Some(st); f.area = q; f.max = o.max; }
        let f = self.fields[&i].clone(); let (a, b) = f.sel();
        self.g.clip(area.pad(-2.0, if o.multi { -3.0 } else { 0.0 }));
        if o.multi {
            let h = self.g.th(if f.text.is_empty() { " " } else { &f.text }, st, w); let mut sy = f.sx; let (_, cy, ch) = self.g.caret(&f.text, st, w, f.caret);
            if on { if cy - sy < 0.0 { sy = cy; } if cy + ch - sy > area.h { sy = cy + ch - area.h; } } sy = sy.within(0.0, (h - area.h).max(0.0)); if let Some(f) = self.fields.get_mut(&i) { f.sx = sy; }
            if on && a != b { let mut p = a; while p < b { let (x, y, hh) = self.g.caret(&f.text, st, w, p); let mut e = p; let mut x2 = x; while e < b { let n = right(&f.text, e); let (nx, ny, _) = self.g.caret(&f.text, st, w, n); if ny > y + 1.0 { x2 = x2.max(x) + 4.0; e = n; break; } x2 = nx; e = n; } self.g.rect(r(area.x + x, area.y + y - sy, (x2 - x).max(3.0), hh), z.accent.a(0.35)); if e == p { break; } p = e; } }
            if f.text.is_empty() { self.g.para(o.ph, area.x, area.y - sy, w, st, z.faint); } else { self.g.para(&f.text, area.x, area.y - sy, w, st, z.ink); }
            if on && self.page_focus_blink(now, f.blink) { let (x, y, hh) = self.g.caret(&f.text, st, w, f.caret); self.g.rr(r(area.x + x - 0.75, area.y + y - sy, 1.5, hh), 0.7, z.accent); }
        } else {
            let cy = q.cy(); let (cx, _, _) = self.g.caret(&f.text, st, 0.0, f.caret); let tw = self.g.tw(&f.text, st); let mut sx = f.sx; if on { if cx - sx < 0.0 { sx = cx; } if cx - sx > w - 2.0 { sx = cx - w + 2.0; } } else { sx = 0.0; } sx = sx.within(0.0, (tw - w + 2.0).max(0.0)); if let Some(f) = self.fields.get_mut(&i) { f.sx = sx; }
            // centred text stays centred while it fits
            let off = if o.t.align == 1 && tw < w { (w - tw) / 2.0 } else { 0.0 }; let lt = T { align: 0, ..st }; let x0 = area.x + off - sx; let lh = o.t.size * 1.35;
            if on && a != b { let (x, _, _) = self.g.caret(&f.text, st, 0.0, a); let (y, _, _) = self.g.caret(&f.text, st, 0.0, b); self.g.rr(r(x0 + x, cy - lh / 2.0, y - x, lh), 2.5, z.accent.a(0.38)); }
            if f.text.is_empty() { let pw = self.g.tw(o.ph, lt); let px = if o.t.align == 1 { area.x + ((w - pw) / 2.0).max(0.0) } else { area.x }; self.g.text(o.ph, px, cy, w, lt, z.faint); } else { let tw2 = self.g.text(&f.text, x0, cy, 100_000.0, lt, z.ink); if on && !o.ghost.is_empty() && f.caret == len(&f.text) { self.g.text(o.ghost, x0 + tw2, cy, (w - tw2 + sx).max(0.0), lt, z.faint); } }
            if on && self.page_focus_blink(now, f.blink) { let cx = if f.text.is_empty() && o.t.align == 1 { let pw = self.g.tw(o.ph, lt); ((w - pw) / 2.0).max(0.0) - 1.0 } else { cx }; self.g.rr(r(x0 + cx - 0.75 - if f.text.is_empty() { off } else { 0.0 }, cy - lh / 2.0 - 0.5, 1.6, lh + 1.0), 0.8, z.accent); }
        }
        self.g.unclip();
        self.hit(q, i).cur(Cur::Text).quiet().press(move |u| u.field_press(i)).menu(move |u| { if u.focus != Some(i) { u.focus_field(i, true); } u.field_menu(i); });
        self.fields.get_mut(&i).unwrap()
    }
    /// A field that is drawn by whoever asks for it; only the typing happens here.
    pub fn field_bare(&mut self, i: u64, q: R, max: usize) -> &mut Field { let f = self.fields.entry(i).or_default(); f.multi = false; f.area = q; f.max = max; f.st = Some(gfx::t(20.0)); self.hit(q, i).cur(Cur::Text).quiet().press(move |u| if u.focus != Some(i) { u.focus_field(i, false); }).menu(move |u| { if u.focus != Some(i) { u.focus_field(i, true); } u.field_menu(i); }); self.fields.get_mut(&i).unwrap() }
    /// The caret blinks half a second on, half off; the next change is asked for, not waited for in a loop.
    pub fn page_focus_blink(&mut self, now: f64, from: f64) -> bool { if !self.active_win { return false; } let t = now - from; let on = (t / 530.0) as i64 % 2 == 0; let next = 530.0 - t % 530.0 + 1.0; if t < 60_000.0 { self.later("blink", next, |_| {}); on } else { true } }
    fn field_pos(&mut self, i: u64, x: f32, y: f32) -> usize { let Some(f) = self.fields.get(&i).cloned() else { return 0 }; let Some(st) = f.st else { return 0 }; let pad = 9.0f32.min(f.area.w / 2.0); if f.multi { let w = f.area.w - 18.0; self.g.pos_at(&f.text, st, w, x - f.area.x - pad, y - f.area.y - 7.0 + f.sx) } else { let tw = self.g.tw(&f.text, st); let w = f.area.w - 2.0 * pad; let off = if st.align == 1 && tw < w { (w - tw) / 2.0 } else { 0.0 }; self.g.pos_at(&f.text, st, 0.0, x - f.area.x - pad - off + f.sx, 2.0) } }
    fn field_press(&mut self, i: u64) {
        let was = self.focus == Some(i); if !was { self.focus_field(i, false); } let (x, y) = self.mouse; let p = self.field_pos(i, x, y).min(len(&self.field_text(i))); let shift = self.mods.shift; let twice = self.last_click.1 == i && self.now - self.last_click.0 < 420.0; let n = self.now;
        if let Some(f) = self.fields.get_mut(&i) { f.blink = n; if twice { f.mark = word_left(&f.text, right(&f.text, p)); f.caret = word_right(&f.text, p); if f.caret < f.mark { f.caret = f.mark; } } else { f.caret = p; if !shift || !was { f.mark = p; } } }
        self.last_click = (self.now, i); if !twice { self.grab(2.0, move |u, _, _| { let (x, y) = u.mouse; let p = u.field_pos(i, x, y); if let Some(f) = u.fields.get_mut(&i) { f.caret = p.min(len(&f.text)); } }, |_| {}); }
    }
    fn field_menu(&mut self, i: u64) { let some = self.fields.get(&i).is_some_and(|f| f.caret != f.mark); let k = |k: &'static str| act(move |u: &mut Ui| { u.field_key(i, k); }); let (x, y) = self.mouse; self.open_menu(vec![menu::it("Cut", "scissors", k("Ctrl+X")).key("Ctrl+X").off(!some), menu::it("Copy", "copy", k("Ctrl+C")).key("Ctrl+C").off(!some), menu::it("Paste", "note", k("Ctrl+V")).key("Ctrl+V"), menu::sep(), menu::it("Select All", "", k("Ctrl+A")).key("Ctrl+A")], x, y); }
    /// True when the field used the key.
    pub fn field_key(&mut self, i: u64, k: &str) -> bool {
        let Some(f) = self.fields.get(&i).cloned() else { return false }; if let Some(h) = &f.keys { if h(self, k) { return true; } }
        let now = self.now; let (shift, plain) = (k.contains("Shift+"), k.replace("Shift+", "")); let n = len(&f.text); let (a, b) = f.sel(); let mut to = None; if let Some(k) = match plain.as_str() { "Backspace" | "Delete" | "Ctrl+Backspace" | "Ctrl+Delete" if n > 0 => Some("back"), "Enter" => Some("enter"), "Ctrl+V" => Some("paste"), "Ctrl+C" | "Ctrl+X" if a != b => Some("copy"), "Ctrl+Z" if !shift => Some("undo"), "Ctrl+Y" | "Ctrl+Z" => Some("redo"), _ => None } { self.sfx(k); }
        match plain.as_str() {
            "Left" => to = Some(if a != b && !shift { a } else { left(&f.text, f.caret) }), "Right" => to = Some(if a != b && !shift { b } else { right(&f.text, f.caret) }),
            "Ctrl+Left" => to = Some(word_left(&f.text, f.caret)), "Ctrl+Right" => to = Some(word_right(&f.text, f.caret)),
            "Home" | "End" if !f.multi => to = Some(if plain == "Home" { 0 } else { n }), "Ctrl+Home" => to = Some(0), "Ctrl+End" => to = Some(n),
            "Home" => { let x = byte(&f.text, f.caret); to = Some(len(&f.text[..f.text[..x].rfind('\n').map(|p| p + 1).unwrap_or(0)])); } "End" => { let x = byte(&f.text, f.caret); to = Some(len(&f.text[..f.text[x..].find('\n').map(|p| p + x).unwrap_or(f.text.len())])); }
            "Up" | "Down" if f.multi => { let Some(st) = f.st else { return true }; let w = f.area.w - 18.0; let (x, y, h) = self.g.caret(&f.text, st, w, f.caret); let ny = if plain == "Up" { y - h * 0.5 } else { y + h * 1.5 }; to = Some(if ny < 0.0 { 0 } else { self.g.pos_at(&f.text, st, w, x, ny).min(n) }); }
            "Backspace" | "Delete" | "Ctrl+Backspace" | "Ctrl+Delete" => { if a == b { let e = match plain.as_str() { "Backspace" => left(&f.text, a), "Delete" => right(&f.text, a), "Ctrl+Backspace" => word_left(&f.text, a), _ => word_right(&f.text, a) }; if e == a { return true; } if let Some(f) = self.fields.get_mut(&i) { f.mark = e; } } self.field_insert(i, ""); }
            "Ctrl+A" => { if let Some(f) = self.fields.get_mut(&i) { f.all(); } }
            "Ctrl+C" | "Ctrl+X" | "Ctrl+Insert" => { let t = f.picked(); if !t.is_empty() { self.send("copy", json!({"text":t})); if plain == "Ctrl+X" { self.field_insert(i, ""); } } }
            "Ctrl+V" | "Insert" => self.send("paste", json!({})),
            "Ctrl+Z" if !shift => { if let Some(f) = self.fields.get_mut(&i) { if let Some((t, c)) = f.undo.pop() { f.redo.push((f.text.clone(), f.caret)); f.text = t; f.caret = c; f.mark = c; f.dirty = true; } } self.changed(i); }
            "Ctrl+Y" | "Ctrl+Z" => { if let Some(f) = self.fields.get_mut(&i) { if let Some((t, c)) = f.redo.pop() { f.undo.push((f.text.clone(), f.caret)); f.text = t; f.caret = c; f.mark = c; f.dirty = true; } } self.changed(i); }
            "Enter" => { if f.multi && !(f.enter.is_some() && !shift) { self.field_insert(i, "\n"); } else if let Some(e) = f.enter { let t = f.text.clone(); e(self, &t); } else { self.blur(); } }
            "Escape" => { if f.blur.is_some() || f.multi { self.blur(); } else { return false; } }
            "Tab" => return false,
            // ordinary letters arrive as characters; everything with Ctrl or Alt may be a shortcut
            _ => return !k.contains("Ctrl+") && !k.contains("Alt+") && plain.chars().count() == 1 || plain == "Space",
        }
        if let Some(t) = to { if let Some(f) = self.fields.get_mut(&i) { f.caret = t.min(n); if !shift { f.mark = f.caret; } f.blink = now; } }
        if let Some(f) = self.fields.get_mut(&i) { f.blink = now; } true
    }
    /// Where a window for composing characters should appear, in physical pixels.
    pub fn caret_at(&mut self) -> Option<(f32, f32, f32)> { let i = self.focus?; let f = self.fields.get(&i)?.clone(); let st = f.st?; let (x, y, h) = if f.multi { self.g.caret(&f.text, st, f.area.w - 18.0, f.caret) } else { self.g.caret(&f.text, st, 0.0, f.caret) }; let k = self.k(); let px = f.area.x + 9.0 + x - if f.multi { 0.0 } else { f.sx }; let py = if f.multi { f.area.y + 7.0 + y - f.sx } else { f.area.cy() - h / 2.0 }; Some((px * k, py * k, h * k)) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn moves_over_words_and_wide_characters() { let s = "one two, 😀日本"; assert_eq!(word_right(s, 0), 3); assert_eq!(word_right(s, 3), 7); assert_eq!(word_left(s, 7), 4); let e = len("one two, "); assert_eq!(right(s, e), e + 2); assert_eq!(left(s, e + 2), e); assert_eq!(byte(s, e + 2), "one two, 😀".len()); }
    #[test] fn typing_replaces_what_is_selected_and_can_be_undone() { let mut f = Field { max: 10, ..Default::default() }; f.put("hello", 0.0); f.all(); f.put("a\nb", 10.0); assert_eq!(f.text, "a b"); assert_eq!(f.caret, 3); f.put("0123456789", 20.0); assert_eq!(f.text, "a b0123456"); assert!(!f.undo.is_empty()); }
}
