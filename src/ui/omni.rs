//! Typing an address: suggestions, and the three places they can appear (over the page, in the address, on the start page).
use super::*; use super::tabs::*;
#[derive(Clone, Copy, PartialEq, Debug, Default)] pub enum Place { #[default] Home, Line, Over }
#[derive(Clone)] pub struct Sug { pub label: String, pub sub: String, pub key: String, pub icon: String, pub img: Option<String>, pub ghost: String, pub run: Act }
#[derive(Default)] pub struct Omni { pub on: bool, pub place: Place, pub items: Vec<Sug>, pub sel: i32, pub new_tab: bool, pub fresh: bool, pub live: (String, Vec<String>), pub area: R }
/// How well words match a text: the start of it counts most, then the start of a word.
pub fn score(q: &str, s: &str) -> f32 { let s = s.to_lowercase(); let mut v = 0.0; for w in q.split_whitespace() { let Some(i) = s.find(w) else { return 0.0 }; v += if i == 0 { 3.0 } else if s[..i].chars().next_back().is_some_and(|c| " ./-".contains(c)) { 2.0 } else { 1.0 }; } v }

impl Ui {
    pub fn omni_field(&self) -> u64 { if self.omni.place == Place::Home { id("home") } else { id("omni") } }
    pub fn focus_home(&mut self) { if self.bx.is_some() || self.sheet.is_some() || self.pop.is_some() { return; } if self.s.s("homeSearch") != "none" { if self.focus != Some(id("home")) { self.focus_field(id("home"), false); } } else { self.focus = None; self.focus_ui(); } }
    pub fn home_clear(&mut self) { if let Some(f) = self.fields.get_mut(&id("home")) { f.set(""); } if self.omni.place == Place::Home { self.omni.on = false; self.omni.items.clear(); } }
    /// Is the address somewhere it can be typed into?
    fn line_ok(&self) -> bool { let st = self.s.s("addrStyle"); !self.win_full && (st == "line" || st == "auto" && self.top()) && (self.top() || !self.s.b("slim") && !self.s.strs("railHide").iter().any(|x| x == "addr") && self.s.s("tabsShow") != "never") }
    pub fn open_address(&mut self, text: Option<&str>, new_tab: bool) {
        let line = self.line_ok(); if !line && self.at_home() && self.s.s("homeSearch") != "none" && !new_tab { self.focus_home(); if let Some(t) = text { if let Some(f) = self.fields.get_mut(&id("home")) { f.set(t); } if !t.is_empty() { self.home_typed(); } } return; }
        self.open_omni(if line { Place::Line } else { Place::Over }, text, new_tab);
    }
    pub fn open_omni(&mut self, p: Place, text: Option<&str>, new_tab: bool) {
        self.close_floats(); let u = if new_tab { String::new() } else { self.url() }; let v = text.map(String::from).unwrap_or(u); self.omni = Omni { on: true, place: p, new_tab, fresh: text.is_none_or(|t| t.is_empty()), live: std::mem::take(&mut self.omni.live), sel: 0, ..Default::default() };
        let i = id("omni"); self.fields.entry(i).or_default().set(&v); self.focus_field(i, true); if self.motion() { self.a.set(id("omni-in"), 0.0); }
        if self.omni.fresh && p == Place::Over { self.omni.items = self.suggest(""); self.omni.sel = -1; } else if !self.omni.fresh { self.refresh_omni(); }
        if p == Place::Over { let k = if self.s.s("glass") == "off" { self.s.n("recede") / 100.0 } else { (self.s.n("recede") / 100.0).max(0.0) }; let ms = self.ms(420.0); if k > 0.0 { self.send("recede", json!({"on":true,"k":k,"ms":ms})); } } self.redraw();
    }
    pub fn close_omni(&mut self, quiet: bool) { if !self.omni.on { return; } self.omni.on = false; self.omni.items.clear(); if self.omni.place == Place::Home { self.home_clear(); return; } if self.focus == Some(id("omni")) { self.focus = None; } if self.omni.place == Place::Over { let ms = self.ms(320.0); self.send("recede", json!({"on":false,"k":0.0,"ms":ms})); } if !quiet { self.focus_page(); } self.redraw(); }
    pub fn home_typed(&mut self) { let t = self.field_text(id("home")); if t.trim().is_empty() { self.omni.on = false; self.omni.items.clear(); } else { self.omni.on = true; self.omni.place = Place::Home; self.omni.new_tab = false; self.omni.sel = 0; self.omni.fresh = false; self.refresh_omni(); } self.redraw(); }
    pub fn refresh_omni(&mut self) { if !self.omni.on { return; } let q = self.field_text(self.omni_field()); self.omni.items = self.suggest(&q); let n = self.omni.items.len() as i32; if q.trim().is_empty() { self.omni.sel = -1; } else if self.omni.sel < 0 || self.omni.sel >= n { self.omni.sel = 0; } self.redraw(); }
    pub fn omni_go(&mut self, n: i32, m: Mods) {
        let q = self.field_text(self.omni_field()); let it = if n >= 0 { self.omni.items.get(n as usize).cloned() } else { None }; let nt = self.omni.new_tab || m.alt || m.ctrl; let bg = m.ctrl; if it.is_none() && q.trim().is_empty() { return self.close_omni(false); } let home = self.omni.place == Place::Home; self.close_omni(true); let _ = home;
        self.mods = m; self.stay = None; if nt { self.stay = Some(if bg { "bg" } else { "new" }.into()); } match it { Some(it) => { let f = it.run; f(self); } None => { let u = self.resolve(&q); self.open_picked(&u); } } self.stay = None; self.redraw();
    }
    fn open_picked(&mut self, u: &str) { match self.stay.take().as_deref() { Some("bg") => { self.new_tab(u, true); } Some(_) => { self.new_tab(u, false); } None => self.go_url(u) } }
    pub fn omni_key(&mut self, k: &str) -> bool {
        let n = self.omni.items.len() as i32; match k.replace("Ctrl+", "").replace("Alt+", "").as_str() {
            "Down" | "Tab" => { if self.omni.fresh { self.omni.fresh = false; self.omni.items = self.suggest(""); self.omni.sel = 0; } else if n > 0 { self.omni.sel = (self.omni.sel + 1).rem_euclid(n); } true } "Up" | "Shift+Tab" => { if n > 0 { self.omni.sel = if self.omni.sel <= 0 { n - 1 } else { self.omni.sel - 1 }; } true }
            "Right" | "End" if k == "Right" || k == "End" => { let g = self.ghost(); let f = self.omni_field(); let end = self.fields.get(&f).is_some_and(|f| f.caret == f.mark && f.caret == f.text.encode_utf16().count()); if !g.is_empty() && end { self.field_insert(f, &g); true } else { false } }
            "Enter" => { let m = self.mods; let s = if self.omni.fresh && self.omni.place == Place::Line { -1 } else { self.omni.sel }; self.omni_go(s, m); true } _ => false,
        }
    }
    pub fn ghost(&self) -> String { if !self.omni.on || self.omni.sel != 0 { return String::new(); } let q = self.field_text(self.omni_field()); self.omni.items.first().filter(|i| !i.ghost.is_empty() && !q.is_empty() && i.ghost.starts_with(&q.to_lowercase()) && i.ghost.is_char_boundary(q.len())).map(|i| i.ghost[q.len()..].to_string()).unwrap_or_default() }

    /// What fits what was typed: a site you know first, then the search, open tabs, pages, words from the search engine, commands.
    pub fn suggest(&mut self, q: &str) -> Vec<Sug> {
        let q = q.trim().to_string(); let lq = q.to_lowercase(); let max = self.s.n("suggestN") as usize; let mut out: Vec<Sug> = vec![]; let mut seen = HashSet::new(); let s = self.s.clone(); let (mk, ps) = (s.b("suggestMarks"), s.b("suggestPast"));
        let page = |u: &Ui, url: &str, t: &str, ic: Option<String>| { let x = url.to_string(); let h = parts(url).host; Sug { label: if t.is_empty() { h.clone() } else { t.into() }, sub: h, key: url.into(), icon: site_glyph(url).unwrap_or("globe").into(), img: ic.or_else(|| u.icon_for(url)), ghost: String::new(), run: act(move |u| u.open_picked(&x)) } };
        let search = |l: String, sub: String, key: String, url: String| Sug { label: l, sub, key, icon: "search".into(), img: None, ghost: String::new(), run: act(move |u| u.open_picked(&url)) };
        macro_rules! add { ($x:expr) => {{ let x: Sug = $x; if seen.insert(x.key.clone()) { out.push(x); } }} }
        if q.is_empty() { if mk { for b in self.marks.iter().take(4) { add!(page(self, &b.url, &b.title, b.icon.clone())); } } if ps { let mut l: Vec<&Past> = self.history.iter().take(80).collect(); l.sort_by_key(|b| std::cmp::Reverse(b.n)); for x in l.into_iter().take(max) { add!(page(self, &x.u, &x.t, None)); } } out.truncate(max); return out; }
        self.want_live(&q); let url = to_url(&q); let kw = q.split_once(char::is_whitespace).and_then(|(a, b)| Some((self.keyword(a)?, b.trim().to_string()))).filter(|k| !k.1.is_empty());
        // a site you visit that starts with what you typed goes first, so Enter takes you there
        if url.is_none() && kw.is_none() && !q.contains(' ') && lq.len() > 1 { let mut best: Option<(u32, &str)> = None; let marks = self.marks.iter().filter(|_| mk).map(|b| (50, b.url.as_str())); let past = self.history.iter().filter(|_| ps).map(|x| (x.n, x.u.as_str())); for (n, u) in marks.chain(past) { if is_web(u) && best.is_none_or(|b| n > b.0) && parts(u).host.starts_with(&lq) { best = Some((n, u)); } } if let Some((_, u)) = best { let h = parts(u).host; let root = { let e = u.find("://").map(|i| i + 3).unwrap_or(0); let e = u[e..].find('/').map(|i| i + e).unwrap_or(u.len()); format!("{}/", &u[..e]) }; let mut x = page(self, &root, &h, None); x.sub = "Go to site".into(); x.ghost = h; add!(x); } }
        if let Some(u) = &url { let mut x = page(self, u, &q, None); x.sub = "Go to address".into(); x.icon = "globe".into(); add!(x); } else if let Some((k, w)) = &kw { let u = k.1.replace("%s", &enc(w)); add!(search(w.clone(), format!("Search {}", k.0), u.clone(), u)); }
        let find = search(q.clone(), format!("Search {}", self.engine_name()), format!("?{lq}"), self.search_url(&q)); if url.is_none() { add!(find.clone()); }
        if s.b("suggestTabs") { let l: Vec<Tab> = self.tabs.iter().filter(|t| !t.url.is_empty() && t.id != self.active && score(&lq, &format!("{} {}", t.label(), parts(&t.url).host)) > 0.0).take(3).cloned().collect(); for t in l { let i = t.id.clone(); add!(Sug { label: t.label(), sub: "Switch to tab".into(), key: format!("t{i}"), icon: site_glyph(&t.url).unwrap_or("globe").into(), img: t.icon, ghost: String::new(), run: act(move |u| u.switch(&i)) }); } }
        let mut known: Vec<(f32, &str, &str, Option<String>)> = vec![]; if mk { for b in &self.marks { let v = score(&lq, &format!("{} {} {}", b.title, b.url, b.folder)); if v > 0.0 { known.push((v + 4.0, &b.url, &b.title, b.icon.clone())); } } } if ps { for x in self.history.iter().take(2500) { let v = score(&lq, &format!("{} {}", x.t, x.u)); if v > 0.0 { known.push((v + (1.0 + x.n as f32).log2().min(4.0), &x.u, &x.t, None)); } } } known.sort_by(|a, b| b.0.total_cmp(&a.0));
        let lv = &self.omni.live; let first = lq.chars().next(); let web: Vec<String> = if url.is_none() && kw.is_none() && s.b("suggestWeb") && !lv.1.is_empty() && (lv.0 == q || q.starts_with(&lv.0)) { lv.1.iter().filter(|x| { let l = x.to_lowercase(); l != lq && l.chars().next() == first }).cloned().collect() } else { vec![] };
        let room = max.saturating_sub(out.len()).max(1); let fw = if web.is_empty() { 0 } else { web.len().min(room.div_ceil(2)) }; let l: Vec<Sug> = known.into_iter().take(room - fw).map(|x| page(self, x.1, x.2, x.3)).collect(); for x in l { add!(x); } for w in web.into_iter().take(fw) { let u = self.search_url(&w); add!(search(w.clone(), String::new(), format!("?{}", w.to_lowercase()), u)); }
        if s.b("suggestDo") && lq.len() > 2 {
            let mut more: Vec<Sug> = vec![]; for c in menu::commands().filter(|c| score(&lq, c.name) >= 2.0).take(2) { let k = self.key_of(c.id); let i = c.id; more.push(Sug { label: c.name.into(), sub: if k.is_empty() { "Command".into() } else { menu::nice_key(&k) }, key: format!("c{i}"), icon: c.icon.into(), img: None, ghost: String::new(), run: act(move |u| u.run(i)) }); }
            for sec in schema() { for o in &sec.items { if more.len() < 4 && !o.key.is_empty() && !matches!(o.ty, Ty::Hidden | Ty::Head) && score(&lq, o.label) >= 2.0 { let (a, k) = (sec.id, o.key); more.push(Sug { label: o.label.into(), sub: format!("Settings, {}", sec.name), key: format!("s{k}"), icon: "gear".into(), img: None, ghost: String::new(), run: act(move |u| u.open_settings(a, k)) }); } } }
            if !more.is_empty() { let keep = 2.max(max - more.len().min(2)); out.truncate(keep); more.truncate(max.saturating_sub(out.len())); out.extend(more); }
        }
        if url.is_some() && out.len() < max { out.push(find); } for (n, x) in self.suggest_own(&q, &lq) { let n = n.min(out.len()); out.insert(n, x); } out.truncate(max); out
    }
    /// What you type goes to your search engine only when that is on, never from a private tab, and never when it is an address.
    fn want_live(&mut self, q: &str) { let e = self.s.s("engine").to_string(); if !self.s.b("suggestWeb") || self.private || self.cur().is_some_and(|t| t.private) || !ENGINES.iter().any(|x| x.0 == e) || q.chars().count() < 2 || q.chars().count() > 80 || to_url(q).is_some() || q.contains("://") || (q.contains('@') && !q.contains(' ')) || self.omni.live.0 == q { return; } let q = q.to_string(); self.later("live", 90.0, move |u| { if u.omni.on { u.send("suggest", json!({"q":q,"engine":e})); } }); }
}
