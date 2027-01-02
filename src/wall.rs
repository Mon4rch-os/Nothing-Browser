//! Wallpaper Engine. Its moving wallpaper lies behind this see-through window, so the two have to get along:
//! it can be told to stand still or be quiet while a video plays here, and is always set going again.
use crate::util;
use std::cell::RefCell;
use std::path::PathBuf;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
#[derive(Clone, Copy, Default, PartialEq, Debug)] pub struct Hold { pub pause: bool, pub mute: bool }
/// The commands that lead from one state to the other.
fn steps(was: Hold, now: Hold) -> Vec<&'static str> { let mut v = vec![]; if was.pause != now.pause { v.push(if now.pause { "pause" } else { "play" }); } if was.mute != now.mute { v.push(if now.mute { "mute" } else { "unmute" }); } v }
/// The program behind the wallpaper, while it runs.
pub fn running() -> Option<PathBuf> { unsafe {
    let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?; let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() }; let mut pid = 0;
    if Process32FirstW(s, &mut e).is_ok() { loop { let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0); let t = String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase(); if t == "wallpaper64.exe" || t == "wallpaper32.exe" { pid = e.th32ProcessID; break; } if Process32NextW(s, &mut e).is_err() { break; } } } let _ = CloseHandle(s); if pid == 0 { return None; }
    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?; let mut b = [0u16; 1024]; let mut n = b.len() as u32; let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(b.as_mut_ptr()), &mut n); let _ = CloseHandle(h); r.ok()?; Some(PathBuf::from(String::from_utf16_lossy(&b[..n as usize])))
} }
/// Is there a moving wallpaper here? It counts for two more weeks after it was last seen, because at sign-in the browser can be up first.
pub fn about() -> bool { let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0); if running().is_some() { util::save("wallseen", &format!("{{\"at\":{now}}}")); return true; } util::load("wallseen")["at"].as_f64().is_some_and(|t| now - t < 14.0 * 86_400_000.0) }
/// pause, play, mute, unmute, nextWallpaper: the words Wallpaper Engine itself understands.
pub fn tell(op: &str) -> bool { let Some(exe) = running() else { return false }; let r = std::process::Command::new(&exe).args(["-control", op]).current_dir(exe.parent().unwrap_or(&exe)).spawn(); if let Err(e) = &r { util::log(&format!("wallpaper engine: {e}")); } r.is_ok() }
thread_local! { static H: RefCell<(Vec<(isize, Hold)>, Hold)> = Default::default(); }
/// What one window asks for. It stays that way until no window wants it any more.
pub fn hold(who: isize, want: Hold) { let l = H.with(|h| { let mut h = h.borrow_mut(); h.0.retain(|x| x.0 != who); if want != Hold::default() { h.0.push((who, want)); } let now = h.0.iter().fold(Hold::default(), |a, x| Hold { pause: a.pause || x.1.pause, mute: a.mute || x.1.mute }); let was = std::mem::replace(&mut h.1, now); (steps(was, now), now) }); if l.0.is_empty() { return; } if l.1 == Hold::default() { let _ = std::fs::remove_file(util::data_dir().join("wall.json")); } else { util::save("wall", &format!("{{\"pause\":{},\"mute\":{}}}", l.1.pause, l.1.mute)); } for c in l.0 { tell(c); } }
/// After a crash or a power cut the wallpaper could still be standing still because of us.
pub fn mend() { let v = util::load("wall"); if v.is_null() { return; } let _ = std::fs::remove_file(util::data_dir().join("wall.json")); for c in steps(Hold { pause: v["pause"] == true, mute: v["mute"] == true }, Hold::default()) { tell(c); } }
#[cfg(test)] mod tests { use super::*; #[test] fn always_set_going_again() { let (n, p) = (Hold::default(), Hold { pause: true, mute: false }); assert_eq!(steps(n, p), ["pause"]); assert_eq!(steps(p, n), ["play"]); assert_eq!(steps(p, Hold { pause: false, mute: true }), ["play", "mute"]); assert!(steps(p, p).is_empty()); } }
