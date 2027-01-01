//! See-through websites. Hand-made styles come from the Zen Internet project (MIT, github.com/sameerasw/my-internet);
//! sites it doesn't cover are handled by page.js. This picks which styles and features are on.
use super::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Zen { pub sites: BTreeMap<String, Vec<(String, String)>>, pub map: HashMap<String, String>, dash: HashMap<String, String>, pub busy: bool, quiet: bool }
#[derive(Clone, Copy, PartialEq, Debug, PartialOrd)] pub enum Kind { Clear, Tidy, Extra, Never }
static STYLES: &[u8] = include_bytes!("../../page/styles.json.gz");
/// Repairs for switches a website's redesign has broken. Laid over the downloaded style, so an update can't undo them.
const MEND: &[(&str, &str, &str)] = &[
    ("youtube.com", "yt-Immersive search", r##"yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) { align-self: flex-start !important; top: 20vh !important; height: auto !important; max-height: none !important; margin: 0 !important; transform-origin: 50% 0 !important; box-shadow: none !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) > * { flex-shrink: 0 !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) .ytSearchboxComponentInputWrapper { background: none !important; border-radius: 28px !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) .ytSearchboxComponentInputContainer { background: #fffc !important; border-radius: 26px !important; box-shadow: 0 0 30px #0006 !important; padding-bottom: 0 !important; align-items: center !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) .ytSearchboxComponentInputBox { background: none !important; box-shadow: none !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) .ytSearchboxComponentActions { padding-top: 0 !important; }
yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) :is(#i0, .ytSearchboxComponentSuggestionsContainer) { margin-top: 10px !important; max-height: min(56vh, 620px) !important; border-radius: 26px !important; background: #fffc !important; box-shadow: 0 0 30px #0006 !important; }
html[dark] yt-searchbox.ytSearchboxComponentHostUnified:has(.ytSearchboxComponentInputBoxHasFocus) :is(#i0, .ytSearchboxComponentInputContainer, .ytSearchboxComponentSuggestionsContainer) { background: #000c !important; box-shadow: 0 0 30px #000 !important; }
yt-searchbox.ytSearchboxComponentHostUnified .ytSearchboxComponentSuggestionsContainerFooterGradient { display: none !important; }
#content:has(.ytSearchboxComponentInputBoxHasFocus) { overflow-x: clip !important; }"##),
    ("youtube.com", "yt-no distractions", r##"#contents.ytd-rich-grid-renderer:not(:has(> ytd-rich-item-renderer)) > ytd-rich-section-renderer:not(:has(ytd-rich-shelf-renderer)) { display: block !important; }"##),
    ("youtube.com", "yt-Compact feed", r##"ytd-rich-item-renderer .ytLockupMetadataViewModelMenuButton { opacity: 0 !important; transition: opacity .3s ease-in-out !important; }
ytd-rich-item-renderer:is(:hover, :focus-within) .ytLockupMetadataViewModelMenuButton { opacity: 1 !important; }
ytd-rich-item-renderer .ytContentMetadataViewModelHost { display: flex !important; flex-flow: row wrap !important; column-gap: 1em !important; }
ytd-rich-item-renderer #metadata.ytd-video-meta-block { flex-flow: row wrap !important; column-gap: 1em !important; overflow: hidden !important; }
ytd-rich-item-renderer #metadata.ytd-video-meta-block #metadata-line span:nth-child(3) { margin-left: 0 !important; }"##),
];
/// What a feature does, judged by its name: see-through styling, tidying things away, or changing the layout.
pub fn kind(name: &str) -> Kind {
    let n = name.split('$').next().unwrap_or("").to_lowercase(); let has = |l: &[&str]| l.iter().any(|w| n.contains(w)); let word = |w: &str| n.split(|c: char| !c.is_alphanumeric()).any(|x| x == w || x == format!("{w}s"));
    if has(&["can't be themed", "cant be themed"]) { return Kind::Never; }
    if has(&["no border", "no-border", "noborder", "remove-border", "remove border", "border mods"]) { return Kind::Clear; }
    if has(&["footer", "hide", "hidden", "remove", "no thank", "advert", "clean", "distraction", "unwanted", "undesirable", "nag", "banner"]) || word("ad") || word("no") { return Kind::Tidy; }
    if !n.starts_with("cgpt-") && (has(&["hover", "immersive", "center", "centre", "compact", "sticky", "zen view", "toggle", "on left", "solid", "captions", "feed layout", "addon", "readability", "animation", "spacing", "misc", "tab text", "revert", "player bar", "chip"]) || word("mini")) { return Kind::Extra; }
    Kind::Clear
}
pub fn nice(n: &str) -> String { let t = n.split('$').next().unwrap_or("").trim(); let t = match t.split_once('-') { Some((a, b)) if (2..=10).contains(&a.len()) && a.chars().all(|c| c.is_ascii_alphabetic()) && !b.starts_with(' ') && !b.is_empty() => b, _ => t }; menu::cap(&t.replace(['-', '_'], " ")) }
/// A style may never call out to the web.
fn tidy_css(c: &str) -> String {
    let mut o = String::with_capacity(c.len()); let mut r_ = c; while let Some(a) = r_.find("/*") { o.push_str(&r_[..a]); r_ = r_[a + 2..].find("*/").map(|b| &r_[a + 4 + b..]).unwrap_or(""); } o.push_str(r_);
    while let Some(a) = o.to_ascii_lowercase().find("@import") { let e = o[a..].find(';').map(|e| a + e + 1).unwrap_or(o.len()); o.replace_range(a..e, ""); }
    let mut out = String::with_capacity(o.len()); let mut r_ = o.as_str(); loop { let Some(a) = r_.to_ascii_lowercase().find("url(") else { break }; let e = r_[a..].find(')').map(|e| a + e + 1).unwrap_or(r_.len()); let inner = r_[a + 4..e.max(a + 5) - 1].trim().trim_start_matches(['"', '\'']); out.push_str(&r_[..a]); if inner.starts_with("data:") || inner.starts_with('#') { out.push_str(&r_[a..e]); } else { out.push_str("none"); } r_ = &r_[e..]; } out.push_str(r_);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
impl Zen {
    pub fn load(&mut self, d: &Value) -> bool {
        let Some(s) = d["sites"].as_object().filter(|s| !s.is_empty()) else { return false };
        self.sites = s.iter().map(|(k, f)| (k.clone(), f.as_object().into_iter().flatten().filter_map(|(n, c)| Some((n.clone(), c.as_str()?.to_string()))).collect())).collect();
        self.map = d["map"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect();
        self.dash = self.sites.keys().filter(|k| k.starts_with('-')).map(|k| (k[1..].split('.').next().unwrap_or("").to_string(), k.clone())).collect(); true
    }
    pub fn builtin() -> Value { let b = STYLES; let mut i = 10; if b[3] & 8 != 0 { while b[i] != 0 { i += 1; } i += 1; } miniz_oxide::inflate::decompress_to_vec(&b[i..b.len() - 8]).ok().and_then(|v| serde_json::from_slice(&v).ok()).unwrap_or(Value::Null) }
    /// The same rules the app uses: exact address, "+site" covers subdomains, "-site" covers other endings.
    pub fn find(&self, h: &str) -> Option<String> {
        if h.is_empty() { return None; } for k in [h.to_string(), format!("www.{h}")] { if self.sites.contains_key(&k) { return Some(k); } } if let Some(k) = self.map.get(h).filter(|k| self.sites.contains_key(*k)) { return Some(k.clone()); }
        let b: Vec<&str> = h.split('.').collect(); for i in 0..b.len().saturating_sub(1) { let k = format!("+{}", b[i..].join(".")); if self.sites.contains_key(&k) { return Some(k); } } for i in 1..b.len() { if let Some(k) = self.dash.get(&b[..i].join(".")) { return Some(k.clone()); } } None
    }
}
impl Ui {
    pub fn zen_off(&self, h: &str) -> bool { self.s.val("zenOff").as_array().is_some_and(|l| l.iter().any(|x| x == h)) }
    pub fn zen_wants(&self, site: &str, name: &str) -> bool { if let Some(v) = self.s.val("zenPick").get(site).and_then(|p| p.get(name)).and_then(|v| v.as_bool()) { return v; } match kind(name) { Kind::Clear => true, Kind::Tidy => self.s.s("zenLevel") != "clear", Kind::Extra => self.s.s("zenLevel") == "all", Kind::Never => false } }
    pub fn zen_css(&self, site: &str) -> String { let Some(f) = self.zen.sites.get(site) else { return String::new() }; let mut o = String::new(); for (n, c) in f { if !self.zen_wants(site, n) { continue; } if !o.is_empty() { o.push('\n'); } o.push_str(c); let b = n.split('$').next().unwrap_or("").trim(); if let Some(m) = MEND.iter().find(|m| m.0 == site && m.1 == b) { o.push('\n'); o.push_str(m.2); } } o }
    pub fn send_zen(&mut self, all: bool) {
        // how dark and how light the glass behind a page can get
        let l = self.z.bg.lum(); let g = self.glass_now(); let back = if g == "off" { [l, l] } else { let t = self.glass_tint(); let w = if g == "blur" { [0.16, 0.84] } else { [0.06, 0.94] }; [l * t + w[0] * (1.0 - t), l * t + w[1] * (1.0 - t)] }; let s = &self.s;
        let cfg = json!({"on":s.b("zen"),"smart":s.s("zenAuto") == "smart","guard":s.b("zenGuard"),"frost":s.b("zenFrost"),"veil":s.n("zenVeil")/100.0,"fluid":s.b("fluid"),"dark":self.z.dark,"back":back,"ms":if s.b("motion") { 1.0 / s.n("speed") } else { 0.0 }}); let mut m = json!({"cfg":cfg,"off":s.val("zenOff")});
        if all { let mut o = serde_json::Map::new(); for k in self.zen.sites.keys() { let c = self.zen_css(k); if !c.is_empty() { o.insert(k.clone(), c.into()); } } m["sites"] = Value::Object(o); m["map"] = json!(self.zen.map); self.last.remove("zen"); self.send("zen", m); } else { self.send_new("zen", m); }
    }
    pub fn load_styles(&mut self, saved: &Value) { if !self.zen.load(saved) { let d = Zen::builtin(); self.zen.load(&d); } self.send_zen(true); if self.s.b("zenUpdate") && ms_now() - self.s.val("zenAt").as_f64().unwrap_or(0.0) > 864e5 { self.update_styles(true); } }
    pub fn update_styles(&mut self, quiet: bool) { if self.zen.busy { return; } self.zen.busy = true; self.zen.quiet = quiet; if !quiet { self.toast("Getting site styles", "leaf"); } self.send("get", json!({"tag":"styles","host":"raw.githubusercontent.com","path":"/sameerasw/my-internet/main/styles.json","max":12_000_000})); }
    pub fn got_styles(&mut self, body: &str) {
        self.zen.busy = false; let quiet = self.zen.quiet; let j: Value = serde_json::from_str(body).unwrap_or(Value::Null); let strip = |k: &str| k.strip_suffix(".css").unwrap_or(k).to_string(); let mut sites = serde_json::Map::new(); let mut map = serde_json::Map::new();
        for (k, f) in j["website"].as_object().into_iter().flatten() { let mut o = serde_json::Map::new(); for (n, c) in f.as_object().into_iter().flatten() { if n.to_lowercase().contains("darkreader") { continue; } if let Some(c) = c.as_str() { let x = tidy_css(c); if !x.is_empty() { o.insert(n.trim().into(), x.into()); } } } if !o.is_empty() { sites.insert(strip(k), Value::Object(o)); } }
        for (t, l) in j["mapping"].as_object().into_iter().flatten() { for x in l.as_array().into_iter().flatten().filter_map(|x| x.as_str()) { map.insert(x.into(), strip(t).into()); } }
        if sites.len() < 50 { if !quiet { self.toast("Couldn't get the styles", "warn"); } return; } let n = sites.len(); let d = json!({"sites":sites,"map":map}); self.zen.load(&d); self.send("save", json!({"file":"styles","data":d})); self.s.put("zenAt", json!(ms_now())); self.save_settings(); self.send_zen(true); if !quiet { self.toast(format!("{n} site styles ready"), "leaf"); }
    }
    pub fn zen_toggle(&mut self, h: &str) { let mut l = self.s.strs("zenOff"); if l.iter().any(|x| x == h) { l.retain(|x| x != h); } else { l.push(h.into()); } self.s.put("zenOff", json!(l)); self.save_settings(); self.send_zen(false); self.redraw(); }
    /// Ctrl+Shift+Z: this site on or off.
    pub fn zen_here(&mut self) { let h = self.host_now(); if h.is_empty() { return self.toast("Open a website first", "leaf"); } if !self.s.b("zen") { self.set("zen", json!(true)); if self.zen_off(&h) { self.zen_toggle(&h); } return self.toast("Zen is on", "leaf"); } self.zen_toggle(&h); let t = format!("{} for {h}", if self.zen_off(&h) { "Zen is off" } else { "Zen is on" }); self.toast(t, "leaf"); }
    pub fn zen_pick(&mut self, site: &str, name: Option<(&str, bool)>) { let mut p = self.s.val("zenPick").clone(); if !p.is_object() { p = json!({}); } match name { Some((n, v)) => { if !p[site].is_object() { p[site] = json!({}); } p[site][n] = json!(v); } None => { p.as_object_mut().unwrap().remove(site); } } self.s.put("zenPick", p); self.save_settings(); let c = self.zen_css(site); self.send("zenSite", json!({"name":site,"css":c})); self.redraw(); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn styles_open_and_match() { let mut z = Zen::default(); assert!(z.load(&Zen::builtin())); assert!(z.sites.len() > 50); let y = z.find("youtube.com").unwrap(); assert!(z.sites[&y].iter().any(|f| f.0.starts_with("yt-Immersive search"))); assert_eq!(z.find(""), None); assert_eq!(z.find("no.such.site.example"), None); assert!(z.find("mail.google.com").is_some() || z.find("google.com").is_some()); }
    #[test] fn names_are_judged() { assert_eq!(kind("yt-Immersive search"), Kind::Extra); assert_eq!(kind("yt-no distractions"), Kind::Tidy); assert_eq!(kind("google-transparency"), Kind::Clear); assert_eq!(kind("google-shadows and borders"), Kind::Clear); assert_eq!(nice("yt-Compact feed$x"), "Compact feed"); }
    #[test] fn styles_cannot_reach_the_web() { let c = tidy_css("/* a */ @import url(https://x); b{background:url( 'https://e.com/x.png' ) red;mask:url(\"data:image/x\")} c { color : red }"); assert!(!c.contains("https"), "{c}"); assert!(c.contains("none red") && c.contains("data:image/x")); }
}
