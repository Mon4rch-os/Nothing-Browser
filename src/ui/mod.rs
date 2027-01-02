//! The interface: tabs, bars, menus, windows and the start page, drawn natively. No web page is involved.
//! `Ui::on` takes messages from the app, `Ui::out` holds the ones going back. Everything visible is drawn again when
//! something changed, and at no other time.
pub mod anim; pub mod gfx; pub mod icons; pub mod opts;
mod common; mod field; mod menu; mod omni; mod panels; mod rows; mod sfx; mod site; mod sky; mod tabs; mod zen;
/// Everything that decides how it looks and feels belongs to one browser alone.
#[cfg_attr(feature = "nothing", path = "nothing/chrome.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/chrome.rs")] mod chrome;
#[cfg_attr(feature = "nothing", path = "nothing/home.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/home.rs")] mod home;
#[cfg_attr(feature = "nothing", path = "nothing/kit.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/kit.rs")] mod kit;
#[cfg_attr(feature = "nothing", path = "nothing/look.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/look.rs")] mod look;
#[cfg_attr(feature = "nothing", path = "nothing/overview.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/overview.rs")] mod overview;
#[cfg_attr(feature = "nothing", path = "nothing/plate.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/plate.rs")] mod plate;
#[cfg_attr(feature = "nothing", path = "nothing/sheet.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/sheet.rs")] mod sheet;
#[cfg(feature = "nothing")] #[path = "nothing/dots.rs"] pub mod dots; #[cfg(feature = "nothing")] #[path = "nothing/bar.rs"] mod bar; #[cfg(feature = "nothing")] #[path = "nothing/faces.rs"] mod faces; #[cfg(feature = "nothing")] #[path = "nothing/family.rs"] mod family; #[cfg(feature = "nothing")] #[path = "nothing/glyph.rs"] mod glyph;
#[cfg_attr(feature = "nothing", path = "nothing/schema.rs")] #[cfg_attr(not(feature = "nothing"), path = "something/schema.rs")] pub mod schema;
#[cfg(test)] mod tests; #[cfg(all(test, feature = "nothing"))] #[path = "nothing/tests.rs"] mod tests_own;
pub use anim::id;
use anim::*; use gfx::*; use opts::*; use schema::load;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
pub use tabs::Tab;

pub type Act = Rc<dyn Fn(&mut Ui)>;
pub fn act(f: impl Fn(&mut Ui) + 'static) -> Act { Rc::new(f) }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Cur { #[default] Arrow, Hand, Text, WE, NS }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mods { pub ctrl: bool, pub shift: bool, pub alt: bool }

/// A place that reacts to the mouse.
#[derive(Clone, Default)]
pub struct Hit { pub r: R, pub id: u64, pub act: Option<Act>, pub menu: Option<Act>, pub mid: Option<Act>, pub dbl: Option<Act>, pub press: Option<Act>, pub wheel: Option<Rc<dyn Fn(&mut Ui, f32)>>, pub tip: String, pub cur: Cur, pub quiet: bool }
impl Hit {
    pub fn on(&mut self, f: impl Fn(&mut Ui) + 'static) -> &mut Hit { self.act = Some(act(f)); self }
    pub fn menu(&mut self, f: impl Fn(&mut Ui) + 'static) -> &mut Hit { self.menu = Some(act(f)); self }
    pub fn mid(&mut self, f: impl Fn(&mut Ui) + 'static) -> &mut Hit { self.mid = Some(act(f)); self }
    pub fn dbl(&mut self, f: impl Fn(&mut Ui) + 'static) -> &mut Hit { self.dbl = Some(act(f)); self }
    pub fn press(&mut self, f: impl Fn(&mut Ui) + 'static) -> &mut Hit { self.press = Some(act(f)); self }
    pub fn wheel(&mut self, f: impl Fn(&mut Ui, f32) + 'static) -> &mut Hit { self.wheel = Some(Rc::new(f)); self }
    pub fn tip(&mut self, s: impl Into<String>) -> &mut Hit { self.tip = s.into(); self }
    pub fn cur(&mut self, c: Cur) -> &mut Hit { self.cur = c; self }
    pub fn quiet(&mut self) -> &mut Hit { self.quiet = true; self }
}
/// A sheet of glass under the top layer: what is behind it shows through, blurred.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pane { pub r: R, pub rad: f32, pub a: f32 }
/// Something being dragged. `mv` gets the distance from where it started.
pub struct Drag { pub from: (f32, f32), pub moved: bool, pub mv: Rc<dyn Fn(&mut Ui, f32, f32)>, pub up: Option<Act>, pub slop: f32 }
/// The interface is drawn on three surfaces: what is always there, what lies on top for a while, and one small
/// moving thing, so that its movement never means drawing the whole window again.
pub const BASE: usize = 0; pub const OVER: usize = 1; pub const CHIP: usize = 2;

pub struct Toast { pub text: String, pub icon: String, pub act: Option<(String, Act)>, pub until: f64, pub at: f64 }

pub struct Ui {
    pub g: G, pub s: Set, pub z: Pal, pub a: Springs, pub wnd: isize,
    pub w: f32, pub h: f32, pub dpi: f32, px: (f32, f32),
    pub out: Vec<Value>, pub now: f64, timers: Vec<(f64, u64, Act)>, pub wake: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
    pub dirty: [bool; 3], pub layer: usize, live: [bool; 3], pub chip: Option<R>,
    pub hits: [Vec<Hit>; 3], pub panes: Vec<Pane>, pub real_glass: bool,
    pub mouse: (f32, f32), pub inside: bool, pub hot: u64, pub down: u64, down_btn: u8, last_click: (f64, u64), pub mods: Mods, pub drag: Option<Drag>, eat: bool,
    tip_at: f64, tip_id: u64, mute_char: bool,
    pub fields: HashMap<u64, field::Field>, pub focus: Option<u64>, pub page_focus: bool, pub active_win: bool,
    pub scroll: HashMap<u64, (f32, f32, f32)>,
    // what the browser knows
    pub booted: bool, pub gone: bool, pub version: String, pub engine: String, pub private: bool, file: String,
    pub tabs: Vec<Tab>, pub active: String, pub closed: Vec<tabs::Closed>, pub spaces: Vec<tabs::Space>, pub space: String, pub groups: Vec<tabs::Group>, pub picked: HashSet<String>, pub shapes: HashMap<String, (bool, f32)>,
    pub marks: Vec<tabs::Mark>, pub history: Vec<tabs::Past>, pub downloads: Vec<tabs::Down>, pub exts: Vec<tabs::Ext>, pub sites: Value, pub notes: Value, pub dotbar: Value, pub mac: Value,
    pub win_max: bool, pub win_full: bool, pub page_full: bool, pub on_top: bool, pub edge: String, last_folder: String,
    pub ext_busy: String, pub ext_asks: Vec<Value>, pub pop_of: Option<(String, R)>, pop_left: (String, f64),
    pub perms: Vec<Value>, pub talks: Vec<Value>, pub site_info: Value,
    // what is open
    pub menu: Option<menu::Menu>, pub omni: omni::Omni, pub sheet: Option<rows::Sheet>, pub pop: Option<panels::Pop>, pub bx: Option<panels::Box_>, pub over: bool, pub find: site::Find, pub toast: Option<Toast>,
    pub hover_tabs: bool, pub hover_bar: bool, pub card: chrome::Card, pub gesture: Option<(Vec<(f32, f32)>, String)>, pub recording: Option<String>, pub trail_at: (f32, f32), pub import_at: (f32, f32), pub green_at: (f32, f32), closing: bool, paste_new: bool,
    pub wall_on: Option<bool>, pub zen: zen::Zen, pub weather: sky::Weather, pub month_at: i32, pub timer: (f64, f64), pub shut_folders: HashSet<String>, pub bar_runs: Vec<Act>, bar_last: String, pub home_at: f64, pub lead: f32,
    last: HashMap<&'static str, String>, prog: f64, pub jobs: (std::sync::mpsc::Sender<Job>, std::sync::mpsc::Receiver<Job>), last_frame: f64, pub stay: Option<String>, was_night: Option<(bool, bool)>, pub geo: chrome::Geo, pub own: kit::Own, pub geo_page: R, pub geo_chip: Option<(&'static str, usize, f32, f32)>, pub geo_mark: Option<(String, f32)>, pub mark_spots: Vec<(String, String, R)>,
}
/// Work done on another thread, on its way back.
pub enum Job { Img(u64, Option<Pixels>), Call(Box<dyn FnOnce(&mut Ui) + Send>) }

pub fn sv<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
pub fn nv(v: &Value, k: &str) -> f64 { v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) }
pub fn bv(v: &Value, k: &str) -> bool { v.get(k).and_then(|x| x.as_bool()).unwrap_or(false) }
pub fn uid() -> String { use std::sync::atomic::{AtomicU64, Ordering}; static N: AtomicU64 = AtomicU64::new(0); let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_micros() as u64).unwrap_or(0); format!("{:x}{:x}", t & 0xffff_ffff_ffff, N.fetch_add(1, Ordering::Relaxed)) }
pub fn ms_now() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0) }

/// A moment as the clock on the wall shows it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct When { pub y: i32, pub mo: u32, pub d: u32, pub wd: usize, pub h: u32, pub m: u32, pub s: u32 }
pub const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub fn local(ms: f64) -> When {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME}; use windows::Win32::System::Time::*;
    let t = ((ms + 11_644_473_600_000.0) * 10_000.0) as u64; let ft = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe { let _ = FileTimeToSystemTime(&ft, &mut u); if SystemTimeToTzSpecificLocalTime(None, &u, &mut l).is_err() { l = u; } }
    When { y: l.wYear as i32, mo: (l.wMonth as u32).clamp(1, 12), d: l.wDay as u32, wd: l.wDayOfWeek as usize % 7, h: l.wHour as u32, m: l.wMinute as u32, s: l.wSecond as u32 }
}
/// Days since 1970 for a date, and the weekday that goes with it.
pub fn day_no(y: i32, m: u32, d: u32) -> i64 { let y = if m <= 2 { y - 1 } else { y } as i64; let e = y.div_euclid(400); let yo = y - e * 400; let m = m as i64; let dy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1; e * 146_097 + yo * 365 + yo / 4 - yo / 100 + dy - 719_468 }

/// These run in the background and ask for a new picture themselves if they changed something.
const QUIET: [&str; 9] = ["share-look", "glyph", "clock", "sleepers", "save-settings", "save-marks", "save-sites", "save-notes", "save-downloads"];
impl Ui {
    pub fn new() -> windows::core::Result<Ui> {
        Ok(Ui {
            g: G::new()?, s: Set { m: defaults().clone() }, z: Pal::default(), a: Springs::default(), wnd: 0, w: 1000.0, h: 700.0, dpi: 1.0, px: (1000.0, 700.0), out: vec![], now: 0.0, timers: vec![], wake: None, dirty: [true; 3], layer: 0, live: [false; 3], chip: None, hits: Default::default(), panes: vec![], real_glass: false,
            mouse: (-1.0, -1.0), inside: false, hot: 0, down: 0, down_btn: 0, last_click: (0.0, 0), mods: Mods::default(), drag: None, eat: false, tip_at: 0.0, tip_id: 0, mute_char: false, fields: HashMap::new(), focus: None, page_focus: false, active_win: true, scroll: HashMap::new(),
            booted: false, gone: false, version: crate::util::VERSION.into(), engine: String::new(), private: false, file: String::new(), tabs: vec![], active: String::new(), closed: vec![], spaces: vec![], space: String::new(), groups: vec![], picked: HashSet::new(), shapes: HashMap::new(), marks: vec![], history: vec![], downloads: vec![], exts: vec![], sites: json!({}), notes: json!({}), dotbar: Value::Null, mac: Value::Null,
            win_max: false, win_full: false, page_full: false, on_top: false, edge: String::new(), last_folder: String::new(), ext_busy: String::new(), ext_asks: vec![], pop_of: None, pop_left: (String::new(), -1e9), perms: vec![], talks: vec![], site_info: Value::Null,
            menu: None, omni: Default::default(), sheet: None, pop: None, bx: None, over: false, find: Default::default(), toast: None, hover_tabs: false, hover_bar: false, card: Default::default(), gesture: None, recording: None, trail_at: (0.0, 0.0), import_at: (0.0, 0.0), green_at: (20.0, 40.0), closing: false, paste_new: false,
            wall_on: None, zen: Default::default(), weather: Default::default(), month_at: 0, timer: (0.0, 0.0), shut_folders: HashSet::new(), bar_runs: vec![], bar_last: String::new(), home_at: 0.0, lead: 0.0, last: HashMap::new(), prog: -2.0, jobs: std::sync::mpsc::channel(), last_frame: 0.0, stay: None, was_night: None, geo: Default::default(), own: Default::default(), geo_page: R::default(), geo_chip: None, geo_mark: None, mark_spots: vec![],
        })
    }
    pub fn send(&mut self, t: &str, mut v: Value) { if self.takes(t, &v) { return; } if !v.is_object() { v = json!({}); } v["t"] = t.into(); self.out.push(v); }
    /// Send only when it differs from the last time.
    fn send_new(&mut self, t: &'static str, v: Value) { let k = v.to_string(); if self.last.get(t) != Some(&k) { self.last.insert(t, k); self.send(t, v); } }
    pub fn redraw(&mut self) { self.dirty[BASE] = true; self.dirty[OVER] = true; }
    /// Run something later. A second one with the same name replaces the first; an empty name never does.
    pub fn later(&mut self, name: &str, ms: f64, f: impl Fn(&mut Ui) + 'static) { let k = if name.is_empty() { id(uid()) } else { id(name) }; self.timers.retain(|t| t.1 != k); let at = self.now + ms; self.timers.push((at, k, act(f))); }
    /// Is something with this name still to come?
    pub fn waits(&self, name: &str) -> bool { let k = id(name); self.timers.iter().any(|t| t.1 == k) }
    pub fn never(&mut self, name: &str) { let k = id(name); self.timers.retain(|t| t.1 != k); }
    /// Milliseconds until the next thing is due, if anything is.
    pub fn due(&self) -> Option<f64> { self.timers.iter().map(|t| (t.0 - self.now).max(0.0)).min_by(|a, b| a.total_cmp(b)) }
    pub fn animating(&self) -> bool { self.a.moving || self.dirty.contains(&true) || self.live.contains(&true) }
    /// This layer has something that never rests, like a spinner.
    pub fn keep_going(&mut self) { self.live[self.layer] = true; }
    pub fn motion(&self) -> bool { self.s.b("motion") }
    pub fn ms(&self, v: f32) -> i64 { if self.motion() { (v / self.s.n("speed").max(0.1)) as i64 } else { 0 } }
    /// An animated value for this layer. `k` names the setting that says how much this part moves.
    pub fn an(&mut self, i: u64, to: f32, from: f32) -> f32 { self.a.go(i, to, from, 1.0) }

    /// Move time on: run what is due and advance the springs.
    pub fn tick(&mut self, now: f64) {
        let dt = ((now - self.last_frame) / 1000.0) as f32; self.now = now;
        loop { let Some(i) = self.timers.iter().position(|t| t.0 <= now) else { break }; let t = self.timers.remove(i); let quiet = QUIET.iter().any(|q| id(q) == t.1); (t.2)(self); if !quiet { self.redraw(); } }
        while let Ok(j) = self.jobs.1.try_recv() { match j { Job::Img(i, p) => self.g.put_img(i, p), Job::Call(f) => f(self) } self.redraw(); }
        if self.a.moving { self.a.step(dt.min(0.034)); self.redraw(); }
        for l in 0..3 { if self.live[l] { self.dirty[l] = true; } }
        self.last_frame = now;
    }
    /// The window's size in physical pixels, and how large one logical pixel is.
    pub fn size(&mut self, w: f32, h: f32, dpi: f32) { self.px = (w, h); self.dpi = dpi; self.fit(); }
    pub fn k(&self) -> f32 { self.dpi * self.s.n("uiScale") / 100.0 }
    fn fit(&mut self) { let k = self.k(); let (w, h) = (self.px.0 / k, self.px.1 / k); if (w, h) != (self.w, self.h) { self.w = w; self.h = h; self.card.on = false; } self.layout(); self.redraw(); }

    /// The graphics card was reset: make everything again.
    pub fn renew(&mut self) { if self.g.renew().is_ok() { for t in &mut self.tabs { t.thumb = false; } self.load_photo(); self.redraw(); } }

    // ---------------------------------------------------------------- drawing
    pub fn begin(&mut self, layer: usize) { self.layer = layer; self.live[layer] = false; self.dirty[layer] = false; self.hits[layer].clear(); if layer == OVER { self.panes.clear(); } }
    /// Draw one layer. The caller has pointed `g` at the right surface.
    pub fn paint(&mut self, layer: usize) {
        self.begin(layer);
        if self.booted { match layer { BASE => self.paint_base(), OVER => self.paint_over(), _ => self.paint_chip() } }
        self.g.end();
        if layer == CHIP { return; } if layer == OVER { self.g.tidy(); self.a.painted(); }
        // things may have moved under a resting mouse
        let h = self.top_at(self.mouse.0, self.mouse.1); if self.down == 0 && self.drag.is_none() && h != self.hot { self.set_hot(h); }
    }
    fn paint_base(&mut self) { self.paint_frame(); if self.at_home() { self.paint_home(); } self.paint_rail(false); self.paint_bars(false); }
    fn paint_over(&mut self) {
        self.paint_rail(true); self.paint_bars(true); self.paint_split(); self.paint_card(); self.paint_find(); self.paint_perm();
        self.paint_overview(); self.paint_sheet(); self.paint_omni(); self.paint_pop(); self.paint_toast(); self.paint_gesture(); self.paint_box(); self.paint_menu(); self.paint_tip();
    }
    pub fn hit(&mut self, r: R, i: u64) -> &mut Hit {
        let r = self.g.clips.last().map(|c| r.cut(c)).unwrap_or(r); let l = &mut self.hits[self.layer]; l.push(Hit { r, id: i, ..Default::default() }); l.last_mut().unwrap()
    }
    /// A surface that takes the mouse but does nothing itself, so clicks don't fall through it.
    pub fn block(&mut self, r: R, i: u64) -> &mut Hit { self.hit(r, i).quiet() }
    pub fn is_hot(&self, i: u64) -> bool { self.hot == i && (self.down == 0 || self.down == i) }
    pub fn is_down(&self, i: u64) -> bool { self.down == i && self.hot == i }
    /// Text the way the settings ask for: weight, capitals, and a soft edge where the glass is thin.
    pub fn txt(&mut self, s: &str, x: f32, cy: f32, w: f32, st: T, c: C) -> f32 {
        let st = self.st(st); let up; let s = match self.s.s("uiCase") { "lowercase" => { up = s.to_lowercase(); &up } "uppercase" => { up = s.to_uppercase(); &up } _ => s };
        if self.z.halo > 0.0 && self.layer == BASE { let h = if self.z.dark { BLACK } else { WHITE }.a(self.z.halo * c.a); for (dx, dy) in [(0.0, 1.0), (0.7, 0.0), (-0.7, 0.0), (0.0, -0.7)] { self.g.text(s, x + dx, cy + dy, w, st, h); } }
        self.g.text(s, x, cy, w, st, c)
    }
    pub fn st(&self, st: T) -> T { let d = self.s.n("uiWeight") - 400.0; if d == 0.0 { st } else { T { weight: ((st.weight as f32 + d).clamp(300.0, 700.0) / 100.0).round() as u16 * 100, ..st } } }
    pub fn tw(&mut self, s: &str, st: T) -> f32 { let st = self.st(st); match self.s.s("uiCase") { "uppercase" => { let u = s.to_uppercase(); self.g.tw(&u, st) } "lowercase" => { let u = s.to_lowercase(); self.g.tw(&u, st) } _ => self.g.tw(s, st) } }
    pub fn icon(&mut self, n: &str, x: f32, y: f32, size: f32, c: C) { let w = self.s.n("iconWeight") * size / 16.0; let w = w.max(0.9); if self.z.halo > 0.0 && self.layer == BASE { let h = if self.z.dark { BLACK } else { WHITE }; self.g.icon(n, x, y + 0.8, size, w + 0.8, h.a(self.z.halo * 0.8)); } self.g.icon(n, x, y, size, w, c); }

    // ---------------------------------------------------------------- the mouse
    fn find_hit(&self, x: f32, y: f32) -> Option<&Hit> { self.hits[OVER].iter().rev().chain(self.hits[BASE].iter().rev()).find(|h| h.r.has(x, y)) }
    fn top_at(&self, x: f32, y: f32) -> u64 { if !self.inside { return 0; } self.find_hit(x, y).map(|h| h.id).unwrap_or(0) }
    /// Does the interface want the mouse here? Everything else belongs to the page.
    pub fn wants(&self, x: f32, y: f32) -> bool { if self.modal() || self.at_home() || self.drag.is_some() { return true; } self.find_hit(x, y).is_some() || !self.page_rect().has(x, y) }
    pub fn modal(&self) -> bool { self.bx.is_some() || self.over || (self.omni.on && self.omni.place == omni::Place::Over) }
    fn set_hot(&mut self, h: u64) {
        if h == self.hot { return; } self.hot = h; self.redraw();
        self.tip_id = 0; self.never("tip"); let tip = self.find_hit(self.mouse.0, self.mouse.1).filter(|x| !x.tip.is_empty()).map(|x| x.id);
        if let Some(i) = tip.filter(|_| !crate::util::NOTHING || self.s.b("tips")) { let d = if crate::util::NOTHING { self.s.n("tipAfter") as f64 } else { 650.0 }; self.later("tip", d, move |u| if u.hot == i && u.down == 0 && u.menu.is_none() { u.tip_id = i; u.tip_at = u.now; }); }
    }
    pub fn cursor(&self) -> Cur { if self.drag.is_some() { return self.find_id(self.down).map(|h| h.cur).unwrap_or_default(); } self.find_hit(self.mouse.0, self.mouse.1).map(|h| h.cur).unwrap_or_default() }
    fn find_id(&self, i: u64) -> Option<&Hit> { self.hits[OVER].iter().chain(self.hits[BASE].iter()).find(|h| h.id == i) }
    pub fn mouse_move(&mut self, x: f32, y: f32) {
        self.mouse = (x, y); self.inside = true;
        if let Some(d) = &mut self.drag { let (dx, dy) = (x - d.from.0, y - d.from.1); if !d.moved && dx.hypot(dy) < d.slop { return; } d.moved = true; let f = d.mv.clone(); f(self, dx, dy); self.redraw(); return; }
        if self.menu.is_some() { self.menu_hover(x, y); }
        let h = self.top_at(x, y); self.set_hot(h); self.hover_bars();
    }
    pub fn mouse_leave(&mut self) { if self.drag.is_some() || self.down != 0 { return; } self.inside = false; self.mouse = (-1.0, -1.0); self.set_hot(0); self.hover_bars(); }
    /// `btn` is 0 left, 1 right, 2 middle, 3 back, 4 forward.
    pub fn mouse_down(&mut self, x: f32, y: f32, btn: u8, m: Mods) {
        self.mouse = (x, y); self.inside = true; self.mods = m; self.tip_id = 0; self.never("tip"); self.drag = None;
        if btn > 2 { let i = self.active.clone(); self.send(if btn == 3 { "back" } else { "fwd" }, json!({"id": i})); return; }
        let h = self.find_hit(x, y).cloned(); let i = h.as_ref().map(|h| h.id).unwrap_or(0);
        self.eat = false;
        // a click outside a menu puts it away; on the button that opened it, that is all it does
        if self.menu.is_some() && !self.in_menu(x, y) { let from = self.menu.as_ref().map(|m| m.from).unwrap_or(0); self.close_menu(None); if from != 0 && from == i { self.eat = true; self.down = i; self.down_btn = btn; return; } }
        self.outside(x, y, i);
        if let Some(f) = self.focus { if !self.field_at(f, x, y) { self.blur(); } }
        self.down = i; self.down_btn = btn; self.hot = i; self.redraw();
        let Some(h) = h else { return };
        if btn == 0 && h.act.is_some() && !h.quiet { self.sfx("press"); }
        if btn == 0 { if let Some(p) = &h.press { let p = p.clone(); p(self); } }
        if btn == 1 { if let Some(p) = h.menu { self.down = 0; p(self); } }
    }
    pub fn mouse_up(&mut self, x: f32, y: f32, btn: u8, m: Mods) {
        self.mouse = (x, y); self.mods = m; let d = std::mem::take(&mut self.down); self.redraw();
        if let Some(g) = self.drag.take() { let mv = g.moved; if let Some(u) = g.up { if mv { u(self); } } if mv { self.sfx("drop"); self.last_click.1 = 0; let h = self.top_at(x, y); self.set_hot(h); return; } }
        if std::mem::take(&mut self.eat) || d == 0 || btn != self.down_btn { return; }
        let Some(h) = self.find_hit(x, y).filter(|h| h.id == d).cloned() else { return };
        if btn == 2 { if let Some(f) = h.mid { f(self); } }
        if btn == 0 {
            let twice = self.now - self.last_click.0 < 420.0 && self.last_click.1 == d; self.last_click = (self.now, if twice { 0 } else { d });
            if twice { if let Some(f) = h.dbl { f(self); return; } }
            if let Some(f) = h.act { if !h.quiet { self.sfx("tap"); } f(self); }
        }
        // after a click on a bar, typing goes back to the page
        if self.focus.is_none() && !self.at_home() && !self.modal() && self.menu.is_none() && self.sheet.is_none() && self.pop.is_none() && self.pop_of.is_none() { self.focus_page(); }
    }
    pub fn wheel(&mut self, x: f32, y: f32, d: f32, m: Mods) {
        self.mouse = (x, y); self.mods = m; if self.menu.is_some() { self.menu_wheel(d); return; }
        if m.ctrl { self.zoom_by(if d > 0.0 { 10.0 } else { -10.0 }); return; }
        let f = self.hits[OVER].iter().rev().chain(self.hits[BASE].iter().rev()).filter(|h| h.r.has(x, y)).find_map(|h| h.wheel.clone()); if let Some(f) = f { f(self, d); self.redraw(); }
    }
    /// The button came up somewhere we couldn't see: forget the press.
    pub fn mouse_lost(&mut self) { self.down = 0; if let Some(g) = self.drag.take() { if g.moved { if let Some(u) = g.up { u(self); } } } self.redraw(); }
    pub fn grab(&mut self, slop: f32, mv: impl Fn(&mut Ui, f32, f32) + 'static, up: impl Fn(&mut Ui) + 'static) { self.drag = Some(Drag { from: self.mouse, moved: false, mv: Rc::new(mv), up: Some(act(up)), slop }); }
    /// Put away what doesn't belong to the place that was clicked.
    fn outside(&mut self, x: f32, y: f32, i: u64) {
        if self.bx.is_some() { return; }
        if self.omni.on && self.omni.place != omni::Place::Home && !self.omni.area.has(x, y) { self.close_omni(true); }
        if self.pop.as_ref().is_some_and(|p| !p.area.has(x, y) && p.from != i) { self.close_pop(); }
        if self.sheet.as_ref().is_some_and(|s| !s.area.has(x, y)) && self.sheet_loose() { self.close_sheet(true); }
    }

    // ---------------------------------------------------------------- the keyboard
    /// A key by name, like "Ctrl+Shift+T" or "Left". True when it was ours.
    pub fn key(&mut self, k: &str, m: Mods) -> bool {
        self.mods = m; self.tip_id = 0; self.mute_char = false;
        if let Some(what) = self.recording.take() { self.record(what, k); self.mute_char = true; return true; }
        if self.menu.is_some() { if k == "Escape" { self.close_menu(None); return true; } if self.menu_key(k) { self.mute_char = k == "Space"; self.redraw(); return true; } }
        if self.bx.is_some() { return self.box_key(k); }
        if let Some(f) = self.focus { if self.field_key(f, k) { self.redraw(); return true; } }
        if self.over && self.over_key(k) { self.redraw(); return true; }
        self.redraw(); self.run_key(k)
    }
    pub fn chr(&mut self, c: char) -> bool {
        if std::mem::take(&mut self.mute_char) { return true; }
        if self.menu.is_some() && self.menu_chr(c) { self.redraw(); return true; }
        if self.focus.is_none() && self.bx.is_none() && self.sheet.is_none() && self.pop.is_none() && self.at_home() && !c.is_control() && c != ' ' { self.focus_home(); if self.focus.is_none() { self.open_omni(omni::Place::Over, Some(""), false); if let Some(f) = self.focus { self.field_insert(f, &c.to_string()); } self.omni.fresh = false; self.omni.sel = 0; self.refresh_omni(); return true; } }
        if let Some(f) = self.focus { if !c.is_control() { self.field_insert(f, &c.to_string()); self.redraw(); return true; } }
        false
    }
    pub fn escape(&mut self) {
        if self.escape_own() { return self.redraw(); }
        if self.menu.is_some() { self.close_menu(None); } else if self.bx.is_some() { self.box_key("Escape"); } else if self.omni.on && self.omni.place != omni::Place::Home { self.close_omni(false); } else if !self.picked.is_empty() { self.picked.clear(); } else if self.find.on { self.stop_find(); }
        else if self.over { self.close_over(); } else if self.pop.is_some() { self.close_pop(); self.focus_page(); } else if self.sheet.is_some() { self.close_sheet(false); } else if self.omni.on { self.home_clear(); }
        else if self.win_full && !self.page_full { self.send("win", json!({"op":"full"})); }
        else { let i = self.active.clone(); let (l, r) = self.cur().map(|t| (t.loading, t.reading)).unwrap_or_default(); if l { self.send("stop", json!({"id": i})); } else if r { self.toggle_reader(); } }
        self.redraw();
    }
    pub fn close_floats(&mut self) { self.close_menu(None); self.card.on = false; self.close_omni(true); self.close_over(); self.close_pop(); if self.sheet_loose() { self.close_sheet(true); } }
    pub fn focus_page(&mut self) { if self.at_home() { self.focus_home(); return; } self.focus = None; self.page_focus = true; self.send("focus", json!({"who":"page"})); }
    pub fn focus_ui(&mut self) { self.page_focus = false; self.send("focus", json!({"who":"ui"})); }

    /// A setting changed.
    pub fn set(&mut self, k: &str, v: Value) {
        self.wind(); if k != "sound" { self.sfx_set(k, &v); }
        if k == "theme" { self.s.put("dayNight", json!("off")); self.s.put("followDotbar", json!(false)); if crate::util::NOTHING { self.s.put("followWothing", json!(false)); } if self.s.s("wallColor") == "all" { self.s.put("wallColor", json!("off")); } if self.mac_on() && self.s.s("macColor") == "all" { self.s.put("macColor", json!("accent")); } let sp = self.space.clone(); if let Some(x) = self.spaces.iter_mut().find(|x| x.id == sp) { x.theme = None; } self.save_data(); }
        if k == "winButtons" && (v == "mac") != (self.s.s(k) == "mac") { self.s.put("winSide", json!(if v == "mac" { "left" } else { "right" })); }
        self.s.put(k, v); self.apply(k); self.save_settings();
    }
    pub fn flip(&mut self, k: &str) { let v = !self.s.b(k); self.set(k, json!(v)); }
    pub fn save_settings(&mut self) { self.later("save-settings", 250.0, |u| { let v = Value::Object(u.s.m.clone()); u.send("save", json!({"file":"settings","data":v})); }); }
    pub fn apply(&mut self, k: &str) {
        self.look(); if k.is_empty() || k == "uiScale" { self.fit(); } self.layout();
        const PAGE: &[&str] = &["scheme", "scrollbars", "pageFilter", "pageCss", "tracking", "passwords", "autofill", "downloadDir", "askDownload", "menus", "clearOnExit", "pageZoom", "theme", "customBg", "customInk", "followDotbar", "followWothing", "glass", "tint", "pageAlpha", "idleAlpha", "zen", "pageFont", "minFont", "scrollColor", "macCalm", "macColor", "pCamera", "pMic", "pPlace", "pNotify", "pClip", "pFiles", "pMidi", "scrollW", "selColor", "filterWhen", "nightFrom", "nightTo", "siteCss", "gest", "videoSolid", "videoFull", "wallColor", "dayNight", "dayTheme", "nightTheme"];
        if k.is_empty() || PAGE.contains(&k) { self.send_prefs(); }
        if k.is_empty() || k.starts_with("zen") || ["fluid", "motion", "speed", "glass", "tint", "theme", "customBg", "customInk", "followDotbar", "followWothing", "macColor", "macCalm", "wallColor", "dayNight", "dayTheme", "nightTheme"].contains(&k) { self.send_zen(k.is_empty() || k == "zenLevel"); }
        if k.is_empty() || k == "keys" { let l: Vec<String> = self.key_table().into_keys().collect(); self.send_new("keys", json!({"list": l})); }
        if matches!(k, "city" | "unit" | "weather" | "weatherIcon") { self.load_weather(true); }
        if matches!(k, "wallPlay" | "wallFull") { self.wall_soon(); }
        if k == "keepHistory" && !self.s.b(k) { self.history.clear(); self.save_history(); }
        if k == "historyDays" { self.trim_history(); }
        if k == "wallColor" && self.s.s(k) != "off" { self.send("wall", json!({})); }
        if k == "siteTint" { for t in self.tabs.iter().map(|t| t.id.clone()).collect::<Vec<_>>() { self.read_colour(&t); } }
        if matches!(k, "" | "field" | "photo" | "photoStyle" | "photoBlur") { self.load_photo(); }
        if k.starts_with("read") && self.cur().is_some_and(|t| t.reading) { self.toggle_reader(); self.later("reader", 150.0, |u| u.toggle_reader()); }
        if k == "greetFx" { self.home_at = self.now; }
        self.menubar_soon(); self.redraw(); self.dirty[CHIP] = true;
    }
    pub fn send_prefs(&mut self) {
        let s = &self.s; let z = self.z; let css_name = |v: &str| v.replace(['"', '\\', '{', '}', ';', '<', '>'], "").trim().to_string(); let mut css: Vec<String> = vec![];
        match s.s("scrollbars") { "thin" => { let (w, c) = (s.n("scrollW"), s.s("scrollColor")); let (a, b) = if c.is_empty() { ("#8886", "#888b") } else { (c, c) }; css.push(format!("::-webkit-scrollbar{{width:{w}px;height:{w}px}}::-webkit-scrollbar-track,::-webkit-scrollbar-corner{{background:transparent}}::-webkit-scrollbar-thumb{{background:{a};border-radius:20px}}::-webkit-scrollbar-thumb:hover{{background:{b}}}")); } "hidden" => css.push("*{scrollbar-width:none!important}::-webkit-scrollbar{display:none!important}".into()), _ => {} }
        let f = if s.s("filterWhen") == "night" && !self.is_night(true) { "none" } else { s.s("pageFilter") };
        let f = match f { "mono" => "grayscale(1)", "dim" => "brightness(.78)", "warm" => "sepia(.28)", "sharp" => "contrast(1.2)", "soft" => "contrast(.86)", "pale" => "saturate(.45)", "vivid" => "saturate(1.4)", _ => "" }; if !f.is_empty() { css.push(format!("html{{filter:{f}}}")); }
        let pf = css_name(s.s("pageFont")); if !pf.is_empty() { css.push(format!("body,p,li,td,th,h1,h2,h3,h4,h5,h6,a,span:not([class*=\"icon\"]):not([class*=\"Icon\"]):not([class*=\"symbol\"]),input,textarea,button,label,blockquote{{font-family:\"{pf}\",system-ui,sans-serif!important}}")); }
        let mf = s.n("minFont"); if mf > 0.0 { css.push(format!("body{{-webkit-text-size-adjust:100%}}:where(p,li,td,a,span,div,label,button,input){{font-size:max({mf}px,1em)}}")); }
        if let Some(c) = s.color("selColor") { css.push(format!("::selection{{background:{}!important;color:{}!important}}", c.to_hex(), if c.lum() > 0.55 { "#111" } else { "#fff" })); }
        if !s.s("pageCss").is_empty() { css.push(s.s("pageCss").into()); }
        let perms: serde_json::Map<String, Value> = panels::KINDS.iter().filter(|k| s.s(k.1) == "block").map(|k| (k.0.to_string(), json!("block"))).collect();
        let nojs: Vec<&String> = self.sites.as_object().map(|o| o.iter().filter(|(_, v)| v.get("nojs").is_some()).map(|(k, _)| k).collect()).unwrap_or_default();
        let site_css: Vec<Value> = s.list("siteCss").into_iter().filter(|x| !sv(x, "site").is_empty() && !sv(x, "css").is_empty()).collect();
        let v = json!({"zen":s.b("zen"),"glass":self.glass_now(),"perms":perms,"nojs":nojs,"tint":self.glass_tint(),"pageAlpha":s.n("pageAlpha")/100.0,"idleAlpha":s.n("idleAlpha")/100.0,"scheme": if s.s("scheme") == "theme" { if z.dark { "dark" } else { "light" } } else { s.s("scheme") },"tracking":s.s("tracking"),"passwords":s.b("passwords"),"autofill":s.b("autofill"),"dir":s.s("downloadDir"),"ask":s.b("askDownload"),"menus":s.b("menus"),"clearOnExit":s.b("clearOnExit"),"bg":z.bg.to_hex(),"dark":z.dark,"gest":s.b("gest"),"wall":s.s("wallColor") != "off","film":s.s("videoSolid"),"filmFull":s.b("videoFull"),"siteCss":site_css,"css":css.join("\n"),"zoom":s.n("pageZoom")/100.0});
        self.send_new("prefs", v);
    }
    /// Wear a look: options that shape how things look, everything else stays as it is.
    pub fn wear(&mut self, set: &Value) { if let Some(o) = set.as_object() { for (k, v) in o { if let Some((f, _)) = fields().get(k.as_str()) { if let Some(x) = check(f, v) { self.s.put(k, x); } } } } self.apply(""); self.save_settings(); self.home_at = self.now; }
    pub fn flip_theme(&mut self) { let t = self.theme_now(); self.s.put("scheme", json!("theme")); self.set("theme", json!(t.pair)); }
    pub fn toast(&mut self, text: impl Into<String>, icon: &str) { if self.s.b("messages") { let t = self.s.n("sayTime") as f64 * 1000.0; self.toast_(text.into(), icon, None, t); } }
    pub fn toast_do(&mut self, text: impl Into<String>, icon: &str, label: &str, f: impl Fn(&mut Ui) + 'static) { self.toast_(text.into(), icon, Some((label.into(), act(f))), 5200.0); }
    /// What Wallpaper Engine should do right now. A little late on purpose, so a gap between two videos doesn't show.
    pub fn wall_soon(&mut self) { self.later("wall", 700.0, |u| { let play = u.tabs.iter().any(|t| t.audio && !t.muted); let p = play && u.s.s("wallPlay") == "pause" || u.page_full && u.s.s("wallFull") == "pause"; let m = play && u.s.s("wallPlay") == "mute"; if p || m || u.last.contains_key("wallHold") { u.send_new("wallHold", json!({"pause":p,"mute":m})); } }); }
    /// Something the person has to know, even with messages turned off.
    pub fn notice(&mut self, text: impl Into<String>) { self.toast_(text.into(), "info", None, 4200.0); }
    fn toast_(&mut self, text: String, icon: &str, a: Option<(String, Act)>, ms: f64) { self.signal(icon); let (n, at) = (self.now, self.toast.as_ref().filter(|t| t.until > self.now).map(|t| t.at).unwrap_or(self.now)); self.toast = Some(Toast { text, icon: icon.into(), act: a, until: n + ms, at }); self.later("toast", ms, |_| {}); self.later("toast-gone", ms + 700.0, |u| if u.toast.as_ref().is_some_and(|t| t.until <= u.now) { u.toast = None; }); self.redraw(); }
    pub fn copy(&mut self, t: &str) { self.sfx("copy"); self.send("copy", json!({"text": t})); self.toast("Copied", "copy"); }
}
/// Bring a colour to where an accent works: not too dark, not too pale.
fn lively(mut c: C, dark: bool) -> C { for _ in 0..12 { if dark && c.lum() < 0.28 { c = c.mix(WHITE, 0.1); } if !dark && c.lum() > 0.55 { c = c.mix(BLACK, 0.1); } } c }
pub fn sys_dark() -> bool {
    use windows::{core::w, Win32::System::Registry::*}; let (mut v, mut n) = (1u32, 4u32);
    unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as *mut _), Some(&mut n)); } v == 0
}
