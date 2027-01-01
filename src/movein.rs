//! Something Browser is what Nothing Browser 2 looked like. The first time it starts it takes over what was in there:
//! tabs, bookmarks, history, settings, extensions and sign-ins. The other browser keeps all of it too.
use crate::util;
use std::path::Path;
/// Files of the engine that only make pages faster, or that belong to the other copy alone.
const SKIP: &[&str] = &["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnGraphiteCache", "DawnWebGPUCache", "ShaderCache", "GrShaderCache", "CacheStorage", "ScriptCache", "blob_storage", "Crashpad", "Sessions", "LOCK", "lockfile"];
/// The parts of a profile that hold sign-ins and what sites keep.
const PARTS: &[&str] = &["Network", "Local Storage", "IndexedDB", "Session Storage", "Login Data", "Login Data For Account", "Web Data", "Local Extension Settings", "Sync Extension Settings", "Service Worker"];
fn copy(from: &Path, to: &Path, room: &mut u64) {
    let name = from.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(); if SKIP.contains(&name.as_str()) { return; }
    if from.is_dir() { if let Ok(l) = std::fs::read_dir(from) { let _ = std::fs::create_dir_all(to); for f in l.flatten() { copy(&f.path(), &to.join(f.file_name()), room); } } }
    else if let Ok(m) = from.metadata() { if m.len() < 200_000_000 && *room > m.len() { *room -= m.len(); let _ = std::fs::copy(from, to); } }
}
pub fn move_in() {
    if util::NOTHING || util::portable().is_some() || util::exists("settings") || util::exists("data") { return; }
    let (Some(a), Some(b)) = (std::env::var_os("APPDATA"), std::env::var_os("LOCALAPPDATA")) else { return };
    let (a, b) = (Path::new(&a).join("NothingBrowser"), Path::new(&b).join("NothingBrowser")); if !a.join("data.json").is_file() { return; }
    let n = take(&a, &b, &util::data_dir(), &util::local()); util::log(&format!("moved in: {n} files from Nothing Browser"));
}
fn take(a: &Path, b: &Path, to: &Path, local: &Path) -> usize {
    let mut n = 0; let mine = |t: String| t.replace("\\\\NothingBrowser\\\\", "\\\\SomethingBrowser\\\\");
    let v = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v["v"].as_i64()).unwrap_or(0);
    // the other browser may have been rebuilt already; then its old settings lie beside the new ones
    let set = [a.join("settings.json"), a.join("settings-2.0.json")].into_iter().find(|p| p.is_file() && v(p) < 30);
    if let Some(t) = set.and_then(|p| std::fs::read_to_string(p).ok()) { if std::fs::write(to.join("settings.json"), mine(t)).is_ok() { n += 1; } }
    for f in std::fs::read_dir(a).into_iter().flatten().flatten() { let name = f.file_name().to_string_lossy().to_string(); if name.starts_with("photo-") { let _ = std::fs::copy(f.path(), to.join(&name)); } let Some(stem) = name.strip_suffix(".json") else { continue }; if stem.starts_with("settings") || matches!(stem, "running" | "wipe" | "window") || stem.ends_with(".broken") { continue; } if let Ok(t) = std::fs::read_to_string(f.path()) { if std::fs::write(to.join(&name), mine(t)).is_ok() { n += 1; } } }
    let mut room = 3_000_000_000u64; if b.join("Extensions").is_dir() { copy(&b.join("Extensions"), &local.join("Extensions"), &mut room); let _ = std::fs::write(to.join("readd.json"), "true"); }
    let (p, q) = (b.join("Profile").join("EBWebView"), local.join("Profile").join("EBWebView")); if p.join("Local State").is_file() && !q.exists() { let _ = std::fs::create_dir_all(q.join("Default")); let _ = std::fs::copy(p.join("Local State"), q.join("Local State")); for x in PARTS { let from = p.join("Default").join(x); if from.exists() { copy(&from, &q.join("Default").join(x), &mut room); } } }
    n
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn everything_worth_keeping_comes_along() {
        let d = std::env::temp_dir().join(format!("nb-movein-{}", std::process::id())); let (a, b, to, l) = (d.join("a"), d.join("b"), d.join("to"), d.join("l")); for x in [&a, &to, &l, &b.join("Extensions/abc/1.0"), &b.join("Profile/EBWebView/Default/Network"), &b.join("Profile/EBWebView/Default/Cache"), &b.join("Profile/EBWebView/Default/Service Worker/CacheStorage")] { std::fs::create_dir_all(x).unwrap(); }
        let w = |p: &Path, t: &str| std::fs::write(p, t).unwrap(); w(&a.join("settings.json"), r#"{"v":30,"theme":"black"}"#); w(&a.join("settings-2.0.json"), r#"{"v":20,"theme":"blank","photo":"C:\\Users\\x\\AppData\\Roaming\\NothingBrowser\\photo-1.jpg"}"#); w(&a.join("data.json"), "{}"); w(&a.join("running.json"), "true"); w(&a.join("photo-1.jpg"), "x"); w(&b.join("Extensions/abc/1.0/manifest.json"), "{}"); w(&b.join("Profile/EBWebView/Local State"), "s"); w(&b.join("Profile/EBWebView/Default/Network/Cookies"), "c"); w(&b.join("Profile/EBWebView/Default/Cache/big"), "c"); w(&b.join("Profile/EBWebView/Default/Service Worker/CacheStorage/x"), "c"); w(&b.join("Profile/EBWebView/Default/Preferences"), "c");
        assert_eq!(take(&a, &b, &to, &l), 2); let s = std::fs::read_to_string(to.join("settings.json")).unwrap(); assert!(s.contains("blank") && s.contains("SomethingBrowser\\\\photo-1.jpg")); assert!(to.join("photo-1.jpg").is_file() && !to.join("running.json").exists() && to.join("readd.json").is_file()); assert!(l.join("Extensions/abc/1.0/manifest.json").is_file()); let e = l.join("Profile/EBWebView"); assert!(e.join("Local State").is_file() && e.join("Default/Network/Cookies").is_file() && !e.join("Default/Cache").exists() && !e.join("Default/Preferences").exists() && !e.join("Default/Service Worker/CacheStorage").exists()); let _ = std::fs::remove_dir_all(d);
    }
}
