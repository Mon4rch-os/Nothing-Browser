//! Joins the interface to the window: when it is drawn, and what the mouse and keyboard mean to it.
use crate::{ui, util, App};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::Ime::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_FRAME: u32 = WM_APP + 9;
pub const WM_WAKE: u32 = WM_APP + 10;
pub const T_UI: usize = 6;
pub const T_REST: usize = 9;

/// Waits for the screen to finish a picture, then asks for the next one. Asleep unless something moves.
struct Pulse { ev: isize, hwnd: isize, stop: AtomicBool }
impl Pulse {
    fn new(hwnd: HWND) -> Arc<Pulse> {
        let ev = unsafe { CreateEventW(None, false, false, None) }.unwrap_or_default();
        let p = Arc::new(Pulse { ev: ev.0 as isize, hwnd: hwnd.0 as isize, stop: AtomicBool::new(false) });
        let q = p.clone();
        let _ = std::thread::Builder::new().name("pulse".into()).stack_size(64 * 1024).spawn(move || unsafe {
            loop {
                WaitForSingleObject(HANDLE(q.ev as *mut _), INFINITE);
                if q.stop.load(Ordering::Relaxed) { break; }
                // with the screen off there is nothing to wait for, so a pause keeps this from spinning
                let t = std::time::Instant::now();
                if DwmFlush().is_err() || t.elapsed().as_micros() < 300 { std::thread::sleep(std::time::Duration::from_millis(6)); }
                let _ = PostMessageW(Some(HWND(q.hwnd as *mut _)), WM_FRAME, WPARAM(0), LPARAM(0));
            }
            let _ = CloseHandle(HANDLE(q.ev as *mut _));
        });
        p
    }
    fn go(&self) { unsafe { let _ = SetEvent(HANDLE(self.ev as *mut _)); } }
}
impl Drop for Face { fn drop(&mut self) { self.pulse.stop.store(true, Ordering::Relaxed); self.pulse.go(); } }

pub struct Face { ui: RefCell<ui::Ui>, queue: RefCell<VecDeque<Value>>, posted: Cell<bool>, asked: Cell<bool>, last: Cell<std::time::Instant>, start: std::time::Instant, pulse: Arc<Pulse>, high: Cell<u16>, clip: Cell<([f32; 4], f32)>, pub frames: Cell<u64>, pub spent: Cell<f64>, broken: Cell<u32>, resting: Cell<bool>, bare: Cell<Option<std::time::Instant>>, chip: Cell<(i32, i32, i32, i32)> }
impl Face {
    /// Treat the interface as if nothing had happened for a while.
    pub fn idle(&self) { self.last.set(self.last.get().checked_sub(std::time::Duration::from_secs(60)).unwrap_or(self.last.get())); }
    pub fn new(hwnd: HWND) -> Result<Face> {
        let mut u = ui::Ui::new()?; u.wnd = hwnd.0 as isize;
        let h = hwnd.0 as isize;
        u.wake = Some(Arc::new(move || unsafe { let _ = PostMessageW(Some(HWND(h as *mut _)), WM_WAKE, WPARAM(0), LPARAM(0)); }));
        let now = std::time::Instant::now();
        Ok(Face { ui: RefCell::new(u), queue: Default::default(), posted: Cell::new(false), asked: Cell::new(false), last: Cell::new(now), start: now, pulse: Pulse::new(hwnd), high: Cell::new(0), clip: Cell::new(([-1.0; 4], 0.0)), frames: Cell::new(0), spent: Cell::new(0.0), broken: Cell::new(0), resting: Cell::new(true), bare: Cell::new(None), chip: Cell::new((0, 0, 0, 0)) })
    }
}

impl App {
    /// Do something with the interface, unless it is busy with something else right now.
    pub fn with_ui<R>(&self, f: impl FnOnce(&mut ui::Ui) -> R) -> Option<R> { self.face.ui.try_borrow_mut().ok().map(|mut u| f(&mut u)) }
    /// Tell the interface something. It arrives after the current work is done, in order.
    pub fn say(&self, v: Value) {
        util::trace(|| format!("> {}", v.to_string().chars().take(4000).collect::<String>()));
        self.face.queue.borrow_mut().push_back(v);
        if !self.face.posted.replace(true) { unsafe { let _ = PostMessageW(Some(self.hwnd), crate::WM_PUMP, WPARAM(0), LPARAM(0)); } }
    }
    /// Pass messages both ways until there are none left, then draw.
    pub fn pump(self: &Rc<Self>) {
        self.face.posted.set(false);
        loop {
            let l: Vec<Value> = self.face.queue.borrow_mut().drain(..).collect();
            if l.is_empty() { break; }
            let mut l = VecDeque::from(l);
            let ok = self.with_ui(|u| { u.now = self.ui_now(); while let Some(v) = l.pop_front() { u.on(&v); } }).is_some();
            if !ok { let mut q = self.face.queue.borrow_mut(); for v in l.into_iter().rev() { q.push_front(v); } drop(q); if !self.face.posted.replace(true) { unsafe { SetTimer(Some(self.hwnd), T_UI, 10, None); } } return; }
            self.drain();
        }
        self.after();
    }
    fn drain(self: &Rc<Self>) {
        loop {
            let l = self.with_ui(|u| std::mem::take(&mut u.out)).unwrap_or_default();
            if l.is_empty() { break; }
            for v in l { util::trace(|| format!("< {}", v.to_string().chars().take(4000).collect::<String>())); self.handle(&v); if self.gone() { return; } }
        }
    }
    fn gone(&self) -> bool { !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() }
    fn ui_now(&self) -> f64 { self.face.start.elapsed().as_secs_f64() * 1000.0 }
    /// After anything happened: carry out what the interface wants and show the change.
    pub fn after(self: &Rc<Self>) {
        self.drain(); if self.gone() { return; }
        let Some((busy, due)) = self.with_ui(|u| (u.dirty[0] || u.dirty[1] || u.dirty[2] && u.chip.is_some(), u.due())) else { return };
        match due { Some(d) => unsafe { SetTimer(Some(self.hwnd), T_UI, (d.ceil() as u32).clamp(1, 60_000), None); }, None => unsafe { let _ = KillTimer(Some(self.hwnd), T_UI); } }
        if busy && !self.face.asked.get() && !self.hidden.get() { if self.face.last.get().elapsed().as_micros() > 3500 { self.draw_ui(); } else { self.ask_frame(); } }
    }
    fn ask_frame(&self) { if !self.face.asked.replace(true) { self.face.pulse.go(); } }
    pub fn on_frame(self: &Rc<Self>) { self.face.asked.set(false); if !self.hidden.get() { self.draw_ui(); } }
    pub fn on_ui_timer(self: &Rc<Self>) { let now = self.ui_now(); self.with_ui(|u| u.tick(now)); if !self.face.queue.borrow().is_empty() { self.pump(); } else { self.after(); } }
    pub fn size_ui(self: &Rc<Self>) { let c = self.client(); if c.right <= 0 || c.bottom <= 0 { return; } let k = self.scale() as f32; self.with_ui(|u| u.size(c.right as f32, c.bottom as f32, k)); self.drain(); if !self.gone() && !self.hidden.get() { self.draw_ui(); } }
    /// Some time after the last picture, memory that was only needed for speed is given back.
    pub fn on_rest(&self) {
        // the top layer has been empty for a while
        if self.face.bare.get().is_some_and(|t| t.elapsed().as_millis() > 2300) { self.face.bare.set(None); if let Some(s) = &self.stage { s.free(ui::OVER); } unsafe { SetTimer(Some(self.hwnd), T_REST, 14_000, None); } return; }
        let idle = self.face.last.get().elapsed().as_secs(); if idle < 14 && !self.hidden.get() { return; } unsafe { let _ = KillTimer(Some(self.hwnd), T_REST); } self.face.resting.set(true); let all = self.hidden.get(); self.with_ui(|u| u.g.rest(all)); }
    /// Draw what changed. Runs at most once for every picture on the screen.
    pub fn draw_ui(self: &Rc<Self>) {
        let Some(st) = &self.stage else { return };
        if self.face.resting.replace(false) { unsafe { SetTimer(Some(self.hwnd), T_REST, 15_000, None); } }
        let (now, c) = (self.ui_now(), self.client()); if c.right <= 0 || c.bottom <= 0 { return; }
        let t0 = std::time::Instant::now();
        let res = self.with_ui(|u| -> Result<bool> {
            u.tick(now); u.real_glass = st.real_glass(); if !st.ready() { st.attach(&u.g.d2)?; u.redraw(); }
            let k = u.k(); let size = (c.right as f32 / k, c.bottom as f32 / k);
            for l in [ui::BASE, ui::OVER] { if !u.dirty[l] { continue; }
                // is there anything on top at all? Without its surface this is found out first
                if l == ui::OVER && !st.has(l) { let b = u.g.blank()?; unsafe { b.BeginDraw(); } u.g.begin(b.clone(), k, (0.0, 0.0), size); u.paint(l); unsafe { b.EndDraw(None, None)?; } if !u.g.used.get() { continue; } }
                st.draw(l, 0, 0, c.right, c.bottom, |ctx, off| { u.g.begin(ctx, k, off, size); u.paint(l); })?;
                if l == ui::OVER { if u.g.used.get() { self.face.bare.set(None); } else if self.face.bare.get().is_none() { self.face.bare.set(Some(std::time::Instant::now())); unsafe { SetTimer(Some(self.hwnd), T_REST, 2500, None); } self.face.resting.set(true); } }
            }
            match u.chip { None => { st.free(ui::CHIP); u.dirty[ui::CHIP] = false; } Some(q) => { let (x, y) = ((q.x * k).round() as i32, (q.y * k).round() as i32); let at = (x, y, (q.w * k).ceil() as i32, (q.h * k).ceil() as i32); if self.face.chip.replace(at) != at || !st.has(ui::CHIP) { u.dirty[ui::CHIP] = true; } if u.dirty[ui::CHIP] { st.draw(ui::CHIP, at.0, at.1, at.2, at.3, |ctx, off| { u.g.begin(ctx, k, off, (at.2 as f32 / k, at.3 as f32 / k)); u.paint(ui::CHIP); })?; } } }
            st.panes(&u.panes, u.k())?;
            let cl = u.clip_px(); if self.face.clip.replace(cl) != cl { st.window(cl.0, cl.1)?; }
            Ok(u.animating())
        });
        self.face.spent.set(self.face.spent.get() + t0.elapsed().as_secs_f64() * 1000.0); self.face.last.set(std::time::Instant::now()); self.face.frames.set(self.face.frames.get() + 1);
        match res {
            Some(Ok(more)) => { self.face.broken.set(0); if more { self.ask_frame(); } }
            Some(Err(e)) => {
                // the graphics card went away (driver update, sleep): start over with a fresh one
                let n = self.face.broken.get() + 1; self.face.broken.set(n); if n < 6 { util::log(&format!("drawing: {e}")); }
                st.detach(); self.with_ui(|u| u.renew()); if n < 40 { unsafe { SetTimer(Some(self.hwnd), T_UI, 60 * n.min(20), None); } self.with_ui(|u| u.redraw()); }
            }
            None => self.ask_frame(),
        }
        let left = self.with_ui(|u| !u.out.is_empty()).unwrap_or(false); if left { self.drain(); if !self.gone() { self.after(); } }
    }

    // ---------------------------------------------------------------- mouse and keyboard
    fn to_ui(&self, p: POINT) -> (f32, f32) { let k = self.with_ui(|u| u.k()).unwrap_or(1.0); (p.x as f32 / k, p.y as f32 / k) }
    pub fn ui_wants(&self, p: POINT) -> bool { let (x, y) = self.to_ui(p); self.face.ui.try_borrow().map(|u| u.wants(x, y)).unwrap_or(false) }
    pub fn ui_mouse(self: &Rc<Self>, msg: u32, p: POINT, wp: WPARAM) {
        let (x, y) = self.to_ui(p); let now = self.ui_now(); let m = ui::Mods { ctrl: wp.0 & 8 != 0, shift: wp.0 & 4 != 0, alt: unsafe { GetKeyState(VK_MENU.0 as i32) } < 0 };
        let side = if (wp.0 >> 16) & 0xffff == 2 { 4 } else { 3 }; let turn = ((wp.0 >> 16) & 0xffff) as i16 as f32 / 120.0;
        self.with_ui(|u| { u.now = now; match msg {
            WM_MOUSEMOVE => u.mouse_move(x, y),
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => u.mouse_down(x, y, 0, m), WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => u.mouse_down(x, y, 1, m), WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => u.mouse_down(x, y, 2, m), WM_XBUTTONDOWN | WM_XBUTTONDBLCLK => u.mouse_down(x, y, side, m),
            WM_LBUTTONUP => u.mouse_up(x, y, 0, m), WM_RBUTTONUP => u.mouse_up(x, y, 1, m), WM_MBUTTONUP => u.mouse_up(x, y, 2, m), WM_MOUSEWHEEL => u.wheel(x, y, turn, m), WM_MOUSEHWHEEL => u.wheel(x, y, -turn, m), _ => {}
        } });
        self.after();
    }
    pub fn ui_leave(self: &Rc<Self>) { let now = self.ui_now(); self.with_ui(|u| { u.now = now; u.mouse_leave(); }); self.after(); }
    pub fn ui_lost(self: &Rc<Self>) { self.with_ui(|u| u.mouse_lost()); self.after(); }
    pub fn ui_cursor(&self) { let c = self.face.ui.try_borrow().map(|u| u.cursor()).unwrap_or_default(); let i = match c { ui::Cur::Hand => IDC_HAND, ui::Cur::Text => IDC_IBEAM, ui::Cur::WE => IDC_SIZEWE, ui::Cur::NS => IDC_SIZENS, _ => IDC_ARROW }; unsafe { if let Ok(h) = LoadCursorW(None, i) { SetCursor(Some(h)); } } }
    /// True when the interface used the key.
    pub fn ui_key(self: &Rc<Self>, k: &str) -> bool { let now = self.ui_now(); let m = ui::Mods { ctrl: k.contains("Ctrl+"), shift: k.contains("Shift+"), alt: k.contains("Alt+") }; let r = self.with_ui(|u| { u.now = now; u.key(k, m) }).unwrap_or(false); self.after(); r }
    pub fn ui_char(self: &Rc<Self>, w: u16) {
        let h = self.face.high.replace(0); let c = if (0xD800..0xDC00).contains(&w) { self.face.high.set(w); return; } else if (0xDC00..0xE000).contains(&w) { char::decode_utf16([h, w]).next().and_then(|r| r.ok()) } else { char::from_u32(w as u32) };
        let now = self.ui_now(); if let Some(c) = c.filter(|c| !c.is_control()) { self.with_ui(|u| { u.now = now; u.chr(c); }); self.after(); }
    }
    /// Put the window for composing characters (Japanese, Chinese and others) at the caret.
    pub fn ui_compose(&self) { if let Some(Some((x, y, h))) = self.with_ui(|u| u.caret_at()) { unsafe { let c = ImmGetContext(self.hwnd); if c.is_invalid() { return; } let p = POINT { x: x as i32, y: y as i32 }; let _ = ImmSetCompositionWindow(c, &COMPOSITIONFORM { dwStyle: CFS_POINT, ptCurrentPos: p, ..Default::default() }); let _ = ImmSetCandidateWindow(c, &CANDIDATEFORM { dwIndex: 0, dwStyle: CFS_EXCLUDE, ptCurrentPos: p, rcArea: RECT { left: p.x, top: p.y, right: p.x + 1, bottom: p.y + h as i32 } }); let _ = ImmReleaseContext(self.hwnd, c); } } }
    /// Everything the interface needs to begin. Pages can come later; the window is already usable.
    pub fn hello(self: &Rc<Self>) {
        let (at, db) = if util::NOTHING { util::dotbar() } else { (0, Value::Null) }; self.dotbar_at.set(at); let look = if util::NOTHING { util::wothing() } else { crate::mac::look() }; *self.mac_look.borrow_mut() = look.clone(); let l = util::load; let data = if self.file.is_empty() { Value::Null } else { l(&self.file) };
        // the first start of a new generation keeps a copy of the settings as they were
        let set = l("settings"); if set.get("v").and_then(|v| v.as_i64()).is_some_and(|v| v < util::SCHEMA) { let old = if set["v"].as_i64() < Some(20) { "settings-1.4" } else if set["v"].as_i64() >= Some(32) { "settings-3.2" } else if set["v"].as_i64() >= Some(30) { "settings-3.0" } else { "settings-2.0" }; if !util::exists(old) { util::save(old, &set.to_string()); } }
        self.say(json!({"t":"init","version":util::VERSION,"engine":"","settings":set,"data":data,"seed":self.seed.take(),"bookmarks":l("bookmarks"),"sites":l("sites"),"downloads":l("downloads"),"notes":l("notes"),"history":l("history"),"dotbar":db,"mac":look,"private":self.private,"file":self.file,"urls":self.urls.take()}));
        self.say(json!({"t":"max","on":unsafe { IsZoomed(self.hwnd) }.as_bool()}));
        self.pump();
    }
}
