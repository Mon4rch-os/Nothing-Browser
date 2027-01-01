//! Getting along with WacOS, a Mac-style desktop for Windows (github.com/renzyxx/WacOS).
//! Its menu bar shows the menu of the window in front. A window without a classic Windows menu can still have one
//! there by keeping it in the window property "MacJanelaMenu"; a pick comes back as an ordinary WM_COMMAND.
//! Nothing here does anything when WacOS isn't running.
use super::*;

/// first command number of our menus; anything lower belongs to Windows
pub const FIRST: usize = 0x1000;
const PROP: PCWSTR = w!("MacJanelaMenu");
const SHELL: PCWSTR = w!("ShellMensagens");

fn shell() -> Option<HWND> { unsafe { FindWindowW(SHELL, None).ok().filter(|h| !h.is_invalid()) } }
fn file() -> PathBuf { util::roaming().join("Shell").join("ajustes.txt") }
fn on(m: &HashMap<String, String>, k: &str) -> bool { m.get(k).is_some_and(|v| v == "1") }

/// "key=value" lines, UTF-8 with a byte order mark
pub fn parse(t: &str) -> HashMap<String, String> {
    t.trim_start_matches('\u{feff}').lines().map(|l| l.trim_end()).filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('=')).map(|(a, b)| (a.to_string(), b.to_string())).collect()
}
fn accent(name: &str) -> &'static str {
    match name { "roxo" => "#953D96", "rosa" => "#F74F9E", "vermelho" => "#E0383E", "laranja" => "#F7821B", "amarelo" => "#FCB827", "verde" => "#62BA46", "grafite" => "#8C8C8C", "lavanda" => "#98A8D9", _ => "#007AFF" }
}
/// What WacOS looks like right now: whether it runs, its accent colour, light or dark, and its calm settings.
pub fn look() -> Value {
    let Some(_) = shell() else { return json!({"on": false}) };
    let m = parse(&std::fs::read_to_string(file()).unwrap_or_default());
    let get = |k: &str| m.get(k).map(|s| s.as_str()).unwrap_or("");
    let system = util::reg_dword(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0);
    let dark = match get("tema") { "claro" => false, "escuro" => true, _ => system };
    let style = if on(&m, "leopard") { "leopard" } else if on(&m, "golden_gate") { "golden" } else if on(&m, "liquid_glass") { "tahoe" } else { "sequoia" };
    json!({"on": true, "dark": dark, "accent": accent(get("destaque")), "grey": get("destaque") == "grafite", "calm": on(&m, "reduzir_movimento"), "solid": on(&m, "reduzir_transparencia"), "style": style})
}

fn build(list: &[Value], top: bool) -> Result<HMENU> {
    unsafe {
        let m = if top { CreateMenu()? } else { CreatePopupMenu()? };
        for x in list {
            if b(x, "sep") { AppendMenuW(m, MF_SEPARATOR, 0, None)?; continue; }
            // & marks a shortcut letter in Windows menus, and a tab starts the shortcut's name
            let label: String = s(x, "label").replace('&', "&&").replace(['\t', '\n', '\r'], " ").chars().take(90).collect();
            let text = wide(&if s(x, "key").is_empty() { label } else { format!("{label}\t{}", s(x, "key")) });
            if let Some(kids) = x.get("kids").and_then(|k| k.as_array()) {
                let k = build(kids, false)?;
                AppendMenuW(m, MF_POPUP, k.0 as usize, PCWSTR(text.as_ptr()))?;
                continue;
            }
            let mut f = MF_STRING;
            if b(x, "off") { f |= MF_GRAYED; }
            if b(x, "check") { f |= MF_CHECKED; }
            let id = n(x, "i") as usize;
            AppendMenuW(m, f, FIRST + id.min(0xDFFF - FIRST), PCWSTR(text.as_ptr()))?;
        }
        Ok(m)
    }
}

impl App {
    /// Put our menus where WacOS looks for them.
    pub fn menubar(&self, menus: &Value) {
        let list = menus.as_array().cloned().unwrap_or_default();
        unsafe {
            if list.is_empty() { let _ = RemovePropW(self.hwnd, PROP); }
            else if let Ok(m) = build(&list, true) {
                let _ = SetPropW(self.hwnd, PROP, Some(HANDLE(m.0)));
                // the one before may still be open on screen, so only the one before that goes
                let [last, older] = self.menus_mac.replace([m, self.menus_mac.get()[0]]);
                let _ = last;
                if !older.is_invalid() { let _ = DestroyMenu(older); }
                return;
            }
        }
        self.menubar_gone();
    }
    pub fn menubar_gone(&self) {
        unsafe { let _ = RemovePropW(self.hwnd, PROP); for m in self.menus_mac.replace(Default::default()) { if !m.is_invalid() { let _ = DestroyMenu(m); } } }
    }
    /// WacOS's own menu for the green button, just under the pointer. False when WacOS isn't there.
    pub fn green_menu(&self) -> bool {
        let Some(sh) = shell() else { return false };
        unsafe {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let l = (p.x & 0xffff) as isize | (((p.y + 14) & 0xffff) << 16) as isize;
            PostMessageW(Some(sh), RegisterWindowMessageW(w!("ShellMenuVerde")), WPARAM(self.hwnd.0 as usize), LPARAM(l)).is_ok()
        }
    }
    fn work(&self) -> RECT {
        let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe { let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut m); }
        m.rcWork
    }
    /// The menu bar is always on top, so a window dragged under it would lose its own buttons.
    pub fn keep_below(&self, r: &mut RECT) -> bool {
        if shell().is_none() { return false; }
        let mut m = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); let _ = GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut m); }
        let d = m.rcWork.top - r.top;
        if d <= 0 || r.top < m.rcMonitor.top - 200 { return false; }
        r.top += d;
        r.bottom += d;
        true
    }
    /// Halves, quarters and the like, for the browser's own window menu.
    pub fn tile(&self, how: &str) {
        let (w, k) = (self.work(), 0);
        let (cx, cy) = ((w.left + w.right) / 2, (w.top + w.bottom) / 2);
        let want = match how {
            "left" => RECT { left: w.left, top: w.top, right: cx, bottom: w.bottom }, "right" => RECT { left: cx, top: w.top, right: w.right, bottom: w.bottom },
            "top" => RECT { left: w.left, top: w.top, right: w.right, bottom: cy }, "bottom" => RECT { left: w.left, top: cy, right: w.right, bottom: w.bottom },
            "tl" => RECT { left: w.left, top: w.top, right: cx, bottom: cy }, "tr" => RECT { left: cx, top: w.top, right: w.right, bottom: cy },
            "bl" => RECT { left: w.left, top: cy, right: cx, bottom: w.bottom }, "br" => RECT { left: cx, top: cy, right: w.right, bottom: w.bottom },
            "fill" => w,
            _ => { let (ww, hh) = ((w.right - w.left) * 7 / 10, (w.bottom - w.top) * 8 / 10); RECT { left: cx - ww / 2, top: cy - hh / 2, right: cx + ww / 2, bottom: cy + hh / 2 } }
        };
        unsafe {
            if IsZoomed(self.hwnd).as_bool() { let _ = ShowWindow(self.hwnd, SW_RESTORE); }
            // Windows adds an invisible border around windows; line up what you can see
            let (mut r, mut v) = (RECT::default(), RECT::default());
            let _ = GetWindowRect(self.hwnd, &mut r);
            if DwmGetWindowAttribute(self.hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as *mut _, std::mem::size_of::<RECT>() as u32).is_err() { v = r; }
            let (l, t, rr, bb) = (v.left - r.left + k, v.top - r.top, r.right - v.right, r.bottom - v.bottom);
            let _ = SetWindowPos(self.hwnd, None, want.left - l, want.top - t, want.right - want.left + l + rr, want.bottom - want.top + t + bb, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    /// Copy, paste and so on from a menu that isn't ours: the keys go to whatever has the keyboard in this window.
    pub fn edit(self: &std::rc::Rc<Self>, op: &str) {
        let k = match op { "undo" => b'Z', "redo" => b'Y', "cut" => b'X', "copy" => b'C', "paste" => b'V', "all" => b'A', _ => return };
        unsafe {
            if GetForegroundWindow() != self.hwnd { let _ = SetForegroundWindow(self.hwnd); }
            if GetForegroundWindow() != self.hwnd { return; }
            let key = |v: u16, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(v), dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
            let c = VK_CONTROL.0;
            SendInput(&[key(c, false), key(k as u16, false), key(k as u16, true), key(c, true)], std::mem::size_of::<INPUT>() as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_the_settings_file() {
        let m = parse("\u{feff}golden_gate=1\r\n# note=x\nno_equals\ndestaque=rosa  \ntema=escuro\norder=a|b=c\n");
        assert_eq!(m["golden_gate"], "1");
        assert_eq!(m["destaque"], "rosa");
        assert_eq!(m["order"], "a|b=c");
        assert_eq!(m.len(), 4);
        assert_eq!(accent(&m["destaque"]), "#F74F9E");
        assert_eq!(accent("multicor"), "#007AFF");
    }
}
