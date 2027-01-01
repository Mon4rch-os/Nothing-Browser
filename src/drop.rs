//! Dragging files, links and text into pages (layered WebViews don't get this for free), or onto the interface to open them.
use crate::{app, Over};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CompositionController3;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::Media::{Audio::{CoRegisterMessageFilter, IMessageFilter, IMessageFilter_Impl}, HTASK};
use windows::Win32::System::Com::{IDataObject, INTERFACEINFO, PENDINGMSG_WAITNOPROCESS, SERVERCALL_ISHANDLED, SERVERCALL_RETRYLATER};
use windows::Win32::System::Ole::*;
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;

#[implement(IDropTarget)]
struct Target(HWND);

impl Target {
    /// Is the pointer over the interface rather than a page?
    fn ours(&self, pt: &POINTL) -> bool { let Some(a) = app(self.0) else { return false }; let mut p = POINT { x: pt.x, y: pt.y }; unsafe { let _ = ScreenToClient(self.0, &mut p); } matches!(a.hit(p), Over::Ui | Over::None) }
    fn at(&self, pt: &POINTL) -> Option<(ICoreWebView2CompositionController3, POINT)> {
        let a = app(self.0)?;
        let mut p = POINT { x: pt.x, y: pt.y };
        unsafe { let _ = ScreenToClient(self.0, &mut p); }
        let o = a.hit(p);
        let (_, c, off) = a.view_of(o)?;
        Some((c.cast().ok()?, POINT { x: p.x - off.x, y: p.y - off.y }))
    }
}
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, d: Ref<IDataObject>, k: MODIFIERKEYS_FLAGS, pt: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        if let Some((c, p)) = self.at(pt) { let mut e = unsafe { (*fx).0 }; unsafe { let _ = c.DragEnter(d.as_ref(), k.0, p, &mut e); *fx = DROPEFFECT(e); } } else { unsafe { *fx = if self.ours(pt) { DROPEFFECT_COPY | DROPEFFECT_LINK } else { DROPEFFECT_NONE } & *fx; } }
        Ok(())
    }
    fn DragOver(&self, k: MODIFIERKEYS_FLAGS, pt: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        if let Some((c, p)) = self.at(pt) { let mut e = unsafe { (*fx).0 }; unsafe { let _ = c.DragOver(k.0, p, &mut e); *fx = DROPEFFECT(e); } } else { unsafe { *fx = if self.ours(pt) { DROPEFFECT_COPY | DROPEFFECT_LINK } else { DROPEFFECT_NONE } & *fx; } }
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        for o in [Over::Page, Over::Side] { if let Some((_, c, _)) = app(self.0).and_then(|a| a.view_of(o)) { if let Ok(c) = c.cast::<ICoreWebView2CompositionController3>() { unsafe { let _ = c.DragLeave(); } } } }
        Ok(())
    }
    fn Drop(&self, d: Ref<IDataObject>, k: MODIFIERKEYS_FLAGS, pt: &POINTL, fx: *mut DROPEFFECT) -> Result<()> {
        if let Some((c, p)) = self.at(pt) { let mut e = unsafe { (*fx).0 }; unsafe { let _ = c.Drop(d.as_ref(), k.0, p, &mut e); *fx = DROPEFFECT(e); } }
        else if let (true, Some(d), Some(a)) = (self.ours(pt), d.as_ref(), app(self.0)) { if let Some(t) = what(d) { a.say(serde_json::json!({"t":"dropped","url":t})); unsafe { *fx = DROPEFFECT_COPY & *fx; } } }
        Ok(())
    }
}
/// A file, an address or some text, in that order.
fn what(d: &IDataObject) -> Option<String> {
    use windows::Win32::System::{Com::{DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL}, Memory::{GlobalLock, GlobalSize, GlobalUnlock}, DataExchange::RegisterClipboardFormatW};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    let read = |cf: u16, f: &dyn Fn(HGLOBAL) -> Option<String>| unsafe { let mut m = d.GetData(&FORMATETC { cfFormat: cf, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }).ok()?; let r = f(m.u.hGlobal); ReleaseStgMedium(&mut m); r };
    let text = |h: HGLOBAL| unsafe { let n = GlobalSize(h) / 2; let p = GlobalLock(h) as *const u16; if p.is_null() { return None; } let s = std::slice::from_raw_parts(p, n); let s = String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(n)]); let _ = GlobalUnlock(h); let s: String = s.trim().chars().take(4000).collect(); (!s.is_empty()).then_some(s) };
    let file = |h: HGLOBAL| unsafe { let mut b = [0u16; 1024]; let n = DragQueryFileW(HDROP(h.0), 0, Some(&mut b)) as usize; (n > 0).then(|| crate::file_url(&String::from_utf16_lossy(&b[..n]))) };
    let url = unsafe { RegisterClipboardFormatW(w!("UniformResourceLocatorW")) } as u16;
    read(15, &file).or_else(|| read(url, &text)).or_else(|| read(13, &text))
}
pub fn register(hwnd: HWND) { let t: IDropTarget = Target(hwnd).into(); unsafe { let _ = RegisterDragDrop(hwnd, &t); } }

/// While the engine is asked for something (a new tab, say), Windows waits in a loop of its own, and by default it throws
/// away clicks that arrive meanwhile. A lost release once left the whole window dead. This leaves them in the queue.
#[implement(IMessageFilter)]
struct Patient;
impl IMessageFilter_Impl for Patient_Impl {
    fn HandleInComingCall(&self, _: u32, _: HTASK, _: u32, _: *const INTERFACEINFO) -> u32 { SERVERCALL_ISHANDLED.0 as u32 }
    fn RetryRejectedCall(&self, _: HTASK, ticks: u32, why: u32) -> u32 { if why == SERVERCALL_RETRYLATER.0 as u32 && ticks < 5000 { 100 } else { u32::MAX } }
    fn MessagePending(&self, _: HTASK, _: u32, _: u32) -> u32 { crate::util::trace(|| "  waiting call kept a message".into()); PENDINGMSG_WAITNOPROCESS.0 as u32 }
}
pub fn keep_clicks() { let f: IMessageFilter = Patient.into(); unsafe { let _ = CoRegisterMessageFilter(&f, None); } }
