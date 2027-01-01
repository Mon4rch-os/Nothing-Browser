//! Colours, worked out from the theme and your own choices.
use super::*;
impl Ui {
    // ---------------------------------------------------------------- the look
    pub fn is_night(&self, hours: bool) -> bool { if !hours && self.s.s("dayNight") == "win" { return sys_dark(); } let h = local(ms_now()).h as f32; let (a, b) = (self.s.n("nightFrom"), self.s.n("nightTo")); if a > b { h >= a || h < b } else { h >= a && h < b } }
    pub fn mac_on(&self) -> bool { bv(&self.mac, "on") }
    pub fn theme_now(&self) -> &'static Theme {
        let s = &self.s;
        if let Some(t) = self.spaces.iter().find(|x| x.id == self.space).and_then(|x| x.theme.as_deref()) { return theme(t); }
        if s.s("dayNight") != "off" { return theme(if self.is_night(false) { s.s("nightTheme") } else { s.s("dayTheme") }); }
        let t = theme(s.s("theme")); if self.mac_on() && s.s("macColor") == "all" && bv(&self.mac, "dark") != t.dark { return theme(t.pair); } t
    }
    pub fn glass_now(&self) -> &str { self.s.s("glass") }
    pub fn glass_tint(&self) -> f32 { if self.glass_now() == "off" { return 1.0; } let t = self.s.n("tint") / 100.0; if self.mac_on() && self.s.b("macCalm") && self.glass_now() == "clear" { t.max(0.5) } else { t } }
    pub fn look(&mut self) {
        let s = self.s.clone(); let t = self.theme_now(); let (mut dark, mut bg, mut ink, mut card, mut acc) = (t.dark, C::rgb(t.bg), C::rgb(t.ink), C::rgb(t.card), C::rgb(t.accent));
        if s.b("followDotbar") { if let Some(d) = self.dotbar.get("theme").filter(|d| d.is_object()) { dark = sv(d, "theme") != "Light"; let c = |k: &str| C::hex(sv(d, k)); bg = c("panel").or(c("swatch")).unwrap_or(C::rgb(if dark { 0x141414 } else { 0xF2F2F2 })); ink = c("text").unwrap_or(C::rgb(if dark { 0xFFFFFF } else { 0x111111 })); card = c("flyout").unwrap_or(bg.mix(ink, 0.07)); acc = c("accent").unwrap_or(acc); } }
        let wall: Vec<C> = s.strs("wallPal").iter().filter_map(|x| C::hex(x)).collect();
        if s.s("wallColor") != "off" && wall.len() == 2 { acc = lively(wall[1], dark); if s.s("wallColor") == "all" { bg = wall[0].mix(if dark { BLACK } else { WHITE }, if dark { 0.78 } else { 0.84 }); card = bg.mix(ink, 0.08); } }
        if self.mac_on() && s.s("macColor") != "off" { if let Some(c) = C::hex(sv(&self.mac, "accent")) { acc = c; } }
        if let Some(c) = s.color("accent") { acc = c; }
        if let Some(c) = s.color("customBg") { bg = c; dark = c.lum() < 0.5; ink = if dark { WHITE } else { C::rgb(0x1D1D1F) }; card = c.mix(ink, 0.08); }
        if let Some(c) = s.color("customInk") { ink = c; }
        if let Some(c) = s.color("customCard") { card = c; }
        let glass = s.s("glass") != "off"; let shade = s.n("shade") / 100.0; let tint = self.glass_tint();
        // the site's colour, kept where the text can still be read
        let site = if s.s("siteTint") != "off" { self.cur().filter(|t| !t.url.is_empty()).and_then(|t| t.tint) } else { None }.map(|mut c| { for _ in 0..14 { if if dark { c.lum() > 0.3 } else { c.lum() < 0.72 } { c = c.mix(if dark { BLACK } else { WHITE }, 0.12); } } c });
        let full = s.s("siteTint") == "full"; let base = s.color("customFrame").unwrap_or(if dark { bg.mix(BLACK, 0.25) } else { bg.mix(ink, 0.045) });
        let (frame, fa) = match site { Some(c) => (base.mix(c, if full { 0.9 } else { 0.45 }), shade.max(if full { 0.82 } else { 0.42 })), None => (base, shade * 0.55) };
        let panel = s.color("cPanel").unwrap_or(card); let ma = s.n("menuAlpha") / 100.0;
        // how much of the picture behind is covered decides whether names need help
        let cover = 1.0 - (1.0 - tint) * (1.0 - fa) * (1.0 - 0.28);
        self.z = Pal {
            dark, bg, ink, accent: acc, on: acc.on(), card,
            dim: ink.a(if dark { 0.62 } else { 0.60 }), faint: ink.a(if dark { 0.36 } else { 0.38 }), line: ink.a(if dark { 0.11 } else { 0.10 }), hover: s.color("cHover").map(|c| c.a(0.5)).unwrap_or(ink.a(if dark { 0.075 } else { 0.055 })), fill: ink.a(if dark { 0.10 } else { 0.065 }), pick: s.color("cTab").unwrap_or(ink.a(if dark { 0.155 } else { 0.11 })),
            frame: frame.a(if glass { fa } else { 1.0 }), side: (if dark { bg.mix(ink, 0.05) } else { WHITE.mix(bg, 0.35) }).a(if glass { (0.22 + 0.55 * shade).min(0.95) } else { 1.0 }),
            panel: panel.a(ma.max(0.55) + (1.0 - ma) * 0.45), menu: card.mix(ink, if dark { 0.03 } else { 0.0 }).a(ma), tab: s.color("cTab").unwrap_or(CLEAR), tab_ink: s.color("cTabInk").unwrap_or(ink), addr: s.color("cAddr").unwrap_or(ink.a(if dark { 0.10 } else { 0.07 })),
            halo: if s.b("halo") && glass && cover < 0.62 { (0.62 - cover) * 0.5 } else { 0.0 },
        };
        let (w, z) = feel(&s); self.a.feel = Feel { w: w * s.n("speed").max(0.1), z, on: s.b("motion") };
        self.g.letters = s.n("letters"); self.g.fonts(s.s("uiFont"), s.s("tabFont"));
        let line = match s.s("winLine") { "none" => "none".into(), "accent" => acc.to_hex(), "ink" => ink.to_hex(), _ => String::new() };
        self.send_new("corner", json!({"v": s.s("winCorner"), "line": line})); self.redraw();
    }
    pub fn rad(&self, part: &str, base: f32) -> f32 { let v = if self.s.b("ownCorners") { self.s.n(part) } else { self.s.n("corners") }; base * v / 50.0 }
    pub fn auto_24(&self) -> bool { sky::is_24h() }
    pub fn icon_style(&self) -> &str { self.s.s("tabIcons") }
}
