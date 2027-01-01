//! Colours. Black, white and one red; the depth of a surface says what lies on what.
use super::*;
thread_local! { /// Spacing of the small labels.
    pub static CAPS: std::cell::Cell<f32> = const { std::cell::Cell::new(0.06) }; }
pub const RED: u32 = 0xD71921;
impl Ui {
    pub fn is_night(&self, hours: bool) -> bool { if !hours && self.s.s("dayNight") == "win" { return sys_dark(); } let h = local(ms_now()).h as f32; let (a, b) = (self.s.n("nightFrom"), self.s.n("nightTo")); if a > b { h >= a || h < b } else { h >= a && h < b } }
    /// The Mac shell belongs to the other browser.
    pub fn mac_on(&self) -> bool { false }
    pub fn theme_now(&self) -> &'static Theme { let s = &self.s; if let Some(t) = self.spaces.iter().find(|x| x.id == self.space).and_then(|x| x.theme.as_deref()) { return theme(t); } if s.s("dayNight") != "off" { return theme(if self.is_night(false) { s.s("nightTheme") } else { s.s("dayTheme") }); } theme(s.s("theme")) }
    pub fn glass_now(&self) -> &str { self.s.s("glass") }
    pub fn glass_tint(&self) -> f32 { if self.glass_now() == "off" { 1.0 } else { self.s.n("tint") / 100.0 } }
    /// Wothing OS, while it runs and this browser is told to go along with it.
    pub fn wothing(&self) -> Option<&Value> { Some(&self.mac).filter(|m| self.s.b("followWothing") && m["on"] == true) }
    /// Liquid glass: a pane has a lit edge, bright where the light from above meets it and thin at the sides.
    pub fn lit(&self) -> bool { self.s.s("edge") == "lit" && self.s.s("glass") != "off" }
    pub fn rim(&self, q: R, rad: f32, a: f32) {
        if q.w < 4.0 || q.h < 4.0 || a <= 0.0 { return; } let d = self.z.dark; let k = |v: f32| WHITE.a((v * a).min(1.0)); let h = 26.0_f32.min(q.h * 0.5);
        self.g.line_grad(q, rad, 1.2, if d { [k(0.46), k(0.13), k(0.24)] } else { [k(0.95), k(0.50), k(0.72)] }, (q.x, q.y), (q.x + q.w * 0.12, q.bottom()));
        self.g.line_grad(q.inset(1.2), (rad - 1.2).max(0.0), 3.0, [k(if d { 0.10 } else { 0.34 }), CLEAR, CLEAR], (q.x, q.y), (q.x, q.y + h));
    }
    /// One of DotBar's own settings, when this browser is told to go along with it.
    pub fn bar_set(&self, on: &str, k: &str) -> Option<&Value> { if !self.s.b(on) { return None; } self.dotbar.get("set").and_then(|s| s.get(k)).filter(|v| !v.is_null()) }
    pub fn look(&mut self) {
        let s = self.s.clone(); let t = self.theme_now(); let (mut dark, mut bg, mut ink, mut card, mut acc) = (t.dark, C::rgb(t.bg), C::rgb(t.ink), C::rgb(t.card), C::rgb(t.accent));
        if s.b("followDotbar") { if let Some(d) = self.dotbar.get("theme").filter(|d| d.is_object()) { dark = bv(d, "dark"); let c = |k: &str| C::hex(sv(d, k)); bg = c("panel").unwrap_or(C::rgb(if dark { 0x121212 } else { 0xE6E6E6 })); ink = c("text").unwrap_or(C::rgb(if dark { 0xF3F3F3 } else { 0x111111 })); card = c("card").unwrap_or(bg.mix(ink, 0.07)); acc = c("accent").unwrap_or(acc); } }
        if let Some(w) = self.wothing().cloned() { dark = bv(&w, "dark"); let c = |k: &str| C::hex(sv(&w, k)); bg = c("base").unwrap_or(bg); ink = c("ink").unwrap_or(ink); card = c("card").unwrap_or(bg.mix(ink, 0.09)); acc = c("accent").unwrap_or(acc); }
        let wall: Vec<C> = s.strs("wallPal").iter().filter_map(|x| C::hex(x)).collect(); if s.s("wallColor") != "off" && wall.len() == 2 { acc = lively(wall[1], dark); if s.s("wallColor") == "all" { bg = wall[0].mix(if dark { BLACK } else { WHITE }, if dark { 0.82 } else { 0.86 }); card = bg.mix(ink, 0.08); } }
        if let Some(c) = s.color("accent") { acc = c; }
        if let Some(c) = s.color("customBg") { bg = c; dark = c.lum() < 0.5; ink = if dark { WHITE } else { C::rgb(0x0A0A0A) }; card = c.mix(ink, 0.09); } if let Some(c) = s.color("customInk") { ink = c; } if let Some(c) = s.color("customCard") { card = c; }
        let glass = s.s("glass") != "off"; let ma = s.n("menuAlpha") / 100.0;
        self.z = Pal {
            dark, bg, ink, accent: acc, on: acc.on(), card,
            dim: ink.a(s.n("inkDim") / 100.0), faint: ink.a(s.n("inkDim") / 100.0 * 0.6), line: ink.a((0.10 * s.n("lines") / 100.0).min(1.0)), hover: ink.a(if dark { 0.08 } else { 0.06 }), fill: ink.a(if dark { 0.11 } else { 0.075 }), pick: ink.a(if dark { 0.15 } else { 0.11 }),
            frame: match s.color("customFrame") { Some(c) => c.a(if glass { 0.72 } else { 1.0 }), None => bg.a(if glass { 0.30 } else { 1.0 }) }, side: ink.a(if dark { 0.05 } else { 0.05 }), panel: bg.mix(card, 0.55).a(if glass { ma } else { 1.0 }), menu: card.a(if glass { (ma + 0.06).min(1.0) } else { 1.0 }), tab: CLEAR, tab_ink: ink, addr: ink.a(0.08), halo: 0.0,
        };
        let (mut w, z) = feel(&s); let mut on = s.b("motion"); w *= s.n("speed").max(0.1);
        if let Some(v) = self.bar_set("dbMotion", "speed").and_then(|v| v.as_f64()) { w *= (v as f32).clamp(0.4, 2.5); } if self.bar_set("dbMotion", "anim") == Some(&Value::Bool(false)) { on = false; }
        self.a.feel = Feel { w, z, on };
        self.g.letters = s.n("letters"); self.g.fonts(s.s("uiFont"), ""); self.g.square = s.s("dotShape") == "square"; self.g.fill = s.n("dotFill") / 100.0; self.g.mono(s.s("capFont")); CAPS.set(s.n("capSpace") / 100.0); kit::set_row(s.n("menuRow")); self.g.caps = match s.s("capCase") { "lower" => 1, "plain" => 2, _ => 0 };
        let line = match s.s("winLine") { "none" => "none".into(), "accent" => acc.to_hex(), "ink" => ink.to_hex(), _ => String::new() };
        self.send_new("corner", json!({"v": s.s("winCorner"), "line": line})); self.redraw(); self.dirty[CHIP] = true; self.share_look(); let on = s.b("famOn").to_string(); if self.booted && self.last.get("fam").is_some_and(|x| *x != on) && !cfg!(test) { self.later("family", 50.0, |u| u.find_mates()); } self.last.insert("fam", on);
    }
    /// How round things are: 0 is square, 1 as round as it gets.
    pub fn round(&self) -> f32 { self.bar_set("dbShape", "round").and_then(|v| v.as_f64()).map(|v| v as f32).unwrap_or(self.s.n("corners") / 100.0).clamp(0.0, 1.0) }
    /// A corner that belongs to something this size: a pill when everything is round.
    pub fn cr(&self, max: f32) -> f32 { max * self.round() }
    pub fn rad(&self, _part: &str, base: f32) -> f32 { base * 2.0 * self.round() }
    pub fn auto_24(&self) -> bool { match self.bar_set("dbClock", "clock").and_then(|v| v.as_str()) { Some(c) if c.contains("24") || c.contains('H') => true, Some(c) if c.contains("12") || c.contains('h') => false, _ => sky::is_24h() } }
    pub fn icon_style(&self) -> &str { match self.bar_set("dbIcons", "icons").and_then(|v| v.as_str()) { Some("Glyph") => "dots", Some("Mono") => "mono", Some("Original") => "original", _ => self.s.s("tabIcons") } }
}
