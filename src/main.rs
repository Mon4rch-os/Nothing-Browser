//! The window, the pages and everything Windows.
//! The interface (src/ui) is drawn natively on two layers of its own; each tab is a WebView2 underneath.
#![windows_subsystem = "windows"]
mod addons;
mod crx;
mod extra;
#[cfg(feature = "nothing")] mod family; mod movein;
mod mac;
#[path = "drop.rs"]
mod dragdrop;
mod face;
mod stage;
mod sound;
mod ui;
mod util;
mod wall;

use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::*;
use windows::core::*;
use windows::core::{Error, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::ContainerVisual;
use util::{flag, get, wide};

/// The names one browser is recognised by. A portable copy has its own, one for every folder.
fn names() -> &'static (Vec<u16>, Vec<u16>) { static N: std::sync::OnceLock<(Vec<u16>, Vec<u16>)> = std::sync::OnceLock::new(); N.get_or_init(|| match util::portable() { None => (wide(&format!("{}Window", util::ID)), wide(&format!("Local\\{}Single", util::ID))), Some(p) => { let h = ui::anim::id(p.to_string_lossy().to_lowercase()); (wide(&format!("{}-{h:x}", util::ID)), wide(&format!("Local\\{}-{h:x}", util::ID))) } }) }
fn class() -> PCWSTR { PCWSTR(names().0.as_ptr()) }
fn single() -> PCWSTR { PCWSTR(names().1.as_ptr()) }
const WM_PUMP: u32 = WM_APP + 1;
const T_DOTBAR: usize = 1;
const T_BYE: usize = 2;
const T_QUIT: usize = 3;
const T_JUMP: usize = 5;
const T_WEIGH: usize = 8;

/// One WebView2 and the layer it draws into.
pub struct View {
    pub ctl: ICoreWebView2Controller,
    pub comp: Option<ICoreWebView2CompositionController>,
    web: ICoreWebView2,
    vis: Option<ContainerVisual>,
}
pub(crate) struct Tab {
    id: String,
    v: View,
    ready: Cell<bool>,
    hide_at: Cell<bool>,
    lean: Cell<bool>,
    script: RefCell<String>,
    host: RefCell<String>,
    armed: RefCell<Option<String>>,
    /// where the tab is heading; differs from `host` until that page starts drawing
    aim: RefCell<String>,
    find: RefCell<Option<ICoreWebView2Find>>,
    /// where its videos are, and whether the page is being asked about that
    film: RefCell<Vec<[f32; 5]>>,
    films: Cell<bool>,
}

/// What runs inside pages: clears site backgrounds and makes pages flow.
const PAGE_JS: &str = include_str!("../page/page.js");
const FILM_JS: &str = include_str!("../page/film.js");

/// See-through websites: the interface decides which styles are on, this finds the right one for an address.
#[derive(Default)]
struct Zen { cfg: Value, sites: HashMap<String, String>, map: HashMap<String, String>, off: HashSet<String>, dash: HashMap<String, String> }
impl Zen {
    fn css(&self, host: &str) -> Option<&String> {
        let get = |k: &str| self.sites.get(k);
        if let Some(c) = get(host).or_else(|| get(&format!("www.{host}"))).or_else(|| self.map.get(host).and_then(|k| get(k))) { return Some(c); }
        let parts: Vec<&str> = host.split('.').collect();
        for i in 0..parts.len().saturating_sub(1) { if let Some(c) = get(&format!("+{}", parts[i..].join("."))) { return Some(c); } }
        for i in 1..parts.len() { if let Some(c) = self.dash.get(&parts[..i].join(".")).and_then(|k| get(k)) { return Some(c); } }
        None
    }
    /// is this address shown see-through?
    fn clears(&self, host: &str) -> bool { !host.is_empty() && b(&self.cfg, "on") && !self.off.contains(host) && (b(&self.cfg, "smart") || self.css(host).is_some()) }
}
/// "https://www.site.com:80/x" gives "site.com"; anything that isn't a website gives ""
fn host_of(url: &str) -> String {
    let Some(r) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return String::new() };
    let h = r.split(['/', '?', '#']).next().unwrap_or("").rsplit('@').next().unwrap_or("");
    let h = if h.starts_with('[') { h } else { h.split(':').next().unwrap_or("") };
    h.trim_start_matches("www.").to_ascii_lowercase()
}

#[derive(Clone, Copy, PartialEq, Debug)]
/// Side is the other half of a split view: the one that isn't the current tab.
enum Over { None, Ui, Page, Pop, Side }
/// Tabs and private tabs keep their things apart.
#[derive(Clone, Copy, PartialEq)]
enum Kind { Normal, Private }

#[derive(Default)]
struct Prefs { v: Value }

type Ask = (ICoreWebView2PermissionRequestedEventArgs, ICoreWebView2Deferral);
/// One window. They all share the engine, the profile and the settings; each has its own tabs.
pub struct App {
    pub hwnd: HWND,
    /// the file this window's tabs are kept in; empty for private windows, which leave nothing behind
    file: String,
    private: bool,
    /// tabs shown side by side, with their rectangles
    panes: RefCell<Vec<(String, [f64; 4])>>,
    side: RefCell<String>,
    pane_radius: Cell<f32>,
    asks: RefCell<HashMap<u32, Ask>>,
    menus_mac: Cell<[HMENU; 2]>,
    mac_look: RefCell<Value>,
    /// tabs handed over by the window that opened this one
    seed: RefCell<Value>,
    stage: Option<stage::Stage>,
    env: RefCell<Option<ICoreWebView2Environment>>,
    face: face::Face,
    /// what has to wait until the engine is there
    early: RefCell<Vec<Value>>,
    /// tabs that were sent somewhere else before they existed
    detour: RefCell<HashMap<String, String>>,
    tabs: RefCell<HashMap<String, Rc<Tab>>>,
    cur: RefCell<String>,
    pending_show: RefCell<Option<(String, String, f32, i64)>>,
    bounds: Cell<[f64; 4]>,
    grab: RefCell<Option<Grab>>, focus_on: RefCell<String>, gest: RefCell<Option<Gest>>, dialogs: RefCell<HashMap<u32, (String, ICoreWebView2ScriptDialogOpeningEventArgs, ICoreWebView2Deferral)>>, wall_at: Cell<u64>,
    keys: RefCell<HashSet<String>>,
    prefs: RefCell<Prefs>,
    zen: RefCell<Zen>,
    /// Counts changes to how pages look, so a page can tell an old script from a new one.
    looks: Cell<u64>,
    find_opt: Cell<u8>,
    menus: RefCell<HashMap<u32, (ICoreWebView2ContextMenuRequestedEventArgs, ICoreWebView2Deferral)>>,
    downloads: RefCell<HashMap<u32, ICoreWebView2DownloadOperation>>,
    exts: RefCell<HashMap<String, ICoreWebView2BrowserExtension>>,
    /// extensions that are unpacked and wait for a yes
    packs: RefCell<HashMap<String, (PathBuf, Value)>>,
    busy: RefCell<HashSet<String>>,
    pop: RefCell<Option<Rc<addons::Pop>>>,
    next: Cell<u32>,
    over: Cell<Over>,
    held: Cell<bool>,
    focused: Cell<Over>,
    tracking: Cell<bool>,
    edge: Cell<&'static str>,
    full: Cell<bool>,
    page_full: Cell<bool>,
    normal: Cell<WINDOWPLACEMENT>,
    dotbar_at: Cell<u64>,
    urls: RefCell<Vec<String>>,
    quitting: Cell<bool>,
    was_max: Cell<bool>,
    hidden: Cell<bool>,
}

thread_local! { static WINS: RefCell<Vec<Rc<App>>> = const { RefCell::new(Vec::new()) }; static CLOSING: Cell<bool> = const { Cell::new(false) }; }
pub fn windows_() -> Vec<Rc<App>> { WINS.with(|a| a.borrow().clone()) }
pub fn app(h: HWND) -> Option<Rc<App>> { WINS.with(|a| a.borrow().iter().find(|x| x.hwnd == h).cloned()) }
/// Every window's tabs have a file of their own: data.json, data-2.json and so on.
fn sessions() -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(util::data_dir()).into_iter().flatten().flatten().filter_map(|f| f.file_name().to_string_lossy().strip_suffix(".json").map(String::from)).filter(|n| n == "data" || n.strip_prefix("data-").is_some_and(|x| x.parse::<u32>().is_ok())).collect();
    l.sort_by_key(|n| n.strip_prefix("data-").and_then(|x| x.parse::<u32>().ok()).unwrap_or(1));
    l
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
fn n(v: &Value, k: &str) -> f64 { v.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0) }
fn b(v: &Value, k: &str) -> bool { v.get(k).and_then(|x| x.as_bool()).unwrap_or(false) }
fn hex(c: &str) -> Option<u32> { u32::from_str_radix(c.trim_start_matches('#'), 16).ok() }

impl App {
    fn scale(&self) -> f64 { (unsafe { GetDpiForWindow(self.hwnd) } as f64 / 96.0).max(0.5) }
    fn client(&self) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetClientRect(self.hwnd, &mut r); } r }
    fn tab(&self, id: &str) -> Option<Rc<Tab>> { self.tabs.borrow().get(id).cloned() }
    fn current(&self) -> Option<Rc<Tab>> { let c = self.cur.borrow().clone(); self.tab(&c) }
    fn id(&self) -> u32 { self.next.set(self.next.get() + 1); self.next.get() }
    /// page rectangle in physical pixels
    fn page_px(&self) -> RECT {
        let (k, b) = (self.scale(), self.bounds.get());
        let r = |v: f64| (v * k).round() as i32;
        RECT { left: r(b[0]), top: r(b[1]), right: r(b[0] + b[2]).max(r(b[0]) + 1), bottom: r(b[1] + b[3]).max(r(b[1]) + 1) }
    }
    fn page_f(&self) -> [f32; 4] { to_f(self.page_px()) }
    fn pane_of(&self, id: &str) -> Option<[f64; 4]> { self.panes.borrow().iter().find(|p| p.0 == id).map(|p| p.1) }
    /// where a tab is drawn: its half of a split view, or the whole page area
    fn rect_of(&self, id: &str) -> RECT {
        let Some(b) = self.pane_of(id) else { return self.page_px() };
        let k = self.scale();
        let r = |v: f64| (v * k).round() as i32;
        RECT { left: r(b[0]), top: r(b[1]), right: r(b[0] + b[2]).max(r(b[0]) + 1), bottom: r(b[1] + b[3]).max(r(b[1]) + 1) }
    }
    /// Show, hide and place the halves of a split view after they changed.
    fn set_panes(&self, list: Vec<(String, [f64; 4])>, radius: f32) {
        self.pane_radius.set(radius);
        let was = self.panes.replace(list);
        let cur = self.cur.borrow().clone();
        let now: Vec<String> = self.panes.borrow().iter().map(|p| p.0.clone()).collect();
        for (id, _) in &was {
            if now.contains(id) { continue; }
            if let Some(t) = self.tab(id) {
                if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) { s.round(v, None); if *id != cur { let _ = s.play(v, self.page_f(), "none", 1.0, 0, false); } }
                if *id != cur { t.hide_at.set(false); unsafe { let _ = t.v.ctl.SetIsVisible(false); } }
            }
        }
        for id in &now {
            let Some(t) = self.tab(id) else { continue };
            let (px, k) = (self.rect_of(id), self.scale() as f32);
            if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) { s.round(v, Some((to_f(px), radius * k))); }
            if *id != cur && !was.iter().any(|w| w.0 == *id) { self.enter_pane(&t); }
        }
        self.place();
        if self.over.get() == Over::Side { self.over.set(Over::None); }
    }
    fn enter_pane(&self, t: &Rc<Tab>) {
        lean(t, false);
        t.hide_at.set(false);
        t.ready.set(true);
        let px = self.rect_of(&t.id);
        unsafe {
            let _ = t.v.ctl.SetBounds(px);
            let _ = t.v.ctl.SetIsVisible(true);
            if let Ok(w) = t.v.web.cast::<ICoreWebView2_3>() { if flag(|p| w.IsSuspended(p)) { let _ = w.Resume(); } }
        }
        if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) { let _ = s.play(v, to_f(px), "fade", 1.0, 200, true); }
        self.film_soon(t);
    }

    fn resize(self: &Rc<Self>) {
        let r = self.client();
        if r.right <= 0 || r.bottom <= 0 { return; }
        self.size_ui();
        self.place();
    }
    fn place(&self) {
        let cur = self.cur.borrow().clone();
        for t in self.tabs.borrow().values() {
            if t.id != cur && !t.hide_at.get() && self.pane_of(&t.id).is_none() { continue; }
            let px = self.rect_of(&t.id);
            let f = to_f(px);
            unsafe { let _ = t.v.ctl.SetBounds(px); }
            if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) { let _ = s.place(v, f); }
        }
    }

    // ---------------------------------------------------------------- showing pages
    fn show(&self, id: &str, fx: &str, dir: f32, ms: i64) {
        let old = self.current();
        if old.as_ref().is_some_and(|o| o.id == id) { if let Some(t) = self.tab(id) { self.enter(&t, "none", 1.0, 0); } return; }
        *self.cur.borrow_mut() = id.to_string();
        // the other half of a split view is already there: only the keyboard moves
        if self.pane_of(id).is_some() && old.as_ref().is_some_and(|o| self.pane_of(&o.id).is_some()) && self.tab(id).is_some() { self.over.set(Over::None); return; }
        if let Some(o) = old.filter(|o| self.pane_of(&o.id).is_none()) {
            o.hide_at.set(true);
            if let (Some(s), Some(v)) = (&self.stage, &o.v.vis) { let _ = s.play(v, self.page_f(), if id.is_empty() { "zoom" } else { fx }, dir, ms, false); }
            else { self.hide_old(); }
            unsafe { SetTimer(Some(self.hwnd), 100, (ms as u32).max(10) + 40, None); }
        }
        *self.pending_show.borrow_mut() = None;
        match self.tab(id) {
            Some(t) => self.enter(&t, fx, dir, ms),
            None if !id.is_empty() => *self.pending_show.borrow_mut() = Some((id.into(), fx.into(), dir, ms)),
            _ => {}
        }
        if self.over.get() == Over::Page { self.over.set(Over::None); }
    }
    fn enter(&self, t: &Rc<Tab>, fx: &str, dir: f32, ms: i64) {
        lean(t, false);
        t.hide_at.set(false);
        self.clear_page(t);
        unsafe {
            let _ = t.v.ctl.SetBounds(self.rect_of(&t.id));
            let _ = t.v.ctl.SetIsVisible(true);
            if let Ok(w) = t.v.web.cast::<ICoreWebView2_3>() { if flag(|p| w.IsSuspended(p)) { let _ = w.Resume(); } }
        }
        if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) {
            s.raise(v);
            // a brand new page stays hidden until it has something to show, so nothing flashes white
            let f = to_f(self.rect_of(&t.id));
            if t.ready.get() { let r = s.play(v, f, fx, dir, ms, true); util::trace(|| format!("  enter {} {fx} {ms} {f:?} {r:?}", t.id)); }
            else { let _ = s.place(v, f); *self.pending_show.borrow_mut() = Some((t.id.clone(), fx.into(), dir, ms)); unsafe { SetTimer(Some(self.hwnd), 101, 1400, None); } }
        }
        self.film_soon(t); if let Some(st) = &self.stage { st.solid(self.shut_glass(), !self.page_full.get()); }
    }
    /// Pages lie see-through over the wallpaper; the videos in them shouldn't. The page is asked where they are and answers
    /// whenever that changes. Pages that aren't see-through, or can't be seen, are never asked.
    fn film(self: &Rc<Self>, t: &Rc<Tab>) {
        let Some(st) = &self.stage else { return }; let how = s(&self.prefs.borrow().v, "film").to_string();
        let seen = (*self.cur.borrow() == t.id || self.pane_of(&t.id).is_some()) && !t.lean.get();
        if how == "off" || !seen || !st.see_through() { if !t.film.borrow().is_empty() { t.film.borrow_mut().clear(); if let Some(v) = &t.v.vis { let _ = st.films(v, &[]); } st.solid(self.shut_glass(), !self.page_full.get()); } return; }
        if t.films.replace(true) { return; }
        let l: Vec<Vec<i64>> = t.film.borrow().iter().map(|q| q.iter().map(|x| *x as i64).collect()).collect(); let was = json!(l).to_string();
        let args = json!({"expression": format!("{}({})", FILM_JS.trim_end(), json!(was)), "awaitPromise": true, "returnByValue": true}).to_string();
        let (me, tt) = (self.clone(), t.clone()); let j = wide(&args);
        let ok = unsafe { t.v.web.CallDevToolsProtocolMethod(w!("Runtime.evaluate"), PCWSTR(j.as_ptr()), &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |r, j| {
            tt.films.set(false); let v: Value = serde_json::from_str(&j).unwrap_or(Value::Null);
            let Some(l) = v["result"]["value"].as_str().filter(|_| r.is_ok() && me.tab(&tt.id).is_some()).and_then(|x| serde_json::from_str::<Vec<[f32; 5]>>(x).ok()) else { me.show_films(&tt, vec![]); return Ok(()) };
            me.show_films(&tt, l); me.film(&tt); Ok(())
        }))) }; if ok.is_err() { t.films.set(false); }
    }
    fn show_films(&self, t: &Rc<Tab>, l: Vec<[f32; 5]>) {
        if *t.film.borrow() == l { return; } util::trace(|| format!("videos in {}: {l:?}", t.id)); *t.film.borrow_mut() = l; let Some(st) = &self.stage else { return };
        if s(&self.prefs.borrow().v, "film") != "page" && t.film.borrow().iter().all(|q| q[4] >= 0.0) { if let Some(v) = &t.v.vis { if let Err(e) = st.films(v, &t.film.borrow()) { util::log(&format!("solid videos: {e}")); } } } else if let Some(v) = &t.v.vis { let _ = st.films(v, &[]); }
        st.solid(self.shut_glass(), !self.page_full.get());
    }
    /// Whether the glass is shut at the moment: something fills the screen, or the whole page is to be solid while it has a video.
    fn shut_glass(&self) -> bool { let p = self.prefs.borrow(); self.page_full.get() && b(&p.v, "filmFull") || self.current().is_some_and(|t| { let f = t.film.borrow(); !f.is_empty() && (s(&p.v, "film") == "page" || f.iter().any(|q| q[4] < 0.0)) }) }
    fn film_soon(&self, t: &Rc<Tab>) { if let Some(a) = windows_().into_iter().find(|w| w.hwnd == self.hwnd) { a.film(t); } }
    fn page_ready(&self, id: &str) {
        let Some(t) = self.tab(id) else { return };
        if t.ready.replace(true) { return; }
        let p = self.pending_show.borrow().clone();
        if let Some((pid, fx, dir, ms)) = p { if pid == id { *self.pending_show.borrow_mut() = None; if *self.cur.borrow() == id { self.enter(&t, &fx, dir, ms); } } }
    }
    fn hide_old(&self) {
        let cur = self.cur.borrow().clone();
        for t in self.tabs.borrow().values() { if t.hide_at.get() && t.id != cur && self.pane_of(&t.id).is_none() { t.hide_at.set(false); unsafe { let _ = t.v.ctl.SetIsVisible(false); } } }
    }
    // ---------------------------------------------------------------- mouse
    fn hit(&self, p: POINT) -> Over {
        if self.over_pop(p) { return Over::Pop; }
        if self.ui_wants(p) { return Over::Ui; }
        let cur = self.cur.borrow().clone();
        let inside = |r: RECT| p.x >= r.left && p.y >= r.top && p.x < r.right && p.y < r.bottom;
        if self.current().is_some() && inside(self.rect_of(&cur)) { return Over::Page; }
        let other = self.panes.borrow().iter().map(|x| x.0.clone()).find(|id| *id != cur && inside(self.rect_of(id)));
        match other { Some(id) if self.tab(&id).is_some() => { *self.side.borrow_mut() = id; Over::Side } _ => Over::Ui }
    }
    fn view_of(&self, o: Over) -> Option<(ICoreWebView2Controller, ICoreWebView2CompositionController, POINT)> {
        match o {
            Over::Ui => None,
            Over::Page => self.current().and_then(|t| { let r = self.rect_of(&t.id); Some((t.v.ctl.clone(), t.v.comp.clone()?, POINT { x: r.left, y: r.top })) }),
            Over::Side => { let id = self.side.borrow().clone(); self.tab(&id).and_then(|t| { let r = self.rect_of(&id); Some((t.v.ctl.clone(), t.v.comp.clone()?, POINT { x: r.left, y: r.top })) }) }
            Over::Pop => self.pop_view(),
            Over::None => None,
        }
    }
    fn mouse(self: &Rc<Self>, msg: u32, wp: WPARAM, lp: LPARAM) {
        let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
        let wheel = msg == WM_MOUSEWHEEL || msg == WM_MOUSEHWHEEL;
        unsafe {
            if wheel { let _ = ScreenToClient(self.hwnd, &mut p); }
            let down = matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_MBUTTONDBLCLK | WM_XBUTTONDBLCLK);
            let up = matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP);
            if self.gesture(msg, p, wp) { return; }
            // a release that never arrived (another window took it) must not swallow the next click
            if self.held.get() && press_over(wp.0, down, up) { util::log("note: let go of a mouse press whose release never came");
                // the page still thinks the button is down
                if let Some((g, c)) = self.grab.borrow().as_ref().and_then(|g| Some((g, g.comp.as_ref()?))) { let _ = c.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND(WM_LBUTTONUP as i32), COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_NONE, 0, POINT { x: p.x - g.off.x, y: p.y - g.off.y }); }
                let ours = self.grab.borrow().as_ref().is_some_and(|g| g.comp.is_none()); if ours { self.ui_lost(); }
                self.let_go(); }
            if self.held.get() {
                // whatever opened or closed since the button went down, the press stays with the view it began on
                let g = self.grab.borrow().as_ref().map(|g| (g.comp.clone(), g.off));
                if let Some((None, _)) = g { if up && wp.0 & BUTTONS == 0 { self.let_go(); } self.ui_mouse(msg, p, wp); self.ui_cursor(); if msg == WM_MOUSEMOVE { self.edges(p); } return; }
                if let Some((Some(comp), off)) = g { let _ = comp.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND(msg as i32), COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS((wp.0 & 0xffff) as i32), side_data(msg, wp), POINT { x: p.x - off.x, y: p.y - off.y }); }
                if up && wp.0 & BUTTONS == 0 { self.let_go(); }
                if msg == WM_MOUSEMOVE { self.edges(p); }
                return;
            }
            let mut target = self.hit(p);
            if target != self.over.get() { self.leave(); self.over.set(target); }
            // a click in the other half of a split view makes it the current tab
            if target == Over::Side && matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
                let id = self.side.borrow().clone();
                *self.cur.borrow_mut() = id.clone();
                self.say(json!({"t":"pane","id":id}));
                target = Over::Page;
                self.over.set(target);
                self.focused.set(Over::None);
            }
            if !self.tracking.get() {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                self.tracking.set(true);
            }
            if target == Over::Ui {
                if down { self.held.set(true); SetCapture(self.hwnd); *self.grab.borrow_mut() = Some(Grab { comp: None, off: POINT::default() }); self.close_pop(); if self.focused.get() != Over::Ui { self.focused.set(Over::Ui); self.focus_on.borrow_mut().clear(); let _ = SetFocus(Some(self.hwnd)); } }
                self.ui_mouse(msg, p, wp); self.ui_cursor();
                if msg == WM_MOUSEMOVE { self.edges(p); }
                return;
            }
            let Some((ctl, comp, off)) = self.view_of(target) else { return };
            if down {
                util::trace(|| format!("  mouse: {msg:#x} to {target:?}"));
                self.held.set(true);
                SetCapture(self.hwnd);
                *self.grab.borrow_mut() = Some(Grab { comp: Some(comp.clone()), off });
                if target != Over::Pop { self.close_pop(); }
                if target == Over::Page { self.say(json!({"t":"pagedown"})); }
                // a page that was just opened may not have the keyboard yet, even though pages in general do
                let on = if target == Over::Page { self.cur.borrow().clone() } else { String::new() };
                if self.focused.get() != target || *self.focus_on.borrow() != on { self.focused.set(target); *self.focus_on.borrow_mut() = on; let _ = ctl.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }
            }
            let data = side_data(msg, wp);
            let _ = comp.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND(msg as i32), COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS((wp.0 & 0xffff) as i32), data, POINT { x: p.x - off.x, y: p.y - off.y });
        }
        if msg == WM_MOUSEMOVE { self.edges(p); }
    }
    /// The desktop picture, for looks that take their colours from it. Only read while that is switched on.
    fn wallpaper(&self, now: bool) {
        if !now && !b(&self.prefs.borrow().v, "wall") { return; }
        let p = util::roaming().join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
        let Ok(m) = std::fs::metadata(&p) else { return };
        let at = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(1);
        if (!now && at == self.wall_at.get()) || m.len() > 24_000_000 { return; }
        self.wall_at.set(at);
        if let Ok(d) = std::fs::read(&p) { self.say(json!({"t":"wall","data":format!("data:image/jpeg;base64,{}", util::base64(&d))})); }
    }
    fn let_go(&self) {
        *self.grab.borrow_mut() = None;
        *self.gest.borrow_mut() = None;
        if self.held.replace(false) { unsafe { let _ = ReleaseCapture(); } }
    }
    /// Hold the right button and draw: nothing reaches the page until it is clear this isn't a plain right-click.
    fn gesture(&self, msg: u32, p: POINT, wp: WPARAM) -> bool {
        if msg == WM_RBUTTONDOWN && !self.held.get() && self.hit(p) == Over::Page && b(&self.prefs.borrow().v, "gest") {
            self.held.set(true);
            unsafe { SetCapture(self.hwnd); }
            *self.gest.borrow_mut() = Some(Gest { from: p, at: p, dirs: String::new() });
            return true;
        }
        if self.gest.borrow().is_none() { return false; }
        let k = self.scale();
        match msg {
            WM_MOUSEMOVE if wp.0 & 2 == 0 => { self.let_go(); self.say(json!({"t":"gesture","end":true})); return false; }
            WM_MOUSEMOVE => {
                let mut g = self.gest.borrow_mut();
                let g = g.as_mut().unwrap();
                if let Some(d) = way((p.x - g.at.x) as f64 / k, (p.y - g.at.y) as f64 / k) { g.at = p; if !g.dirs.ends_with(d) && g.dirs.len() < 6 { g.dirs.push(d); } }
                if !g.dirs.is_empty() { self.say(json!({"t":"gesture","x":p.x as f64 / k,"y":p.y as f64 / k,"x0":g.from.x as f64 / k,"y0":g.from.y as f64 / k,"dirs":g.dirs})); }
            }
            WM_RBUTTONUP => {
                let g = self.gest.borrow_mut().take().unwrap();
                self.let_go();
                if !g.dirs.is_empty() { self.say(json!({"t":"gesture","end":true,"dirs":g.dirs})); }
                // just a click after all: give the page both halves of it
                else if let Some((ctl, comp, off)) = self.view_of(Over::Page) {
                    self.over.set(Over::Page);
                    self.focused.set(Over::Page);
                    let q = POINT { x: g.from.x - off.x, y: g.from.y - off.y };
                    self.say(json!({"t":"pagedown"}));
                    unsafe {
                        let _ = ctl.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                        for (m, v) in [(WM_RBUTTONDOWN, 2), (WM_RBUTTONUP, 0)] { let _ = comp.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND(m as i32), COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS(v), 0, q); }
                    }
                }
            }
            _ => {}
        }
        true
    }
    fn leave(self: &Rc<Self>) {
        if self.over.get() == Over::Ui { self.ui_leave(); }
        if let Some((_, comp, _)) = self.view_of(self.over.get()) {
            unsafe { let _ = comp.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND_LEAVE, COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_NONE, 0, POINT::default()); }
        }
        self.over.set(Over::None);
    }
    /// Tell the interface when the pointer rests on an edge of the window.
    fn edges(&self, p: POINT) {
        let (k, r) = (self.scale(), self.client());
        // the right side is slim so it never fights with a page's scrollbar
        let (near, slim) = ((10.0 * k) as i32, (4.0 * k) as i32);
        let e = if self.page_full.get() || self.held.get() { "" }
            else if p.y <= near { "top" } else if p.x <= near { "left" } else if p.y >= r.bottom - slim { "bottom" } else if p.x >= r.right - slim { "right" } else { "" };
        if self.edge.replace(e) != e { self.say(json!({"t":"edge","side": if e.is_empty() { Value::Null } else { e.into() }})); }
    }

    // ---------------------------------------------------------------- window
    fn win(self: &Rc<Self>, op: &str) {
        unsafe {
            match op {
                "min" => { let _ = ShowWindow(self.hwnd, SW_MINIMIZE); }
                "max" => { let _ = ShowWindow(self.hwnd, if IsZoomed(self.hwnd).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }); }
                "close" => { let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); }
                "full" => self.fullscreen(!self.full.get(), false),
                "green" => if !self.green_menu() { self.say(json!({"t":"greenMenu"})); },
                "top" => { let top = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize != 0; let _ = SetWindowPos(self.hwnd, Some(if top { HWND_NOTOPMOST } else { HWND_TOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); self.say(json!({"t":"onTop","on":!top})); }
                x if x.starts_with("tile:") => self.tile(&x[5..]),
                "drag" => {
                    if self.full.get() { return; }
                    self.let_go();
                    let mut p = POINT::default();
                    let _ = GetCursorPos(&mut p);
                    self.ui_lost();
                    if GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 { let _ = PostMessageW(Some(self.hwnd), WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM((p.x & 0xffff) as isize | ((p.y & 0xffff) << 16) as isize)); }
                }
                _ => {}
            }
        }
    }
    fn fullscreen(&self, on: bool, page: bool) {
        if self.full.get() == on { return; }
        unsafe {
            self.full.set(on);
            self.page_full.set(on && page);
            let style = GetWindowLongPtrW(self.hwnd, GWL_STYLE);
            if on {
                let mut w = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(self.hwnd, &mut w);
                self.normal.set(w);
                let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut m);
                SetWindowLongPtrW(self.hwnd, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW.0 as isize));
                let r = m.rcMonitor;
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
            } else {
                SetWindowLongPtrW(self.hwnd, GWL_STYLE, style | WS_OVERLAPPEDWINDOW.0 as isize);
                let w = self.normal.get();
                let _ = SetWindowPlacement(self.hwnd, &w);
                let _ = SetWindowPos(self.hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
            }
        }
        if let Some(st) = &self.stage { st.solid(self.shut_glass(), !(on && page)); }
        self.say(json!({"t":"full","on":on,"page":page}));
    }
    fn save_place(&self) {
        unsafe {
            let mut w = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if self.full.get() { w = self.normal.get(); } else if GetWindowPlacement(self.hwnd, &mut w).is_err() { return; }
            let r = w.rcNormalPosition;
            if self.private { return; }
            // parked beside the screen by WacOS, or on a screen that is gone: the last place that could be seen counts
            let mut r = r; if MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_invalid() { let o = util::load("window"); if n(&o, "w") > 300.0 { r = RECT { left: n(&o, "x") as i32, top: n(&o, "y") as i32, right: n(&o, "x") as i32 + r.right - r.left, bottom: n(&o, "y") as i32 + r.bottom - r.top }; } }
            util::save("window", &json!({"x":r.left,"y":r.top,"w":r.right-r.left,"h":r.bottom-r.top,"max":w.showCmd == SW_SHOWMAXIMIZED.0 as u32}).to_string());
        }
    }

    // ---------------------------------------------------------------- settings that live in WebView2
    fn page_script(&self, host: &str) -> String {
        let z = self.zen.borrow();
        let mut c = z.cfg.clone();
        if !c.is_object() { c = json!({}); }
        let mut g = s(&self.prefs.borrow().v, "css").to_string();
        // your own rules for single sites, "example.com" covers its subdomains too
        if let Some(l) = self.prefs.borrow().v.get("siteCss").and_then(|l| l.as_array()) { for x in l { let site = s(x, "site"); if !site.is_empty() && (host == site || host.ends_with(&format!(".{site}"))) { g.push('\n'); g.push_str(s(x, "css")); } } }
        c["g"] = g.into();
        c["on"] = z.clears(host).into();
        c["css"] = z.css(host).map(|x| x.as_str()).unwrap_or("").into();
        let key = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); c.to_string().hash(&mut h); format!("{:x}", h.finish()) };
        c["k"] = key.into();
        c["v"] = self.looks.get().into();
        format!("{}({c})", PAGE_JS.trim())
    }
    /// Put the right script in place before a page starts, so it never shows its old background first.
    fn arm(&self, t: &Rc<Tab>, host: &str, force: bool) {
        if !force && t.armed.borrow().as_deref() == Some(host) { return; }
        *t.armed.borrow_mut() = Some(host.to_string());
        unsafe {
            let old = std::mem::take(&mut *t.script.borrow_mut());
            let js = wide(&self.page_script(host));
            let (tt, h) = (Rc::downgrade(t), host.to_string());
            let _ = t.v.web.AddScriptToExecuteOnDocumentCreated(PCWSTR(js.as_ptr()), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, id| {
                let Some(t) = tt.upgrade() else { return Ok(()) };
                // the address changed again while this was on its way: it is already out of date
                if t.armed.borrow().as_deref() == Some(h.as_str()) { let was = t.script.replace(id); if !was.is_empty() { let w = wide(&was); let _ = t.v.web.RemoveScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr())); } }
                else { let w = wide(&id); let _ = t.v.web.RemoveScriptToExecuteOnDocumentCreated(PCWSTR(w.as_ptr())); }
                Ok(())
            })));
            if !old.is_empty() { let o = wide(&old); let _ = t.v.web.RemoveScriptToExecuteOnDocumentCreated(PCWSTR(o.as_ptr())); }
        }
    }
    /// Refresh the page that is already open.
    fn restyle(&self, t: &Rc<Tab>) {
        self.looks.set(self.looks.get() + 1);
        let aim = t.aim.borrow().clone();
        self.arm(t, &aim, true);
        self.run_page(t);
        self.clear_page(t);
    }
    /// Run the script in the page as it is now. The one put in place beforehand can arrive late, or be from before the
    /// styles were loaded; the script itself does nothing when the page already has this version.
    fn run_page(&self, t: &Rc<Tab>) {
        let js = wide(&self.page_script(&t.host.borrow()));
        unsafe { let _ = t.v.web.ExecuteScript(PCWSTR(js.as_ptr()), None); }
    }
    /// A see-through page gets a see-through canvas; every other page keeps the white one it expects.
    fn clear_page(&self, t: &Rc<Tab>) {
        let clear = self.stage.is_some() && self.zen.borrow().clears(&t.host.borrow());
        unsafe { if let Ok(c) = t.v.ctl.cast::<ICoreWebView2Controller2>() { let _ = c.SetDefaultBackgroundColor(if clear { COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 } } else { COREWEBVIEW2_COLOR { A: 255, R: 255, G: 255, B: 255 } }); } }
        if *self.cur.borrow() == t.id { if let Some(s) = &self.stage { s.crisp(clear); } }
    }
    fn apply_prefs(self: &Rc<Self>, t: &Rc<Tab>) {
        let p = self.prefs.borrow().v.clone();
        unsafe {
            if let Ok(pr) = t.v.web.cast::<ICoreWebView2_13>().and_then(|w| w.Profile()) {
                let _ = pr.SetPreferredColorScheme(match s(&p, "scheme") { "light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT, "dark" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO });
                if let Ok(q) = pr.cast::<ICoreWebView2Profile3>() {
                    let _ = q.SetPreferredTrackingPreventionLevel(match s(&p, "tracking") { "off" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_NONE, "basic" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC, "strict" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT, _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED });
                }
                if let Ok(q) = pr.cast::<ICoreWebView2Profile6>() { let _ = q.SetIsPasswordAutosaveEnabled(b(&p, "passwords")); let _ = q.SetIsGeneralAutofillEnabled(b(&p, "autofill")); }
                let d = s(&p, "dir");
                if !d.is_empty() && std::path::Path::new(d).is_dir() { let w = wide(d); let _ = pr.SetDefaultDownloadFolderPath(PCWSTR(w.as_ptr())); }
            }
        }
        self.restyle(t);
    }
    fn look(&self) {
        let p = self.prefs.borrow().v.clone();
        if let (Some(s), Some(c)) = (&self.stage, hex(s(&p, "bg"))) { let _ = s.color(c); }
        if let Some(st) = &self.stage {
            let g = s(&p, "glass");
            let f = |k: &str, d: f64| p.get(k).and_then(|x| x.as_f64()).unwrap_or(d) as f32;
            // Windows only hands out the blurred backdrop to windows that ask for it
            let host = BOOL((g == "blur") as i32);
            unsafe { let _ = DwmSetWindowAttribute(self.hwnd, DWMWINDOWATTRIBUTE(17), &host as *const _ as *const _, 4); }
            if let Err(e) = st.set_glass(stage::Glass { on: g == "blur" || g == "clear", blur: g == "blur", tint: f("tint", 1.0), page: f("pageAlpha", 1.0), idle: f("idleAlpha", 1.0) }) { util::log(&format!("glass: {e}")); }
        }
        let dark = BOOL(b(&p, "dark") as i32);
        unsafe { let _ = DwmSetWindowAttribute(self.hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as *const _, 4); }
    }

    // ---------------------------------------------------------------- messages from the interface
    fn handle(self: &Rc<Self>, m: &Value) {
        // the window opens before the engine does; what needs a page waits for it
        if self.env.borrow().is_none() && matches!(s(m, "t"), "newTab" | "ready" | "ext") { self.early.borrow_mut().push(m.clone()); return; }
        let id = s(m, "id");
        let tab = self.tab(id);
        unsafe {
            match s(m, "t") {
                "ready" => {
                    let engine = self.env.borrow().as_ref().map(|e| get(|p| e.BrowserVersionString(p))).unwrap_or_default();
                    if windows_().len() < 2 { util::log(&format!("started {} with engine {engine}, {} ms after the start", util::VERSION, since())); unsafe { SetTimer(Some(self.hwnd), T_WEIGH, 15_000, None); } }
                    addons::start(self);
                }
                "newTab" => new_tab(self, id.to_string(), s(m, "url").to_string(), b(m, "private"), n(m, "zoom"), None),
                "nav" => if tab.is_none() { self.detour.borrow_mut().insert(id.to_string(), s(m, "url").to_string()); } else if let Some(t) = tab { let u = wide(s(m, "url")); if t.v.web.Navigate(PCWSTR(u.as_ptr())).is_err() { self.say(json!({"t":"tab","id":id,"loading":false})); } },
                "show" => self.show(id, s(m, "fx"), n(m, "dir") as f32, n(m, "ms") as i64),
                "dialog" => { let it = self.dialogs.borrow_mut().remove(&(n(m, "token") as u32)); if let Some((_, x, d)) = it { if b(m, "ok") { let v = wide(s(m, "text")); let _ = x.SetResultText(PCWSTR(v.as_ptr())); let _ = x.Accept(); } let _ = d.Complete(); } }
                "close" => {
                    self.early.borrow_mut().retain(|e| !(s(e, "t") == "newTab" && s(e, "id") == id)); self.detour.borrow_mut().remove(id);
                    let asked: Vec<u32> = self.dialogs.borrow().iter().filter(|(_, d)| d.0 == id).map(|(k, _)| *k).collect();
                    for k in asked { let it = self.dialogs.borrow_mut().remove(&k); if let Some((_, _, d)) = it { let _ = d.Complete(); } }
                    let gone = self.tabs.borrow_mut().remove(id);
                    if let Some(t) = gone {
                        if let (Some(s), Some(v)) = (&self.stage, &t.v.vis) { s.remove(v); }
                        let _ = t.v.ctl.Close();
                    }
                    if *self.cur.borrow() == id { self.cur.borrow_mut().clear(); self.over.set(Over::None); }
                }
                "reload" => if let Some(t) = tab {
                    self.let_go();
                    if b(m, "hard") { let _ = t.v.web.CallDevToolsProtocolMethod(w!("Page.reload"), w!("{\"ignoreCache\":true}"), &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())))); } else { let _ = t.v.web.Reload(); }
                },
                "back" => if let Some(t) = tab { let _ = t.v.web.GoBack(); },
                "fwd" => if let Some(t) = tab { let _ = t.v.web.GoForward(); },
                "stop" => if let Some(t) = tab { let _ = t.v.web.Stop(); },
                "focus" => self.focus(if s(m, "who") == "ui" { Over::Ui } else { Over::Page }),
                "bounds" => { self.bounds.set([n(m, "x"), n(m, "y"), n(m, "w"), n(m, "h")]); self.place(); }
                "wall" => self.wallpaper(true),
                "wallHold" => wall::hold(self.hwnd.0 as isize, wall::Hold { pause: b(m, "pause"), mute: b(m, "mute") }),
                "wallDo" => { wall::tell(s(m, "op")); }
                "wallAsk" => { let on = wall::running().is_some(); self.say(json!({"t":"wallState","on":on})); }
                "note" => util::log(&format!("note: {}", s(m, "text").chars().take(120).collect::<String>())),
                "recede" => if let Some(st) = &self.stage { let c = self.client(); let _ = st.recede(b(m, "on"), n(m, "k") as f32, n(m, "ms") as i64, c.right as f32, c.bottom as f32); },
                "keys" => *self.keys.borrow_mut() = m.get("list").and_then(|l| l.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
                "prefs" => { self.prefs.borrow_mut().v = m.clone(); self.look(); let all: Vec<_> = self.tabs.borrow().values().cloned().collect(); for t in all { self.apply_prefs(&t); self.film(&t); } if let Some(st) = &self.stage { st.solid(self.shut_glass(), !self.page_full.get()); } }
                "zen" => {
                    let strs = |v: &Value| -> HashMap<String, String> { v.as_object().map(|o| o.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()).unwrap_or_default() };
                    {
                        let mut z = self.zen.borrow_mut();
                        z.cfg = m.get("cfg").cloned().unwrap_or(Value::Null);
                        z.off = m.get("off").and_then(|o| o.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                        if let Some(x) = m.get("sites") { z.sites = strs(x); z.dash = z.sites.keys().filter(|k| k.starts_with('-')).map(|k| (k[1..].split('.').next().unwrap_or("").to_string(), k.clone())).collect(); }
                        if let Some(x) = m.get("map") { z.map = strs(x); }
                    }
                    let all: Vec<_> = self.tabs.borrow().values().cloned().collect();
                    for t in all { self.restyle(&t); }
                }
                "zenSite" => {
                    let (k, c) = (s(m, "name").to_string(), s(m, "css").to_string());
                    { let mut z = self.zen.borrow_mut(); if c.is_empty() { z.sites.remove(&k); } else { z.sites.insert(k, c); } }
                    let all: Vec<_> = self.tabs.borrow().values().cloned().collect();
                    for t in all { self.restyle(&t); }
                }
                "loadStyles" => self.say(json!({"t":"styles","data":util::load("styles")})),
                "win" => self.win(s(m, "op")),
                "title" => { let t = wide(s(m, "text")); let _ = SetWindowTextW(self.hwnd, PCWSTR(t.as_ptr())); }
                "save" => if let (f @ ("settings" | "data" | "history" | "styles" | "bookmarks" | "sites" | "downloads" | "notes"), Some(d)) = (s(m, "file"), m.get("data")) {
                    if f == "data" { if !self.file.is_empty() { util::save(&self.file, &d.to_string()); } return; }
                    util::save(f, &d.to_string());
                    // the other windows follow along
                    if matches!(f, "settings" | "bookmarks" | "sites" | "notes") { self.others(json!({"t":"sync","file":f,"data":d})); }
                },
                "visit" => self.others(json!({"t":"visited","url":s(m, "url"),"title":s(m, "title")})),
                "forgot" => self.others(json!({"t":"sync","file":"history","data":m.get("data")})),
                "window" => { let urls = m.get("urls").and_then(|u| u.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(); if let Err(e) = open_window(String::new(), b(m, "private"), urls, m.get("seed").cloned().unwrap_or(Value::Null), Some(self)) { util::log(&format!("new window: {e}")); } }
                "quitAll" => { CLOSING.with(|c| c.set(true)); for w in windows_() { let _ = PostMessageW(Some(w.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
                "restart" => { if CLOSING.with(|c| c.get()) { return; } let _ = std::process::Command::new(std::env::current_exe().unwrap_or_default()).arg("--restart").spawn(); CLOSING.with(|c| c.set(true)); for w in windows_() { let _ = PostMessageW(Some(w.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); } }
                "panes" => { let l = m.get("list").and_then(|l| l.as_array()).map(|a| a.iter().map(|x| (s(x, "id").to_string(), [n(x, "x"), n(x, "y"), n(x, "w"), n(x, "h")])).collect()).unwrap_or_default(); self.set_panes(l, n(m, "r") as f32); }
                "menubar" => self.menubar(m.get("menus").unwrap_or(&Value::Null)),
                "edit" => self.edit(s(m, "op")),
                "paste" => { let t = util::paste_text(self.hwnd); if !t.is_empty() { self.say(json!({"t":"pasted","text":t})); } }
                "pick" => { let k = match s(m, "kind") { "image" => ("Pictures", "*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.gif;*.heic;*.avif"), "html" => ("Bookmarks", "*.html;*.htm"), "exe" => ("Programs", "*.exe"), _ => ("Settings", "*.json") }; if let Some(p) = util::pick_kind(self.hwnd, k.0, k.1) { self.say(json!({"t":"picked","for":s(m, "for"),"path":p})); } }
                "get" => { let (h, host, path, tag, max) = (self.hwnd.0 as isize, s(m, "host").to_string(), s(m, "path").to_string(), s(m, "tag").to_string(), n(m, "max") as usize); std::thread::spawn(move || { let b = extra::https_get(&host, &path, max).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default(); extra::post_say(h, json!({"t":"got","tag":tag,"body":b})); }); }
                "suggest" => self.suggest(s(m, "q"), s(m, "engine")),
                "import" => self.import(m),
                "progress" => self.progress(n(m, "v")),
                "permPick" => self.permission_pick(m),
                "site" => if let Some(t) = tab { self.site(&t); },
                "siteSet" => if let Some(t) = tab { self.site_set(&t, m); },
                "trail" => if let Some(t) = tab { self.trail(&t); },
                "trailGo" => if let Some(t) = tab { self.cdp(&t, "Page.navigateToHistoryEntry", json!({"entryId": n(m, "entry") as i64}), |_| {}); },
                "shotAll" => if let Some(t) = tab { self.shot_all(&t); },
                "poke" => if let Some(t) = tab { self.poke(&t, s(m, "js")); },
                "script" => if let Some(t) = tab { self.script(&t, s(m, "name"), s(m, "js")); },
                "saveAs" => if let Some(w) = tab.and_then(|t| t.v.web.cast::<ICoreWebView2_25>().ok()) { let _ = w.ShowSaveAsUI(&ShowSaveAsUICompletedHandler::create(Box::new(|_, _| Ok(())))); },
                "mem" => { let (own, all, n, _) = self.memory(); let mut r = windows::Win32::System::SystemInformation::MEMORYSTATUSEX { dwLength: std::mem::size_of::<windows::Win32::System::SystemInformation::MEMORYSTATUSEX>() as u32, ..Default::default() }; let _ = windows::Win32::System::SystemInformation::GlobalMemoryStatusEx(&mut r); self.say(json!({"t":"mem","data":{"app":own,"all":own + all,"n":n,"ram":r.ullTotalPhys / 1_048_576}})); }
                "lean" => if let Some(t) = tab { if *self.cur.borrow() != id && self.pane_of(id).is_none() { lean(&t, true); } },
                "trim" => { for t in self.tabs.borrow().values() { if *self.cur.borrow() != t.id && self.pane_of(&t.id).is_none() { lean(t, true); } } self.face.idle(); self.on_rest(); }
                "tasks" => if let Some(w) = self.any_web().and_then(|w| w.cast::<ICoreWebView2_6>().ok()) { let _ = w.OpenTaskManagerWindow(); },
                "openFile" => if let Some(p) = util::pick_file(self.hwnd) { self.say(json!({"t":"open","url":file_url(&p)})); },
                "corner" => { let c = match s(m, "v") { "square" => DWMWCP_DONOTROUND, "small" => DWMWCP_ROUNDSMALL, _ => DWMWCP_ROUND }; let _ = DwmSetWindowAttribute(self.hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &c as *const _ as *const _, 4); let e = match s(m, "line") { "" => 0xFFFFFFFFu32, "none" => 0xFFFFFFFE, x => hex(x).map(|c| (c & 0xff) << 16 | c & 0xff00 | c >> 16).unwrap_or(0xFFFFFFFF) }; let _ = DwmSetWindowAttribute(self.hwnd, DWMWA_BORDER_COLOR, &e as *const _ as *const _, 4); }
                "copy" => util::copy_text(self.hwnd, s(m, "text")),
                "zoom" => if let Some(t) = tab { let _ = t.v.ctl.SetZoomFactor(n(m, "f").clamp(0.25, 5.0)); },
                "mute" => if let Some(w) = tab.and_then(|t| t.v.web.cast::<ICoreWebView2_8>().ok()) { let _ = w.SetIsMuted(b(m, "on")); },
                "sleep" => if let Some(t) = tab { if *self.cur.borrow() != id { let _ = t.v.ctl.SetIsVisible(false); if let Ok(w) = t.v.web.cast::<ICoreWebView2_3>() { let _ = w.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); } } },
                "print" => if let Some(w) = tab.and_then(|t| t.v.web.cast::<ICoreWebView2_16>().ok()) { let _ = w.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER); },
                "dev" => if let Some(t) = tab { let _ = t.v.web.OpenDevToolsWindow(); },
                "thumb" => if let Some(t) = tab { let me = self.clone(); let id = id.to_string(); capture(&t, false, move |b| me.say(json!({"t":"thumb","id":id,"data":format!("data:image/jpeg;base64,{}", util::base64(&b))}))); },
                "shot" => if let Some(t) = tab { let me = self.clone(); capture(&t, true, move |b| me.save_shot(&b)); },
                "find" => if let Some(t) = tab { self.find_opt.set(b(m, "case") as u8 | (b(m, "word") as u8) << 1); self.find(&t, s(m, "op"), s(m, "text")); },
                "menuPick" => { let it = self.menus.borrow_mut().remove(&(n(m, "token") as u32)); if let Some((a, d)) = it { let _ = a.SetSelectedCommandId(n(m, "cmd") as i32); let _ = d.Complete(); } }
                "dl" => { let op = windows_().iter().find_map(|w| w.downloads.borrow().get(&id.trim_start_matches('d').parse().unwrap_or(0)).cloned()); if let Some(op) = op { let _ = match s(m, "op") { "pause" => op.Pause(), "resume" => op.Resume(), _ => op.Cancel() }; } }
                "open" => util::shell_open(s(m, "path"), ""),
                "reveal" => util::shell_open("explorer.exe", &format!("/select,\"{}\"", s(m, "path"))),
                "pickFolder" => if let Some(p) = util::pick_folder(self.hwnd) { self.say(json!({"t":"folder","for":s(m, "for"),"path":p})); },
                "export" => { let dir = util::known(&FOLDERID_Documents).unwrap_or_default(); let name = if s(m, "name").is_empty() { if util::NOTHING { "Nothing Browser settings.json" } else { "Something Browser settings.json" } } else { s(m, "name") }; if let Some(p) = util::pick_save(self.hwnd, &dir, name) { let body = if s(m, "text").is_empty() { serde_json::to_string_pretty(m.get("data").unwrap_or(&Value::Null)).unwrap_or_default() } else { s(m, "text").to_string() }; let ok = std::fs::write(&p, body).is_ok(); self.say(json!({"t":"say","text": if ok { "Saved" } else { "Couldn't save there" }})); } }
                "clip" => self.say(json!({"t":"clip","text":util::paste_text(self.hwnd)})),
                "clear" => self.clear_range(m),
                "setDefault" => match util::register_browser() { Ok(_) => util::shell_open(&format!("ms-settings:defaultapps?registeredAppUser={}", util::ID), ""), Err(e) => { util::log(&format!("register: {e}")); self.say(json!({"t":"say","text":"Windows didn't allow that"})); } },
                "ext" => self.ext(m),
                "quit" => self.quit(),
                _ => {}
            }
        }
    }
    fn focus(&self, o: Over) {
        unsafe {
            if GetForegroundWindow() != self.hwnd && !IsChild(self.hwnd, GetFocus()).as_bool() && GetFocus() != self.hwnd { self.focused.set(o); return; }
            self.focused.set(o);
            *self.focus_on.borrow_mut() = if o == Over::Page && self.current().is_some() { self.cur.borrow().clone() } else { String::new() };
            if o == Over::Ui || o == Over::None || o == Over::Page && self.current().is_none() { if GetFocus() != self.hwnd { let _ = SetFocus(Some(self.hwnd)); } return; }
            let c = match o { Over::Pop => self.pop_view().map(|v| v.0), _ => self.current().map(|t| t.v.ctl.clone()) };
            if let Some(c) = c { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }
        }
    }
    /// Private memory in MB: this program, the engine with all its processes, how many those are, and each of them by kind.
    fn memory(&self) -> (usize, usize, u32, String) {
        use windows::Win32::System::ProcessStatus::*;
        let mem = |pid: u32| unsafe { let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0 }; // what the Task Manager shows; older systems only know the larger, reserved amount
            let mut c = PROCESS_MEMORY_COUNTERS_EX2::default(); let mut ok = K32GetProcessMemoryInfo(h, &mut c as *mut _ as *mut _, std::mem::size_of_val(&c) as u32).as_bool() && c.PrivateWorkingSetSize > 0; let mut b = c.PrivateWorkingSetSize;
            if !ok { let mut c = PROCESS_MEMORY_COUNTERS_EX::default(); ok = K32GetProcessMemoryInfo(h, &mut c as *mut _ as *mut _, std::mem::size_of_val(&c) as u32).as_bool(); b = c.PrivateUsage; }
            let _ = CloseHandle(h); if ok { b / 1_048_576 } else { 0 } };
        let own = mem(std::process::id()); let (mut n_, mut all, mut parts) = (0, 0, String::new());
        if let Some(l) = self.env.borrow().as_ref().and_then(|e| e.cast::<ICoreWebView2Environment8>().ok()).and_then(|e| unsafe { e.GetProcessInfos() }.ok()) { unsafe { let _ = l.Count(&mut n_); for i in 0..n_ { if let Ok(p) = l.GetValueAtIndex(i) { let (mut id, mut k) = (0i32, COREWEBVIEW2_PROCESS_KIND::default()); let _ = p.ProcessId(&mut id); let _ = p.Kind(&mut k); let m = mem(id as u32); all += m; parts.push_str(&format!(" {}:{m}", k.0)); } } } }
        (own, all, n_, parts.trim().into())
    }
    /// How much memory the browser uses a little after starting: a line in the log, nothing more.
    fn weigh(&self) {
        let (own, all, n, parts) = self.memory();
        util::log(&format!("memory: app {own} MB, engine {all} MB in {n} processes ({parts}), {} tabs, {} pictures drawn, {:.2} ms each", self.tabs.borrow().len(), self.face.frames.get(), self.face.spent.get() / self.face.frames.get().max(1) as f64));
    }
    fn nojs(&self, host: &str) -> bool { !host.is_empty() && self.prefs.borrow().v.get("nojs").and_then(|l| l.as_array()).is_some_and(|l| l.iter().any(|x| x == host)) }
    fn save_shot(&self, png: &[u8]) {
        let dir = util::known(&FOLDERID_Pictures).unwrap_or_else(util::data_dir).join(util::APP);
        let _ = std::fs::create_dir_all(&dir);
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        let p = util::free_path(&dir, &format!("Page {:04}-{:02}-{:02} {:02}.{:02}.{:02}.png", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond));
        let ok = std::fs::write(&p, png).is_ok();
        self.say(json!({"t":"say","text": if ok { "Saved to Pictures" } else { "Couldn't save the picture" }}));
    }
    /// any page, for things that belong to the whole browser
    fn any_web(&self) -> Option<ICoreWebView2> { self.current().map(|t| t.v.web.clone()).or_else(|| self.tabs.borrow().values().next().map(|t| t.v.web.clone())).or_else(|| self.pop.borrow().as_ref().map(|p| p.web())) }
    fn others(&self, v: Value) { for w in windows_() { if w.hwnd != self.hwnd { w.say(v.clone()); } } }
    /// Clear chosen kinds of data, from some hours ago until now (0 means everything).
    fn clear_range(&self, m: &Value) {
        let Some(p) = self.profile().and_then(|p| p.cast::<ICoreWebView2Profile2>().ok()) else { return };
        let mut k = 0;
        for x in m.get("kinds").and_then(|k| k.as_array()).into_iter().flatten().filter_map(|x| x.as_str()) {
            k |= match x {
                "history" => COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY.0 | COREWEBVIEW2_BROWSING_DATA_KINDS_DOWNLOAD_HISTORY.0, "cache" => COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0 | COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE.0,
                "cookies" => COREWEBVIEW2_BROWSING_DATA_KINDS_ALL_SITE.0, "forms" => COREWEBVIEW2_BROWSING_DATA_KINDS_GENERAL_AUTOFILL.0, "passwords" => COREWEBVIEW2_BROWSING_DATA_KINDS_PASSWORD_AUTOSAVE.0, "perms" => COREWEBVIEW2_BROWSING_DATA_KINDS_SETTINGS.0, _ => 0,
            };
        }
        if k == 0 { return; }
        let (kinds, h) = (COREWEBVIEW2_BROWSING_DATA_KINDS(k), ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(()))));
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
        unsafe { let _ = if n(m, "hours") > 0.0 { p.ClearBrowsingDataInTimeRange(kinds, now - n(m, "hours") * 3600.0, now + 60.0, &h) } else { p.ClearBrowsingData(kinds, &h) }; }
    }
    fn clear(&self, what: &str, done: impl FnOnce() + 'static) {
        let Some(p) = self.profile().and_then(|p| p.cast::<ICoreWebView2Profile2>().ok()) else { return done() };
        let h = ClearBrowsingDataCompletedHandler::create(Box::new(move |_| { done(); Ok(()) }));
        unsafe {
            let _ = match what {
                "history" => p.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_BROWSING_HISTORY | COREWEBVIEW2_BROWSING_DATA_KINDS_DOWNLOAD_HISTORY, &h),
                "cache" => p.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE | COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE, &h),
                _ => p.ClearBrowsingDataAll(&h),
            };
        }
    }
    fn quit(self: &Rc<Self>) {
        if self.quitting.replace(true) { return; }
        unsafe { let _ = KillTimer(Some(self.hwnd), T_BYE); }
        let hwnd = self.hwnd;
        self.menubar_gone();
        let all = windows_();
        let last = all.len() == 1;
        // one of several windows closed on its own: its tabs move to "recently closed" in the others
        if let Some(w) = all.iter().find(|w| w.hwnd != hwnd && !w.private).filter(|_| !CLOSING.with(|c| c.get()) && !self.file.is_empty()) {
            let d = util::load(&self.file);
            util::forget(&self.file);
            w.say(json!({"t":"lostWindow","data":d}));
        }
        if last { util::forget("running"); }
        if last && b(&self.prefs.borrow().v, "clearOnExit") {
            unsafe { SetTimer(Some(hwnd), T_QUIT, 3000, None); }
            self.clear("all", move || unsafe { SetTimer(Some(hwnd), T_QUIT, 10, None); });
        } else { unsafe { let _ = DestroyWindow(hwnd); } }
    }

    // ---------------------------------------------------------------- find in page
    fn find(self: &Rc<Self>, t: &Rc<Tab>, op: &str, text: &str) {
        unsafe {
            match op {
                "start" => {
                    let env = self.env.borrow().clone();
                    let Some(o) = env.and_then(|e| e.cast::<ICoreWebView2Environment15>().ok()).and_then(|e| e.CreateFindOptions().ok()) else { return };
                    let Some(f) = t.v.web.cast::<ICoreWebView2_28>().ok().and_then(|w| w.Find().ok()) else { return };
                    if text.is_empty() { let _ = f.Stop(); return; }
                    let x = wide(text);
                    let _ = o.SetFindTerm(PCWSTR(x.as_ptr()));
                    let _ = o.SetIsCaseSensitive(self.find_opt.get() & 1 != 0);
                    let _ = o.SetShouldMatchWord(self.find_opt.get() & 2 != 0);
                    let _ = o.SetSuppressDefaultFindDialog(true);
                    let _ = o.SetShouldHighlightAllMatches(true);
                    let (me, g) = (self.clone(), f.clone());
                    let tell = move || { let (mut n, mut i) = (0, 0); let _ = g.MatchCount(&mut n); let _ = g.ActiveMatchIndex(&mut i); me.say(json!({"t":"found","n":n,"i":(i - 1).max(0)})); };
                    if t.find.borrow().is_none() {
                        let mut tok = 0i64;
                        let (a, c) = (tell.clone(), tell.clone());
                        let _ = f.add_MatchCountChanged(&FindMatchCountChangedEventHandler::create(Box::new(move |_, _| { a(); Ok(()) })), &mut tok);
                        let _ = f.add_ActiveMatchIndexChanged(&FindActiveMatchIndexChangedEventHandler::create(Box::new(move |_, _| { c(); Ok(()) })), &mut tok);
                        *t.find.borrow_mut() = Some(f.clone());
                    }
                    let _ = f.Start(&o, &FindStartCompletedHandler::create(Box::new(move |_| { tell(); Ok(()) })));
                }
                _ => if let Some(f) = t.find.borrow().as_ref() { let _ = match op { "next" => f.FindNext(), "prev" => f.FindPrevious(), _ => f.Stop() }; },
            }
        }
    }
}

fn capture(t: &Rc<Tab>, png: bool, done: impl FnOnce(Vec<u8>) + 'static) {
    unsafe {
        let Some(st) = SHCreateMemStream(None) else { return };
        let k = st.clone();
        let _ = t.v.web.CapturePreview(if png { COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG } else { COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG }, &st, &CapturePreviewCompletedHandler::create(Box::new(move |r| { if r.is_ok() { let b = util::read_stream(&k); if !b.is_empty() { done(b); } } Ok(()) })));
    }
}

// ==================================================================== creating views
fn make_view(a: &Rc<App>, kind: Kind, done: impl FnOnce(Result<View>) + 'static) -> Result<()> {
    let env = a.env.borrow().clone().ok_or(Error::from(E_FAIL))?;
    let hwnd = a.hwnd;
    unsafe {
        let e10 = env.cast::<ICoreWebView2Environment10>()?;
        let o = e10.CreateCoreWebView2ControllerOptions()?;
        if kind == Kind::Private { o.SetIsInPrivateModeEnabled(true)?; }
        e10.CreateCoreWebView2CompositionControllerWithOptions(hwnd, &o, &CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(move |r, c| {
            done(r.and_then(|_| c.ok_or(Error::from(E_FAIL))).and_then(|comp| { let ctl: ICoreWebView2Controller = comp.cast()?; let web = ctl.CoreWebView2()?; Ok(View { ctl, comp: Some(comp), web, vis: None }) }));
            Ok(())
        })))
    }
}
fn plug(a: &Rc<App>, v: &mut View, layer: Option<ContainerVisual>) -> Result<()> {
    v.vis = layer;
    if let (Some(c), Some(l)) = (&v.comp, &v.vis) {
        unsafe {
            c.SetRootVisualTarget(&stage::Stage::inner(l))?;
            let (me, cc) = (Rc::downgrade(a), c.clone());
            let mut tok = 0i64;
            c.add_CursorChanged(&CursorChangedEventHandler::create(Box::new(move |_, _| {
                if let Some(a) = me.upgrade() { if a.view_of(a.over.get()).is_some_and(|(_, x, _)| x == cc) { a.cursor(); } }
                Ok(())
            })), &mut tok)?;
        }
    }
    Ok(())
}
impl App {
    fn cursor(&self) -> bool {
        if self.over.get() == Over::Ui { self.ui_cursor(); return true; }
        let Some((_, c, _)) = self.view_of(self.over.get()) else { return false };
        let mut h = HCURSOR::default();
        unsafe { if c.Cursor(&mut h).is_ok() && !h.is_invalid() { SetCursor(Some(h)); return true; } }
        false
    }
}

fn basics(web: &ICoreWebView2, ui: bool) -> Result<()> {
    unsafe {
        let st = web.Settings()?;
        st.SetIsStatusBarEnabled(!ui)?;
        st.SetIsWebMessageEnabled(ui)?;
        st.SetAreHostObjectsAllowed(false)?;
        st.SetIsZoomControlEnabled(!ui)?;
        if ui { st.SetAreDefaultContextMenusEnabled(false)?; st.SetAreDevToolsEnabled(false)?; }
        if let Ok(x) = st.cast::<ICoreWebView2Settings3>() { x.SetAreBrowserAcceleratorKeysEnabled(!ui)?; }
        if let Ok(x) = st.cast::<ICoreWebView2Settings5>() { x.SetIsPinchZoomEnabled(!ui)?; }
        if let Ok(x) = st.cast::<ICoreWebView2Settings6>() { x.SetIsSwipeNavigationEnabled(!ui)?; }
    }
    Ok(())
}

/// The engine is there: carry out what waited for it.
fn engine_ready(a: &Rc<App>) {
    let v = a.env.borrow().as_ref().map(|e| get(|p| unsafe { e.BrowserVersionString(p) })).unwrap_or_default();
    a.say(json!({"t":"engine","v":v}));
    for m in a.early.take() { a.handle(&m); }
}

/// The mouse buttons in a message's key flags: left, right, middle and the two on the side.
const BUTTONS: usize = 0x73;
/// Who a press belongs to until it is released: a page, or (without `comp`) the interface.
struct Grab { comp: Option<ICoreWebView2CompositionController>, off: POINT }
struct Gest { from: POINT, at: POINT, dirs: String }
fn side_data(msg: u32, wp: WPARAM) -> u32 { if matches!(msg, WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK) { ((wp.0 >> 16) & 0xffff) as i16 as i32 as u32 } else { 0 } }
/// Is a press we still count as held really over? True when a message says no other button is down and isn't the release itself.
fn press_over(keys: usize, down: bool, up: bool) -> bool { let b = keys & BUTTONS; if up { false } else if down { b.count_ones() <= 1 } else { b == 0 } }
/// Which way a drawn line goes once it is long enough to mean something.
fn way(x: f64, y: f64) -> Option<char> { if x.hypot(y) < 26.0 { None } else if x.abs() > y.abs() * 1.4 { Some(if x > 0.0 { 'R' } else { 'L' }) } else if y.abs() > x.abs() * 1.4 { Some(if y > 0.0 { 'D' } else { 'U' }) } else { None } }
#[cfg(test)]
mod mouse_tests {
    use super::*;
    #[test]
    fn a_lost_release_never_blocks_the_next_click() {
        assert!(press_over(0, false, false)); // moving with nothing pressed
        assert!(press_over(1, true, false)); // a new press while an old one is still counted
        assert!(!press_over(1, false, false)); // still dragging
        assert!(!press_over(0, false, true)); // the release itself still has to reach the page
        assert!(!press_over(3, true, false)); // right button added while the left one is down
    }
    #[test]
    fn drawn_lines() { assert_eq!((way(40.0, 5.0), way(-40.0, 5.0), way(3.0, -30.0), way(4.0, 60.0), way(9.0, 9.0), way(30.0, 30.0)), (Some('R'), Some('L'), Some('U'), Some('D'), None, None)); }
}

type NewWin = (ICoreWebView2NewWindowRequestedEventArgs, ICoreWebView2Deferral);
fn new_tab(a: &Rc<App>, id: String, url: String, private: bool, zoom: f64, opener: Option<NewWin>) {
    let me = a.clone();
    let id2 = id.clone();
    let r = make_view(a, if private { Kind::Private } else { Kind::Normal }, move |r| {
        let op2 = opener.clone();
        let go = || -> Result<()> {
            let mut v = r?;
            let layer = match &me.stage { Some(s) => Some(s.page()?), None => None };
            plug(&me, &mut v, layer)?;
            basics(&v.web, false)?;
            unsafe { let _ = v.ctl.SetBounds(me.page_px()); let _ = v.ctl.SetIsVisible(false); if zoom > 0.0 { let _ = v.ctl.SetZoomFactor(zoom); } }
            let t = Rc::new(Tab { id: id.clone(), v, ready: Cell::new(me.stage.is_none()), hide_at: Cell::new(false), lean: Cell::new(false), script: Default::default(), host: Default::default(), armed: Default::default(), aim: Default::default(), find: Default::default(), film: Default::default(), films: Cell::new(false) });
            wire(&me, &t, private)?;
            me.apply_prefs(&t);
            me.tabs.borrow_mut().insert(id.clone(), t.clone());
            unsafe {
                if let Some((args, d)) = &op2 { args.SetNewWindow(&t.v.web)?; args.SetHandled(true)?; d.Complete()?; }
                else { let url = me.detour.borrow_mut().remove(&id).unwrap_or(url); let u = wide(&url); if t.v.web.Navigate(PCWSTR(u.as_ptr())).is_err() { me.say(json!({"t":"tab","id":id,"loading":false})); } }
            }
            if *me.cur.borrow() != id && me.pane_of(&id).is_some() { let l = me.panes.borrow().clone(); me.panes.borrow_mut().retain(|p| p.0 != id); let r = me.pane_radius.get(); me.set_panes(l, r); }
            if *me.cur.borrow() == id { let p = me.pending_show.borrow_mut().take(); let (_, fx, dir, ms) = p.unwrap_or((id.clone(), "fade".into(), 1.0, 200)); me.enter(&t, &fx, dir, ms); if me.focused.get() == Over::Page { me.focus(Over::Page); } }
            Ok(())
        };
        if let Err(e) = go() { util::log(&format!("new tab: {e}")); if let Some((_, d)) = opener { unsafe { let _ = d.Complete(); } } me.say(json!({"t":"closeReq","id":id})); }
    });
    if let Err(e) = r { util::log(&format!("new tab: {e}")); a.say(json!({"t":"closeReq","id":id2})); }
}

fn combo(vk: u32) -> Option<String> {
    let k = match vk {
        0x41..=0x5A | 0x30..=0x39 => (vk as u8 as char).to_string(),
        0x60..=0x69 => ((vk - 0x30) as u8 as char).to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x25 => "Left".into(), 0x26 => "Up".into(), 0x27 => "Right".into(), 0x28 => "Down".into(),
        0x21 => "PageUp".into(), 0x22 => "PageDown".into(), 0x23 => "End".into(), 0x24 => "Home".into(),
        0x09 => "Tab".into(), 0x0D => "Enter".into(), 0x1B => "Escape".into(), 0x20 => "Space".into(), 0x08 => "Backspace".into(), 0x2E => "Delete".into(), 0x2D => "Insert".into(),
        0xBB | 0x6B => "=".into(), 0xBD | 0x6D => "-".into(), 0xBC => ",".into(), 0xBE => ".".into(), 0xBF => "/".into(), 0xBA => ";".into(), 0xC0 => "`".into(), 0xDB => "[".into(), 0xDD => "]".into(), 0xDC => "\\".into(), 0xDE => "'".into(),
        _ => return None,
    };
    let d = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0 as i32) } < 0;
    Some(format!("{}{}{}{}", if d(VK_CONTROL) { "Ctrl+" } else { "" }, if d(VK_MENU) { "Alt+" } else { "" }, if d(VK_SHIFT) { "Shift+" } else { "" }, k))
}

fn wire(a: &Rc<App>, t: &Rc<Tab>, private: bool) -> Result<()> {
    let (w, id) = (&t.v.web, t.id.clone());
    let mut tok = 0i64;
    // say(tab update) helper for closures
    let tell = { let (a, id) = (a.clone(), id.clone()); move |mut v: Value| { v["t"] = "tab".into(); v["id"] = id.clone().into(); a.say(v); } };
    unsafe {
        let (x, me, tt) = (tell.clone(), a.clone(), Rc::downgrade(t));
        w.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let (Some(t), Some(n)) = (tt.upgrade(), args) { if me.store_link(&t, &get(|p| n.Uri(p)), flag(|p| n.IsUserInitiated(p))) { n.SetCancel(true)?; return Ok(()); } let h = host_of(&get(|p| n.Uri(p))); *t.aim.borrow_mut() = h.clone(); me.arm(&t, &h, false); if let Ok(st) = t.v.web.Settings() { let _ = st.SetIsScriptEnabled(!me.nojs(&h)); } }
            x(json!({"loading":true}));
            Ok(())
        })), &mut tok)?;
        let (me, i, tt) = (a.clone(), id.clone(), Rc::downgrade(t));
        w.add_ContentLoading(&ContentLoadingEventHandler::create(Box::new(move |w, _| {
            if let (Some(t), Some(w)) = (tt.upgrade(), w) { *t.host.borrow_mut() = host_of(&get(|p| w.Source(p))); me.clear_page(&t); me.run_page(&t); me.store_page(&t); me.film(&t); }
            me.page_ready(&i);
            Ok(())
        })), &mut tok)?;
        let x = tell.clone();
        w.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(move |w, _| { if let Some(w) = w { x(json!({"url":get(|p| w.Source(p))})); } Ok(()) })), &mut tok)?;
        let x = tell.clone();
        w.add_HistoryChanged(&HistoryChangedEventHandler::create(Box::new(move |w, _| { if let Some(w) = w { x(json!({"back":flag(|p| w.CanGoBack(p)),"fwd":flag(|p| w.CanGoForward(p))})); } Ok(()) })), &mut tok)?;
        let x = tell.clone();
        w.add_DocumentTitleChanged(&DocumentTitleChangedEventHandler::create(Box::new(move |w, _| { if let Some(w) = w { let t = get(|p| w.DocumentTitle(p)); if !t.is_empty() { x(json!({"title":t})); } } Ok(()) })), &mut tok)?;
        let (x, me, i, tt) = (tell.clone(), a.clone(), id.clone(), Rc::downgrade(t));
        w.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |w, _| {
            me.page_ready(&i);
            // in case the styles arrived while the page was on its way
            if let Some(t) = tt.upgrade() { me.run_page(&t); me.film(&t); }
            if let Some(w) = w { x(json!({"loading":false,"url":get(|p| w.Source(p)),"back":flag(|p| w.CanGoBack(p)),"fwd":flag(|p| w.CanGoForward(p))})); }
            Ok(())
        })), &mut tok)?;
        let me = a.clone(); let i = id.clone();
        w.add_WindowCloseRequested(&WindowCloseRequestedEventHandler::create(Box::new(move |_, _| { me.say(json!({"t":"closeReq","id":i})); Ok(()) })), &mut tok)?;
        let me = a.clone(); let i = id.clone();
        w.add_ProcessFailed(&ProcessFailedEventHandler::create(Box::new(move |_, args| {
            let mut k = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            if let Some(x) = args { let _ = x.ProcessFailedKind(&mut k); }
            util::log(&format!("page process failed: {}", k.0));
            // without the engine every page is dead, and no page can bring it back: start again with the same tabs
            if k == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED && !CLOSING.with(|c| c.get()) { me.say(json!({"t":"engineGone","soon":since() < 30_000})); }
            if k == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE { me.say(json!({"t":"stuck","id":i})); }
            if k == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED { me.say(json!({"t":"crash","id":i})); }
            Ok(())
        })), &mut tok)?;
        // links that open a window become a tab that keeps its connection to the page that opened it
        let me = a.clone(); let i = id.clone();
        w.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(x) = args else { return Ok(()) };
            let url = get(|p| x.Uri(p));
            if !flag(|p| x.IsUserInitiated(p)) { util::log("blocked a pop-up"); return x.SetHandled(true); }
            let d = x.GetDeferral()?;
            let new = format!("w{}", me.id());
            let bg = GetKeyState(VK_CONTROL.0 as i32) < 0 || GetKeyState(VK_MBUTTON.0 as i32) < 0;
            me.say(json!({"t":"opened","id":new,"url":url,"from":i,"bg":bg}));
            new_tab(&me, new, url, private, 0.0, Some((x, d)));
            Ok(())
        })), &mut tok)?;
        let me = a.clone(); let i = id.clone();
        w.add_PermissionRequested(&PermissionRequestedEventHandler::create(Box::new(move |_, x| { if let Some(x) = x { me.permission(&i, private, x)?; } Ok(()) })), &mut tok)?;
        let me = a.clone();
        w.add_ContainsFullScreenElementChanged(&ContainsFullScreenElementChangedEventHandler::create(Box::new(move |w, _| { if let Some(w) = w { let on = flag(|p| w.ContainsFullScreenElement(p)); if on || me.page_full.get() { me.fullscreen(on, true); } } Ok(()) })), &mut tok)?;
        if let Ok(w8) = w.cast::<ICoreWebView2_8>() {
            let x = tell.clone();
            w8.add_IsDocumentPlayingAudioChanged(&IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |w, _| { if let Some(w) = w.and_then(|w| w.cast::<ICoreWebView2_8>().ok()) { x(json!({"audio":flag(|p| w.IsDocumentPlayingAudio(p))})); } Ok(()) })), &mut tok)?;
        }
        if let Ok(w15) = w.cast::<ICoreWebView2_15>() {
            let x = tell.clone();
            w15.add_FaviconChanged(&FaviconChangedEventHandler::create(Box::new(move |w, _| {
                let Some(w) = w.and_then(|w| w.cast::<ICoreWebView2_15>().ok()) else { return Ok(()) };
                let x = x.clone();
                w.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &GetFaviconCompletedHandler::create(Box::new(move |_, st| { let b = st.map(|s| util::read_stream(&s)).unwrap_or_default(); x(json!({"icon": if b.is_empty() || b.len() > 200_000 { Value::Null } else { format!("data:image/png;base64,{}", util::base64(&b)).into() }})); Ok(()) })))
            })), &mut tok)?;
        }
        let x = tell.clone();
        t.v.ctl.add_ZoomFactorChanged(&ZoomFactorChangedEventHandler::create(Box::new(move |c, _| { if let Some(c) = c { let mut z = 1.0; c.ZoomFactor(&mut z)?; x(json!({"zoom":z})); } Ok(()) })), &mut tok)?;
        // shortcuts work while a page has the keyboard
        let me = a.clone();
        t.v.ctl.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            let Some(x) = args else { return Ok(()) };
            let (mut kind, mut vk) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0u32);
            x.KeyEventKind(&mut kind)?;
            x.VirtualKey(&mut vk)?;
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN { return Ok(()); }
            let Some(k) = combo(vk) else { return Ok(()) };
            if k == "Escape" { if !me.page_full.get() { me.say(json!({"t":"key","k":k})); } }
            else if me.keys.borrow().contains(&k) { x.SetHandled(true)?; me.say(json!({"t":"key","k":k})); }
            Ok(())
        })), &mut tok)?;
        let (me, i) = (a.clone(), id.clone());
        t.v.ctl.add_GotFocus(&FocusChangedEventHandler::create(Box::new(move |_, _| { me.focused.set(Over::Page); *me.focus_on.borrow_mut() = i.clone(); Ok(()) })), &mut tok)?;
        // questions from a page (alerts, "leave this site?") hold it still until they are answered, so they are asked in
        // the browser's own window, where they can't end up behind another one
        let _ = w.Settings()?.SetAreDefaultScriptDialogsEnabled(false);
        let (me, i) = (a.clone(), id.clone());
        w.add_ScriptDialogOpening(&ScriptDialogOpeningEventHandler::create(Box::new(move |_, args| {
            let Some(x) = args else { return Ok(()) };
            let mut k = COREWEBVIEW2_SCRIPT_DIALOG_KIND::default();
            x.Kind(&mut k)?;
            let (tok, d) = (me.id(), x.GetDeferral()?);
            let cut = |v: String| v.chars().take(2000).collect::<String>();
            me.say(json!({"t":"dialog","token":tok,"id":i,"kind":k.0,"text":cut(get(|p| x.Message(p))),"def":cut(get(|p| x.DefaultText(p))),"host":host_of(&get(|p| x.Uri(p)))}));
            me.dialogs.borrow_mut().insert(tok, (i.clone(), x, d));
            Ok(())
        })), &mut tok)?;
        if let Ok(w4) = w.cast::<ICoreWebView2_4>() { let me = a.clone(); w4.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(move |_, args| { if let Some(x) = args { download(&me, x)?; } Ok(()) })), &mut tok)?; }
        if let Ok(w11) = w.cast::<ICoreWebView2_11>() { let me = a.clone(); w11.add_ContextMenuRequested(&ContextMenuRequestedEventHandler::create(Box::new(move |_, args| { if let Some(x) = args { context_menu(&me, x)?; } Ok(()) })), &mut tok)?; }
    }
    Ok(())
}

fn download(a: &Rc<App>, x: ICoreWebView2DownloadStartingEventArgs) -> Result<()> {
    unsafe {
        x.SetHandled(true)?; // our own progress instead of the built-in bubble
        let op = x.DownloadOperation()?;
        let mut path = PathBuf::from(get(|p| x.ResultFilePath(p)));
        if b(&a.prefs.borrow().v, "ask") {
            let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            match util::pick_save(a.hwnd, path.parent().unwrap_or(&path), &name) { Some(p) => { let w = wide(&p.to_string_lossy()); x.SetResultFilePath(PCWSTR(w.as_ptr()))?; path = p; } None => return x.SetCancel(true) }
        }
        let n = a.id() + 100_000 * (a.hwnd.0 as usize as u32 % 40_000);
        let name = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        a.downloads.borrow_mut().insert(n, op.clone());
        let me = a.clone();
        let last = Cell::new(std::time::Instant::now());
        let tell = Rc::new(move |op: &ICoreWebView2DownloadOperation, force: bool| {
            if !force && last.get().elapsed().as_millis() < 120 { return; }
            last.set(std::time::Instant::now());
            let (mut got, mut total, mut st) = (0i64, 0i64, COREWEBVIEW2_DOWNLOAD_STATE::default());
            let _ = op.BytesReceived(&mut got);
            let _ = op.TotalBytesToReceive(&mut total);
            let _ = op.State(&mut st);
            let state = if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED { "done" } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED { "fail" } else { "run" };
            let mut why = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
            let _ = op.InterruptReason(&mut why);
            let paused = why == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED;
            let state = if paused { "pause" } else { state };
            let v = json!({"t":"dl","id":format!("d{n}"),"name":name,"path":get(|p| op.ResultFilePath(p)),"from":get(|p| op.Uri(p)),"got":got,"total":total,"state":state});
            if me.private { me.say(v); } else { for w in windows_() { if !w.private { w.say(v.clone()); } } }
            if state != "run" && state != "pause" { me.downloads.borrow_mut().remove(&n); }
        });
        tell(&op, true);
        let mut tok = 0i64;
        let f = tell.clone();
        op.add_BytesReceivedChanged(&BytesReceivedChangedEventHandler::create(Box::new(move |o, _| { if let Some(o) = o { f(&o, false); } Ok(()) })), &mut tok)?;
        op.add_StateChanged(&StateChangedEventHandler::create(Box::new(move |o, _| { if let Some(o) = o { tell(&o, true); } Ok(()) })), &mut tok)?;
    }
    Ok(())
}

fn context_menu(a: &Rc<App>, x: ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
    if !b(&a.prefs.borrow().v, "menus") { return Ok(()); }
    unsafe fn items(c: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<Value>> {
        let mut n = 0u32;
        c.Count(&mut n)?;
        let mut out = vec![];
        for i in 0..n {
            let it = c.GetValueAtIndex(i)?;
            let mut k = COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND::default();
            it.Kind(&mut k)?;
            if k == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR { out.push(json!({"sep":true})); continue; }
            let mut id = 0i32;
            it.CommandId(&mut id)?;
            let kids = if k == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU { it.Children().ok().and_then(|c| items(&c).ok()) } else { None };
            out.push(json!({"id":id,"name":get(|p| it.Name(p)),"label":get(|p| it.Label(p)).replace('&', ""),"key":get(|p| it.ShortcutKeyDescription(p)),"on":flag(|p| it.IsEnabled(p)),"check":flag(|p| it.IsChecked(p)),"kids":kids}));
        }
        Ok(out)
    }
    unsafe {
        let list = items(&x.MenuItems()?)?;
        if list.is_empty() { return Ok(()); }
        let g = x.ContextMenuTarget()?;
        let mut kind = COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND::default();
        let _ = g.Kind(&mut kind);
        let about = json!({"link":get(|p| g.LinkUri(p)),"text":get(|p| g.SelectionText(p)).chars().take(400).collect::<String>(),"image": if kind == COREWEBVIEW2_CONTEXT_MENU_TARGET_KIND_IMAGE { get(|p| g.SourceUri(p)) } else { String::new() },"edit":flag(|p| g.IsEditable(p))});
        let mut p = POINT::default();
        x.Location(&mut p)?;
        x.SetHandled(true)?;
        let d = x.GetDeferral()?;
        let tok = a.id();
        a.menus.borrow_mut().insert(tok, (x, d));
        let (k, r) = (a.scale(), a.rect_of(&a.cur.borrow().clone()));
        a.say(json!({"t":"menu","token":tok,"about":about,"x":(p.x + r.left) as f64 / k,"y":(p.y + r.top) as f64 / k,"items":list}));
    }
    Ok(())
}

// ==================================================================== the window
extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = app(hwnd) else { return unsafe { DefWindowProcW(hwnd, msg, wp, lp) } };
    unsafe {
        match msg {
            WM_PUMP => { a.pump(); LRESULT(0) }
            face::WM_FRAME => { a.on_frame(); LRESULT(0) }
            face::WM_WAKE => { a.on_ui_timer(); LRESULT(0) }
            WM_KEYDOWN | WM_SYSKEYDOWN => { if let Some(k) = combo(wp.0 as u32) { if a.ui_key(&k) { return LRESULT(0); } } DefWindowProcW(hwnd, msg, wp, lp) }
            WM_CHAR => { a.ui_char(wp.0 as u16); LRESULT(0) }
            WM_IME_STARTCOMPOSITION => { a.ui_compose(); DefWindowProcW(hwnd, msg, wp, lp) }
            WM_SYSCOLORCHANGE | WM_THEMECHANGED => { a.say(json!({"t":"sysTheme"})); DefWindowProcW(hwnd, msg, wp, lp) }
            extra::WM_SAY => { let v = Box::from_raw(lp.0 as *mut Value); a.say(*v); LRESULT(0) }
            // picked from our menus in WacOS's menu bar
            WM_COMMAND if lp.0 == 0 && (wp.0 & 0xffff) >= mac::FIRST => { a.say(json!({"t":"menubarPick","i":(wp.0 & 0xffff) - mac::FIRST})); LRESULT(0) }
            // the room left by menu bars and docks changed: a maximised window fits itself in again
            WM_SETTINGCHANGE => {
                let r = DefWindowProcW(hwnd, msg, wp, lp);
                if lp.0 != 0 && PCWSTR(lp.0 as *const u16).to_string().is_ok_and(|s| s == "ImmersiveColorSet") { a.say(json!({"t":"sysTheme"})); }
                if wp.0 == SPI_SETWORKAREA.0 as usize && IsZoomed(hwnd).as_bool() { let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED); }
                r
            }
            addons::WM_EXT => { let l = Box::from_raw(lp.0 as *mut Vec<addons::Fetched>); a.fetched(*l); LRESULT(0) }
            // no title bar: the whole window is ours, but Windows still gives us snapping, shadow and rounded corners
            WM_NCCALCSIZE if wp.0 != 0 => {
                let p = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
                if IsZoomed(hwnd).as_bool() && !a.full.get() {
                    let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
                    if GetMonitorInfoW(MonitorFromRect(&p.rgrc[0], MONITOR_DEFAULTTONEAREST), &mut m).as_bool() { p.rgrc[0] = m.rcWork; }
                }
                LRESULT(0)
            }
            WM_NCHITTEST => {
                if a.full.get() || IsZoomed(hwnd).as_bool() { return LRESULT(HTCLIENT as isize); }
                let mut r = RECT::default();
                let _ = GetWindowRect(hwnd, &mut r);
                let (x, y) = ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32);
                let g = (5.0 * a.scale()) as i32;
                let (l, t, rr, bb) = (x < r.left + g, y < r.top + g, x >= r.right - g, y >= r.bottom - g);
                LRESULT(match (l, t, rr, bb) { (true, true, ..) => HTTOPLEFT, (_, true, true, _) => HTTOPRIGHT, (true, _, _, true) => HTBOTTOMLEFT, (_, _, true, true) => HTBOTTOMRIGHT, (true, ..) => HTLEFT, (_, true, ..) => HTTOP, (_, _, true, _) => HTRIGHT, (_, _, _, true) => HTBOTTOM, _ => HTCLIENT } as isize)
            }
            WM_NCACTIVATE => DefWindowProcW(hwnd, msg, wp, LPARAM(-1)),
            WM_ACTIVATE => { if let Some(st) = &a.stage { st.focus(wp.0 & 0xffff != 0); } a.say(json!({"t":"active","on":wp.0 & 0xffff != 0})); DefWindowProcW(hwnd, msg, wp, lp) }
            WM_ERASEBKGND => LRESULT(1),
            WM_SIZE => {
                // nothing to draw while minimised; wake everything when it comes back
                let min = wp.0 == SIZE_MINIMIZED as usize;
                if a.hidden.replace(min) != min {
                    if let Some(t) = a.current() { let _ = t.v.ctl.SetIsVisible(!min); lean(&t, min); } if min { for t in a.tabs.borrow().values() { lean(t, true); } }
                    for (id, _) in a.panes.borrow().iter() { if let Some(t) = a.tab(id) { let _ = t.v.ctl.SetIsVisible(!min); } }
                }
                a.close_pop();
                if min { a.on_rest(); return LRESULT(0); }
                a.resize();
                let max = IsZoomed(hwnd).as_bool();
                if a.was_max.replace(max) != max { a.say(json!({"t":"max","on":max})); }
                LRESULT(0)
            }
            WM_MOVE | WM_MOVING => {
                if let Some(t) = a.current() { let _ = t.v.ctl.NotifyParentWindowPositionChanged(); }
                if msg == WM_MOVING && lp.0 != 0 && a.keep_below(&mut *(lp.0 as *mut RECT)) { return LRESULT(1); }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                a.resize();
                LRESULT(0)
            }
            WM_GETMINMAXINFO => { let m = &mut *(lp.0 as *mut MINMAXINFO); let k = a.scale(); m.ptMinTrackSize = POINT { x: (480.0 * k) as i32, y: (340.0 * k) as i32 }; LRESULT(0) }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_MBUTTONDBLCLK | WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                a.mouse(msg, wp, lp);
                LRESULT(if matches!(msg, WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK) { 1 } else { 0 })
            }
            // the resize border still counts as touching the edge
            WM_NCMOUSEMOVE => {
                let mut p = POINT { x: (lp.0 & 0xffff) as i16 as i32, y: ((lp.0 >> 16) & 0xffff) as i16 as i32 };
                let _ = ScreenToClient(hwnd, &mut p);
                a.edges(p);
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: hwnd, dwHoverTime: 0 };
                let _ = TrackMouseEvent(&mut t);
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_MOUSELEAVE | WM_NCMOUSELEAVE => {
                if msg == WM_MOUSELEAVE { a.tracking.set(false); if !a.held.get() { a.leave(); } }
                let mut p = POINT::default();
                let _ = GetCursorPos(&mut p);
                let mut r = RECT::default();
                let _ = GetWindowRect(hwnd, &mut r);
                if !PtInRect(&r, p).as_bool() { if !a.edge.replace("").is_empty() { a.say(json!({"t":"edge","side":null})); } }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => { if HWND(lp.0 as *mut _) != hwnd { let ours = a.held.get() && a.grab.borrow().as_ref().is_some_and(|g| g.comp.is_none()); if ours { a.ui_lost(); } a.held.set(false); *a.grab.borrow_mut() = None; if a.gest.borrow_mut().take().is_some() { a.say(json!({"t":"gesture","end":true})); } } LRESULT(0) }
            WM_SETCURSOR if (lp.0 & 0xffff) as u32 == HTCLIENT => { if a.cursor() { LRESULT(1) } else { DefWindowProcW(hwnd, msg, wp, lp) } }
            WM_SETFOCUS => { a.focus(if a.focused.get() == Over::None { Over::Ui } else { a.focused.get() }); LRESULT(0) }
            WM_TIMER => {
                match wp.0 {
                    face::T_REST => a.on_rest(),
                    face::T_UI => { let _ = KillTimer(Some(hwnd), face::T_UI); a.on_ui_timer(); }
                    T_WEIGH => { let _ = KillTimer(Some(hwnd), T_WEIGH); a.weigh(); }
                    100 => { let _ = KillTimer(Some(hwnd), 100); a.hide_old(); }
                    101 => { let _ = KillTimer(Some(hwnd), 101); let c = a.cur.borrow().clone(); a.page_ready(&c); }
                    T_DOTBAR => {
                        let at = if !util::NOTHING { 0 } else { std::fs::metadata(util::roaming().join("DotBar").join("settings.json")).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0) };
                        if at != a.dotbar_at.get() && at != 0 { let (at, d) = util::dotbar(); if !d.is_null() { a.dotbar_at.set(at); a.say(json!({"t":"dotbar","data":d})); } }
                        a.wallpaper(false);
                        let l = if util::NOTHING { util::wothing() } else { mac::look() };
                        if l != *a.mac_look.borrow() { a.say(json!({"t":"mac","look":l})); *a.mac_look.borrow_mut() = l; }
                    }
                    T_JUMP => { let _ = KillTimer(Some(hwnd), T_JUMP); if let Err(e) = extra::jump_list() { util::log(&format!("dock menu: {e}")); } }
                    addons::T_POP => { let _ = KillTimer(Some(hwnd), addons::T_POP); a.pop_late(); }
                    T_BYE => { let _ = KillTimer(Some(hwnd), T_BYE); a.quit(); }
                    T_QUIT => { let _ = KillTimer(Some(hwnd), T_QUIT); let _ = DestroyWindow(hwnd); }
                    _ => {}
                }
                LRESULT(0)
            }
            // a link opened from another app, or a second launch
            WM_COPYDATA => {
                let c = &*(lp.0 as *const COPYDATASTRUCT);
                if c.dwData == 0x4E42 && !c.lpData.is_null() {
                    let t = String::from_utf8_lossy(std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize)).to_string();
                    launched(&a, &t.lines().filter(|u| !u.is_empty()).map(String::from).collect::<Vec<_>>());
                }
                LRESULT(1)
            }
            WM_CLOSE | WM_ENDSESSION => {
                a.save_place();
                if msg == WM_ENDSESSION { if wp.0 == 0 { return LRESULT(0); } CLOSING.with(|c| c.set(true)); }
                if a.quitting.get() { let _ = DestroyWindow(hwnd); return LRESULT(0); }
                a.say(json!({"t":"bye"}));
                SetTimer(Some(hwnd), T_BYE, 900, None);
                LRESULT(0)
            }
            WM_DESTROY => { wall::hold(hwnd.0 as isize, Default::default());
                let _ = RevokeDragDrop(hwnd);
                let tabs = a.tabs.take();
                for t in tabs.values() { let _ = t.v.ctl.Close(); }
                a.shut_pop();
                WINS.with(|w| w.borrow_mut().retain(|x| x.hwnd != hwnd));
                if windows_().is_empty() { PostQuitMessage(0); }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn fatal(text: &str) {
    util::log(text);
    let t = wide(text);
    unsafe { MessageBoxW(None, PCWSTR(t.as_ptr()), PCWSTR(wide(util::APP).as_ptr()), MB_ICONERROR | MB_OK); }
    std::process::exit(1);
}

/// The small Microsoft loader travels inside the exe, so there is only one file to keep.
type CreateEnv = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut core::ffi::c_void, *mut core::ffi::c_void) -> HRESULT;
fn loader() -> Option<CreateEnv> {
    const DLL: &[u8] = include_bytes!("../res/WebView2Loader.dll");
    let p = util::local().join("WebView2Loader.dll");
    if std::fs::read(&p).map(|b| b != DLL).unwrap_or(true) { let _ = std::fs::write(&p, DLL); }
    let w = wide(&p.to_string_lossy());
    unsafe {
        let h = LoadLibraryW(PCWSTR(w.as_ptr())).ok()?;
        GetProcAddress(h, s!("CreateCoreWebView2EnvironmentWithOptions")).map(|f| std::mem::transmute::<_, CreateEnv>(f))
    }
}

fn start_engine(a: &Rc<App>) -> Result<()> {
    let Some(create) = loader() else { fatal("WebView2Loader.dll couldn't be loaded."); return Ok(()) };
    let opt = CoreWebView2EnvironmentOptions::default();
    unsafe {
        opt.set_are_browser_extensions_enabled(true);
        let mut args = engine_args(&util::load("settings"));
        if let Some(x) = std::env::var_os("NB_ARGS") { args.push_str(&x.to_string_lossy()); }
        if !args.trim().is_empty() { opt.set_additional_browser_arguments(args.trim().to_string()); }
        let opt: ICoreWebView2EnvironmentOptions = opt.into();
        let dir = wide(&util::local().join("Profile").to_string_lossy());
        let rt = std::env::var_os("NB_RUNTIME").map(|r| wide(&r.to_string_lossy()));
        let me = a.clone();
        let h = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, env| {
            match r.and_then(|_| env.ok_or(Error::from(E_FAIL))) {
                Ok(env) => { let _ = &me; let l = windows_(); for w in &l { *w.env.borrow_mut() = Some(env.clone()); } for w in &l { engine_ready(w); } }
                Err(e) => fatal(&format!("Microsoft Edge WebView2 didn't start.\n\n{e}")),
            }
            Ok(())
        }));
        let hr = create(rt.as_ref().map_or(PCWSTR::null(), |r| PCWSTR(r.as_ptr())), PCWSTR(dir.as_ptr()), opt.as_raw(), h.as_raw());
        if hr.is_err() { fatal(&format!("Microsoft Edge WebView2 isn't installed, or didn't start ({hr}).\n\nIt normally comes with Windows 11. You can get it from Microsoft by searching for \"WebView2 Runtime\".")); }
    }
    Ok(())
}

/// Settings that belong to the engine itself and only count when it starts.
fn engine_args(set: &Value) -> String {
    let mut a = String::new();
    match s(set, "autoplay") { "block" => a.push_str(" --autoplay-policy=document-user-activation-required"), "allow" => a.push_str(" --autoplay-policy=no-user-gesture-required"), _ => {} }
    // pages of the same site share a process; the least also does without the spare one that waits for the next site
    match s(set, "memory") { "speed" => {} "least" => a.push_str(" --process-per-site --disable-features=SpareRendererForSitePerProcess"), _ => a.push_str(" --process-per-site") }
    // how much of a video is kept loaded: 150 MB unless told otherwise, which is most of what a long one adds to a page
    match s(set, "memory") { "speed" => {} "least" => a.push_str(" --mse-video-buffer-size-limit-mb=30 --mse-audio-buffer-size-limit-mb=4"), _ => a.push_str(" --mse-video-buffer-size-limit-mb=60") }
    if set.get("gpu") == Some(&Value::Bool(false)) { a.push_str(" --disable-gpu"); }
    // video planes of their own can flicker over a wallpaper that moves; without them videos go the same way as everything else
    if match s(set, "videoPath") { "plain" => true, "normal" => false, _ => wall::about() } { a.push_str(" --disable-direct-composition-video-overlays"); }
    // a wallpaper that is a video itself keeps the card's video reader busy. On the one PC where both glitched, only the run with the processor reading was clean
    if match s(set, "videoRead") { "cpu" => true, "gpu" => false, _ => wall::about() } { a.push_str(" --disable-accelerated-video-decode"); }
    if set.get("smooth") == Some(&Value::Bool(false)) { a.push_str(" --disable-smooth-scrolling"); }
    let proxy = s(set, "proxy");
    if !proxy.is_empty() && proxy.chars().all(|c| c.is_ascii_alphanumeric() || ":/.-_[]".contains(c)) { a.push_str(&format!(" --proxy-server={proxy}")); }
    a
}
/// Tell the engine that a page is out of sight, so it lets go of what it only keeps for speed. A page with sound is left alone.
fn lean(t: &Tab, on: bool) { if t.lean.get() == on { return; } unsafe { if on && t.v.web.cast::<ICoreWebView2_8>().is_ok_and(|w| flag(|p| w.IsDocumentPlayingAudio(p))) { return; } if let Ok(w) = t.v.web.cast::<ICoreWebView2_19>() { if w.SetMemoryUsageTargetLevel(if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL }).is_ok() { t.lean.set(on); } } } }
fn to_f(r: RECT) -> [f32; 4] { [r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32] }
fn file_url(p: &str) -> String { format!("file:///{}", p.trim_start_matches(r"\\?\").replace('\\', "/").replace('%', "%25").replace(' ', "%20").replace('#', "%23")) }

/// A link from another app, a second launch, or a pick from the Dock's menu.
fn launched(a: &Rc<App>, list: &[String]) {
    let has = |f: &str| list.iter().any(|x| x == f);
    let urls: Vec<String> = list.iter().filter(|x| !x.starts_with("--")).cloned().collect();
    if has("--private") { let _ = open_window(String::new(), true, urls, Value::Null, Some(a)); return; }
    if has("--new-window") { let _ = open_window(String::new(), false, urls, Value::Null, Some(a)); return; }
    // links from outside never land in a private window
    let w = if a.private { windows_().into_iter().rev().find(|w| !w.private) } else { Some(a.clone()) };
    let Some(w) = w else { let _ = open_window(String::new(), false, urls, Value::Null, Some(a)); return };
    for u in &urls { w.say(json!({"t":"open","url":u})); }
    if has("--new-tab") { w.say(json!({"t":"run","id":"newTab"})); }
    unsafe { if IsIconic(w.hwnd).as_bool() { let _ = ShowWindow(w.hwnd, SW_RESTORE); } let _ = SetForegroundWindow(w.hwnd); }
}

/// Open a window. `file` is where its tabs are kept; empty picks a free one, and private windows have none.
fn open_window(file: String, private: bool, urls: Vec<String>, seed: Value, from: Option<&Rc<App>>) -> Result<Rc<App>> {
    unsafe {
        let used: Vec<String> = windows_().iter().map(|w| w.file.clone()).collect();
        let file = if private { String::new() } else if !file.is_empty() { file } else { (1u32..).map(|i| if i == 1 { "data".to_string() } else { format!("data-{i}") }).find(|f| !used.contains(f)).unwrap() };
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        // where the window was last time, or centred at 80% of the screen; a further window steps down a little
        let saved = util::load("window");
        let mut wa = RECT::default();
        let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut wa as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        let (ww, wh) = ((wa.right - wa.left) * 4 / 5, (wa.bottom - wa.top) * 86 / 100);
        let mut r = RECT { left: wa.left + (wa.right - wa.left - ww) / 2, top: wa.top + (wa.bottom - wa.top - wh) / 2, right: 0, bottom: 0 };
        (r.right, r.bottom) = (r.left + ww, r.top + wh);
        if n(&saved, "w") > 300.0 {
            let q = RECT { left: n(&saved, "x") as i32, top: n(&saved, "y") as i32, right: (n(&saved, "x") + n(&saved, "w")) as i32, bottom: (n(&saved, "y") + n(&saved, "h")) as i32 };
            if !MonitorFromRect(&q, MONITOR_DEFAULTTONULL).is_invalid() { r = q; }
        }
        let max = b(&saved, "max") && from.is_none();
        if let Some(f) = from { if !IsZoomed(f.hwnd).as_bool() && !IsIconic(f.hwnd).as_bool() && !f.full.get() { let _ = GetWindowRect(f.hwnd, &mut r); } }
        if !windows_().is_empty() { let d = 28 * windows_().len().min(6) as i32; if r.right + d < wa.right + 200 && r.bottom + d < wa.bottom + 120 { r = RECT { left: r.left + d, top: r.top + d, right: r.right + d, bottom: r.bottom + d }; } }
        // never with its buttons under a menu bar at the top of the screen
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() && r.top < mi.rcWork.top { let d = mi.rcWork.top - r.top; r.top += d; r.bottom = (r.bottom + d).min(mi.rcWork.bottom.max(r.top + 340)); }
        let make = |ex: WINDOW_EX_STYLE| CreateWindowExW(ex, class(), PCWSTR(wide(util::APP).as_ptr()), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, Some(inst), None);
        let hwnd = make(WS_EX_NOREDIRECTIONBITMAP)?;
        let st;
        {
            match stage::Stage::new(hwnd) {
                Ok(x) => st = Some(x),
                Err(e) => { util::log(&format!("composition isn't available: {e}")); let _ = DestroyWindow(hwnd); return Err(e); }
            }
        }
        // placement uses its own coordinates, so restore it the same way it was read
        if n(&saved, "w") > 300.0 && from.is_none() && windows_().is_empty() {
            let q = RECT { left: r.left - (wa.left - mi.rcMonitor.left), top: r.top - (wa.top - mi.rcMonitor.top), right: r.right - (wa.left - mi.rcMonitor.left), bottom: r.bottom - (wa.top - mi.rcMonitor.top) };
            let raw = RECT { left: n(&saved, "x") as i32, top: n(&saved, "y") as i32, right: (n(&saved, "x") + n(&saved, "w")) as i32, bottom: (n(&saved, "y") + n(&saved, "h")) as i32 };
            // all of it on the screen, whatever moved it off
            let (ww, wh) = (mi.rcWork.right - mi.rcWork.left, mi.rcWork.bottom - mi.rcWork.top); let raw = fit(raw, mi.rcMonitor.left, mi.rcMonitor.top, ww, wh); let q = fit(q, mi.rcMonitor.left, mi.rcMonitor.top, ww, wh);
            // saved numbers are already in those coordinates; only a corrected position needs the shift
            let w = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, showCmd: SW_HIDE.0 as u32, rcNormalPosition: if MonitorFromRect(&raw, MONITOR_DEFAULTTONULL).is_invalid() { q } else { raw }, ..Default::default() };
            let _ = SetWindowPlacement(hwnd, &w);
            let mut now = RECT::default();
            let _ = GetWindowRect(hwnd, &mut now);
            if now.top < mi.rcWork.top { let _ = SetWindowPos(hwnd, None, now.left, mi.rcWork.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); }
        }
        let env = windows_().iter().find_map(|w| w.env.borrow().clone());
        let first = windows_().is_empty();
        let a = Rc::new(App {
            hwnd, file, private, panes: Default::default(), side: Default::default(), pane_radius: Cell::new(0.0), asks: Default::default(), menus_mac: Default::default(), mac_look: Default::default(), seed: RefCell::new(seed),
            stage: st, env: RefCell::new(env.clone()), face: face::Face::new(hwnd)?, early: Default::default(), detour: Default::default(), tabs: Default::default(), cur: Default::default(), pending_show: Default::default(), bounds: Cell::new([4.0, 4.0, 800.0, 600.0]),
            grab: Default::default(), focus_on: Default::default(), gest: Default::default(), dialogs: Default::default(), wall_at: Cell::new(0), keys: Default::default(), prefs: RefCell::new(Prefs { v: json!({"bg":"#141414","dark":true,"menus":true}) }), zen: Default::default(), looks: Default::default(), find_opt: Default::default(), menus: Default::default(), downloads: Default::default(), exts: Default::default(), packs: Default::default(), busy: Default::default(), pop: Default::default(),
            next: Cell::new(0), over: Cell::new(Over::None), held: Cell::new(false), focused: Cell::new(Over::Ui), tracking: Cell::new(false), edge: Cell::new(""), full: Cell::new(false), page_full: Cell::new(false), normal: Default::default(), dotbar_at: Cell::new(0), urls: RefCell::new(urls), quitting: Cell::new(false), was_max: Cell::new(false), hidden: Cell::new(false),
        });
        WINS.with(|x| x.borrow_mut().push(a.clone()));
        a.look();
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as *const _, 4);
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
        dragdrop::register(hwnd);
        // the engine starts on its own while the window is being drawn
        if env.is_none() && first { start_engine(&a)?; }
        a.hidden.set(true);
        a.hello();
        a.hidden.set(false);
        a.resize();
        let _ = ShowWindow(hwnd, if max && first { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL });
        if first { util::log(&format!("window shown and drawn {} ms after the start", since())); }
        SetTimer(Some(hwnd), T_DOTBAR, 2500, None);
        if first { SetTimer(Some(hwnd), T_JUMP, 4000, None); }
        Ok(a)
    }
}

/// A window that fits a screen of this size: moved back onto it, and only made smaller if it is too large.
fn fit(r: RECT, x: i32, y: i32, w: i32, h: i32) -> RECT {
    if w < 300 || h < 300 { return r; }
    let (rw, rh) = ((r.right - r.left).min(w), (r.bottom - r.top).min(h)); let l = r.left.clamp(x - 8, (x + w - rw + 8).max(x - 8)); let t = r.top.clamp(y, y + h - rh);
    RECT { left: l, top: t, right: l + rw, bottom: t + rh }
}

/// When the program started, for the log.
fn since() -> u128 { static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); T.get_or_init(std::time::Instant::now).elapsed().as_millis() }

fn main() {
    since();
    std::panic::set_hook(Box::new(|i| util::log(&format!("crash: {i}"))));
    // every link or file we were started with
    let list: Vec<String> = std::env::args().skip(1).map(|a| if !a.starts_with("--") && std::path::Path::new(&a).is_file() { file_url(&std::fs::canonicalize(&a).unwrap_or(a.clone().into()).to_string_lossy()) } else { a }).collect();
    let urls: Vec<String> = list.iter().filter(|a| !a.starts_with("--")).cloned().collect();
    unsafe {
        // one browser: a second launch hands its links to the first
        let mut mutex = CreateMutexW(None, false, single());
        let mut taken = GetLastError() == ERROR_ALREADY_EXISTS;
        if list.iter().any(|a| a == "--restart") {
            for _ in 0..60 { if !taken { break; } if let Ok(m) = &mutex { let _ = CloseHandle(*m); } std::thread::sleep(std::time::Duration::from_millis(200)); mutex = CreateMutexW(None, false, single()); taken = GetLastError() == ERROR_ALREADY_EXISTS; }
        }
        if taken {
            for _ in 0..30 {
                if let Ok(h) = FindWindowW(class(), None) {
                    let t = list.join("\n");
                    let c = COPYDATASTRUCT { dwData: 0x4E42, cbData: t.len() as u32, lpData: t.as_ptr() as *mut _ };
                    let mut pid = 0u32;
                    GetWindowThreadProcessId(h, Some(&mut pid));
                    let _ = AllowSetForegroundWindow(pid);
                    SendMessageW(h, WM_COPYDATA, Some(WPARAM(0)), Some(LPARAM(&c as *const _ as isize)));
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = OleInitialize(None);
        dragdrop::keep_clicks();
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide(&format!("Mon4rch.{}", util::ID)).as_ptr()));
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
        let icon = LoadIconW(Some(inst), PCWSTR(1 as *const u16)).unwrap_or_default();
        let wc = WNDCLASSEXW { cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: inst, hIcon: icon, hIconSm: icon, hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(), lpszClassName: class(), ..Default::default() };
        RegisterClassExW(&wc);

        movein::move_in(); wall::mend();
        // before 1.3 bookmarks lived in the same file as the tabs
        if !util::exists("bookmarks") { if let Some(l) = util::load("data").get("bookmarks").filter(|l| l.as_array().is_some_and(|a| !a.is_empty())) { util::save("bookmarks", &l.to_string()); } }
        let set = util::load("settings");
        // WacOS's Quit (and a crash) ends the browser on the spot; what should be gone on exit goes now instead
        if util::exists("running") && b(&set, "clearOnExit") { util::forget("history"); util::save("wipe", "true"); }
        util::save("running", "true");
        let private = list.iter().any(|a| a == "--private");
        let keep = set.get("restore") != Some(&Value::Bool(false));
        let mut files = sessions();
        if !keep { for f in files.iter().skip(1) { util::forget(f); } files.truncate(1); }
        let first = if private { open_window(String::new(), true, urls, Value::Null, None) } else { open_window(files.first().cloned().unwrap_or_default(), false, urls, Value::Null, None) };
        match first { Err(e) => return fatal(&format!("The window couldn't be created.\n\n{e}")), Ok(_) => if !private { for f in files.iter().skip(1) { let _ = open_window(f.clone(), false, vec![], Value::Null, None); } } }

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        OleUninitialize();
    }
}

#[cfg(test)]
mod place {
    use super::*;
    #[test]
    fn windows_come_back_onto_the_screen() {
        let f = |l, t, w, h| { let r = fit(RECT { left: l, top: t, right: l + w, bottom: t + h }, 0, 0, 1920, 1035); (r.left, r.top, r.right - r.left, r.bottom - r.top) };
        assert_eq!(f(678, 237, 1849, 981), (79, 54, 1849, 981)); assert_eq!(f(236, 113, 1536, 890), (236, 113, 1536, 890));
        assert_eq!(f(-900, -50, 1000, 700), (-8, 0, 1000, 700)); assert_eq!(f(10, 10, 4000, 3000), (8, 0, 1920, 1035));
    }
}

#[cfg(test)] mod engine_tests { use super::*;
    #[test] fn who_reads_videos_can_be_chosen() { let has = |v: Value| engine_args(&v).contains("--disable-accelerated-video-decode"); assert!(has(json!({"videoRead":"cpu"}))); assert!(!has(json!({"videoRead":"gpu"}))); assert!(engine_args(&json!({"memory":"balanced"})).contains("--mse-video-buffer-size-limit-mb=60")); assert!(!engine_args(&json!({"memory":"speed"})).contains("mse-video")); }
}
