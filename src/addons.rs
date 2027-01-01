//! Extensions: adding, updating and removing them, and showing their pop-ups.
//! Extensions live in the profile the tabs use. The interface has a profile of its own, so no extension can reach it.
use super::*;
use crate::crx;

/// One view stays around for extensions: it keeps the tabs' profile at hand and shows one pop-up at a time.
pub struct Pop { v: View, id: RefCell<String>, at: Cell<[f64; 2]>, size: Cell<[f64; 2]>, up: Cell<bool>, rect: Cell<RECT> }
pub struct Fetched { id: String, update: bool, got: std::result::Result<(PathBuf, Value), String> }
pub const WM_EXT: u32 = WM_APP + 3;
pub const T_POP: usize = 4;
const POP_JS: &str = include_str!("../page/pop.js");
const STORE_JS: &str = include_str!("../page/store.js");
const STORE_HOST: &str = "chromewebstore.google.com";
/// the link behind our button on store pages; it is caught before it goes anywhere
const ADD: &str = "https://nothing-browser.invalid/add/";

fn records() -> Value { let v = util::load("extensions"); if v.is_object() { v } else { json!({}) } }
fn keep(v: &Value) { util::save("extensions", &v.to_string()); }

pub fn start(a: &Rc<App>) {
    let r = records();
    let first = windows_().iter().position(|w| w.hwnd == a.hwnd) == Some(0);
    if first { crx::tidy(&r.as_object().unwrap().values().map(|x| PathBuf::from(s(x, "dir"))).collect::<Vec<_>>()); }
    let me = a.clone();
    let made = make_view(a, Kind::Normal, move |v| {
        let go = || -> Result<()> {
            let mut v = v?;
            let layer = match &me.stage { Some(s) => Some(s.popup()?), None => None };
            plug(&me, &mut v, layer)?;
            basics(&v.web, false)?;
            unsafe {
                v.web.Settings()?.SetIsWebMessageEnabled(true)?;
                if let Ok(x) = v.web.Settings()?.cast::<ICoreWebView2Settings>() { x.SetIsStatusBarEnabled(false)?; }
                let _ = v.ctl.SetIsVisible(false);
                let js = wide(POP_JS);
                v.web.AddScriptToExecuteOnDocumentCreated(PCWSTR(js.as_ptr()), None)?;
                let mut tok = 0i64;
                let m = me.clone();
                v.web.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_, x| {
                    let Some(x) = x else { return Ok(()) };
                    let (from, j) = (get(|p| x.Source(p)), get(|p| x.WebMessageAsJson(p)));
                    if let Ok(v) = serde_json::from_str::<Value>(&j) { m.pop_says(&from, &v); }
                    Ok(())
                })), &mut tok)?;
                let m = me.clone();
                v.web.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, x| {
                    let Some(x) = x else { return Ok(()) };
                    let u = get(|p| x.Uri(p));
                    // links leave the pop-up and open as tabs
                    if u != "about:blank" && !m.own_page(&u) { x.SetCancel(true)?; m.pop_link(&u); }
                    Ok(())
                })), &mut tok)?;
                let m = me.clone();
                v.web.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(move |_, x| { if let Some(x) = x { x.SetHandled(true)?; m.pop_link(&get(|p| x.Uri(p))); } Ok(()) })), &mut tok)?;
                let m = me.clone();
                v.web.add_WindowCloseRequested(&WindowCloseRequestedEventHandler::create(Box::new(move |_, _| { m.close_pop(); Ok(()) })), &mut tok)?;
                let m = me.clone();
                v.ctl.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, x| {
                    let Some(x) = x else { return Ok(()) };
                    let (mut k, mut vk) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0u32);
                    x.KeyEventKind(&mut k)?;
                    x.VirtualKey(&mut vk)?;
                    if k == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN && vk == VK_ESCAPE.0 as u32 { x.SetHandled(true)?; m.close_pop(); m.focus(Over::Page); }
                    Ok(())
                })), &mut tok)?;
                if let Ok(w4) = v.web.cast::<ICoreWebView2_4>() { let m = me.clone(); w4.add_DownloadStarting(&DownloadStartingEventHandler::create(Box::new(move |_, x| { if let Some(x) = x { download(&m, x)?; } Ok(()) })), &mut tok)?; }
                let _ = v.web.Navigate(w!("about:blank"));
            }
            *me.pop.borrow_mut() = Some(Rc::new(Pop { v, id: Default::default(), at: Default::default(), size: Default::default(), up: Cell::new(false), rect: Default::default() }));
            me.list_own();
            if first {
                // extensions that came along from the other browser are new to this engine
                if util::exists("readd") { util::forget("readd"); if let Some(o) = records().as_object() { for (k, r) in o { let d = PathBuf::from(s(r, "dir")); if !k.starts_with('_') && d.is_dir() { me.add_ext(d, b(r, "store"), true); } } } }
                me.check_updates(false);
                // left over from a session that ended before it could clear up after itself
                if util::exists("wipe") { me.clear("all", || util::forget("wipe")); }
            }
            Ok(())
        };
        if let Err(e) = go() { util::log(&format!("extensions: {e}")); }
    });
    if let Err(e) = made { util::log(&format!("extensions: {e}")); }
}

impl Pop { pub fn web(&self) -> ICoreWebView2 { self.v.web.clone() } }
impl App {
    /// the profile the tabs use (not the interface's)
    pub fn profile(&self) -> Option<ICoreWebView2Profile> { let w = self.pop.borrow().as_ref()?.v.web.clone(); unsafe { w.cast::<ICoreWebView2_13>().ok()?.Profile().ok() } }
    fn engine(&self) -> String { self.env.borrow().as_ref().map(|e| get(|p| unsafe { e.BrowserVersionString(p) })).unwrap_or_default().split(' ').next().unwrap_or("").to_string() }

    /// Something changed: every window looks again.
    pub fn list_exts(self: &Rc<Self>) { for w in windows_() { w.list_own(); } }
    fn list_own(self: &Rc<Self>) {
        let Some(p) = self.profile().and_then(|p| p.cast::<ICoreWebView2Profile7>().ok()) else { return };
        let me = self.clone();
        unsafe {
            let _ = p.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |_, list| {
                let Some(l) = list else { return Ok(()) };
                let mut c = 0u32;
                l.Count(&mut c)?;
                let (mut out, rec) = (vec![], records());
                me.exts.borrow_mut().clear();
                for i in 0..c {
                    let e = l.GetValueAtIndex(i)?;
                    let (id, name) = (get(|p| e.Id(p)), get(|p| e.Name(p)));
                    if matches!(name.as_str(), "Microsoft Clipboard Extension" | "Microsoft Edge PDF Viewer") { continue; } // part of WebView2
                    let r = rec.get(&id).cloned().unwrap_or(Value::Null);
                    let mut x = crx::info(std::path::Path::new(s(&r, "dir")));
                    if !x.is_object() { x = json!({}); }
                    x["id"] = id.clone().into(); x["name"] = name.into(); x["on"] = flag(|p| e.IsEnabled(p)).into(); x["store"] = b(&r, "store").into(); x["newer"] = me.packs.borrow().contains_key(&id).into();
                    out.push(x);
                    me.exts.borrow_mut().insert(id, e);
                }
                util::trace(|| format!("extensions: {}", out.iter().map(|x| format!("{} {} {}", s(x, "id"), s(x, "name"), s(x, "version"))).collect::<Vec<_>>().join(", ")));
                me.say(json!({"t":"exts","list":out}));
                let all: Vec<_> = me.tabs.borrow().values().cloned().collect();
                for t in all { me.store_page(&t); }
                Ok(())
            })));
        }
    }
    pub fn ext(self: &Rc<Self>, m: &Value) {
        let id = s(m, "id").to_string();
        let e = self.exts.borrow().get(&id).cloned();
        match s(m, "op") {
            "get" => self.fetch_ext(&id, false),
            "yes" => { let p = self.packs.borrow_mut().remove(&id); if let Some((dir, _)) = p { self.add_ext(dir, true, false); } }
            "no" => { let p = self.packs.borrow_mut().remove(&id); if let Some((dir, _)) = p { if !b(m, "keep") { let _ = std::fs::remove_dir_all(dir); } else { self.packs.borrow_mut().insert(id, (dir, Value::Null)); } } }
            "ask" => { let p = self.packs.borrow().get(&id).cloned(); if let Some((dir, _)) = p { self.ask(&id, &crx::info(&dir), true); } }
            "folder" => if let Some(d) = util::pick_folder(self.hwnd) {
                if crx::manifest(std::path::Path::new(&d)).is_none() { return self.say(json!({"t":"say","text":"There's no extension in that folder"})); }
                self.add_ext(PathBuf::from(d), false, false);
            },
            "on" => if let Some(e) = e { let me = self.clone(); self.close_pop(); unsafe { let _ = e.Enable(b(m, "on"), &BrowserExtensionEnableCompletedHandler::create(Box::new(move |_| { me.list_exts(); Ok(()) }))); } },
            "remove" => if let Some(e) = e {
                let me = self.clone();
                self.close_pop();
                unsafe { let _ = e.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(move |r| {
                    if r.is_ok() {
                        let mut all = records();
                        let old = all.as_object_mut().and_then(|o| o.remove(&id));
                        keep(&all);
                        me.packs.borrow_mut().remove(&id);
                        if old.is_some_and(|o| b(&o, "store")) { let _ = std::fs::remove_dir_all(crx::home().join(&id)); }
                    } else { me.say(json!({"t":"say","text":"It couldn't be removed"})); }
                    me.list_exts();
                    Ok(())
                }))); }
            },
            "update" => self.check_updates(true),
            "open" => self.open_pop(&id, s(m, "page"), n(m, "x"), n(m, "y")),
            "close" => self.close_pop(),
            _ => {}
        }
    }
    fn fetch_ext(self: &Rc<Self>, id: &str, update: bool) {
        if !crx::valid_id(id) { return; }
        if !update && self.exts.borrow().contains_key(id) { return self.say(json!({"t":"say","text":"You already have that one"})); }
        if !self.busy.borrow_mut().insert(id.to_string()) { return; }
        if !update { self.say(json!({"t":"extBusy","id":id})); }
        let (id, v, h) = (id.to_string(), self.engine(), self.hwnd.0 as isize);
        std::thread::spawn(move || { let got = crx::fetch(&id, &v); post(h, vec![Fetched { id, update, got }]); });
    }
    /// A download finished (on its own thread) and is handed over to the window.
    pub fn fetched(self: &Rc<Self>, list: Vec<Fetched>) {
        for f in list {
            self.busy.borrow_mut().remove(&f.id);
            match f.got {
                Err(e) => { util::log(&format!("extension {}: {e}", f.id)); if !f.update { self.say(json!({"t":"extFail","id":f.id,"text":e})); } }
                Ok((dir, info)) if f.update => {
                    let old = crx::info(std::path::Path::new(s(records().get(&f.id).unwrap_or(&Value::Null), "dir")));
                    // an update that asks for more waits for a yes
                    if crx::wants_more(&old, &info) { self.packs.borrow_mut().insert(f.id, (dir, info)); self.list_exts(); } else { self.add_ext(dir, true, true); }
                }
                Ok((dir, info)) => { self.ask(&f.id, &info, false); self.packs.borrow_mut().insert(f.id, (dir, info)); }
            }
        }
    }
    fn ask(&self, id: &str, info: &Value, update: bool) { let mut v = info.clone(); v["t"] = "extAsk".into(); v["id"] = id.into(); v["update"] = update.into(); self.say(v); }
    fn add_ext(self: &Rc<Self>, dir: PathBuf, store: bool, quiet: bool) {
        let Some(p) = self.profile().and_then(|p| p.cast::<ICoreWebView2Profile7>().ok()) else { return };
        let (d, me) = (wide(&dir.to_string_lossy()), self.clone());
        unsafe {
            let _ = p.AddBrowserExtension(PCWSTR(d.as_ptr()), &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |r, e| {
                match (&r, e) {
                    (Ok(_), Some(e)) => {
                        let (id, name) = (get(|p| e.Id(p)), get(|p| e.Name(p)));
                        let mut all = records();
                        all[&id] = json!({"dir":dir.to_string_lossy(),"store":store});
                        keep(&all);
                        util::log(&format!("extension added: {name} {id}"));
                        if !quiet { me.say(json!({"t":"extDone","id":id,"name":name})); }
                    }
                    _ => { util::log(&format!("extension {}: {r:?}", dir.display())); if store { let _ = std::fs::remove_dir_all(&dir); } if !quiet { me.say(json!({"t":"extFail","id":"","text":"This one doesn't work in this browser"})); } }
                }
                me.list_exts();
                Ok(())
            })));
        }
    }
    /// Once a day, look for new versions of the extensions that came from the store.
    fn check_updates(self: &Rc<Self>, now: bool) {
        let day = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 3600).unwrap_or(0);
        let mut all = records();
        let have: Vec<(String, String)> = all.as_object().unwrap().iter().filter(|(_, x)| b(x, "store")).map(|(k, x)| (k.clone(), s(&crx::info(std::path::Path::new(s(x, "dir"))), "version").to_string())).collect();
        if have.is_empty() || (!now && all["_at"]["h"].as_u64().is_some_and(|h| day < h + 24)) { if now { self.say(json!({"t":"say","text":"Nothing to update"})); } return; }
        all["_at"] = json!({"h":day});
        keep(&all);
        let (v, h) = (self.engine(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let got: Vec<Fetched> = have.into_iter().filter(|(id, ver)| crx::newer(id, ver, &v).is_some()).map(|(id, _)| { let got = crx::fetch(&id, &v); Fetched { id, update: true, got } }).collect();
            post(h, got);
        });
    }

    // ---------------------------------------------------------------- the button on store pages
    /// Is this our own link? Only a real click on a page of the store counts.
    pub(crate) fn store_link(self: &Rc<Self>, t: &Tab, url: &str, clicked: bool) -> bool {
        let Some(id) = url.strip_prefix(ADD) else { return false };
        if clicked && *t.host.borrow() == STORE_HOST { self.fetch_ext(id, false); }
        true
    }
    pub(crate) fn store_page(&self, t: &Tab) {
        if *t.host.borrow() != STORE_HOST { return; }
        let have: Vec<String> = self.exts.borrow().keys().cloned().collect();
        let js = wide(&format!("{}({})", STORE_JS.trim(), json!({"have":have,"add":ADD,"app":crate::util::APP})));
        unsafe { let _ = t.v.web.ExecuteScript(PCWSTR(js.as_ptr()), None); }
    }

    // ---------------------------------------------------------------- pop-ups
    fn own_page(&self, url: &str) -> bool { let p = self.pop.borrow(); p.as_ref().is_some_and(|p| { let id = p.id.borrow(); !id.is_empty() && url.starts_with(&format!("chrome-extension://{id}/")) }) }
    fn open_pop(&self, id: &str, page: &str, x: f64, y: f64) {
        let Some(p) = self.pop.borrow().clone() else { return };
        if page.is_empty() || page.contains("..") || !self.exts.borrow().contains_key(id) { return; }
        let url = format!("chrome-extension://{id}/{page}");
        if self.stage.is_none() { return self.say(json!({"t":"open","url":url})); }
        self.close_pop();
        *p.id.borrow_mut() = id.to_string();
        p.at.set([x, y]);
        p.size.set([0.0, 0.0]);
        let k = self.scale();
        unsafe {
            let _ = p.v.ctl.SetBounds(RECT { left: 0, top: 0, right: (400.0 * k) as i32, bottom: (600.0 * k) as i32 });
            let _ = p.v.ctl.SetIsVisible(true);
            let w = wide(&url);
            let _ = p.v.web.Navigate(PCWSTR(w.as_ptr()));
            SetTimer(Some(self.hwnd), T_POP, 1500, None);
        }
    }
    /// a pop-up that never said how big it is still has to show up
    pub fn pop_late(&self) { let Some(p) = self.pop.borrow().clone() else { return }; if !p.up.get() && !p.id.borrow().is_empty() { self.size_pop(&p, 380.0, 520.0); } }
    fn size_pop(&self, p: &Rc<Pop>, w: f64, h: f64) {
        let (k, c) = (self.scale(), self.client());
        let (cw, ch) = (c.right as f64 / k, c.bottom as f64 / k);
        let (w, h) = (w.clamp(60.0, 800f64.min(cw - 16.0)), h.clamp(30.0, 600f64.min(ch - 16.0)));
        if p.up.get() && p.size.get() == [w, h] { return; }
        p.size.set([w, h]);
        let a = p.at.get();
        let (x, y) = (a[0].min(cw - w - 8.0).max(8.0), a[1].min(ch - h - 8.0).max(8.0));
        let r = |v: f64| (v * k).round() as i32;
        let q = RECT { left: r(x), top: r(y), right: r(x) + r(w), bottom: r(y) + r(h) };
        p.rect.set(q);
        unsafe { let _ = p.v.ctl.SetBounds(RECT { left: 0, top: 0, right: q.right - q.left, bottom: q.bottom - q.top }); KillTimer(Some(self.hwnd), T_POP).ok(); }
        let first = !p.up.replace(true);
        if let (Some(s), Some(v)) = (&self.stage, &p.v.vis) { let _ = s.show_popup(v, [q.left as f32, q.top as f32, (q.right - q.left) as f32, (q.bottom - q.top) as f32], 12.0 * k as f32, first); }
        self.say(json!({"t":"pop","id":*p.id.borrow(),"x":x,"y":y,"w":w,"h":h}));
        if first { self.focus(Over::Pop); }
    }
    pub fn close_pop(&self) {
        let Some(p) = self.pop.borrow().clone() else { return };
        if p.id.borrow().is_empty() { return; }
        let id = std::mem::take(&mut *p.id.borrow_mut());
        p.up.set(false);
        if self.over.get() == Over::Pop { self.over.set(Over::None); }
        if let (Some(s), Some(v)) = (&self.stage, &p.v.vis) { s.hide_popup(v); }
        unsafe { let _ = KillTimer(Some(self.hwnd), T_POP); let _ = p.v.web.Navigate(w!("about:blank")); let _ = p.v.ctl.SetIsVisible(false); }
        self.say(json!({"t":"pop","id":id,"gone":true}));
    }
    pub fn over_pop(&self, p: POINT) -> bool { self.pop.borrow().as_ref().is_some_and(|x| x.up.get() && unsafe { PtInRect(&x.rect.get(), p) }.as_bool()) }
    pub fn pop_view(&self) -> Option<(ICoreWebView2Controller, ICoreWebView2CompositionController, POINT)> { let p = self.pop.borrow().clone()?; let r = p.rect.get(); Some((p.v.ctl.clone(), p.v.comp.clone()?, POINT { x: r.left, y: r.top })) }
    pub fn shut_pop(&self) { if let Some(p) = self.pop.take() { unsafe { let _ = p.v.ctl.Close(); } } }
    fn pop_link(&self, url: &str) {
        let ok = url.starts_with("https://") || url.starts_with("http://") || self.own_page(url);
        if ok { self.say(json!({"t":"open","url":url,"tab":true})); }
        self.close_pop();
    }
    fn pop_says(&self, from: &str, m: &Value) {
        if !self.own_page(from) { return; }
        let Some(p) = self.pop.borrow().clone() else { return };
        match s(m, "t") {
            "size" => self.size_pop(&p, n(m, "w"), n(m, "h")),
            "open" => self.pop_link(s(m, "url")),
            "close" => self.close_pop(),
            // which page the pop-up is about; only told to extensions that may know it
            "hello" => {
                let i = crx::info(std::path::Path::new(s(records().get(&*p.id.borrow()).unwrap_or(&Value::Null), "dir")));
                let may = i["perms"].as_array().is_some_and(|a| a.iter().any(|x| x == "tabs" || x == "activeTab")) || i["hosts"].as_array().is_some_and(|a| !a.is_empty());
                let (url, title) = self.current().filter(|_| may).map(|t| unsafe { (get(|p| t.v.web.Source(p)), get(|p| t.v.web.DocumentTitle(p))) }).unwrap_or_default();
                let j = wide(&json!({"t":"tab","url":url,"title":title}).to_string());
                unsafe { let _ = p.v.web.PostWebMessageAsJson(PCWSTR(j.as_ptr())); }
            }
            "log" => util::trace(|| format!("pop-up: {m}")),
            _ => {}
        }
    }
}

fn post(h: isize, list: Vec<Fetched>) {
    let p = Box::into_raw(Box::new(list));
    unsafe { if PostMessageW(Some(HWND(h as *mut _)), WM_EXT, WPARAM(0), LPARAM(p as isize)).is_err() { drop(Box::from_raw(p)); } }
}
