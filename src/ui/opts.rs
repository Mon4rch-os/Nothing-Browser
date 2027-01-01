//! Every option lives here once: the settings window, the defaults and the search are all built from this list.
use crate::util::Within;
use super::gfx::C;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::OnceLock;
pub use super::schema::{is_look, schema, LOOKS, THEMES};
#[cfg(test)] use super::schema::load;

pub type Pairs = &'static [(&'static str, &'static str)];
#[derive(Clone, Copy, PartialEq)]
pub enum Ty { Head, Hidden, Toggle, Range(f64, f64, f64, &'static str), Seg(Pairs), Select(Pairs), Theme, Themes, Text(&'static str), Area(&'static str), Color, Accent, Own(&'static str), Button(&'static str, &'static str) }
pub struct Opt { pub key: &'static str, pub ty: Ty, pub def: Value, pub label: &'static str, pub hint: &'static str, pub show: Option<fn(&Set) -> bool> }
impl Opt { pub fn when(mut self, f: fn(&Set) -> bool) -> Opt { self.show = Some(f); self } }
pub struct Sec { pub id: &'static str, pub name: &'static str, pub icon: &'static str, pub color: u32, pub items: Vec<Opt> }

pub fn mk(key: &'static str, ty: Ty, def: Value, label: &'static str, hint: &'static str) -> Opt { Opt { key, ty, def, label, hint, show: None } }
pub fn tog(k: &'static str, d: bool, l: &'static str, h: &'static str) -> Opt { mk(k, Ty::Toggle, json!(d), l, h) }
pub fn seg(k: &'static str, d: &'static str, l: &'static str, h: &'static str, o: Pairs) -> Opt { mk(k, Ty::Seg(o), json!(d), l, h) }
pub fn sel(k: &'static str, d: &'static str, l: &'static str, h: &'static str, o: Pairs) -> Opt { mk(k, Ty::Select(o), json!(d), l, h) }
pub fn rng(k: &'static str, d: f64, l: &'static str, h: &'static str, a: f64, b: f64, st: f64, u: &'static str) -> Opt { mk(k, Ty::Range(a, b, st, u), json!(d), l, h) }
pub fn col(k: &'static str, l: &'static str, h: &'static str) -> Opt { mk(k, Ty::Color, json!(""), l, h) }
pub fn txt(k: &'static str, l: &'static str, h: &'static str, ph: &'static str) -> Opt { mk(k, Ty::Text(ph), json!(""), l, h) }
pub fn head(l: &'static str) -> Opt { mk("", Ty::Head, Value::Null, l, "") }
pub fn own(k: &'static str, w: &'static str, d: Value, l: &'static str, h: &'static str) -> Opt { mk(k, Ty::Own(w), d, l, h) }
pub fn hid(k: &'static str, d: Value) -> Opt { mk(k, Ty::Hidden, d, "", "") }

pub fn fields() -> &'static HashMap<&'static str, (&'static Opt, &'static str)> {
    static X: OnceLock<HashMap<&'static str, (&'static Opt, &'static str)>> = OnceLock::new();
    X.get_or_init(|| schema().iter().flat_map(|s| s.items.iter().filter(|o| !o.key.is_empty()).map(move |o| (o.key, (o, s.id)))).collect())
}
pub fn defaults() -> &'static Map<String, Value> {
    static X: OnceLock<Map<String, Value>> = OnceLock::new();
    X.get_or_init(|| fields().iter().filter(|(k, _)| !k.starts_with('_')).map(|(k, o)| (k.to_string(), o.0.def.clone())).collect())
}

/// The settings as they are now. A value that is missing or of the wrong kind reads as its default.
#[derive(Clone, Default, PartialEq)]
pub struct Set { pub m: Map<String, Value> }
impl Set {
    fn v(&self, k: &str) -> &Value { static NONE: Value = Value::Null; self.m.get(k).or_else(|| defaults().get(k)).unwrap_or(&NONE) }
    pub fn b(&self, k: &str) -> bool { self.v(k).as_bool().unwrap_or(false) }
    pub fn n(&self, k: &str) -> f32 { self.v(k).as_f64().unwrap_or(0.0) as f32 }
    pub fn s(&self, k: &str) -> &str { self.v(k).as_str().unwrap_or("") }
    pub fn val(&self, k: &str) -> &Value { self.v(k) }
    pub fn strs(&self, k: &str) -> Vec<String> { self.v(k).as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() }
    pub fn list(&self, k: &str) -> Vec<Value> { self.v(k).as_array().cloned().unwrap_or_default() }
    pub fn color(&self, k: &str) -> Option<C> { C::hex(self.s(k)) }
    pub fn put(&mut self, k: &str, v: Value) { self.m.insert(k.into(), v); }
}

/// What a value may be: the right kind, inside its range, one of its choices.
pub fn check(o: &Opt, v: &Value) -> Option<Value> {
    match o.ty {
        Ty::Range(a, b, ..) => v.as_f64().filter(|x| x.is_finite()).map(|x| json!(x.within(a, b))),
        Ty::Seg(l) | Ty::Select(l) => v.as_str().filter(|x| l.iter().any(|p| p.0 == *x)).map(|x| json!(x)),
        Ty::Theme | Ty::Themes => v.as_str().filter(|x| THEMES.iter().any(|t| t.id == *x)).map(|x| json!(x)),
        Ty::Color => v.as_str().filter(|x| x.is_empty() || C::hex(x).is_some()).map(|x| json!(x)),
        Ty::Accent => v.as_str().filter(|x| *x == "theme" || C::hex(x).is_some()).map(|x| json!(x)),
        _ => if std::mem::discriminant(v) == std::mem::discriminant(&o.def) { Some(v.clone()) } else { None },
    }
}
pub struct Theme { pub id: &'static str, pub name: &'static str, pub dark: bool, pub accent: u32, pub bg: u32, pub card: u32, pub ink: u32, pub pair: &'static str }
pub const fn th(id: &'static str, name: &'static str, dark: bool, accent: u32, bg: u32, card: u32, ink: u32, pair: &'static str) -> Theme { Theme { id, name, dark, accent, bg, card, ink, pair } }
pub fn theme(id: &str) -> &'static Theme { THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0]) }
/// The colours everything is drawn with, worked out from the theme and your own choices.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pal { pub dark: bool, pub bg: C, pub ink: C, pub dim: C, pub faint: C, pub line: C, pub hover: C, pub fill: C, pub pick: C, pub card: C, pub accent: C, pub on: C, pub side: C, pub frame: C, pub panel: C, pub menu: C, pub tab: C, pub tab_ink: C, pub addr: C, pub halo: f32 }
pub fn feel(s: &Set) -> (f32, f32) {
    // speed and damping; "own" works them out from bounce and time
    match s.s("feel") { "snappy" => (30.0, 1.0), "bouncy" => (19.0, 0.62), "own" => { let z = (1.0 - s.n("bounce") / 100.0).clamp(0.2, 1.0); (5.6 / (s.n("springMs") / 1000.0) / z.max(0.45), z) } _ => (20.0, 0.92) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_valid() { for s in schema() { for o in &s.items { if o.key.is_empty() || o.key.starts_with('_') || matches!(o.ty, Ty::Hidden) { continue; } assert!(check(o, &o.def).is_some(), "{}", o.key); } } assert_eq!(schema().iter().flat_map(|s| s.items.iter()).filter(|o| !o.key.is_empty()).count(), fields().len(), "a key is used twice"); }
    #[test]
    fn looks_only_use_known_options() { for (n, l) in LOOKS { let v: Value = serde_json::from_str(l).unwrap(); for (k, v) in v.as_object().unwrap() { let f = fields().get(k.as_str()).unwrap_or_else(|| panic!("{n}: {k}")); assert!(check(f.0, v).is_some(), "{n}: {k}"); } } for t in THEMES { assert!(THEMES.iter().any(|x| x.id == t.pair), "{}", t.id); } }
}
