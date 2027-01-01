//! The other Nothing apps on this PC: Files, Terminal, Text, DotBar, and whatever comes later.
//!
//! An app joins by itself in one of two ways. Either it puts a small file into %APPDATA%\Nothing\apps:
//!   { "id":"notes", "name":"Nothing Notes", "exe":"C:\\…\\Nothing Notes.exe", "opens":[".md"], "sign":["#####", …],
//!     "folder":"\"{path}\"", "file":"\"{path}\"", "actions":[{"name":"New note","args":"--new"}] }
//! or it is simply called "Nothing something" and has a Start menu entry or an installer entry.
use crate::util;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mate { pub id: String, pub name: String, pub exe: String, pub opens: Vec<String>, pub sign: Vec<String>, pub folder: String, pub file: String, pub actions: Vec<(String, String)>, pub told: bool }
fn dir() -> PathBuf { util::roaming_root().join("Nothing").join("apps") }
/// What Nothing Text says it opens. Scripts stay out: opening one here should show it, never run it.
const TEXT: &str = ".txt .md .markdown .log .ini .cfg .conf .json .xml .yml .yaml .toml .csv .tsv .srt .rs .go .py .js .ts .css .c .h .cpp .hpp .cs .java .lua .sql .sh .bat .cmd .ps1 .reg .vbs .diff .patch .tex .env";

fn slug(name: &str) -> String { let n = name.to_lowercase(); match n.as_str() { "nothing explorer" | "nothing files" => "files".into(), "dotbar" => "dotbar".into(), _ => n.trim_start_matches("nothing").trim().split_whitespace().collect::<Vec<_>>().join("-") } }
fn is_ours(name: &str) -> bool { let n = name.trim(); n.len() < 60 && (n == "DotBar" || n.split_once(' ').is_some_and(|(a, b)| a == "Nothing" && !b.trim().is_empty())) && !n.to_lowercase().contains("uninstall") && !n.ends_with(" Settings") }
fn known(mut m: Mate) -> Mate { match m.id.as_str() { "files" => { if m.folder.is_empty() { m.folder = "\"{path}\"".into(); } if m.name == "Nothing Explorer" { m.name = "Nothing Files".into(); } } "text" => { if m.file.is_empty() { m.file = "\"{path}\"".into(); } if m.opens.is_empty() { m.opens = TEXT.split(' ').map(String::from).collect(); } } _ => {} } m }

fn manifests(out: &mut Vec<Mate>) {
    let Ok(l) = std::fs::read_dir(dir()) else { return };
    for f in l.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "json")).take(60) {
        let Some(v) = std::fs::read(f.path()).ok().filter(|b| b.len() < 200_000).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        let s = |k: &str| v[k].as_str().unwrap_or("").trim().to_string(); let strs = |k: &str| -> Vec<String> { v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str()).take(200).map(String::from).collect() };
        let exe = s("exe"); if !exe.to_lowercase().ends_with(".exe") || !Path::new(&exe).is_file() || s("name").is_empty() { continue; } let id = if s("id").is_empty() { slug(&s("name")) } else { s("id") }; if id == "browser" { continue; }
        out.push(Mate { id, name: s("name").chars().take(40).collect(), exe, opens: strs("opens").iter().map(|x| x.to_lowercase()).collect(), sign: strs("sign").into_iter().filter(|r| r.len() <= 9).take(9).collect(), folder: s("folder"), file: s("file"), actions: v["actions"].as_array().into_iter().flatten().filter_map(|a| Some((a["name"].as_str()?.chars().take(40).collect(), a["args"].as_str()?.to_string()))).take(8).collect(), told: true });
    }
}
fn target(l: &Path) -> Option<String> { unsafe { let s: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?; s.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(l.as_os_str()), STGM_READ).ok()?; let mut b = [0u16; 1024]; s.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?; let n = b.iter().position(|c| *c == 0)?; let t = String::from_utf16_lossy(&b[..n]); if t.is_empty() { None } else { Some(t) } } }
fn links(d: &Path, deep: u8, out: &mut Vec<(String, String)>) { let Ok(l) = std::fs::read_dir(d) else { return }; for f in l.flatten().take(2000) { let p = f.path(); if p.is_dir() { if deep > 0 { links(&p, deep - 1, out); } } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) { let n = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(); if is_ours(&n) { if let Some(t) = target(&p) { out.push((n, t)); } } } } }
/// Installed programs that call themselves Nothing something.
fn installed(out: &mut Vec<(String, String)>) {
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] { unsafe {
        let mut k = HKEY::default(); if RegOpenKeyExW(root, w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall"), None, KEY_READ, &mut k).is_err() { continue; }
        for i in 0..2000 { let mut b = [0u16; 260]; let mut n = 260u32; if RegEnumKeyExW(k, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break; } let sub = HSTRING::from(String::from_utf16_lossy(&b[..n as usize])); let get = |v: &str| { let mut b = vec![0u16; 1024]; let mut n = 2048u32; RegGetValueW(k, &sub, &HSTRING::from(v), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as *mut _), Some(&mut n)).is_ok().then(|| String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)])) };
            let Some(name) = get("DisplayName") else { continue }; let plain = name.split([' ']).filter(|w| !w.starts_with(|c: char| c.is_ascii_digit() || c == 'v' && w.len() < 7 && w.contains('.'))).collect::<Vec<_>>().join(" "); if !is_ours(&plain) { continue; } if let Some(e) = get("DisplayIcon").map(|e| e.trim_matches('"').split(".exe,").next().unwrap_or("").trim_end_matches(",0").trim_matches('"').to_string()).map(|e| if e.to_lowercase().ends_with(".exe") { e } else { format!("{e}.exe") }) { if Path::new(&e).is_file() && !e.to_lowercase().contains("uninst") { out.push((plain, e)); } } }
        let _ = RegCloseKey(k);
    } }
}
/// The app was moved: look for a program of the same name around the place where it used to be. The newest one wins.
fn moved(old: &str) -> Option<String> {
    let p = Path::new(old); let name = p.file_name()?.to_string_lossy().to_lowercase(); let mut a = p.parent()?; while !a.is_dir() { a = a.parent()?; } if a.parent().is_none() || a.components().count() < 2 { return None; }
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None; let mut todo = vec![(a.to_path_buf(), 0)]; let mut seen = 0; while let Some((d, deep)) = todo.pop() { let Ok(l) = std::fs::read_dir(&d) else { continue }; for f in l.flatten() { seen += 1; if seen > 12_000 { break; } let Ok(t) = f.file_type() else { continue }; if t.is_dir() { let n = f.file_name().to_string_lossy().to_lowercase(); if deep < 4 && !matches!(n.as_str(), "node_modules" | ".git" | "target" | "obj") { todo.push((f.path(), deep + 1)); } } else if f.file_name().to_string_lossy().to_lowercase() == name { if let Ok(m) = f.metadata().and_then(|m| m.modified()) { if best.as_ref().is_none_or(|b| m > b.0) { best = Some((m, f.path())); } } } } } best.map(|b| b.1.to_string_lossy().into_owned())
}
/// Everything that belongs to the family. Slow enough to have a thread of its own. `own` are places somebody chose by hand.
pub fn find(own: &Value) -> Vec<Mate> {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); } let mut out: Vec<Mate> = vec![]; manifests(&mut out);
    if let Some(o) = own.as_object() { for (id, p) in o { if let Some(p) = p.as_str().filter(|p| Path::new(p).is_file()) { out.retain(|m| m.id != *id); let stem = Path::new(p).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(); out.push(Mate { id: id.clone(), name: match id.as_str() { "files" => "Nothing Files".into(), "text" => "Nothing Text".into(), "terminal" => "Nothing Terminal".into(), _ => stem }, exe: p.into(), ..Default::default() }); } } }
    let mut l = vec![]; for r in [util::roaming_root(), PathBuf::from(std::env::var_os("ProgramData").unwrap_or_default())] { links(&r.join(r"Microsoft\Windows\Start Menu\Programs"), 3, &mut l); } installed(&mut l);
    let me = std::env::current_exe().ok().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default(); for (name, exe) in l { let id = slug(&name); if id == "browser" || id.is_empty() || out.iter().any(|m| m.id == id) || exe.to_lowercase() == me { continue; } let exe = if Path::new(&exe).is_file() { Some(exe) } else { moved(&exe) }; if let Some(exe) = exe.filter(|e| e.to_lowercase().ends_with(".exe")) { out.push(Mate { id, name, exe, ..Default::default() }); } }
    let mut seen = HashSet::new(); let mut out: Vec<Mate> = out.into_iter().map(known).filter(|m| seen.insert(m.id.clone())).collect(); let rank = |i: &str| ["files", "terminal", "text", "dotbar"].iter().position(|x| *x == i).unwrap_or(9); out.sort_by(|a, b| rank(&a.id).cmp(&rank(&b.id)).then(a.name.cmp(&b.name))); unsafe { CoUninitialize(); } out
}
/// Tell the family where this browser is and how to use it, the same way the others may do it.
pub fn join() { if util::portable().is_some() { return; } let Ok(exe) = std::env::current_exe() else { return }; let v = json!({"id":"browser","name":util::APP,"version":util::VERSION,"exe":exe.to_string_lossy(),"opens":[".html",".htm",".pdf",".svg","http","https"],"file":"\"{path}\"","actions":[{"name":"New window","args":"--new-window"},{"name":"Private window","args":"--private"}]}); let p = dir().join("browser.json"); let t = serde_json::to_string_pretty(&v).unwrap_or_default(); if std::fs::read_to_string(&p).ok().as_deref() != Some(&t) { let _ = std::fs::create_dir_all(dir()); let _ = std::fs::write(p, t); } }
impl Mate {
    pub fn json(&self) -> Value { json!({"id":self.id,"name":self.name,"exe":self.exe,"opens":self.opens,"sign":self.sign,"folder":!self.folder.is_empty(),"file":!self.file.is_empty(),"actions":self.actions.iter().map(|a| a.0.clone()).collect::<Vec<_>>()}) }
    /// Start it. A path goes where the app said it wants it, always in quotes and never with any of its own.
    pub fn start(&self, how: &str, path: &str) { let path = path.replace('"', ""); let args = match how { "folder" if !self.folder.is_empty() => self.folder.replace("{path}", path.trim_end_matches('\\')), "file" if !self.file.is_empty() => self.file.replace("{path}", &path), h => h.strip_prefix("do:").and_then(|n| n.parse::<usize>().ok()).and_then(|n| self.actions.get(n)).map(|a| a.1.clone()).unwrap_or_default() }; let dir = if how == "folder" { path.clone() } else { String::new() }; util::shell_start(&self.exe, &args, &dir); }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn names_tell_who_belongs() { assert!(is_ours("Nothing Terminal") && is_ours("DotBar") && is_ours("Nothing Paint")); assert!(!is_ours("Nothing") && !is_ours("Uninstall Nothing Text") && !is_ours("Notepad") && !is_ours("DotBar Settings")); assert_eq!((slug("Nothing Explorer"), slug("Nothing Files"), slug("Nothing Voice Memos")), ("files".into(), "files".into(), "voice-memos".into())); let m = known(Mate { id: "files".into(), name: "Nothing Explorer".into(), ..Default::default() }); assert_eq!((m.name.as_str(), m.folder.as_str()), ("Nothing Files", "\"{path}\"")); }
    #[test] fn a_moved_app_is_found_again() { let d = std::env::temp_dir().join(format!("nb-family-{}", std::process::id())); let _ = std::fs::create_dir_all(d.join("apps/terminal/v1.5")); std::fs::write(d.join("apps/terminal/v1.5/Nothing Terminal.exe"), b"x").unwrap(); let old = d.join("apps/Nothing Terminal v1.5/Nothing Terminal.exe"); let f = moved(&old.to_string_lossy()).unwrap(); assert!(f.replace('/', "\\").ends_with("terminal\\v1.5\\Nothing Terminal.exe"), "{f}"); let _ = std::fs::remove_dir_all(d); }
}
