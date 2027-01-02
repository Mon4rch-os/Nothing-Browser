//! Tabs, spaces, groups, split view, addresses, and the messages that come from the app.
use super::*;

#[derive(Clone, Debug, Default)]
pub struct Tab { pub id: String, pub url: String, pub title: String, pub icon: Option<String>, pub live: bool, pub loading: bool, pub back: bool, pub fwd: bool, pub audio: bool, pub muted: bool, pub pinned: bool, pub fav: bool, pub space: String, pub home: Option<String>, pub private: bool, pub group: Option<String>, pub split: Option<String>, pub name: String, pub zoom: f32, pub last: f64, pub unread: bool, pub asleep: bool, pub can_read: bool, pub reading: bool, pub tint: Option<C>, pub thumb: bool, pub asked: f64, pub ask_n: u32, pub hush: Option<String>, pub stuck: f64, pub born: f64, pub lean: bool, pub typed: bool }
impl Tab { pub fn stays(&self) -> bool { self.fav || self.pinned } pub fn label(&self) -> String { if !self.name.is_empty() { self.name.clone() } else if !self.title.is_empty() { self.title.clone() } else if !self.url.is_empty() { parts(&self.url).host } else { "Start Page".into() } } }
#[derive(Clone, Debug, Default)] pub struct Closed { pub url: String, pub title: String, pub icon: Option<String>, pub i: usize, pub pinned: bool, pub fav: bool, pub space: String, pub home: Option<String>, pub group: Option<String>, pub tabs: Vec<Value> }
#[derive(Clone, Debug, Default)] pub struct Space { pub id: String, pub name: String, pub g: String, pub a: Option<C>, pub b: Option<C>, pub theme: Option<String>, pub last: String }
#[derive(Clone, Debug, Default)] pub struct Group { pub id: String, pub name: String, pub color: String, pub shut: bool }
#[derive(Clone, Debug, Default, PartialEq)] pub struct Mark { pub url: String, pub title: String, pub icon: Option<String>, pub folder: String }
#[derive(Clone, Debug, Default)] pub struct Past { pub u: String, pub t: String, pub n: u32, pub d: f64 }
#[derive(Clone, Debug, Default)] pub struct Down { pub id: String, pub name: String, pub path: String, pub from: String, pub got: f64, pub total: f64, pub state: String, pub at: f64, pub rate: f64, pub t0: f64, pub g0: f64, pub private: bool }
#[derive(Clone, Debug, Default)] pub struct Ext { pub id: String, pub name: String, pub version: String, pub icon: Option<String>, pub popup: String, pub options: String, pub on: bool, pub store: bool, pub newer: bool }
pub const GROUP_COLORS: [(&str, &str); 8] = [("#FF453A", "Red"), ("#FF9F0A", "Orange"), ("#30D158", "Green"), ("#0A84FF", "Blue"), ("#BF5AF2", "Purple"), ("#FF375F", "Pink"), ("#40C8E0", "Teal"), ("#8E8E93", "Grey")];
pub const SPACE_ICONS: [&str; 16] = ["moon", "sun", "leaf", "drop", "star", "sparkle", "globe", "music", "gamepad", "play", "code", "terminal", "book", "bag", "chat", "image"];

// ==================================================================== addresses
#[derive(Clone, Debug, Default, PartialEq)] pub struct Parts { pub host: String, pub rest: String, pub secure: bool, pub ext: Option<String>, pub file: bool }
pub fn parts(url: &str) -> Parts {
    let Some((sch, r)) = url.split_once(':') else { return Parts { host: url.into(), secure: true, ..Default::default() } }; let sch = sch.to_ascii_lowercase();
    let body = r.trim_start_matches('/'); let cut = body.find(['/', '?', '#']).unwrap_or(body.len()); let (h, rest) = body.split_at(cut);
    match sch.as_str() {
        "chrome-extension" => Parts { host: "Extension".into(), secure: true, ext: Some(h.into()), ..Default::default() },
        "file" => Parts { host: decode(body.split(['?', '#']).next().unwrap_or("").rsplit('/').find(|x| !x.is_empty()).unwrap_or("File")), secure: true, file: true, ..Default::default() },
        "http" | "https" => { let h = h.rsplit('@').next().unwrap_or(h).to_ascii_lowercase(); let h = h.strip_prefix("www.").unwrap_or(&h); Parts { host: h.into(), rest: rest.split('#').next().unwrap_or("").trim_end_matches('/').into(), secure: sch == "https", ..Default::default() } }
        _ => Parts { host: if h.is_empty() || sch == "view-source" { format!("{sch}:{r}") } else { format!("{sch}:{h}") }, secure: true, ..Default::default() },
    }
}
pub fn is_web(u: &str) -> bool { u.starts_with("http://") || u.starts_with("https://") }
pub fn host_of(u: &str) -> String { if is_web(u) { parts(u).host } else { String::new() } }
pub fn decode(s: &str) -> String { let b = s.as_bytes(); let mut o = vec![]; let mut i = 0; while i < b.len() { if b[i] == b'%' && i + 2 < b.len() + 0 { if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(v); i += 3; continue; } } o.push(b[i]); i += 1; } String::from_utf8_lossy(&o).into() }
pub fn enc(s: &str) -> String { let mut o = String::new(); for b in s.bytes() { if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { o.push(b as char) } else { o.push_str(&format!("%{b:02X}")) } } o }
const TLD: &str = " com org net io dev app gg tv me co uk us de fr jp ai xyz edu gov info so sh fm to ly be ca au nl se no es it pl ru br in eu ch at cc site online store tech cloud wiki blog games live page link art news one space world zone mil int biz pro name tel id kr cn tw hk sg nz za mx ar cl pt gr cz sk hu ro bg fi dk ie il ae tr ua by kz vn th my ph is lt lv ee hr si rs moe lol fun club shop design studio agency media social network systems software digital email chat video music film photos gallery health finance bank money cafe bar pizza run fit team group work works center academy school university foundation report press today plus love life style fashion design house land estate city town travel tours fish garden ink wtf rocks ninja guru expert tips tools directory engineering energy solar bike car auto parts repair services support help host hosting domains website web box mov zip ";
/// An address if that is what was typed, or nothing if it should be searched for.
pub fn to_url(q: &str) -> Option<String> {
    let q = q.trim(); let lq = q.to_ascii_lowercase();
    if ["http:", "https:", "file:", "edge:", "about:", "view-source:", "data:", "blob:", "chrome-extension:"].iter().any(|p| lq.starts_with(p)) { return Some(q.into()); }
    let b = q.as_bytes(); if b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') { return Some(format!("file:///{}", q.replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23"))); }
    if q.is_empty() || q.contains(char::is_whitespace) { return None; }
    let host = q.split(['/', '?', '#']).next().unwrap_or(""); let name = match host.rsplit_once(':') { Some((a, p)) if !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()) => a, _ => host };
    let v4 = name.split('.').count() == 4 && name.split('.').all(|x| !x.is_empty() && x.len() < 4 && x.bytes().all(|c| c.is_ascii_digit()));
    if name.eq_ignore_ascii_case("localhost") || v4 || (name.starts_with('[') && name.ends_with(']')) { return Some(format!("http://{q}")); }
    if name.contains('@') { return None; }
    let bits: Vec<&str> = name.split('.').collect(); let last = bits.last().unwrap_or(&"").to_ascii_lowercase();
    if bits.len() > 1 && bits.iter().all(|x| !x.is_empty()) && last.len() >= 2 && !last.contains(' ') && (TLD.contains(&format!(" {last} ")) || last.starts_with("xn--") || (q.contains('/') && last.chars().all(|c| c.is_alphabetic()))) { return Some(format!("https://{q}")); }
    None
}
pub const ENGINES: &[(&str, &str)] = &[("google", "https://www.google.com/search?q=%s"), ("duckduckgo", "https://duckduckgo.com/?q=%s"), ("brave", "https://search.brave.com/search?q=%s"), ("bing", "https://www.bing.com/search?q=%s"), ("startpage", "https://www.startpage.com/sp/search?query=%s"), ("ecosia", "https://www.ecosia.org/search?q=%s"), ("kagi", "https://kagi.com/search?q=%s")];
pub const KEYWORDS: &[(&str, &str, &str)] = &[("yt", "YouTube", "https://www.youtube.com/results?search_query=%s"), ("w", "Wikipedia", "https://en.wikipedia.org/w/index.php?search=%s"), ("gh", "GitHub", "https://github.com/search?q=%s"), ("r", "Reddit", "https://www.reddit.com/search/?q=%s"), ("a", "Amazon", "https://www.amazon.com/s?k=%s"), ("m", "Maps", "https://www.google.com/maps/search/%s"), ("img", "Images", "https://www.google.com/search?tbm=isch&q=%s"), ("so", "Stack Overflow", "https://stackoverflow.com/search?q=%s"), ("mdn", "MDN", "https://developer.mozilla.org/search?q=%s"), ("steam", "Steam", "https://store.steampowered.com/search/?term=%s")];
/// The address without the parts that only follow you around.
pub fn clean(url: &str) -> String {
    let Some((head, rest)) = url.split_once('?') else { return url.into() }; if !is_web(url) { return url.into(); }
    let (q, hash) = match rest.split_once('#') { Some((a, b)) => (a, format!("#{b}")), None => (rest, String::new()) }; let h = parts(url).host; let yt = h.contains("youtu");
    let bad = |k: &str| ["utm_", "mc_", "_hs", "vero_", "pk_", "mtm_", "oly_"].iter().any(|p| k.starts_with(p)) || ["fbclid", "gclid", "dclid", "gbraid", "wbraid", "msclkid", "igshid", "igsh", "yclid", "twclid", "ttclid", "li_fat_id", "mkt_tok", "ref_src", "ref_url", "spm", "scm", "_ga", "_gl", "cmpid", "trk", "trkcampaign", "s_cid", "wickedid"].contains(&k) || (yt && ["feature", "pp"].contains(&k)) || ((yt || h.contains("spotify")) && k == "si");
    let keep: Vec<&str> = q.split('&').filter(|p| !p.is_empty() && !bad(&p.split('=').next().unwrap_or("").to_ascii_lowercase())).collect();
    if keep.is_empty() { format!("{head}{hash}") } else { format!("{head}?{}{hash}", keep.join("&")) }
}
/// The symbol for a well-known kind of site.
pub fn site_glyph(url: &str) -> Option<&'static str> {
    let p = parts(url); if p.file { return Some("folder"); } let h = if p.host.contains("google") { format!("{}{}", p.host, p.rest) } else { p.host };
    const L: &[(&str, &str)] = &[("play", "youtube netflix twitch vimeo crunchyroll hulu primevideo disneyplus plex. hianime anilist myanimelist"), ("code", "github gitlab stackoverflow codepen npmjs crates.io developer. replit vercel"), ("mail", "mail. gmail outlook proton.me"), ("chat", "discord reddit x.com twitter slack teams. telegram whatsapp messenger bsky threads. mastodon"), ("music", "spotify soundcloud music. bandcamp deezer tidal. last.fm"), ("gamepad", "steam epicgames roblox itch.io xbox playstation nintendo minecraft curseforge modrinth nexusmods ign.com"), ("bag", "amazon ebay etsy shop aliexpress bestbuy walmart target.com"), ("image", "instagram pinterest photos flickr unsplash imgur deviantart wallhaven artstation"), ("map", "maps. /maps openstreetmap"), ("book", "wikipedia wiki medium.com docs. readthedocs goodreads kindle"), ("sparkle", "claude.ai anthropic openai chatgpt gemini perplexity figma"), ("note", "notion evernote keep.google obsidian"), ("calendar", "calendar."), ("cloud", "drive. dropbox icloud weather onedrive"), ("sheet", "sheets airtable excel"), ("search", "google. bing.com duckduckgo search.brave startpage kagi")];
    L.iter().find(|(_, l)| l.split(' ').any(|k| if k == "x.com" { h == k } else { h.contains(k) })).map(|x| x.0)
}

impl Ui {
    // ---------------------------------------------------------------- finding tabs
    pub fn at(&self, i: &str) -> Option<usize> { self.tabs.iter().position(|t| t.id == i) }
    pub fn tab(&self, i: &str) -> Option<&Tab> { self.tabs.iter().find(|t| t.id == i) }
    pub fn tab_mut(&mut self, i: &str) -> Option<&mut Tab> { self.tabs.iter_mut().find(|t| t.id == i) }
    pub fn cur(&self) -> Option<&Tab> { self.tab(&self.active) }
    pub fn url(&self) -> String { self.cur().map(|t| t.url.clone()).unwrap_or_default() }
    pub fn at_home(&self) -> bool { self.cur().is_none_or(|t| t.url.is_empty()) }
    pub fn top(&self) -> bool { self.s.s("layout") == "top" }
    pub fn favs(&self) -> Vec<String> { self.tabs.iter().filter(|t| t.fav).map(|t| t.id.clone()).collect() }
    pub fn pins(&self) -> Vec<String> { self.tabs.iter().filter(|t| !t.fav && t.pinned && t.space == self.space).map(|t| t.id.clone()).collect() }
    pub fn loose(&self) -> Vec<String> { self.tabs.iter().filter(|t| !t.stays() && t.space == self.space).map(|t| t.id.clone()).collect() }
    pub fn order(&self) -> Vec<String> { let mut l = self.favs(); l.extend(self.pins()); l.extend(self.loose()); l }
    pub fn host_now(&self) -> String { host_of(&self.url()) }

    // ---------------------------------------------------------------- where to go
    pub fn engine_name(&self) -> String { let e = self.s.s("engine"); if e == "custom" { "the web".into() } else if let Ty::Select(l) = fields()["engine"].0.ty { l.iter().find(|x| x.0 == e).map(|x| x.1).unwrap_or("Google").into() } else { "Google".into() } }
    pub fn keyword(&self, w: &str) -> Option<(String, String)> { let w = w.to_lowercase(); self.s.list("searches").iter().find(|x| sv(x, "key") == w && !w.is_empty()).map(|x| (sv(x, "name").to_string(), sv(x, "url").to_string())).or_else(|| KEYWORDS.iter().find(|k| k.0 == w).map(|k| (k.1.into(), k.2.into()))) }
    pub fn search_url(&self, q: &str) -> String {
        let q = q.trim(); if let Some((a, b)) = q.split_once(char::is_whitespace) { if let Some(k) = self.keyword(a) { if !b.trim().is_empty() { return k.1.replace("%s", &enc(b.trim())); } } }
        let c = self.s.s("customEngine"); let e = if self.s.s("engine") == "custom" && c.contains("%s") { c } else { ENGINES.iter().find(|e| e.0 == self.s.s("engine")).unwrap_or(&ENGINES[0]).1 }; e.replace("%s", &enc(q))
    }
    pub fn resolve(&self, q: &str) -> String { to_url(q).unwrap_or_else(|| self.search_url(q)) }
    pub fn clean_url(&self, u: &str) -> String { if self.s.b("stripUrls") { clean(u) } else { u.into() } }
    pub fn site_zoom(&self, u: &str) -> Option<f32> { if !self.s.b("zoomSites") { return None; } self.sites.get(host_of(u)).and_then(|s| s.get("zoom")).and_then(|z| z.as_f64()).map(|z| z as f32) }

    // ---------------------------------------------------------------- tabs
    pub fn make_tab(&self) -> Tab { Tab { id: format!("t{}", uid()), space: self.space.clone(), private: self.private, last: ms_now(), born: self.now, asked: -1e9, stuck: -1e9, ..Default::default() } }
    /// Opens a tab and gives back its name. `bg` leaves you where you are.
    pub fn new_tab(&mut self, url: &str, bg: bool) -> String { let o = self.make_tab(); self.new_tab_(url, bg, o, false) }
    pub fn new_tab_(&mut self, url: &str, bg: bool, mut t: Tab, end: bool) -> String {
        let mut url = url.to_string(); if url.is_empty() && !t.private && !self.s.s("newTabUrl").trim().is_empty() { url = self.resolve(self.s.s("newTabUrl")); }
        self.sfx("open"); if !url.is_empty() { t.title = parts(&url).host; }
        let at = match self.at(&self.active) { Some(i) if self.s.b("nextToCurrent") && !end && !self.tabs[i].stays() => i + 1, _ => self.tabs.len() }; let i = t.id.clone(); self.tabs.insert(at, t); self.tidy_groups();
        if !url.is_empty() { self.load(&i, &url); }
        if bg { self.toast("Opened in a new tab", "plus"); } else { self.switch(&i); }
        self.tidy_groups(); self.save_data(); i
    }
    pub fn load(&mut self, i: &str, url: &str) {
        let z = self.site_zoom(url); let dz = self.s.n("pageZoom"); let Some(t) = self.tab_mut(i) else { return };
        t.url = url.into(); t.loading = true; t.asleep = false; if let Some(z) = z { t.zoom = z; } let zoom = if t.zoom > 0.0 { t.zoom } else { dz } / 100.0; let (live, private) = (t.live, t.private); t.live = true;
        if live { self.send("nav", json!({"id":i,"url":url})); if z.is_some() { self.send("zoom", json!({"id":i,"f":zoom})); } } else { self.send("newTab", json!({"id":i,"url":url,"private":private,"zoom":zoom})); }
    }
    /// Go somewhere in this tab, or in a new one.
    pub fn go(&mut self, text: &str) { let u = self.resolve(text); self.go_url(&u) }
    pub fn go_url(&mut self, url: &str) {
        let i = match self.cur() { Some(t) => t.id.clone(), None => { self.new_tab(url, false); return; } }; let was_home = self.at_home();
        self.load(&i, url); if let Some(t) = self.tab_mut(&i) { t.title = parts(url).host; t.icon = None; t.tint = None; }
        self.close_omni(true); if was_home { self.show_page("zoom", 1); } else { self.focus_page(); } self.save_data(); self.redraw();
    }
    pub fn go_or_new(&mut self, url: &str) { if self.mods.ctrl { self.new_tab(url, true); } else { self.go_url(url); } }
    pub fn switch(&mut self, i: &str) { if i != self.active { self.sfx("pick"); self.switch_(i, None); } }
    pub fn switch_(&mut self, i: &str, fx: Option<&str>) {
        self.wind();
        let Some(n) = self.at(i) else { return }; let prev = self.active.clone();
        let l = self.order(); let (a, b) = (l.iter().position(|x| *x == prev), l.iter().position(|x| x == i)); let dir = match (a, b) { (Some(a), Some(b)) if b < a => -1, _ => 1 };
        let (fav, sp) = (self.tabs[n].fav, self.tabs[n].space.clone()); if !fav && sp != self.space { self.enter_space(&sp); }
        if let Some(p) = self.tab(&prev).filter(|p| p.live && !p.url.is_empty()).cloned() { self.send("thumb", json!({"id":p.id})); if self.s.b("autoPip") && p.audio && !(p.split.is_some() && p.split == self.tabs[n].split) { self.float_video(&p.id, true); } }
        let was = std::mem::replace(&mut self.active, i.into()); let now = ms_now(); if let Some(t) = self.tab_mut(&was) { t.last = now; } self.later("lean", 21_000.0, |u| u.unload()); let t = &mut self.tabs[n]; t.last = now; t.unread = false; t.asleep = false; t.lean = false; let (live, url, g) = (t.live, t.url.clone(), t.group.clone());
        let sid = self.space.clone(); if let Some(s) = self.spaces.iter_mut().find(|s| s.id == sid) { s.last = i.into(); }
        if !url.is_empty() && !live { self.load(i, &url); }
        self.stop_find_quiet(); if let Some(g) = g.and_then(|g| self.groups.iter_mut().find(|x| x.id == g)) { g.shut = false; }
        // a question from another tab waits until that tab is back
        if self.bx.as_ref().is_some_and(|b| b.talk.is_some()) { self.bx = None; }
        let fx = fx.map(String::from).unwrap_or(self.s.s("pageFx").into()); self.show_page(&fx, dir); self.scroll.remove(&id("rail-follow")); self.next_talk(); if self.s.s("siteTint") != "off" { self.look(); } self.save_data(); self.redraw();
    }
    fn show_page(&mut self, fx: &str, dir: i32) {
        self.close_floats(); let home = self.at_home(); let fx = if self.motion() && self.booted { fx } else { "none" };
        let split = self.split_of(&self.active.clone()).is_some(); if split { self.send_panes(); }
        let ms = self.ms(self.s.n("pageMs") * if fx == "slide" { 1.0 } else { 0.72 }); let i = if home { String::new() } else { self.active.clone() };
        self.send("show", json!({"id":i,"fx":fx,"dir":dir,"ms":ms})); if !split { self.send_panes(); }
        if home { self.home_at = self.now; self.home_clear(); self.load_weather(false); } self.layout(); self.tell_title(); self.focus_page();
    }
    pub fn tell_title(&mut self) { let t = self.cur().map(|t| if !t.name.is_empty() { t.name.clone() } else { t.title.clone() }).unwrap_or_default(); let t = format!("{}{}{}{}", t, if t.is_empty() { "" } else { " - " }, crate::util::APP, if self.private { " (private)" } else { "" }); self.send_new("title", json!({"text":t})); self.menubar_soon(); }
    pub fn close_tab(&mut self, i: &str) { self.close_tab_(i, false, false, false) }
    /// Pinned tabs and Essentials stay in the sidebar: closing one only puts it away, unless `remove`.
    pub fn close_tab_(&mut self, i: &str, remove: bool, keep: bool, moved: bool) {
        let Some(n) = self.at(i) else { return }; let t = self.tabs[n].clone(); let rest = t.stays() && t.live && !remove;
        let g = self.loose(); let l = self.order(); let j = g.iter().position(|x| x == i); let at = l.iter().position(|x| x == i).unwrap_or(0);
        let next = match j { Some(j) if g.len() > 1 => g.get(j + 1).or(g.get(j.wrapping_sub(1))).cloned(), _ => { let mut o: Vec<&Tab> = g.iter().filter(|x| *x != i).filter_map(|x| self.tab(x)).collect(); o.sort_by(|a, b| b.last.total_cmp(&a.last)); o.first().map(|t| t.id.clone()).or_else(|| l[..at].iter().rev().chain(l.iter().skip(at + 1)).find(|x| self.tab(x).is_some_and(|t| t.live)).cloned()) } };
        if t.split.is_some() { self.unsplit(i, false); }
        let gone: Vec<Value> = self.perms.iter().filter(|a| sv(a, "id") == i).cloned().collect(); self.perms.retain(|a| sv(a, "id") != i); for a in gone { self.send("permPick", json!({"token":a["token"],"ok":false,"keep":false})); }
        self.talks.retain(|d| sv(d, "id") != i); if self.bx.as_ref().is_some_and(|b| b.talk.as_deref() == Some(i)) { self.bx = None; }
        let Some(n) = self.at(i) else { return };
        if !rest {
            if !t.url.is_empty() && !t.private && !moved { self.closed.push(Closed { url: t.url.clone(), title: t.title.clone(), icon: t.icon.clone(), i: n, pinned: t.pinned, fav: t.fav, space: t.space.clone(), home: t.home.clone(), group: t.group.clone(), tabs: vec![] }); if self.closed.len() > 30 { self.closed.remove(0); } }
            self.tabs.remove(n); self.wall_soon(); self.sfx("close");
        }
        self.picked.remove(i); let was_active = self.active == i;
        if rest { let fresh = format!("t{}", uid()); let x = &mut self.tabs[n]; x.live = false; x.loading = false; x.asleep = false; x.audio = false; x.back = false; x.fwd = false; x.thumb = false; if let Some(h) = &x.home { x.url = h.clone(); } x.id = fresh.clone(); if was_active { self.active = String::new(); } }
        if was_active {
            self.active = String::new();
            if let Some(n) = next.filter(|n| self.tab(n).is_some()) { self.switch(&n); }
            else if self.s.s("lastTab") == "close" && !keep { self.save_data_now(); self.send("win", json!({"op":"close"})); return; }
            else { let t = self.make_tab(); let i = t.id.clone(); self.tabs.push(t); self.active = i; self.show_page("fade", -1); }
        }
        if t.live { let (old, ms) = (i.to_string(), self.ms(260.0) as f64); self.later("", ms, move |u| u.send("close", json!({"id":old}))); }
        self.tidy_groups(); self.save_data(); self.menubar_soon(); self.redraw();
    }
    pub fn reopen(&mut self) {
        let Some(c) = self.closed.pop() else { return self.toast("Nothing to reopen", "clockback") };
        if !c.tabs.is_empty() { for x in &c.tabs { let mut t = self.make_tab(); t.url = sv(x, "url").into(); t.title = sv(x, "title").into(); t.icon = x.get("icon").and_then(|i| i.as_str()).map(String::from); self.tabs.push(t); } self.save_data(); let n = c.tabs.len(); return self.toast(format!("{n} tabs are back"), "clockback"); }
        let mut t = self.make_tab(); t.url = c.url; t.title = c.title; t.icon = c.icon; t.pinned = c.pinned; t.fav = c.fav; t.home = c.home; t.group = c.group.filter(|g| self.groups.iter().any(|x| x.id == *g)); if self.spaces.iter().any(|s| s.id == c.space) { t.space = c.space; }
        let i = t.id.clone(); let at = c.i.min(self.tabs.len()); self.tabs.insert(at, t); self.tidy_groups(); self.sfx("open"); self.switch(&i);
    }
    pub fn go_home(&mut self) { if self.at_home() { return; } let i = self.active.clone(); if self.cur().is_some_and(|t| t.split.is_some()) { self.unsplit(&i, false); } if self.cur().is_some_and(|t| t.live) { self.send("close", json!({"id":i})); } let fresh = format!("t{}", uid()); if let Some(t) = self.tab_mut(&i) { let k = t.clone(); *t = Tab { id: fresh.clone(), space: k.space, private: k.private, group: k.group, name: k.name, last: k.last, born: k.born, asked: -1e9, stuck: -1e9, ..Default::default() }; } self.active = fresh; self.show_page("fade", -1); self.save_data(); }
    pub fn step(&mut self, d: i32) { let l = self.order(); if l.len() < 2 { return; } let i = l.iter().position(|x| *x == self.active).unwrap_or(0) as i32; let n = l[(i + d).rem_euclid(l.len() as i32) as usize].clone(); self.switch(&n); }
    /// Where a tab lives: "pin" keeps it at the top of this space, "fav" makes it an Essential, "" is an ordinary tab.
    pub fn keep_tab(&mut self, i: &str, how: &str) {
        if how == "fav" && self.favs().len() >= 12 && !self.favs().iter().any(|x| x == i) { return self.toast("12 Essentials is the limit", "star"); }
        let Some(n) = self.at(i) else { return }; let mut t = self.tabs.remove(n); t.fav = how == "fav"; t.pinned = how == "pin"; t.home = if how.is_empty() { None } else { Some(t.url.clone()) }; t.group = None; if !t.fav { t.space = self.space.clone(); }
        if how.is_empty() { self.tabs.insert(0, t); } else { self.tabs.push(t); } self.tidy_groups(); self.save_data(); self.redraw();
    }
    pub fn pin(&mut self, i: &str) { let p = self.tab(i).is_some_and(|t| t.pinned); self.keep_tab(i, if p { "" } else { "pin" }); }
    pub fn mute(&mut self, i: &str) { if let Some(t) = self.tab_mut(i) { t.muted = !t.muted; let m = t.muted; self.send("mute", json!({"id":i,"on":m})); self.redraw(); } }
    pub fn sleep_tab(&mut self, i: &str) { if i == self.active { return; } if let Some(t) = self.tab_mut(i).filter(|t| t.live) { t.asleep = true; self.send("sleep", json!({"id":i})); self.redraw(); } }
    pub fn sleepers(&mut self) {
        let m = self.s.n("sleep") as f64; if m > 0.0 { let now = ms_now(); let sp = self.cur().and_then(|t| t.split.clone()); let never: Vec<String> = self.s.s("sleepNever").split([',', ' ']).filter(|x| !x.is_empty()).map(String::from).collect();
            let l: Vec<String> = self.tabs.iter().filter(|t| t.id != self.active && !(t.split.is_some() && t.split == sp) && t.live && !t.loading && !t.audio && !t.asleep && now - t.last > m * 6e4 && !{ let h = parts(&t.url).host; never.iter().any(|s| h == *s || h.ends_with(&format!(".{s}"))) }).map(|t| t.id.clone()).collect(); for i in l { if let Some(t) = self.tab_mut(&i) { t.typed = true; } self.send("script", json!({"id":i,"name":"typed","js":TYPED})); let j = i.clone(); self.later(&format!("nap{i}"), 4000.0, move |u| if u.tab(&j).is_some_and(|t| t.live && !t.asleep && !t.audio && ms_now() - t.last > 30_000.0) { u.sleep_tab(&j); }); } }
        self.unload();
        self.later("sleepers", 30_000.0, |u| u.sleepers());
    }
    /// Pages out of sight need less memory; pages asleep for long need none at all.
    fn unload(&mut self) {
        let now = ms_now(); let sp = self.cur().and_then(|t| t.split.clone()); let act_ = self.active.clone(); let away = |t: &&Tab| t.live && t.id != act_ && !(t.split.is_some() && t.split == sp) && !t.audio && !t.loading;
        let l: Vec<String> = self.tabs.iter().filter(away).filter(|t| !t.lean && now - t.last > if self.s.s("memory") == "speed" { 90_000.0 } else { 20_000.0 }).map(|t| t.id.clone()).collect(); for i in l { if let Some(t) = self.tab_mut(&i) { t.lean = true; } self.send("lean", json!({"id":i})); }
        let m = self.s.n("unload") as f64; if m <= 0.0 { return; } let sl = self.s.n("sleep") as f64; let l: Vec<String> = self.tabs.iter().filter(away).filter(|t| t.asleep && !t.typed && !t.private && is_web(&t.url) && now - t.last > (m + sl) * 6e4).map(|t| t.id.clone()).collect(); for i in l { self.unload_tab(&i); }
    }
    /// Close the page behind a tab and keep the tab. What was typed there would be lost, so such pages stay.
    pub fn unload_tab(&mut self, i: &str) { if i == self.active { return; } let f = format!("t{}", uid()); let Some(t) = self.tab_mut(i) else { return }; t.id = f; t.live = false; t.asleep = false; t.lean = false; t.audio = false; self.send("close", json!({"id":i})); self.redraw(); }
    pub fn dupe(&mut self) { let u = self.url(); if !u.is_empty() { self.new_tab(&u, false); } }
    pub fn click_tab(&mut self, what: &str, i: &str) { let u = self.tab(i).map(|t| t.url.clone()).unwrap_or_default(); match what { "close" => self.close_tab(i), "dupe" if !u.is_empty() => { self.new_tab(&u, false); } "mute" if !u.is_empty() => self.mute(i), "pin" if !u.is_empty() => self.pin(i), "rename" if !u.is_empty() => self.rename_tab(i), "split" => self.split_with(i), "sleep" => self.sleep_tab(i), _ => {} } }
    /// A plain click on a tab, with Ctrl or Shift picking several.
    pub fn pick_tab(&mut self, i: &str) {
        if self.mods.ctrl { if self.picked.is_empty() && !self.active.is_empty() { self.picked.insert(self.active.clone()); } if !self.picked.remove(i) { self.picked.insert(i.into()); } return; }
        if self.mods.shift { let l = self.order(); if let (Some(a), Some(b)) = (l.iter().position(|x| *x == self.active), l.iter().position(|x| x == i)) { self.picked = l[a.min(b)..=a.max(b)].iter().cloned().collect(); } return; }
        self.picked.clear(); if i == self.active { if self.s.s("dblTab") == "none" { self.open_address(None, false); } else { self.later("active-click", 320.0, |u| u.open_address(None, false)); } } else { self.switch(i); }
    }
    pub fn rename_tab(&mut self, i: &str) { let Some(t) = self.tab(i) else { return }; let (l, ti) = (if t.name.is_empty() { t.title.clone() } else { t.name.clone() }, t.title.clone()); let i = i.to_string(); self.ask_text("Name this tab", &l, &ti.clone(), move |u, v| { let ti = ti.clone(); if let Some(t) = u.tab_mut(&i) { t.name = if v == ti { String::new() } else { v }; } u.tell_title(); u.save_data(); }); }
    pub fn shift_tab(&mut self, d: i32) { let l = self.loose(); let Some(i) = l.iter().position(|x| *x == self.active) else { return }; let j = i as i32 + d; if j < 0 || j >= l.len() as i32 { return; } let a = self.active.clone(); self.place_tab(&a, &l[j as usize].clone(), d > 0); self.tidy_groups(); self.save_data(); }
    /// Put a tab right before or after another one. Between two tabs of a group it joins them.
    pub fn place_tab(&mut self, i: &str, o: &str, after: bool) {
        let Some(n) = self.at(i) else { return }; let t = self.tabs.remove(n); let m = self.at(o).unwrap_or(0) + after as usize; let stays = t.stays(); self.tabs.insert(m, t);
        if !stays { let l = self.loose(); let k = l.iter().position(|x| x == i).unwrap_or(0); let g = |x: Option<&String>| x.and_then(|x| self.tab(x)).and_then(|t| t.group.clone()); let (a, b) = (if k > 0 { g(l.get(k - 1)) } else { None }, g(l.get(k + 1))); let me = self.tab(i).and_then(|t| t.group.clone()); let now = if a.is_some() && a == b { a } else if me.is_some() && (a == me || b == me) { me } else { None }; if let Some(t) = self.tab_mut(i) { t.group = now; } }
        self.redraw();
    }
    pub fn to_window(&mut self, l: &[String]) {
        let t: Vec<Tab> = l.iter().filter_map(|i| self.tab(i)).filter(|t| !t.url.is_empty()).cloned().collect(); if t.is_empty() { return; }
        let seed: Vec<Value> = t.iter().map(|t| json!({"url":t.url,"title":t.title,"icon":t.icon})).collect(); let p = self.private || t.iter().all(|t| t.private); self.send("window", json!({"private":p,"seed":{"tabs":seed}})); for x in &t { self.close_tab_(&x.id, true, true, true); }
    }

    // ---------------------------------------------------------------- spaces
    pub fn space_now(&self) -> Option<&Space> { self.spaces.iter().find(|s| s.id == self.space).or(self.spaces.first()) }
    fn enter_space(&mut self, i: &str) { let f = |x: &str| self.spaces.iter().position(|s| s.id == x).unwrap_or(0) as f32; let d = (f(i) - f(&self.space)).signum(); let was = self.theme_now().id; self.space = i.into(); if self.motion() { self.a.set(id("space-slide"), d * 40.0); } self.look(); if was != self.theme_now().id { self.apply("theme"); } }
    pub fn set_space(&mut self, i: &str) {
        if i == self.space || !self.spaces.iter().any(|s| s.id == i) { return; } self.enter_space(i); let was = self.space_now().map(|s| s.last.clone()).unwrap_or_default();
        let t = self.tab(&was).filter(|t| !t.fav && t.space == i).map(|t| t.id.clone()).or_else(|| self.loose().first().cloned()).or_else(|| self.pins().into_iter().find(|p| self.tab(p).is_some_and(|t| t.live)));
        match t { Some(t) => self.switch(&t), None => { let t = self.make_tab(); let i = t.id.clone(); self.tabs.push(t); self.switch(&i); } }
    }
    pub fn step_space(&mut self, d: i32) { if self.spaces.len() < 2 { return; } let i = self.spaces.iter().position(|s| s.id == self.space).unwrap_or(0) as i32; let n = self.spaces[(i + d).rem_euclid(self.spaces.len() as i32) as usize].id.clone(); self.set_space(&n); }
    pub fn new_space(&mut self) { if self.spaces.len() >= 9 { return self.toast("9 spaces is the limit", "spaces"); } let g = SPACE_ICONS.iter().find(|g| !self.spaces.iter().any(|s| s.g == **g)).unwrap_or(&"star").to_string(); let s = Space { id: format!("s{}", uid()), name: format!("Space {}", self.spaces.len() + 1), g, ..Default::default() }; let i = s.id.clone(); self.spaces.push(s); self.set_space(&i); self.save_data(); self.rename_space(&i); }
    pub fn rename_space(&mut self, i: &str) { let Some(s) = self.spaces.iter().find(|s| s.id == i) else { return }; let (n, i) = (s.name.clone(), i.to_string()); self.ask_text("Name this space", &n, "Space", move |u, v| { if !v.is_empty() { if let Some(s) = u.spaces.iter_mut().find(|s| s.id == i) { s.name = v.chars().take(24).collect(); } u.save_data(); u.menubar_soon(); } }); }
    pub fn drop_space(&mut self, i: &str) { if self.spaces.len() < 2 { return; } let n = self.spaces.iter().position(|s| s.id == i).unwrap_or(0); if i == self.space { let o = self.spaces.get(n + 1).or(self.spaces.get(n.wrapping_sub(1))).map(|s| s.id.clone()).unwrap_or_default(); self.set_space(&o); } let l: Vec<String> = self.tabs.iter().filter(|t| !t.fav && t.space == i).map(|t| t.id.clone()).collect(); for t in l { self.close_tab_(&t, true, true, false); } self.spaces.retain(|s| s.id != i); self.save_data(); self.redraw(); }
    pub fn move_to_space(&mut self, i: &str, sp: &str) { if i == self.active { let o = self.loose().into_iter().find(|x| x != i); match o { Some(o) => self.switch(&o), None => { let t = self.make_tab(); let n = t.id.clone(); self.tabs.push(t); self.switch(&n); } } } if let Some(t) = self.tab_mut(i) { t.space = sp.into(); t.group = None; } self.save_data(); let n = self.spaces.iter().find(|s| s.id == sp).map(|s| s.name.clone()).unwrap_or_default(); self.toast(format!("Moved to {n}"), "spaces"); }

    // ---------------------------------------------------------------- groups
    pub fn group(&self, i: &Option<String>) -> Option<&Group> { let i = i.as_ref()?; self.groups.iter().find(|g| g.id == *i) }
    pub fn tidy_groups(&mut self) {
        let tabs = &self.tabs; self.groups.retain(|g| tabs.iter().any(|t| t.group.as_ref() == Some(&g.id))); let ids: Vec<String> = self.groups.iter().map(|g| g.id.clone()).collect();
        for t in &mut self.tabs { if t.group.as_ref().is_some_and(|g| !ids.contains(g)) || t.stays() { t.group = None; } }
        for g in ids { let Some(at) = self.tabs.iter().position(|t| t.group.as_ref() == Some(&g)) else { continue }; let mut rest = vec![]; let mut i = at + 1; while i < self.tabs.len() { if self.tabs[i].group.as_ref() == Some(&g) { rest.push(self.tabs.remove(i)); } else { i += 1; } } for (k, t) in rest.into_iter().enumerate() { self.tabs.insert(at + 1 + k, t); } }
    }
    pub fn new_group(&mut self, l: &[String], name: &str) -> String { let g = Group { id: format!("g{}", uid()), name: name.into(), color: GROUP_COLORS[(self.groups.len() + 3) % 8].0.into(), shut: false }; let i = g.id.clone(); self.groups.push(g); for t in l { if let Some(t) = self.tab_mut(t) { t.group = Some(i.clone()); } } if !l.is_empty() { self.tidy_groups(); self.save_data(); if name.is_empty() { self.name_group(&i); } } i }
    pub fn set_group(&mut self, l: &[String], g: Option<String>) { for t in l { if let Some(t) = self.tab_mut(t) { t.group = g.clone(); } } self.tidy_groups(); self.save_data(); self.redraw(); }
    pub fn name_group(&mut self, i: &str) { let n = self.groups.iter().find(|g| g.id == i).map(|g| g.name.clone()).unwrap_or_default(); let i = i.to_string(); self.ask_text("Name this group", &n, "Group", move |u, v| { if let Some(g) = u.groups.iter_mut().find(|g| g.id == i) { g.name = v; } u.save_data(); }); }
    pub fn flip_group(&mut self, i: &str) { let Some(g) = self.groups.iter_mut().find(|g| g.id == i) else { return }; g.shut = !g.shut; let shut = g.shut; if shut && self.cur().is_some_and(|t| t.group.as_deref() == Some(i)) { let o = self.loose().into_iter().find(|x| self.tab(x).is_some_and(|t| t.group.as_deref() != Some(i) && !self.group(&t.group).is_some_and(|g| g.shut))); if let Some(o) = o { self.switch(&o); } } self.save_data(); self.redraw(); }
    pub fn group_here(&mut self) { let Some(t) = self.cur().filter(|t| !t.stays()) else { return }; let (i, g) = (t.id.clone(), t.group.is_some()); if g { self.set_group(&[i], None); } else { let l: Vec<String> = if self.picked.is_empty() { vec![i] } else { self.order().into_iter().filter(|x| self.picked.contains(x) && self.tab(x).is_some_and(|t| !t.stays())).collect() }; self.new_group(&l, ""); self.picked.clear(); } }

    // ---------------------------------------------------------------- split view
    pub fn split_of(&self, i: &str) -> Option<Vec<String>> { let t = self.tab(i).filter(|t| !t.url.is_empty())?; let s = t.split.as_ref()?; let l: Vec<String> = self.tabs.iter().filter(|x| x.split.as_ref() == Some(s) && !x.url.is_empty()).map(|x| x.id.clone()).collect(); (l.len() > 1).then_some(l) }
    pub fn shape(&self) -> (bool, f32) { self.cur().and_then(|t| t.split.as_ref()).and_then(|s| self.shapes.get(s)).copied().unwrap_or((true, 0.5)) }
    pub fn set_shape(&mut self, v: (bool, f32)) { if let Some(s) = self.cur().and_then(|t| t.split.clone()) { self.shapes.insert(s, v); self.send_panes(); self.redraw(); } }
    /// The halves of a split view, in logical pixels.
    pub fn pane_rects(&self) -> Vec<(String, R)> {
        const GAP: f32 = 8.0; let Some(l) = self.split_of(&self.active) else { return vec![] }; if self.page_full { return vec![]; } let q = self.page_rect(); let (row, at) = self.shape(); let n = l.len();
        if n == 2 { let len = if row { q.w } else { q.h } - GAP; let a = (len * at).round(); return l.into_iter().enumerate().map(|(i, t)| (t, if row { r(q.x + if i > 0 { a + GAP } else { 0.0 }, q.y, if i > 0 { len - a } else { a }, q.h) } else { r(q.x, q.y + if i > 0 { a + GAP } else { 0.0 }, q.w, if i > 0 { len - a } else { a }) })).collect(); }
        let cols = if n == 3 { 3 } else { 2 }; let rows = n.div_ceil(cols); let (w, h) = ((q.w - GAP * (cols - 1) as f32) / cols as f32, (q.h - GAP * (rows - 1) as f32) / rows as f32); l.into_iter().enumerate().map(|(i, t)| (t, r(q.x + (i % cols) as f32 * (w + GAP), q.y + (i / cols) as f32 * (h + GAP), w, h))).collect()
    }
    pub fn send_panes(&mut self) {
        let l = if self.at_home() { vec![] } else { self.pane_rects() }; let now = ms_now(); let mut wake = vec![]; for (i, _) in &l { if let Some(t) = self.tab_mut(i) { t.last = now; t.asleep = false; if !t.live { wake.push((i.clone(), t.url.clone())); } } } for (i, u) in wake { self.load(&i, &u); }
        let k = self.s.n("uiScale") as f64 / 100.0; let v: Vec<Value> = l.iter().map(|(i, q)| json!({"id":i,"x":q.x as f64*k,"y":q.y as f64*k,"w":q.w as f64*k,"h":q.h as f64*k})).collect(); let rad = self.s.n("radius"); self.send_new("panes", json!({"list":v,"r":rad as f64*k}));
    }
    pub fn split_tabs(&mut self, l: &[String]) { let i = format!("p{}", uid()); for t in l { if self.tab(t).is_some_and(|t| t.split.is_some()) { self.unsplit(t, false); } let sp = self.space.clone(); if let Some(t) = self.tab_mut(t) { t.split = Some(i.clone()); if !t.fav { t.space = sp; } } } if l.contains(&self.active) { self.show_page("none", 1); } else if let Some(a) = l.first() { let a = a.clone(); self.switch(&a); } self.save_data(); self.redraw(); }
    pub fn split_with(&mut self, i: &str) { if i == self.active || self.at_home() || self.tab(i).is_none_or(|t| t.url.is_empty()) { return; } let a = self.active.clone(); match self.split_of(&a) { Some(l) if l.len() < 4 => { let s = self.cur().and_then(|t| t.split.clone()); if let Some(t) = self.tab_mut(i) { t.split = s; } self.send_panes(); self.save_data(); self.redraw(); } _ => self.split_tabs(&[a, i.to_string()]) } }
    pub fn unsplit(&mut self, i: &str, all: bool) { let Some(s) = self.tab(i).and_then(|t| t.split.clone()) else { return }; let l: Vec<String> = self.tabs.iter().filter(|t| t.split.as_ref() == Some(&s)).map(|t| t.id.clone()).collect(); let few = l.len() < 3; for x in &l { if all || few || x == i { if let Some(t) = self.tab_mut(x) { t.split = None; } } } if l.contains(&self.active) { self.send_panes(); } self.save_data(); self.redraw(); }
    pub fn swap_split(&mut self) { let Some(l) = self.split_of(&self.active) else { return }; if let (Some(a), Some(b)) = (self.at(&l[0]), self.at(&l[l.len() - 1])) { self.tabs.swap(a, b); self.tidy_groups(); self.send_panes(); self.save_data(); self.redraw(); } }

    // ---------------------------------------------------------------- bookmarks, history
    pub fn mark_of(&self, u: &str) -> Option<usize> { if u.is_empty() { None } else { self.marks.iter().position(|m| m.url == u) } }
    pub fn folders(&self) -> Vec<String> { let mut l: Vec<String> = self.marks.iter().map(|m| m.folder.clone()).filter(|f| !f.is_empty()).collect(); l.sort_by_key(|x| x.to_lowercase()); l.dedup(); l }
    pub fn marks_changed(&mut self) { self.later("save-marks", 300.0, |u| u.save_marks_now()); self.layout(); self.menubar_soon(); self.redraw(); }
    fn save_marks_now(&mut self) { let v: Vec<Value> = self.marks.iter().map(|m| json!({"url":m.url,"title":m.title,"icon":m.icon,"folder":m.folder})).collect(); self.send("save", json!({"file":"bookmarks","data":v})); }
    pub fn bookmark(&mut self, u: &str, t: &str, icon: Option<String>) { if u.is_empty() { return; } if let Some(i) = self.mark_of(u) { self.marks.remove(i); self.toast("Bookmark removed", "bookmark"); } else { let title = if t.is_empty() { parts(u).host } else { t.into() }; let folder = self.last_folder.clone(); self.marks.push(Mark { url: u.into(), title, icon: icon.filter(|i| i.len() < 9000), folder }); let u2 = u.to_string(); self.toast_do("Bookmarked", "bookmark", "Edit", move |u| u.edit_mark(&u2)); } self.marks_changed(); }
    /// Ctrl+D: the first time adds it, after that it opens the bookmark.
    pub fn bookmark_here(&mut self) { let Some(t) = self.cur().filter(|t| !t.url.is_empty()).cloned() else { return }; if self.mark_of(&t.url).is_some() { self.edit_mark(&t.url); } else { self.bookmark(&t.url, &t.title, t.icon); } }
    pub fn bookmark_all(&mut self) { let l: Vec<Tab> = self.loose().iter().filter_map(|i| self.tab(i)).filter(|t| !t.url.is_empty() && !t.private && self.mark_of(&t.url).is_none()).cloned().collect(); if l.is_empty() { return self.toast("They're all bookmarked", "bookmark"); } let d = local(ms_now()); let f = format!("{} {}", MONTHS[d.mo as usize - 1], d.d); let n = l.len(); for t in l { self.marks.push(Mark { title: if t.title.is_empty() { parts(&t.url).host } else { t.title }, url: t.url, icon: t.icon.filter(|i| i.len() < 9000), folder: f.clone() }); } self.marks_changed(); self.notice(format!("{n} tabs are in \u{201c}{f}\u{201d}")); }
    pub fn add_marks(&mut self, l: &[Value], from: &str) { let mut n = 0; let mut have: HashSet<String> = self.marks.iter().map(|m| m.url.clone()).collect(); for m in l { let u = sv(m, "url"); if (is_web(u) || u.starts_with("file:")) && have.insert(u.into()) { let ic = sv(m, "icon"); self.marks.push(Mark { url: u.into(), title: { let t = sv(m, "title"); if t.is_empty() { parts(u).host } else { t.chars().take(200).collect() } }, icon: (ic.starts_with("data:image/") && ic.len() < 9000).then(|| ic.into()), folder: sv(m, "folder").chars().take(120).collect() }); n += 1; } } if n > 0 { self.marks_changed(); } self.notice(if n > 0 { format!("{n} bookmarks from {from}") } else { "Nothing new to add".into() }); }
    pub fn remember(&mut self, u: &str, t: &str, told: bool) {
        if self.private || !self.s.b("keepHistory") || !is_web(u) { return; } if !told { self.send("visit", json!({"url":u,"title":t})); }
        let mut e = match self.history.iter().position(|x| x.u == u) { Some(i) => self.history.remove(i), None => Past { u: u.into(), ..Default::default() } }; e.n += 1; e.d = ms_now(); if !t.is_empty() { e.t = t.into(); } self.history.insert(0, e); self.history.truncate(4000); if !told { self.later("save-history", 1500.0, |u| u.save_history()); }
    }
    pub fn history_json(&self) -> Value { if !self.s.b("keepHistory") { return json!([]); } Value::Array(self.history.iter().map(|x| json!({"u":x.u,"t":x.t,"n":x.n,"d":x.d})).collect()) }
    pub fn save_history(&mut self) { self.never("save-history"); let v = self.history_json(); self.send("save", json!({"file":"history","data":v})); }
    pub fn trim_history(&mut self) { let d = self.s.n("historyDays") as f64; if d <= 0.0 { return; } let from = ms_now() - d * 864e5; let n = self.history.len(); self.history.retain(|x| x.d >= from); if n != self.history.len() { self.save_history(); } }
    /// The picture of a site we already have from a tab or a bookmark.
    pub fn icon_for(&self, u: &str) -> Option<String> { let h = parts(u).host; self.tabs.iter().filter(|t| t.icon.is_some() && !t.url.is_empty()).find(|t| parts(&t.url).host == h).and_then(|t| t.icon.clone()).or_else(|| self.marks.iter().filter(|b| b.icon.is_some()).find(|b| parts(&b.url).host == h).and_then(|b| b.icon.clone())) }

    // ---------------------------------------------------------------- saving
    pub fn save_data(&mut self) { if !self.private && self.booted { self.later("save-data", 400.0, |u| u.save_data_now()); } }
    pub fn save_data_now(&mut self) {
        self.never("save-data"); if self.private { return; } let l: Vec<&Tab> = self.tabs.iter().filter(|t| !t.private && !t.url.is_empty()).collect(); let mut sp: Vec<&String> = vec![]; for t in &l { if let Some(s) = &t.split { if !sp.contains(&s) { sp.push(s); } } }
        let tabs: Vec<Value> = l.iter().map(|t| { let mut v = json!({"url":t.url,"title":t.title,"icon":t.icon.as_ref().filter(|i| i.len() < 9000),"pinned":t.pinned,"fav":t.fav,"space":t.space}); if let Some(h) = &t.home { v["home"] = json!(h); } if let Some(g) = &t.group { v["group"] = json!(g); } if let Some(s) = &t.split { v["split"] = json!(sp.iter().position(|x| *x == s).unwrap_or(0) + 1); } if !t.name.is_empty() { v["name"] = json!(t.name); } v }).collect();
        let spaces: Vec<Value> = self.spaces.iter().map(|s| { let mut v = json!({"id":s.id,"name":s.name,"g":s.g}); if let Some(a) = s.a { v["a"] = json!(a.to_hex()); } if let Some(b) = s.b { v["b"] = json!(b.to_hex()); } if let Some(t) = &s.theme { v["theme"] = json!(t); } v }).collect(); let groups: Vec<Value> = self.groups.iter().map(|g| json!({"id":g.id,"name":g.name,"color":g.color,"shut":g.shut})).collect();
        let a = l.iter().position(|t| t.id == self.active).unwrap_or(0); let d = json!({"tabs":tabs,"spaces":spaces,"space":self.space,"groups":groups,"active":a}); self.send("save", json!({"file":"data","data":d}));
    }
    pub fn save_sites(&mut self) { self.later("save-sites", 400.0, |u| { let v = u.sites.clone(); u.send("save", json!({"file":"sites","data":v})); }); }
    pub fn save_notes(&mut self) { self.later("save-notes", 500.0, |u| { let v = u.notes.clone(); u.send("save", json!({"file":"notes","data":v})); }); }
    pub fn save_downloads(&mut self) { if self.private { return; } self.later("save-downloads", 500.0, |u| { let v: Vec<Value> = u.downloads.iter().filter(|d| d.state != "run" && d.state != "pause" && !d.private).take(100).map(|d| json!({"id":d.id,"name":d.name,"path":d.path,"from":d.from,"got":d.got,"total":d.total,"state":d.state,"at":d.at})).collect(); u.send("save", json!({"file":"downloads","data":v})); }); }
    pub fn site_set(&mut self, k: &str, v: Option<Value>) { let h = self.host_now(); if h.is_empty() { return; } if !self.sites.is_object() { self.sites = json!({}); } let o = self.sites.as_object_mut().unwrap(); let e = o.entry(h.clone()).or_insert(json!({})); if !e.is_object() { *e = json!({}); } let m = e.as_object_mut().unwrap(); match v { Some(v) => { m.insert(k.into(), v); } None => { m.remove(k); } } if m.is_empty() { o.remove(&h); } self.save_sites(); }
    pub fn zoom_to(&mut self, v: f32, quiet: bool) { let Some(t) = self.cur().filter(|t| !t.url.is_empty()) else { return }; let (i, p) = (t.id.clone(), t.private); let z = v.round().clamp(25.0, 500.0); if let Some(t) = self.tab_mut(&i) { t.zoom = z; } self.send("zoom", json!({"id":i,"f":z/100.0})); if self.s.b("zoomSites") && !p { let d = self.s.n("pageZoom"); self.site_set("zoom", if z == d { None } else { Some(json!(z)) }); } if !quiet { self.toast(format!("{z}%"), "search"); } }
    pub fn zoom_by(&mut self, d: f32) { let z = self.cur().map(|t| t.zoom).filter(|z| *z > 0.0).unwrap_or(self.s.n("pageZoom")); self.zoom_to(z + d, false); }
    fn down_progress(&mut self) { let l: Vec<&Down> = self.downloads.iter().filter(|d| d.state == "run").collect(); let tot: f64 = l.iter().map(|d| d.total.max(0.0)).sum(); let v = if !l.is_empty() && tot > 0.0 { (l.iter().map(|d| d.got).sum::<f64>() / tot * 100.0).round() / 100.0 } else { -1.0 }; if v != self.prog { self.prog = v; self.send("progress", json!({"v":v})); } }

    // ---------------------------------------------------------------- pages
    pub fn float_video(&mut self, i: &str, quiet: bool) { let js = format!("(()=>{{if(document.pictureInPictureElement){{{}}}const v=[...document.querySelectorAll(\"video\")].filter(v=>v.readyState>1&&!v.disablePictureInPicture&&({})).sort((a,b)=>b.clientWidth*b.clientHeight-a.clientWidth*a.clientHeight)[0];v&&v.requestPictureInPicture().catch(()=>{{}})}})()", if quiet { "return" } else { "return document.exitPictureInPicture()" }, if quiet { "!v.paused" } else { "true" }); self.send("poke", json!({"id":i,"js":js})); }
    pub fn translate(&mut self) { let u = self.url(); if is_web(&u) { let l = lang(); self.new_tab(&format!("https://translate.google.com/translate?sl=auto&tl={l}&u={}", enc(&u)), false); } }
    pub fn toggle_reader(&mut self) { let Some(t) = self.cur().filter(|t| is_web(&t.url) || t.url.starts_with("file:")) else { return }; let (i, rd) = (t.id.clone(), t.reading); let (s, z) = (&self.s, self.z); let c = json!({"font":s.s("readFont"),"ui":s.s("uiFont"),"size":s.n("readSize"),"width":s.n("readWidth"),"line":(s.n("readLine")*100.0).round()/100.0,"theme":s.s("readTheme"),"bg":z.bg.to_hex(),"ink":z.ink.to_hex(),"accent":z.accent.to_hex(),"dark":z.dark,"op":if rd { "close" } else { "open" }}); self.send("script", json!({"id":i,"name":"reader","js":format!("{}({c})", READER.trim())})); }
    fn look_readable(&mut self, i: &str) { let uses = ["btnAddr", "btnTop", "btnFoot"].iter().any(|k| self.s.strs(k).iter().any(|b| b == "reader")); if uses && self.tab(i).is_some_and(|t| is_web(&t.url)) { self.send("script", json!({"id":i,"name":"readable","js":format!("{}({{\"op\":\"test\"}})", READER.trim())})); } }
    pub fn read_colour(&mut self, i: &str) { if self.s.s("siteTint") == "off" || !self.tab(i).is_some_and(|t| t.live) { return; } self.send("script", json!({"id":i,"name":"colour","js":"(()=>{const m=[...document.querySelectorAll('meta[name=\"theme-color\"]')].find(m=>!m.media||matchMedia(m.media).matches);const c=document.createElement(\"canvas\").getContext(\"2d\");c.fillStyle=\"#010203\";c.fillStyle=m?.content||\"#010203\";return c.fillStyle})()"})); }

    // ================================================================ messages from the app
    pub fn on(&mut self, m: &Value) {
        let i = sv(m, "id").to_string(); self.redraw();
        match sv(m, "t") {
            "init" => self.start(m),
            "tab" => self.on_tab(&i, m),
            "engine" => self.engine = sv(m, "v").into(),
            "opened" => {
                self.sfx("open"); let from = self.tab(sv(m, "from")).cloned(); let mut t = self.make_tab(); t.id = i.clone(); t.url = { let u = sv(m, "url"); if u.is_empty() { "about:blank".into() } else { u.to_string() } }; t.live = true; t.loading = true; t.title = if sv(m, "url").is_empty() { String::new() } else { parts(sv(m, "url")).host };
                let mut at = self.tabs.len(); if let Some(f) = &from { t.private |= f.private; if !f.fav { t.space = f.space.clone(); } if !f.stays() { t.group = f.group.clone(); at = self.at(&f.id).map(|x| x + 1).unwrap_or(at); } }
                self.tabs.insert(at, t); self.tidy_groups(); if !(bv(m, "bg") || self.s.b("openBg")) { self.switch(&i); } self.save_data();
            }
            "closeReq" => self.close_tab(&i),
            "open" => { let u = sv(m, "url").to_string(); if self.at_home() && self.tabs.len() == 1 { self.go_url(&u); } else { let t = self.make_tab(); self.new_tab_(&u, false, t, true); } }
            "max" => { self.win_max = bv(m, "on"); }
            "full" => { self.win_full = bv(m, "on"); self.page_full = bv(m, "page"); self.layout(); self.wall_soon(); }
            "wallState" => { self.wall_on = Some(bv(m, "on")); }
            "active" => { self.active_win = bv(m, "on"); if !self.active_win { self.close_menu(None); } }
            "engineGone" => { if self.gone { return; } self.gone = true; if bv(m, "soon") || self.private { self.toast_do("The web engine stopped", "warn", "Restart", |u| u.do_button("restart", R::default())); } else { self.do_button("restart", R::default()); } }
            "crash" => if self.tab(&i).is_some() { self.toast_do("This page crashed", "warn", "Reload", move |u| u.send("reload", json!({"id":i}))); },
            "stuck" => { let n = self.now; if let Some(t) = self.tab_mut(&i).filter(|t| n - t.stuck > 20_000.0) { t.stuck = n; self.toast_do("This page stopped answering", "warn", "Start again", move |u| { let Some(t) = u.tab(&i).cloned() else { return }; u.send("close", json!({"id":t.id})); let f = format!("t{}", uid()); let was = u.active == t.id; if let Some(x) = u.tab_mut(&t.id) { x.id = f.clone(); x.live = false; } if was { u.active = f.clone(); } u.load(&f, &t.url); if was { u.show_page("none", 1); } }); } }
            "mem" => { self.got_mem(&m["data"]); }
            "say" => { let t = sv(m, "text").to_string(); self.toast(t, "info"); }
            "key" => { let k = sv(m, "k").to_string(); if self.recording.is_none() { self.run_key(&k); } }
            "pagedown" => { self.close_menu(None); self.close_omni(true); self.picked.clear(); self.close_pop(); if self.sheet_loose() { self.close_sheet(true); } if self.find.on && self.field_text(id("find")).is_empty() { self.stop_find(); } self.focus = None; self.page_focus = true; }
            "edge" => self.on_edge(m.get("side").and_then(|x| x.as_str()).unwrap_or("")),
            "thumb" => self.on_thumb(&i, sv(m, "data")),
            "found" => { self.find.n = nv(m, "n") as i32; self.find.i = nv(m, "i") as i32; }
            "menu" => self.page_menu(m),
            "bye" => self.bye(),
            "dotbar" => { let was = (self.dotbar.get("theme").cloned(), self.dotbar.get("weather").cloned()); self.dotbar = m["data"].clone(); if self.s.b("followDotbar") && was.0 != self.dotbar.get("theme").cloned() { self.apply("followDotbar"); } if was.1 != self.dotbar.get("weather").cloned() { self.load_weather(true); } }
            "mac" => { self.mac = m["look"].clone(); if crate::util::NOTHING { if self.s.b("followWothing") { self.apply("followDotbar"); } } else if self.s.s("macColor") != "off" || self.s.b("macCalm") { self.apply("macColor"); } }
            "pane" => { if self.tab(&i).is_some() && i != self.active { self.active = i.clone(); let n = ms_now(); if let Some(t) = self.tab_mut(&i) { t.last = n; t.unread = false; } self.focus = None; self.page_focus = true; self.tell_title(); self.save_data(); } }
            "onTop" => { self.on_top = bv(m, "on"); self.toast(if self.on_top { "Stays on top" } else { "No longer on top" }, "pushpin"); }
            "sync" => match sv(m, "file") {
                "settings" => { self.s = load(&m["data"]); self.apply(""); }
                "bookmarks" => { self.marks = read_marks(&m["data"]); self.layout(); } "sites" => self.sites = m["data"].clone(), "notes" => { self.notes = m["data"].clone(); self.sync_notes(); } "history" => self.history = read_history(&m["data"]), _ => {}
            },
            "visited" => { let (u, t) = (sv(m, "url").to_string(), sv(m, "title").to_string()); self.remember(&u, &t, true); }
            "lostWindow" => { let l: Vec<Value> = m["data"]["tabs"].as_array().into_iter().flatten().filter(|t| !sv(t, "url").is_empty()).cloned().collect(); if !l.is_empty() { self.closed.push(Closed { title: format!("{} tabs from a window", l.len()), tabs: l, ..Default::default() }); if self.closed.len() > 30 { self.closed.remove(0); } self.menubar_soon(); } }
            "run" => self.run(&i),
            "perm" => self.perms.push(m.clone()),
            "site" => if i == self.active { if !self.site_info.is_object() { self.site_info = json!({}); } if let Some(o) = m.as_object() { for (k, v) in o { self.site_info[k] = v.clone(); } } },
            "ran" => self.on_ran(&i, sv(m, "name"), &m["value"]),
            "trail" => self.on_trail(&i, m),
            "menubarPick" => { let f = self.bar_runs.get(nv(m, "i") as usize).cloned(); if let Some(f) = f { f(self); } }
            "styles" => { let d = m["data"].clone(); self.load_styles(&d); }
            "exts" => { self.exts = m["list"].as_array().into_iter().flatten().map(|x| Ext { id: sv(x, "id").into(), name: sv(x, "name").into(), version: sv(x, "version").into(), icon: x.get("icon").and_then(|i| i.as_str()).map(String::from), popup: sv(x, "popup").into(), options: sv(x, "options").into(), on: bv(x, "on"), store: bv(x, "store"), newer: x.get("newer").is_some_and(|n| !n.is_null() && n != false) }).collect(); self.ext_busy.clear(); }
            "extBusy" => { self.ext_busy = i; self.toast("Getting the extension", "puzzle"); }
            "extFail" => { self.ext_busy.clear(); let t = sv(m, "text").to_string(); self.notice(t); }
            "extDone" => { self.ext_busy.clear(); let t = format!("{} added", sv(m, "name")); self.toast(t, "check"); }
            "extAsk" => { self.ext_busy.clear(); self.ext_asks.push(m.clone()); self.next_ext(); }
            "pop" => { if bv(m, "gone") { self.pop_of = None; self.pop_left = (i, self.now); } else { let k = self.s.n("uiScale") / 100.0; self.pop_of = Some((i, r(nv(m, "x") as f32 / k, nv(m, "y") as f32 / k, nv(m, "w") as f32 / k, nv(m, "h") as f32 / k))); } }
            "gesture" => self.on_gesture(m),
            "dialog" => self.on_dialog(m),
            "wall" => self.on_wall(sv(m, "data")),
            "folder" => { let (k, p) = (sv(m, "for").to_string(), sv(m, "path").to_string()); if !p.is_empty() && !k.is_empty() { self.set(&k, json!(p)); } }
            "clip" => { let t: String = sv(m, "text").split('\n').map(|x| x.trim()).collect::<Vec<_>>().join(" ").trim().chars().take(4000).collect(); let nt = std::mem::take(&mut self.paste_new); if !t.is_empty() { let u = self.resolve(&t); if nt { self.new_tab(&u, false); } else { self.go_url(&u); } } }
            "pasted" => { let t = sv(m, "text").to_string(); if let Some(f) = self.focus { self.field_insert(f, &t); } }
            "suggested" => { self.omni.live = (sv(m, "q").into(), m["list"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect()); self.refresh_omni(); }
            "importable" => self.import_menu(m),
            "imported" => { let l = m["list"].as_array().cloned().unwrap_or_default(); let f = sv(m, "from").to_string(); self.add_marks(&l, &f); }
            "picked" => self.on_picked(m),
            "got" => self.on_got(sv(m, "tag"), sv(m, "body")),
            "greenMenu" => self.green_menu(),
            "ctrlWheel" => { let d = nv(m, "d") as f32; self.zoom_by(if d > 0.0 { 10.0 } else { -10.0 }); }
            "dropped" => { let u = sv(m, "url").to_string(); if !u.is_empty() { if self.at_home() { self.go(&u); } else { let u = self.resolve(&u); self.new_tab(&u, false); } } }
            "dl" => self.on_dl(m),
            "sysTheme" => if self.s.s("dayNight") == "win" { self.apply("theme"); },
            _ => {}
        }
    }
    fn on_tab(&mut self, i: &str, m: &Value) {
        let Some(n) = self.at(i) else { if m.get("loading") == Some(&json!(false)) { self.send("close", json!({"id":i})); } return }; let act = self.active == i; let t = &mut self.tabs[n]; let was = t.loading; let old_icon = t.icon.is_some();
        if let Some(x) = m.get("title").and_then(|x| x.as_str()) { t.title = x.into(); } if let Some(x) = m.get("icon") { t.icon = x.as_str().map(String::from); }
        for (k, f) in [("loading", &mut t.loading as &mut bool), ("back", &mut t.back), ("fwd", &mut t.fwd), ("audio", &mut t.audio), ("muted", &mut t.muted)] { if let Some(x) = m.get(k).and_then(|x| x.as_bool()) { *f = x; } } let heard = m.get("audio").is_some() || m.get("muted").is_some();
        let u = sv(m, "url"); if !u.is_empty() && u != "about:blank" { t.url = u.into(); } if let Some(z) = m.get("zoom").and_then(|z| z.as_f64()) { t.zoom = (z * 100.0).round() as f32; }
        let (url, title, now) = (t.url.clone(), t.title.clone(), t.loading); if heard { self.wall_soon(); } let t = &mut self.tabs[n]; if now && !was { t.can_read = false; t.reading = false; }
        if now && !was { let l: Vec<Value> = self.perms.iter().filter(|a| sv(a, "id") == i).cloned().collect(); self.perms.retain(|a| sv(a, "id") != i); for a in l { self.send("permPick", json!({"token":a["token"],"ok":false,"keep":false})); } }
        if !u.is_empty() { if let Some(z) = self.site_zoom(&url) { if self.tabs[n].zoom != z { self.tabs[n].zoom = z; self.send("zoom", json!({"id":i,"f":z/100.0})); } } }
        if was && m.get("loading") == Some(&json!(false)) { self.remember(&url, &title, false); if !act { self.tabs[n].unread = true; } else { self.look_readable(i); } self.read_colour(i); }
        if m.get("title").is_some() { if let Some(e) = self.history.iter_mut().find(|x| x.u == url) { e.t = title; } if act { self.tell_title(); } }
        if m.get("icon").is_some() && !old_icon && self.s.s("siteTint") != "off" { self.read_colour(i); }
        self.save_data();
    }
    fn on_ran(&mut self, i: &str, name: &str, v: &Value) {
        match name {
            "typed" => { if let Some(t) = self.tab_mut(i) { t.typed = v.as_bool().unwrap_or(true); } self.sleep_tab(i); }
            "readable" => if let Some(t) = self.tab_mut(i) { t.can_read = v.as_bool().unwrap_or(false); },
            "reader" => { let s = v.as_str().unwrap_or("").to_string(); if let Some(t) = self.tab_mut(i) { t.reading = s == "open"; } if s == "none" { self.toast("There's no article here", "reader"); } }
            "colour" => { let c = v.as_str().filter(|x| *x != "#010203").and_then(C::hex); let dull = c.is_none_or(|c| c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b) < 0.055); let ic = if dull { self.tab(i).and_then(|t| t.icon.clone()).and_then(|x| Some(crate::util::unbase64(x.split(',').nth(1)?))).and_then(|b| decode_px(&b, 32)).and_then(|p| p.colour()) } else { None }; let t = ic.or(c); if let Some(x) = self.tab_mut(i) { x.tint = t; } if i == self.active { self.look(); } }
            n => self.ran_own(i, n, v)
        }
    }
    fn on_dl(&mut self, m: &Value) {
        let (i, st) = (sv(m, "id").to_string(), sv(m, "state").to_string()); let now = self.now; let (got, tot) = (nv(m, "got"), nv(m, "total"));
        match self.downloads.iter().position(|d| d.id == i) {
            None => { if st != "run" && st != "pause" { return; } let d = Down { id: i, name: sv(m, "name").into(), path: sv(m, "path").into(), from: sv(m, "from").into(), got, total: tot, state: st, t0: now, g0: got, private: self.private, ..Default::default() }; self.downloads.insert(0, d); }
            Some(n) => {
                let d = &mut self.downloads[n]; let was = std::mem::replace(&mut d.state, st.clone()); if now - d.t0 > 900.0 { let q = (got - d.g0) / ((now - d.t0) / 1000.0); d.rate = if d.rate > 0.0 { d.rate * 0.6 + q * 0.4 } else { q }; d.t0 = now; d.g0 = got; }
                d.got = got; d.total = tot; let p = sv(m, "path"); if !p.is_empty() { d.path = p.into(); } let (name, path) = (d.name.clone(), d.path.clone());
                if (was == "run" || was == "pause") && st == "done" { d.at = ms_now(); self.save_downloads(); self.sfx("done"); self.light_up(0); if self.s.b("openDone") && SAFE.contains(&format!(" {} ", name.rsplit('.').next().unwrap_or("").to_lowercase())) { self.send("open", json!({"path":path})); } self.toast_do(format!("{name} saved"), "download", "Open", move |u| u.send("open", json!({"path":path}))); }
                if was == "run" && st == "fail" { self.save_downloads(); self.toast("Download stopped", "warn"); }
            }
        }
        self.down_progress();
    }
    /// The window is closing: write everything out first.
    fn bye(&mut self) {
        let l: Vec<(f64, u64, Act)> = std::mem::take(&mut self.timers); for n in ["save-settings", "save-marks", "save-sites", "save-notes", "save-downloads"] { if let Some(t) = l.iter().find(|t| t.1 == id(n)) { let f = t.2.clone(); f(self); } }
        self.save_data_now(); if !self.private { if self.s.b("clearOnExit") { self.history.clear(); } self.save_history(); } self.send("quit", json!({}));
    }
    fn start(&mut self, m: &Value) {
        self.private = bv(m, "private"); self.s = load(&m["settings"]); let old = m["settings"].get("v").and_then(|v| v.as_i64()).is_some_and(|v| v < crate::util::SCHEMA); self.mac = m["mac"].clone(); self.dotbar = m["dotbar"].clone(); if !sv(m, "version").is_empty() { self.version = sv(m, "version").into(); } self.engine = sv(m, "engine").into(); self.file = sv(m, "file").into();
        self.history = read_history(&m["history"]); self.trim_history(); let d = &m["data"]; self.marks = read_marks(if m["bookmarks"].is_array() { &m["bookmarks"] } else { &d["bookmarks"] }); let ob = |v: &Value| if v.is_object() { v.clone() } else { json!({}) }; self.sites = ob(&m["sites"]); self.notes = ob(&m["notes"]);
        if !self.private { self.downloads = m["downloads"].as_array().into_iter().flatten().filter(|x| !sv(x, "path").is_empty()).map(|x| Down { id: sv(x, "id").into(), name: sv(x, "name").into(), path: sv(x, "path").into(), from: sv(x, "from").into(), got: nv(x, "got"), total: nv(x, "total"), state: sv(x, "state").into(), at: nv(x, "at"), ..Default::default() }).collect(); }
        self.groups = d["groups"].as_array().into_iter().flatten().filter(|g| !sv(g, "id").is_empty()).map(|g| Group { id: sv(g, "id").into(), name: sv(g, "name").into(), color: C::hex(sv(g, "color")).map(|c| c.to_hex()).unwrap_or(GROUP_COLORS[0].0.into()), shut: bv(g, "shut") }).collect();
        self.spaces = d["spaces"].as_array().into_iter().flatten().filter(|s| !sv(s, "id").is_empty()).take(9).map(|s| Space { id: sv(s, "id").into(), name: sv(s, "name").chars().take(24).collect(), g: if icons::find(sv(s, "g")).is_some() { sv(s, "g").into() } else { "moon".into() }, a: C::hex(sv(s, "a")), b: C::hex(sv(s, "b")), theme: Some(sv(s, "theme").to_string()).filter(|t| THEMES.iter().any(|x| x.id == t)), last: String::new() }).collect();
        if self.spaces.is_empty() { self.spaces.push(Space { id: "s1".into(), name: if self.private { "Private" } else { "Main" }.into(), g: if self.private { "mask" } else { "globe" }.into(), ..Default::default() }); }
        let first = self.spaces[0].id.clone(); let inn = |x: &str, l: &[Space]| if l.iter().any(|s| s.id == x) { x.to_string() } else { first.clone() }; self.space = inn(sv(d, "space"), &self.spaces); self.look();
        // pinned tabs and Essentials always come back, the others when that is turned on
        let keep = self.s.b("restore"); let opt = |v: &Value, k: &str| v.get(k).and_then(|x| x.as_str()).map(String::from);
        for t in d["tabs"].as_array().into_iter().flatten() { if sv(t, "url").is_empty() || !(keep || bv(t, "pinned") || bv(t, "fav")) { continue; } let mut x = self.make_tab(); x.url = sv(t, "url").into(); x.title = sv(t, "title").into(); x.icon = opt(t, "icon"); x.pinned = bv(t, "pinned"); x.fav = bv(t, "fav"); x.space = inn(sv(t, "space"), &self.spaces); x.home = opt(t, "home"); if keep { x.group = opt(t, "group"); if nv(t, "split") > 0.0 { x.split = Some(format!("p{}", nv(t, "split"))); } } x.name = sv(t, "name").into(); self.tabs.push(x); }
        let seed = m["seed"]["tabs"].as_array().cloned().unwrap_or_default(); for t in &seed { if !sv(t, "url").is_empty() { let mut x = self.make_tab(); x.url = sv(t, "url").into(); x.title = sv(t, "title").into(); x.icon = opt(t, "icon"); self.tabs.push(x); } }
        let seeded = !seed.is_empty(); let pages: Vec<String> = self.s.s("startPages").lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect(); if !self.private && !seeded && self.file == "data" { for p in &pages { let u = self.resolve(p); if !self.tabs.iter().any(|t| t.url == u) { let mut x = self.make_tab(); x.title = parts(&u).host; x.url = u; self.tabs.push(x); } } }
        let saved = self.tabs.len(); let urls: Vec<String> = m["urls"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(String::from)).collect(); for u in &urls { let mut x = self.make_tab(); x.url = u.clone(); x.title = parts(u).host; self.tabs.push(x); }
        if self.tabs.is_empty() || (!keep && urls.is_empty() && !seeded && pages.is_empty()) { let t = self.make_tab(); self.tabs.push(t); }
        let a = if seeded { self.tabs[0].id.clone() } else if !urls.is_empty() || !keep { self.tabs[self.tabs.len() - 1].id.clone() } else { let l: Vec<&Tab> = self.tabs.iter().collect(); l[(nv(d, "active").max(0.0) as usize).min(saved.saturating_sub(1))].id.clone() };
        if let Some(t) = self.tab(&a) { if !t.fav { self.space = t.space.clone(); } }
        self.tidy_groups(); self.fit(); self.apply(""); self.booted = true; self.switch_(&a, Some("none")); self.booted = true; self.home_at = self.now; self.started(); self.later("sleepers", 30_000.0, |u| u.sleepers()); self.later("clock", 1000.0, |u| u.clockwork());
        self.send("loadStyles", json!({})); self.send("ready", json!({})); if self.s.s("wallColor") != "off" { self.send("wall", json!({})); } if old { self.save_settings(); } self.redraw();
    }
    /// Once a second: the clock, timers, and whether night has come. Draws only when something it shows has changed.
    pub fn clockwork(&mut self) {
        let k = (self.s.s("dayNight") != "off" && self.is_night(false), self.s.s("filterWhen") == "night" && self.is_night(true)); if self.was_night.is_some_and(|w| w != k) { self.apply("theme"); self.send_prefs(); } self.was_night = Some(k);
        self.home_tick(); let n = ms_now(); // every second only while something shows seconds or counts down; otherwise when the minute changes
        let quick = self.timer.0 > 0.0 || self.at_home() && (self.s.b("clockSec") || self.counting()); let next = if quick { 1000.0 - n % 1000.0 + 5.0 } else { (60_000.0 - n % 60_000.0 + 5.0).min(60_000.0) }; self.later("clock", next, |u| u.clockwork());
    }
}
/// Has something been typed into this page that would be lost?
const TYPED: &str = "(()=>[...document.querySelectorAll('input,textarea,select')].some(e=>e.type=='password'?!!e.value:e.tagName=='SELECT'?[...e.options].some(o=>o.selected!=o.defaultSelected)&&e.form:/^(checkbox|radio)$/.test(e.type)?e.checked!=e.defaultChecked:!/^(hidden|submit|button|image|reset|search)$/.test(e.type)&&e.value!=e.defaultValue)||[...document.querySelectorAll('[contenteditable=true]')].some(e=>e.innerText.trim()))()";
pub const READER: &str = include_str!("../../page/reader.js");
const SAFE: &str = " pdf txt md csv json png jpg jpeg gif webp avif svg bmp heic mp3 m4a flac wav ogg opus mp4 mkv webm mov avi doc docx xls xlsx ppt pptx odt epub rtf torrent ";
pub fn read_marks(v: &Value) -> Vec<Mark> { v.as_array().into_iter().flatten().filter(|b| !sv(b, "url").is_empty()).map(|b| Mark { url: sv(b, "url").into(), title: if sv(b, "title").is_empty() { sv(b, "url").into() } else { sv(b, "title").into() }, icon: b.get("icon").and_then(|i| i.as_str()).map(String::from), folder: sv(b, "folder").into() }).collect() }
pub fn read_history(v: &Value) -> Vec<Past> { v.as_array().into_iter().flatten().filter(|x| !sv(x, "u").is_empty()).map(|x| Past { u: sv(x, "u").into(), t: sv(x, "t").into(), n: nv(x, "n") as u32, d: nv(x, "d") }).collect() }
pub fn lang() -> String { let mut b = [0u16; 85]; let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut b) }; let s = String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]); s.split('-').next().filter(|x| !x.is_empty()).unwrap_or("en").into() }
pub fn decode_px(b: &[u8], max: u32) -> Option<Pixels> { gfx::decode(b, max) }
