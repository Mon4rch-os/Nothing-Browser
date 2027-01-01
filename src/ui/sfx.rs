//! Small sounds. What they are made of is shared with the other Nothing apps; while Wothing OS runs it plays them.
use super::*;
use crate::sound::Kind;
impl Ui {
    pub fn sfx(&mut self, kind: &str) { self.sfx_at(kind, 0.5) }
    pub fn sfx_at(&mut self, kind: &str, v: f32) {
        if kind == "open" && self.booted { self.light_up(2); }
        let kit = kit(self.s.s("sound")); if kit.is_empty() || !self.booted || !self.active_win && kind != "done" || cfg!(test) { return; }
        let k = match kind { "open" => Kind::Tab, "close" => Kind::Untab, "menu" => Kind::Open, "shut" => Kind::Close, k => match Kind::from(k) { Some(k) => k, None => return } };
        if match k { Kind::Tab | Kind::Untab => !self.s.b("soundTabs"), Kind::Done => !self.s.b("soundDone"), Kind::Key | Kind::Space | Kind::Back | Kind::Enter => !crate::util::NOTHING || !self.s.b("soundType"), _ => !self.s.b("soundTaps") } { return; }
        crate::sound::configure(crate::sound::Set { on: true, kit: kit.into(), vol: self.s.n("soundVol") / 100.0 }); crate::sound::say(k, v);
    }
    /// A setting has been changed: which way a switch went, how far along a slider is.
    pub fn sfx_set(&mut self, k: &str, v: &Value) { if k == "theme" { return self.sfx("theme"); } if k == "sound" { return self.sfx("launch"); } if let Some(b) = v.as_bool() { return self.sfx(if b { "on" } else { "off" }); } let Some((o, _)) = fields().get(k) else { return }; match (&o.ty, v.as_f64()) { (opts::Ty::Range(a, b, ..), Some(x)) => { let p = ((x - a) / (b - a).max(1e-6)) as f32; let n = format!("{:.0}", p * 20.0); if self.last.get("sfx-notch") != Some(&n) { self.last.insert("sfx-notch", n); self.sfx_at("tick", p); } } (opts::Ty::Seg(_) | opts::Ty::Select(_), _) => self.sfx("pick"), _ => {} } }
}
/// Names from before 3.2 lead to their nearest relative.
fn kit(s: &str) -> &'static str { match s { "nothing" | "bit" => "nothing", "drops" | "glass" => "drops", "wood" => "wood", "keys" | "tick" => "keys", _ => "" } }
#[cfg(test)] #[test] fn old_sounds_still_have_a_name() { for (a, b) in [("bit", "nothing"), ("glass", "drops"), ("tick", "keys"), ("wood", "wood"), ("none", "")] { assert_eq!(kit(a), b); } for (k, _) in crate::sound::KITS { assert_eq!(kit(k), k); } }
