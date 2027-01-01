//! The things you only notice when a browser doesn't have them: search suggestions, permission questions,
//! site details, bookmarks from other browsers, the Dock and taskbar menu, download progress on the icon.
use super::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Storage::EnhancedStorage::PKEY_Title;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;

/// An answer from another thread, handed to the window as text.
pub const WM_SAY: u32 = WM_APP + 5;
pub fn post_say(h: isize, v: Value) {
    let p = Box::into_raw(Box::new(v));
    unsafe { if PostMessageW(Some(HWND(h as *mut _)), WM_SAY, WPARAM(0), LPARAM(p as isize)).is_err() { drop(Box::from_raw(p)); } }
}

/// A small https GET for search suggestions. Redirects are off, so what you type only ever goes to the engine you picked.
pub fn https_get(host: &str, path: &str, limit: usize) -> Option<Vec<u8>> {
    struct H(*mut core::ffi::c_void);
    impl Drop for H { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
    unsafe {
        let ses = H(WinHttpOpen(w!("Mozilla/5.0"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0)); if ses.0.is_null() { return None; }
        let _ = WinHttpSetTimeouts(ses.0, 2000, 2000, 2000, 2500);
        let (h, p) = (wide(host), wide(path));
        let con = H(WinHttpConnect(ses.0, PCWSTR(h.as_ptr()), 443, 0)); if con.0.is_null() { return None; }
        let req = H(WinHttpOpenRequest(con.0, w!("GET"), PCWSTR(p.as_ptr()), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE)); if req.0.is_null() { return None; }
        let off = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES;
        WinHttpSetOption(Some(req.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&off.to_ne_bytes())).ok()?;
        WinHttpSendRequest(req.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut()).ok()?;
        let (mut code, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(req.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut u32 as *mut _), &mut len, std::ptr::null_mut()).ok()?;
        if code != 200 { return None; }
        let (mut out, mut buf) = (vec![], vec![0u8; 16384]);
        loop {
            let mut n = 0u32;
            WinHttpReadData(req.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n).ok()?;
            if n == 0 { break; }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > limit { break; }
        }
        Some(out)
    }
}
/// [“typed”, ["one", "two"]] is the shape every engine answers in. Some answer in Latin-1.
pub fn words(b: &[u8]) -> Vec<String> {
    let t = String::from_utf8(b.to_vec()).unwrap_or_else(|_| b.iter().map(|c| *c as char).collect());
    serde_json::from_str::<Value>(&t).ok().and_then(|v| v.get(1)?.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).filter(|x| x.len() < 160).take(8).map(String::from).collect())).unwrap_or_default()
}
const SUGGEST: &[(&str, &str, &str)] = &[
    ("google", "suggestqueries.google.com", "/complete/search?client=firefox&ie=utf8&oe=utf8&q="), ("duckduckgo", "duckduckgo.com", "/ac/?type=list&q="), ("brave", "search.brave.com", "/api/suggest?q="),
    ("bing", "api.bing.com", "/osjson.aspx?query="), ("kagi", "kagi.com", "/api/autosuggest?q="), ("startpage", "www.startpage.com", "/osuggestions?q="), ("ecosia", "ac.ecosia.org", "/autocomplete?type=list&q="),
];

fn walk(node: &Value, path: &str, out: &mut Vec<Value>) {
    for c in node.get("children").and_then(|c| c.as_array()).into_iter().flatten() {
        if out.len() >= 5000 { return; }
        if s(c, "type") == "folder" { let p = if path.is_empty() { s(c, "name").to_string() } else { format!("{path} / {}", s(c, "name")) }; walk(c, &p, out); }
        else if ["http://", "https://", "file://"].iter().any(|p| s(c, "url").starts_with(p)) { out.push(json!({"url": s(c, "url"), "title": s(c, "name"), "folder": path})); }
    }
}
/// Bookmarks from a Chromium browser's own file, folders kept.
pub fn chromium_bookmarks(t: &str) -> Vec<Value> {
    let Ok(v) = serde_json::from_str::<Value>(t) else { return vec![] };
    let (mut out, r) = (vec![], &v["roots"]);
    for k in ["bookmark_bar", "other", "synced", "workspaces"] { walk(&r[k], "", &mut out); }
    out
}
/// Browsers on this PC that keep bookmarks in Chrome's format.
fn others() -> Vec<(String, PathBuf)> {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
    let mut out = vec![];
    for (name, dir) in [("Chrome", r"Google\Chrome\User Data"), ("Edge", r"Microsoft\Edge\User Data"), ("Helium", r"imput\Helium\User Data"), ("Brave", r"BraveSoftware\Brave-Browser\User Data"), ("Vivaldi", r"Vivaldi\User Data"), ("Chromium", r"Chromium\User Data"), ("Thorium", r"Thorium\User Data"), ("Arc", r"Packages\TheBrowserCompany.Arc_ttt1ap7aakyb4\LocalCache\Local\Arc\User Data")] {
        let Ok(l) = std::fs::read_dir(base.join(dir)) else { continue };
        let mut found: Vec<PathBuf> = l.flatten().map(|d| d.path().join("Bookmarks")).filter(|p| p.is_file()).collect();
        found.sort();
        let many = found.len() > 1;
        for p in found { let who = p.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().to_string()).unwrap_or_default(); out.push((if many { format!("{name} ({who})") } else { name.to_string() }, p)); }
    }
    out
}

/// "New window" and friends in the menu of the Dock or taskbar icon.
pub fn jump_list() -> Result<()> {
    unsafe {
        let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
        list.SetAppID(windows::core::PCWSTR(crate::util::wide(&format!("Mon4rch.{}", crate::util::ID)).as_ptr()))?;
        let mut slots = 0u32;
        let _gone: IObjectArray = list.BeginList(&mut slots)?;
        let all: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
        let exe = wide(&std::env::current_exe().unwrap_or_default().to_string_lossy());
        for (title, arg) in [("New Tab", "--new-tab"), ("New Window", "--new-window"), ("New Private Window", "--private")] {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let a = wide(arg);
            l.SetPath(PCWSTR(exe.as_ptr()))?;
            l.SetArguments(PCWSTR(a.as_ptr()))?;
            l.SetIconLocation(PCWSTR(exe.as_ptr()), 0)?;
            let p: IPropertyStore = l.cast()?;
            p.SetValue(&PKEY_Title, &PROPVARIANT::from(title))?;
            p.Commit()?;
            all.AddObject(&l)?;
        }
        list.AddUserTasks(&all.cast::<IObjectArray>()?)?;
        list.CommitList()
    }
}

impl App {
    pub fn suggest(&self, q: &str, engine: &str) {
        let Some((_, host, path)) = SUGGEST.iter().find(|e| e.0 == engine).copied() else { return };
        let (q, h) = (q.to_string(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let esc: String = q.bytes().map(|c| if c.is_ascii_alphanumeric() { (c as char).to_string() } else { format!("%{c:02X}") }).collect();
            if let Some(b) = https_get(host, &format!("{path}{esc}"), 60_000) { post_say(h, json!({"t":"suggested","q":q,"list":words(&b)})); }
        });
    }
    pub fn import(&self, m: &Value) {
        let l = others();
        match m.get("i").and_then(|i| i.as_u64()) {
            None => self.say(json!({"t":"importable","list": l.iter().map(|x| x.0.clone()).collect::<Vec<_>>()})),
            Some(i) => if let Some((name, p)) = l.get(i as usize) { self.say(json!({"t":"imported","from":name,"list":chromium_bookmarks(&std::fs::read_to_string(p).unwrap_or_default())})); },
        }
    }
    /// how far the running downloads are, on the icon; below zero takes it away
    pub fn progress(&self, v: f64) {
        unsafe {
            let Ok(t) = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) else { return };
            if v < 0.0 { let _ = t.SetProgressState(self.hwnd, TBPF_NOPROGRESS); } else { let _ = t.SetProgressValue(self.hwnd, (v.min(1.0) * 1000.0) as u64, 1000); }
        }
    }

    // ---------------------------------------------------------------- sites
    /// A page asks for the camera, your location and so on.
    pub fn permission(&self, tab: &str, private: bool, x: ICoreWebView2PermissionRequestedEventArgs) -> Result<()> {
        unsafe {
            let mut k = COREWEBVIEW2_PERMISSION_KIND::default();
            x.PermissionKind(&mut k)?;
            let uri = get(|p| x.Uri(p));
            let rule = self.prefs.borrow().v.get("perms").and_then(|p| p.get(k.0.to_string())).and_then(|v| v.as_str()).unwrap_or("ask").to_string();
            if private { if let Ok(y) = x.cast::<ICoreWebView2PermissionRequestedEventArgs3>() { let _ = y.SetSavesInProfile(false); } }
            if rule == "block" { return x.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY); }
            if let Ok(y) = x.cast::<ICoreWebView2PermissionRequestedEventArgs2>() { let _ = y.SetHandled(true); }
            let d = x.GetDeferral()?;
            let n = self.id();
            self.asks.borrow_mut().insert(n, (x, d));
            self.say(json!({"t":"perm","token":n,"id":tab,"kind":k.0,"host":host_of(&uri),"private":private}));
            Ok(())
        }
    }
    pub fn permission_pick(&self, m: &Value) {
        let Some((x, d)) = self.asks.borrow_mut().remove(&(n(m, "token") as u32)) else { return };
        unsafe {
            if !b(m, "keep") { if let Ok(y) = x.cast::<ICoreWebView2PermissionRequestedEventArgs3>() { let _ = y.SetSavesInProfile(false); } }
            let _ = x.SetState(if b(m, "ok") { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY });
            let _ = d.Complete();
        }
    }
    /// What this browser knows about the site in a tab: cookies and the permissions you gave or refused.
    pub(crate) fn site(self: &Rc<Self>, t: &Rc<Tab>) {
        unsafe {
            let (me, id, url) = (self.clone(), t.id.clone(), get(|p| t.v.web.Source(p)));
            let origin = origin_of(&url);
            if let Ok(m) = t.v.web.cast::<ICoreWebView2_2>().and_then(|w| w.CookieManager()) {
                let u = wide(&url);
                let _ = m.GetCookies(PCWSTR(u.as_ptr()), &GetCookiesCompletedHandler::create(Box::new(move |_, l| { let mut c = 0u32; if let Some(l) = l { let _ = l.Count(&mut c); } me.say(json!({"t":"site","id":id,"cookies":c})); Ok(()) })));
            }
            let (me, id) = (self.clone(), t.id.clone());
            if let Ok(p) = t.v.web.cast::<ICoreWebView2_13>().and_then(|w| w.Profile()).and_then(|p| p.cast::<ICoreWebView2Profile4>()) {
                let _ = p.GetNonDefaultPermissionSettings(&GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move |_, l| {
                    let mut out = vec![];
                    if let Some(l) = l {
                        let mut c = 0u32;
                        l.Count(&mut c)?;
                        for i in 0..c {
                            let x = l.GetValueAtIndex(i)?;
                            if get(|p| x.PermissionOrigin(p)).trim_end_matches('/') != origin { continue; }
                            let (mut k, mut st) = (COREWEBVIEW2_PERMISSION_KIND::default(), COREWEBVIEW2_PERMISSION_STATE::default());
                            x.PermissionKind(&mut k)?;
                            x.PermissionState(&mut st)?;
                            out.push(json!({"kind":k.0,"ok":st == COREWEBVIEW2_PERMISSION_STATE_ALLOW}));
                        }
                    }
                    me.say(json!({"t":"site","id":id,"perms":out}));
                    Ok(())
                })));
            }
        }
    }
    pub(crate) fn site_set(self: &Rc<Self>, t: &Rc<Tab>, m: &Value) {
        unsafe {
            let url = get(|p| t.v.web.Source(p));
            let origin = origin_of(&url);
            if origin.is_empty() { return; }
            if s(m, "op") == "clear" {
                let (me, tt) = (self.clone(), t.clone());
                self.cdp(t, "Storage.clearDataForOrigin", json!({"origin":origin,"storageTypes":"all"}), move |_| {
                    let Ok(c) = tt.v.web.cast::<ICoreWebView2_2>().and_then(|w| w.CookieManager()) else { return };
                    let (u, c2, me, t3) = (wide(&url), c.clone(), me.clone(), tt.clone());
                    let _ = c.GetCookies(PCWSTR(u.as_ptr()), &GetCookiesCompletedHandler::create(Box::new(move |_, l| {
                        if let Some(l) = l { let mut n = 0u32; l.Count(&mut n)?; for i in 0..n { let _ = c2.DeleteCookie(&l.GetValueAtIndex(i)?); } }
                        me.site(&t3);
                        let _ = t3.v.web.Reload();
                        Ok(())
                    })));
                });
                return;
            }
            let Ok(p) = t.v.web.cast::<ICoreWebView2_13>().and_then(|w| w.Profile()).and_then(|p| p.cast::<ICoreWebView2Profile4>()) else { return };
            let st = match s(m, "state") { "allow" => COREWEBVIEW2_PERMISSION_STATE_ALLOW, "block" => COREWEBVIEW2_PERMISSION_STATE_DENY, _ => COREWEBVIEW2_PERMISSION_STATE_DEFAULT };
            let (o, me, tt) = (wide(&origin), self.clone(), t.clone());
            let _ = p.SetPermissionState(COREWEBVIEW2_PERMISSION_KIND(n(m, "kind") as i32), PCWSTR(o.as_ptr()), st, &SetPermissionStateCompletedHandler::create(Box::new(move |_| { me.site(&tt); Ok(()) })));
        }
    }

    // ---------------------------------------------------------------- pages
    /// One developer-tools command, for the few things WebView2 has no function for.
    pub(crate) fn cdp(&self, t: &Rc<Tab>, method: &str, args: Value, done: impl FnOnce(Value) + 'static) {
        let (m, a) = (wide(method), wide(&args.to_string()));
        unsafe { let _ = t.v.web.CallDevToolsProtocolMethod(PCWSTR(m.as_ptr()), PCWSTR(a.as_ptr()), &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |r, j| { if r.is_ok() { done(serde_json::from_str(&j).unwrap_or(Value::Null)); } Ok(()) }))); }
    }
    /// The pages a tab has been on, for a right-click on Back.
    pub(crate) fn trail(self: &Rc<Self>, t: &Rc<Tab>) {
        let (me, id) = (self.clone(), t.id.clone());
        self.cdp(t, "Page.getNavigationHistory", json!({}), move |v| {
            let l: Vec<Value> = v["entries"].as_array().into_iter().flatten().map(|e| json!({"id":e["id"],"url":e["url"],"title":e["title"]})).collect();
            me.say(json!({"t":"trail","id":id,"at":v["currentIndex"],"list":l}));
        });
    }
    /// The whole page as one picture, not just the part you see.
    pub(crate) fn shot_all(self: &Rc<Self>, t: &Rc<Tab>) {
        let me = self.clone();
        self.cdp(t, "Page.captureScreenshot", json!({"format":"png","captureBeyondViewport":true}), move |v| { let b = util::unbase64(v["data"].as_str().unwrap_or("")); if !b.is_empty() { me.save_shot(&b); } });
    }
    /// Run a line in the page as if you had clicked it, which picture in picture insists on.
    pub(crate) fn poke(&self, t: &Rc<Tab>, js: &str) { self.cdp(t, "Runtime.evaluate", json!({"expression":js,"userGesture":true,"awaitPromise":false}), |_| {}); }
    pub(crate) fn script(self: &Rc<Self>, t: &Rc<Tab>, name: &str, js: &str) {
        let (j, me, id, n) = (wide(js), self.clone(), t.id.clone(), name.to_string());
        unsafe { let _ = t.v.web.ExecuteScript(PCWSTR(j.as_ptr()), &ExecuteScriptCompletedHandler::create(Box::new(move |_, r| { me.say(json!({"t":"ran","id":id,"name":n,"value":serde_json::from_str::<Value>(&r).unwrap_or(Value::Null)})); Ok(()) }))); }
    }
}
pub fn origin_of(url: &str) -> String {
    let Some((p, r)) = url.split_once("://").filter(|(p, _)| *p == "http" || *p == "https") else { return String::new() };
    format!("{p}://{}", r.split(['/', '?', '#']).next().unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suggestions() {
        assert_eq!(words(br#"["dot",["dot matrix","dot com"],[],{"x":1}]"#), ["dot matrix", "dot com"]);
        assert_eq!(words(b"[\"caf\",[\"caf\xe9\"]]"), ["caf\u{e9}"]);
        assert!(words(b"<html>").is_empty());
    }
    #[test]
    fn bookmarks_keep_their_folders() {
        let l = chromium_bookmarks(r#"{"roots":{"bookmark_bar":{"children":[{"type":"url","name":"A","url":"https://a.com/"},{"type":"folder","name":"Work","children":[{"type":"folder","name":"In","children":[{"type":"url","name":"B","url":"https://b.com/"}]},{"type":"url","name":"js","url":"javascript:alert(1)"}]}]},"other":{"children":[]}}}"#);
        assert_eq!(l.len(), 2);
        assert_eq!(l[1]["folder"], "Work / In");
    }
    #[test]
    fn origins() { assert_eq!(origin_of("https://a.com:8080/x?y"), "https://a.com:8080"); assert_eq!(origin_of("file:///c:/x"), ""); }
}

/// Where the inside of a window begins on the screen.
pub fn window_at(h: isize) -> (i32, i32) { let mut p = POINT::default(); unsafe { let _ = windows::Win32::Graphics::Gdi::ClientToScreen(HWND(h as *mut _), &mut p); } (p.x, p.y) }
/// How loud the PC is right now. It only listens to the level, never to the sound itself.
pub struct Meter(windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation);
impl Meter {
    pub fn new() -> Option<Meter> { unsafe { use windows::Win32::Media::Audio::*; use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL}; let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?; let d = e.GetDefaultAudioEndpoint(eRender, eConsole).ok()?; d.Activate::<windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation>(CLSCTX_ALL, None).ok().map(Meter) } }
    pub fn peak(&self) -> f32 { unsafe { self.0.GetPeakValue().unwrap_or(0.0) } }
}
