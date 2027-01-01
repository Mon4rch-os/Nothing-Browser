//! Small Windows helpers: strings, files, registry, clipboard, pickers.
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

/// Read a string out of a WebView2 getter and free it.
pub fn get(f: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut p = PWSTR::null();
    if f(&mut p).is_err() || p.is_null() { return String::new(); }
    webview2_com::take_pwstr(p)
}
pub fn flag(f: impl FnOnce(*mut BOOL) -> Result<()>) -> bool { let mut b = BOOL(0); let _ = f(&mut b); b.as_bool() }

fn env_dir(k: &str) -> PathBuf { std::env::var_os(k).map(PathBuf::from).unwrap_or_else(std::env::temp_dir) }
pub fn roaming() -> PathBuf { env_dir("APPDATA") }
/// Where every program keeps what follows a person around, also for a copy that keeps its own things beside it.
#[allow(dead_code)] pub fn roaming_root() -> PathBuf { env_dir("APPDATA") }
/// Which of the two browsers this is. They share the engine room and nothing else: own files, own window, own settings.
/// The generation of the settings file.
pub const SCHEMA: i64 = if NOTHING { 32 } else { 20 };
pub const NOTHING: bool = cfg!(feature = "nothing");
pub const APP: &str = if NOTHING { "Nothing Browser" } else { "Something Browser" };
pub const ID: &str = if NOTHING { "NothingBrowser" } else { "SomethingBrowser" };
pub const VERSION: &str = if NOTHING { "3.2.0" } else { "1.0.0" };
/// With a folder called `Data` beside the app, everything stays in it: a browser of its own, apart from the installed one.
pub fn portable() -> Option<&'static PathBuf> { static P: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new(); P.get_or_init(|| std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("Data"))).filter(|p| p.is_dir())).as_ref() }
pub fn local() -> PathBuf { if let Some(p) = portable() { return p.clone(); } let d = env_dir("LOCALAPPDATA").join(ID); let _ = std::fs::create_dir_all(&d); d }
pub fn data_dir() -> PathBuf { if let Some(p) = portable() { return p.clone(); } let d = roaming().join(ID); let _ = std::fs::create_dir_all(&d); d }

/// Detailed log, only while a file called `trace.on` in the settings folder says "on".
pub fn trace(f: impl FnOnce() -> String) {
    use std::sync::OnceLock;
    static ON: OnceLock<bool> = OnceLock::new();
    if *ON.get_or_init(|| std::fs::read_to_string(data_dir().join("trace.on")).map(|t| t.trim() == "on").unwrap_or(false)) { let mut t = f(); if t.len() > 400 { t = t.chars().take(400).collect(); } log(&t); }
}
pub fn log(s: &str) {
    use std::io::Write;
    let p = data_dir().join("error.log");
    if std::fs::metadata(&p).map(|m| m.len() > 400_000).unwrap_or(false) { let _ = std::fs::remove_file(&p); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{s}"); }
}

/// Write to a temp file first, so a crash never leaves a half-written settings file.
pub fn save(name: &str, text: &str) {
    let p = data_dir().join(format!("{name}.json"));
    let tmp = p.with_extension("tmp");
    if let Err(e) = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, &p)) { log(&format!("save {name}: {e}")); }
}
pub fn load(name: &str) -> serde_json::Value {
    let p = data_dir().join(format!("{name}.json"));
    let Ok(t) = std::fs::read_to_string(&p) else { return serde_json::Value::Null };
    serde_json::from_str(&t).unwrap_or_else(|_| { let _ = std::fs::copy(&p, p.with_extension("broken.json")); serde_json::Value::Null })
}

pub fn exists(name: &str) -> bool { data_dir().join(format!("{name}.json")).exists() }
pub fn forget(name: &str) { let _ = std::fs::remove_file(data_dir().join(format!("{name}.json"))); }
pub fn free_path(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() { return p; }
    let (stem, ext) = match name.rsplit_once('.') { Some((a, b)) if !a.is_empty() => (a.to_string(), format!(".{b}")), _ => (name.to_string(), String::new()) };
    (1..).map(|i| dir.join(format!("{stem} ({i}){ext}"))).find(|p| !p.exists()).unwrap()
}

pub fn known(id: &GUID) -> Option<PathBuf> {
    unsafe { SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), None).ok().map(|p| PathBuf::from(webview2_com::take_pwstr(p))) }
}

pub fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { o.push(if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' }); }
    }
    o
}

pub fn unbase64(t: &str) -> Vec<u8> {
    let (mut out, mut n, mut k) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for c in t.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue } as u32;
        n = n << 6 | v;
        k += 6;
        if k >= 8 { k -= 8; out.push((n >> k) as u8); n &= (1 << k) - 1; }
    }
    out
}

pub fn read_stream(s: &IStream) -> Vec<u8> {
    let mut out = Vec::new();
    unsafe {
        let _ = s.Seek(0, STREAM_SEEK_SET, None);
        let mut buf = vec![0u8; 65536];
        loop {
            let mut n = 0u32;
            let hr = s.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut n));
            if hr.is_err() || n == 0 { break; }
            out.extend_from_slice(&buf[..n as usize]);
        }
    }
    out
}

pub fn copy_text(hwnd: HWND, text: &str) {
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() { return; }
        let _ = EmptyClipboard();
        let w = wide(text);
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2) {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(w.as_ptr(), p, w.len());
                let _ = GlobalUnlock(h);
                let _ = SetClipboardData(13, Some(HANDLE(h.0)));
            }
        }
        let _ = CloseClipboard();
    }
}

pub fn paste_text(hwnd: HWND) -> String {
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() { return String::new(); }
        let mut out = String::new();
        if let Ok(h) = GetClipboardData(13) {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if !p.is_null() {
                let n = (0..(GlobalSize(g) / 2).min(20_000)).take_while(|i| *p.add(*i) != 0).count();
                out = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                let _ = GlobalUnlock(g);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

pub fn pick_folder(hwnd: HWND) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        d.Show(Some(hwnd)).ok()?;
        Some(webview2_com::take_pwstr(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?))
    }
}
pub fn pick_file(hwnd: HWND) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST).ok()?;
        d.Show(Some(hwnd)).ok()?;
        Some(webview2_com::take_pwstr(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?))
    }
}
/// Pick a file of one kind, like pictures.
pub fn pick_kind(hwnd: HWND, name: &str, spec: &str) -> Option<String> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST).ok()?;
        let (n, s) = (wide(name), wide(spec));
        d.SetFileTypes(&[windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC { pszName: PCWSTR(n.as_ptr()), pszSpec: PCWSTR(s.as_ptr()) }]).ok()?;
        d.Show(Some(hwnd)).ok()?;
        Some(webview2_com::take_pwstr(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?))
    }
}
pub fn pick_save(hwnd: HWND, dir: &Path, name: &str) -> Option<PathBuf> {
    unsafe {
        let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let (n, f) = (wide(name), wide(&dir.to_string_lossy()));
        let _ = d.SetFileName(PCWSTR(n.as_ptr()));
        if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(f.as_ptr()), None) { let _ = d.SetFolder(&i); }
        d.Show(Some(hwnd)).ok()?;
        Some(PathBuf::from(webview2_com::take_pwstr(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?)))
    }
}

pub fn shell_open(target: &str, args: &str) {
    let (t, a) = (wide(target), wide(args));
    unsafe { ShellExecuteW(None, w!("open"), PCWSTR(t.as_ptr()), if args.is_empty() { PCWSTR::null() } else { PCWSTR(a.as_ptr()) }, None, windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL); }
}

/// Start a program with arguments, in a folder.
#[allow(dead_code)] pub fn shell_start(exe: &str, args: &str, dir: &str) { let (t, a, d) = (wide(exe), wide(args), wide(dir)); unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); ShellExecuteW(None, w!("open"), PCWSTR(t.as_ptr()), if args.is_empty() { PCWSTR::null() } else { PCWSTR(a.as_ptr()) }, if dir.is_empty() { PCWSTR::null() } else { PCWSTR(d.as_ptr()) }, windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL); } }

fn reg_set(path: &str, name: &str, val: &str) -> Result<()> {
    let (p, n, v) = (wide(path), wide(name), wide(val));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(p.as_ptr()), PCWSTR(n.as_ptr()), REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32).ok() }
}
pub fn reg_dword(path: &str, name: &str) -> Option<u32> {
    let (p, n) = (wide(path), wide(name));
    let (mut v, mut len) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, PCWSTR(p.as_ptr()), PCWSTR(n.as_ptr()), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut len)).ok().ok()?; }
    Some(v)
}

/// Tell Windows this is a browser (current user only), so it can be picked in Default apps.
pub fn register_browser() -> Result<()> {
    let exe = std::env::current_exe().unwrap_or_default().to_string_lossy().to_string();
    let (icon, cmd) = (format!("\"{exe}\",0"), format!("\"{exe}\" \"%1\""));
    let html = format!("{ID}HTML"); let cls = format!(r"Software\Classes\{html}");
    reg_set(&cls, "", &format!("{APP} Document"))?;
    reg_set(&format!(r"{cls}\DefaultIcon"), "", &icon)?;
    reg_set(&format!(r"{cls}\shell\open\command"), "", &cmd)?;
    let c = format!(r"Software\Clients\StartMenuInternet\{ID}");
    reg_set(&c, "", APP)?;
    reg_set(&format!(r"{c}\DefaultIcon"), "", &icon)?;
    reg_set(&format!(r"{c}\shell\open\command"), "", &format!("\"{exe}\""))?;
    let k = format!(r"{c}\Capabilities");
    reg_set(&k, "ApplicationName", APP)?;
    reg_set(&k, "ApplicationDescription", if NOTHING { "A browser made of dots and light" } else { "A small browser with a Mac feel" })?;
    reg_set(&k, "ApplicationIcon", &icon)?;
    reg_set(&format!(r"{k}\StartMenu"), "StartMenuInternet", ID)?;
    for p in ["http", "https"] { reg_set(&format!(r"{k}\URLAssociations"), p, &html)?; }
    for p in [".htm", ".html", ".pdf", ".svg", ".xhtml"] { reg_set(&format!(r"{k}\FileAssociations"), p, &html)?; }
    reg_set(r"Software\RegisteredApplications", ID, &k)?;
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None); }
    Ok(())
}

/// How Wothing OS looks right now, while it runs. It leaves this in one small file for the other Nothing apps.
pub fn wothing() -> serde_json::Value { std::fs::read_to_string(roaming().join("Wothing").join("look.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).filter(|v| v["on"] == true).map(|v| { let mut o = serde_json::json!({}); for k in ["on", "dark", "glass", "accent", "base", "card", "ink"] { o[k] = v[k].clone(); } o }).unwrap_or(serde_json::Value::Null) }

/// DotBar's theme and weather place, read from its own settings file.
pub fn dotbar() -> (u64, serde_json::Value) {
    use serde_json::{json, Value};
    let p = roaming().join("DotBar").join("settings.json");
    let Some(at) = std::fs::metadata(&p).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64) else { return (0, Value::Null) };
    let Some(v) = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok()) else { return (0, Value::Null) };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let mut accent = s("AccentColor");
    if v.get("UseWindowsAccent").and_then(|x| x.as_bool()).unwrap_or(false) {
        if let Some(c) = reg_dword(r"Software\Microsoft\Windows\DWM", "AccentColor") { accent = format!("#{:02X}{:02X}{:02X}", c & 255, (c >> 8) & 255, (c >> 16) & 255); }
    }
    let sys_dark = reg_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0);
    let dark = match s("Theme").as_str() { "Dark" => true, "System" => sys_dark, _ => false };
    (at, json!({
        "theme": { "id": s("ThemePreset"), "dark": dark, "accent": accent, "panel": s("ColorPanel"), "pill": s("ColorPill"), "card": s("ColorCard"), "flyout": s("ColorFlyout"), "text": s("ColorText"), "tint": v.get("AccentTint").and_then(|x| x.as_f64()).unwrap_or(0.0) },
        "set": { "round": v.get("Roundness"), "icons": s("IconStyle"), "speed": v.get("AnimationSpeed"), "anim": v.get("Animations"), "clock": s("ClockFormat"), "grid": v.get("ShowDotGrid"), "photo": s("PhotoWidgetPath") },
        "weather": { "city": s("WeatherCity"), "lat": v.get("WeatherLat"), "lon": v.get("WeatherLon"), "unit": s("WeatherUnit") }
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_both_ways() { for n in 0..9usize { let b: Vec<u8> = (0..n as u8).map(|x| x.wrapping_mul(77)).collect(); assert_eq!(super::unbase64(&super::base64(&b)), b); } }
}

/// Like `clamp`, but limits the wrong way round (a part squeezed to nothing) are no reason to stop the browser: the lower one wins.
pub trait Within { fn within(self, a: Self, b: Self) -> Self; }
macro_rules! within { ($($t:ty)*) => { $(impl Within for $t { fn within(self, a: Self, b: Self) -> Self { let v = if self < b { self } else { b }; if v > a { v } else { a } } })* } }
within!(f32 f64 i32 i64 isize usize u32);
