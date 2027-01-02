//! The picture: live pages and the interface are separate layers in one window (Windows.UI.Composition),
//! so the frame can open over a running page, and pages can slide, fade and step back while they play.
use windows::core::*;
use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::DirectX::{DirectXAlphaMode, DirectXPixelFormat};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectSource_Impl, IGraphicsEffect_Impl};
use windows::Win32::Foundation::{E_NOTIMPL, HWND, POINT, SIZE};
use windows::Win32::Graphics::Direct2D::{CLSID_D2D1GaussianBlur, CLSID_D2D1Saturation, ID2D1Device, ID2D1DeviceContext};
use windows::Win32::System::WinRT::Composition::{ICompositionDrawingSurfaceInterop, ICompositorInterop};
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl, GRAPHICS_EFFECT_PROPERTY_MAPPING};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::*;
use windows::System::DispatcherQueueController;
use windows::UI::Composition::{Desktop::DesktopWindowTarget, *};
use windows::UI::Color;
use windows_numerics::{Vector2, Vector3};

/// The interface's layers. A surface costs graphics memory (8 MB for a full HD window), so one that shows nothing isn't there.
struct Faces { dev: CompositionGraphicsDevice, surf: [Option<CompositionDrawingSurface>; 3], size: [(i32, i32); 3] }
pub struct Stage {
    comp: Compositor,
    faces: std::cell::RefCell<Option<Faces>>,
    vis: [SpriteVisual; 3],
    between: ContainerVisual,
    sheets: std::cell::RefCell<Vec<(SpriteVisual, RectangleClip, crate::ui::Pane, bool)>>,
    frost: std::cell::RefCell<Option<Option<CompositionEffectFactory>>>,
    root: ContainerVisual,
    _target: DesktopWindowTarget,
    blur: SpriteVisual,
    bg: SpriteVisual,
    pages: ContainerVisual,
    clip: RectangleClip,
    glass: std::cell::Cell<Glass>,
    awake: std::cell::Cell<bool>,
    back: std::cell::Cell<Option<f32>>,
    crisp: std::cell::Cell<bool>,
    solid: std::cell::Cell<bool>,
    films: std::cell::RefCell<Vec<(ContainerVisual, Vec<Film>)>>,
}
/// How see-through the window is. `tint` is the colour laid over the blur, `page` the opacity of web pages,
/// `idle` how much of both is left while another window has the focus.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glass { pub on: bool, pub blur: bool, pub tint: f32, pub page: f32, pub idle: f32 }
const ONE: Vector2 = Vector2 { X: 1.0, Y: 1.0 };
fn v3(x: f32, y: f32, z: f32) -> Vector3 { Vector3 { X: x, Y: y, Z: z } }

/// The compositor needs one message queue per thread, and every window shares this thread.
fn queue() -> Result<()> {
    thread_local! { static Q: std::cell::RefCell<Option<DispatcherQueueController>> = const { std::cell::RefCell::new(None) }; }
    if Q.with(|q| q.borrow().is_some()) { return Ok(()); }
    unsafe {
        // looked up at run time, so the exe still starts where this DLL is missing
        type Make = unsafe extern "system" fn(DispatcherQueueOptions, *mut *mut core::ffi::c_void) -> HRESULT;
        let make: Make = std::mem::transmute(GetProcAddress(LoadLibraryW(w!("coremessaging.dll"))?, s!("CreateDispatcherQueueController")).ok_or(Error::from_thread())?);
        let mut raw = std::ptr::null_mut();
        make(DispatcherQueueOptions { dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_NONE }, &mut raw).ok()?;
        Q.with(|q| *q.borrow_mut() = Some(DispatcherQueueController::from_raw(raw)));
    }
    Ok(())
}

/// The see-through layer of a page and the page in it.
fn inside(v: &Visual) -> Option<(ContainerVisual, ContainerVisual)> { let l: ContainerVisual = v.cast::<ContainerVisual>().ok()?.Children().ok()?.into_iter().next()?.cast().ok()?; let w = l.Children().ok()?.into_iter().next()?.cast().ok()?; Some((l, w)) }
type Film = (SpriteVisual, CompositionVisualSurface, RectangleClip, [f32; 5]);

impl Stage {
    pub fn new(hwnd: HWND) -> Result<Stage> {
        unsafe {
            queue()?;
            let comp = Compositor::new()?;
            let target = comp.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)?;
            let root = comp.CreateContainerVisual()?;
            root.SetRelativeSizeAdjustment(ONE)?;
            target.SetRoot(&root)?;
            let blur = comp.CreateSpriteVisual()?;
            blur.SetRelativeSizeAdjustment(ONE)?;
            blur.SetIsVisible(false)?;
            let bg = comp.CreateSpriteVisual()?;
            bg.SetRelativeSizeAdjustment(ONE)?;
            let pages = comp.CreateContainerVisual()?;
            pages.SetRelativeSizeAdjustment(ONE)?;
            let vis = [comp.CreateSpriteVisual()?, comp.CreateSpriteVisual()?, comp.CreateSpriteVisual()?];
            let between = comp.CreateContainerVisual()?;
            between.SetRelativeSizeAdjustment(ONE)?;
            let kids = root.Children()?;
            kids.InsertAtTop(&blur)?;
            kids.InsertAtTop(&bg)?;
            kids.InsertAtTop(&pages)?;
            kids.InsertAtTop(&vis[0])?;
            kids.InsertAtTop(&vis[2])?;
            kids.InsertAtTop(&between)?;
            kids.InsertAtTop(&vis[1])?;
            let clip = comp.CreateRectangleClip()?;
            Ok(Stage { comp, faces: Default::default(), vis, between, sheets: Default::default(), frost: Default::default(), root, _target: target, blur, bg, pages, clip, glass: std::cell::Cell::new(Glass { on: false, blur: false, tint: 1.0, page: 1.0, idle: 1.0 }), awake: std::cell::Cell::new(true), back: std::cell::Cell::new(None), crisp: std::cell::Cell::new(false), solid: std::cell::Cell::new(false), films: Default::default() })
        }
    }
    pub fn color(&self, rgb: u32) -> Result<()> {
        let b = self.comp.CreateColorBrushWithColor(Color { A: 255, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 })?;
        self.bg.SetBrush(&b)
    }
    /// Turn the glass on or off. The blur is the live picture behind the window, moving wallpapers included.
    pub fn set_glass(&self, g: Glass) -> Result<()> {
        if g == self.glass.get() { return Ok(()); }
        if g.blur && self.blur.Brush().is_err() { self.blur.SetBrush(&self.comp.CreateHostBackdropBrush()?)?; }
        self.blur.SetIsVisible(g.on && g.blur)?;
        if g.on { self.pages.SetClip(&self.clip)?; } else { self.pages.SetClip(None)?; }
        self.glass.set(g);
        self.levels(260)
    }
    /// A page that is already see-through keeps its text at full strength.
    pub fn crisp(&self, on: bool) { if self.crisp.replace(on) != on { let _ = self.levels(260); } }
    pub fn focus(&self, on: bool) { if self.awake.replace(on) != on { let _ = self.levels(260); } }
    /// While a video fills the screen, or for as long as you like, nothing behind the window shows through.
    pub fn solid(&self, on: bool, blur: bool) { if self.solid.replace(on) == on { return; } let g = self.glass.get(); let _ = self.blur.SetIsVisible(g.on && g.blur && blur); let _ = self.levels(if blur { 160 } else { 0 }); }
    pub fn see_through(&self) -> bool { let g = self.glass.get(); g.on && !self.crisp.get() && (g.page < 0.995 || g.idle < 0.995) }
    fn page_level(&self) -> f32 { let g = self.glass.get(); if !g.on || self.solid.get() { 1.0 } else { (if self.crisp.get() { 1.0 } else { g.page }) * if self.awake.get() { 1.0 } else { g.idle } } }
    fn levels(&self, ms: i64) -> Result<()> {
        let (g, e) = (self.glass.get(), self.ease(true)?);
        let t = if !g.on || self.solid.get() { 1.0 } else { g.tint * if self.awake.get() { 1.0 } else { g.idle } };
        self.fade(&self.bg.cast()?, None, t, ms, &e, 1.0)?;
        let k = self.page_level(); for p in self.pages.Children()? { if let Some((l, _)) = inside(&p) { self.fade(&l.cast()?, None, k, ms, &e, 1.0)?; } }
        Ok(())
    }
    /// With glass on, pages are cut to the inside of the frame. Set for every picture while the frame moves, so both stay together.
    pub fn window(&self, r: [f32; 4], radius: f32) -> Result<()> {
        let c = &self.clip;
        let k = Vector2 { X: radius, Y: radius };
        c.SetTopLeftRadius(k)?; c.SetTopRightRadius(k)?; c.SetBottomLeftRadius(k)?; c.SetBottomRightRadius(k)?;
        c.SetLeft(r[0])?; c.SetTop(r[1])?; c.SetRight(r[2])?; c.SetBottom(r[3])
    }

    // ---------------------------------------------------------------- the interface's own layers
    pub fn ready(&self) -> bool { self.faces.borrow().is_some() }
    pub fn detach(&self) { *self.faces.borrow_mut() = None; }
    pub fn attach(&self, d2: &ID2D1Device) -> Result<()> {
        let dev = unsafe { self.comp.cast::<ICompositorInterop>()?.CreateGraphicsDevice(d2)? };
        *self.faces.borrow_mut() = Some(Faces { dev, surf: [None, None, None], size: [(0, 0); 3] }); Ok(())
    }
    pub fn has(&self, layer: usize) -> bool { self.faces.borrow().as_ref().is_some_and(|f| f.surf[layer].is_some()) }
    /// Take a layer off the screen and give its memory back.
    pub fn free(&self, layer: usize) { if let Some(f) = self.faces.borrow_mut().as_mut() { if f.surf[layer].take().is_some() { let _ = self.vis[layer].SetBrush(None); f.size[layer] = (0, 0); } } }
    /// Draw a layer. `x`, `y`, `w` and `h` say where in the window it lies.
    pub fn draw(&self, layer: usize, x: i32, y: i32, w: i32, h: i32, f: impl FnOnce(ID2D1DeviceContext, (f32, f32))) -> Result<()> {
        let mut fs = self.faces.borrow_mut(); let Some(fs) = fs.as_mut() else { return Ok(()) }; let v = &self.vis[layer];
        unsafe {
            if fs.surf[layer].is_none() {
                let s = fs.dev.CreateDrawingSurface(windows::Foundation::Size { Width: w as f32, Height: h as f32 }, DirectXPixelFormat::B8G8R8A8UIntNormalized, DirectXAlphaMode::Premultiplied)?;
                let b = self.comp.CreateSurfaceBrushWithSurface(&s)?; b.SetStretch(CompositionStretch::None)?; b.SetHorizontalAlignmentRatio(0.0)?; b.SetVerticalAlignmentRatio(0.0)?; b.SetBitmapInterpolationMode(CompositionBitmapInterpolationMode::NearestNeighbor)?; v.SetBrush(&b)?;
                fs.surf[layer] = Some(s); fs.size[layer] = (0, 0);
            }
            let s = fs.surf[layer].as_ref().unwrap().cast::<ICompositionDrawingSurfaceInterop>()?;
            if fs.size[layer] != (w, h) { s.Resize(SIZE { cx: w, cy: h })?; v.SetSize(Vector2 { X: w as f32, Y: h as f32 })?; fs.size[layer] = (w, h); }
            v.SetOffset(v3(x as f32, y as f32, 0.0))?;
            let mut at = POINT::default();
            let ctx: ID2D1DeviceContext = s.BeginDraw(None, &mut at)?;
            f(ctx, (at.x as f32, at.y as f32));
            s.EndDraw()
        }
    }
    /// Can menus blur what is behind them here?
    pub fn real_glass(&self) -> bool {
        let mut f = self.frost.borrow_mut();
        f.get_or_insert_with(|| { let go = || -> Result<CompositionEffectFactory> { let src: IGraphicsEffectSource = CompositionEffectSourceParameter::Create(h!("behind"))?.cast()?; let blur: IGraphicsEffectSource = Effect { id: CLSID_D2D1GaussianBlur, props: vec![P::F(24.0), P::U(1), P::U(1)], src, name: Default::default() }.into(); let full: IGraphicsEffect = Effect { id: CLSID_D2D1Saturation, props: vec![P::F(1.5)], src: blur, name: Default::default() }.into(); self.comp.CreateEffectFactory(&full) }; match go() { Ok(f) => Some(f), Err(e) => { crate::util::log(&format!("no blur behind menus: {e}")); None } } }).is_some()
    }
    /// Lay a blurred sheet under every menu and window of the top layer.
    pub fn panes(&self, l: &[crate::ui::Pane], k: f32) -> Result<()> {
        if l.is_empty() && self.sheets.borrow().iter().all(|s| !s.3) { return Ok(()); } if !self.real_glass() { return Ok(()); }
        let mut sh = self.sheets.borrow_mut(); let f = self.frost.borrow(); let Some(Some(f)) = f.as_ref() else { return Ok(()) };
        for (i, p) in l.iter().enumerate() {
            if i >= sh.len() { let v = self.comp.CreateSpriteVisual()?; let b = f.CreateBrush()?; b.SetSourceParameter(h!("behind"), &self.comp.CreateBackdropBrush()?)?; v.SetBrush(&b)?; let c = self.comp.CreateRectangleClip()?; v.SetClip(&c)?; self.between.Children()?.InsertAtTop(&v)?; sh.push((v, c, crate::ui::Pane { r: Default::default(), rad: -1.0, a: -1.0 }, true)); }
            let (v, c, was, on) = &mut sh[i]; if was == p && *on { continue; }
            let q = p.r; let rad = Vector2 { X: p.rad * k, Y: p.rad * k }; v.SetOffset(v3(q.x * k, q.y * k, 0.0))?; v.SetSize(Vector2 { X: q.w * k, Y: q.h * k })?; c.SetRight(q.w * k)?; c.SetBottom(q.h * k)?; c.SetTopLeftRadius(rad)?; c.SetTopRightRadius(rad)?; c.SetBottomLeftRadius(rad)?; c.SetBottomRightRadius(rad)?; v.SetOpacity(p.a.clamp(0.0, 1.0))?; if !*on { v.SetIsVisible(true)?; } *was = *p; *on = true;
        }
        for s in sh.iter_mut().skip(l.len()) { if s.3 { s.0.SetIsVisible(false)?; s.3 = false; } }
        Ok(())
    }
    pub fn page(&self) -> Result<ContainerVisual> {
        // the page itself lies two layers down: the one in between is see-through, and solid videos go on top of that
        let (v, l, w) = (self.comp.CreateContainerVisual()?, self.comp.CreateContainerVisual()?, self.comp.CreateContainerVisual()?);
        for x in [&l, &w] { x.SetRelativeSizeAdjustment(ONE)?; }
        l.Children()?.InsertAtTop(&w)?; l.SetOpacity(self.page_level())?; v.Children()?.InsertAtTop(&l)?;
        v.SetOpacity(0.0)?;
        self.pages.Children()?.InsertAtTop(&v)?;
        Ok(v)
    }
    /// Where the engine draws the page.
    pub fn inner(v: &ContainerVisual) -> ContainerVisual { v.cast::<Visual>().ok().and_then(|x| inside(&x)).map(|x| x.1).unwrap_or_else(|| v.clone()) }
    /// The same picture of these parts of the page once more, solid. A moving wallpaper then can't play through a video.
    pub fn films(&self, v: &ContainerVisual, l: &[[f32; 5]]) -> Result<()> {
        let mut all = self.films.borrow_mut(); let n = match all.iter().position(|x| x.0 == *v) { Some(n) => n, None if l.is_empty() => return Ok(()), None => { all.push((v.clone(), vec![])); all.len() - 1 } }; let have = &mut all[n].1;
        while have.len() > l.len() { if let Some(f) = have.pop() { v.Children()?.Remove(&f.0)?; } }
        for (i, q) in l.iter().enumerate() {
            if i >= have.len() { let (sp, vs) = (self.comp.CreateSpriteVisual()?, self.comp.CreateVisualSurface()?); vs.SetSourceVisual(&Stage::inner(v))?; let b = self.comp.CreateSurfaceBrushWithSurface(&vs)?; b.SetStretch(CompositionStretch::Fill)?; sp.SetBrush(&b)?; let c = self.comp.CreateRectangleClip()?; sp.SetClip(&c)?; v.Children()?.InsertAtTop(&sp)?; have.push((sp, vs, c, [-1.0; 5])); }
            let f = &mut have[i]; if f.3 == *q { continue; } f.3 = *q; let z = Vector2 { X: q[2], Y: q[3] };
            f.1.SetSourceOffset(Vector2 { X: q[0], Y: q[1] })?; f.1.SetSourceSize(z)?; f.0.SetOffset(v3(q[0], q[1], 0.0))?; f.0.SetSize(z)?;
            let k = Vector2 { X: q[4], Y: q[4] }; f.2.SetTopLeftRadius(k)?; f.2.SetTopRightRadius(k)?; f.2.SetBottomLeftRadius(k)?; f.2.SetBottomRightRadius(k)?; f.2.SetRight(q[2])?; f.2.SetBottom(q[3])?;
        }
        if l.is_empty() { all.remove(n); } Ok(())
    }
    pub fn place(&self, v: &ContainerVisual, r: [f32; 4]) -> Result<()> {
        let _ = v.StopAnimation(h!("Offset"));
        v.SetOffset(v3(r[0], r[1], 0.0))?;
        v.SetSize(Vector2 { X: r[2], Y: r[3] })?;
        v.SetCenterPoint(v3(r[2] / 2.0, r[3] / 2.0, 0.0))
    }
    /// The halves of a split view have round corners of their own.
    pub fn round(&self, v: &ContainerVisual, r: Option<([f32; 4], f32)>) {
        let go = || -> Result<()> {
            let Some((r, k)) = r else { return v.SetClip(None) };
            let (c, k) = (self.comp.CreateRectangleClip()?, Vector2 { X: k, Y: k });
            c.SetTopLeftRadius(k)?; c.SetTopRightRadius(k)?; c.SetBottomLeftRadius(k)?; c.SetBottomRightRadius(k)?;
            c.SetRight(r[2])?; c.SetBottom(r[3])?;
            v.SetClip(&c)
        };
        let _ = go();
    }
    fn ease(&self, out: bool) -> Result<CubicBezierEasingFunction> {
        let (a, b) = if out { ((0.16, 1.0), (0.3, 1.0)) } else { ((0.4, 0.0), (0.8, 0.4)) };
        self.comp.CreateCubicBezierEasingFunction(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 })
    }
    fn fade(&self, v: &Visual, from: Option<f32>, to: f32, ms: i64, ease: &CubicBezierEasingFunction, at: f32) -> Result<()> {
        if ms <= 0 { let _ = v.StopAnimation(h!("Opacity")); return v.SetOpacity(to); }
        let a = self.comp.CreateScalarKeyFrameAnimation()?;
        if let Some(f) = from { a.InsertKeyFrame(0.0, f)?; }
        a.InsertKeyFrameWithEasingFunction(at, to, ease)?;
        if at < 1.0 { a.InsertKeyFrame(1.0, to)?; }
        a.SetDuration(windows::Foundation::TimeSpan { Duration: ms * 10_000 })?;
        v.StartAnimation(h!("Opacity"), &a)
    }
    fn slide(&self, v: &ContainerVisual, what: &HSTRING, from: Option<Vector3>, to: Vector3, ms: i64, ease: &CubicBezierEasingFunction) -> Result<()> {
        let a = self.comp.CreateVector3KeyFrameAnimation()?;
        if let Some(f) = from { a.InsertKeyFrame(0.0, f)?; }
        a.InsertKeyFrameWithEasingFunction(1.0, to, ease)?;
        a.SetDuration(windows::Foundation::TimeSpan { Duration: ms.max(1) * 10_000 })?;
        v.StartAnimation(what, &a)
    }
    /// Animate a page in (or out). `fx` is slide, push, drop, fade, zoom, pop or none.
    pub fn play(&self, v: &ContainerVisual, r: [f32; 4], fx: &str, dir: f32, ms: i64, entering: bool) -> Result<()> {
        self.place(v, r)?;
        let _ = v.StopAnimation(h!("Scale"));
        v.SetScale(v3(1.0, 1.0, 1.0))?;
        let ms = if fx == "none" { 0 } else { ms };
        let e = self.ease(entering)?;
        self.fade(&v.cast()?, Some(if entering { 0.0 } else { 1.0 }), if entering { 1.0 } else { 0.0 }, ms, &e, if entering { 0.7 } else { 0.6 })?;
        if ms > 0 && fx == "slide" {
            // tabs are a vertical list, so pages travel vertically too
            let d = r[3] * if entering { 0.10 } else { -0.06 } * dir;
            let (rest, off) = (v3(r[0], r[1], 0.0), v3(r[0], r[1] + d, 0.0));
            self.slide(v, h!("Offset"), Some(if entering { off } else { rest }), if entering { rest } else { off }, ms, &e)?;
        }
        if ms > 0 && (fx == "push" || fx == "drop") {
            // push goes sideways like a row of cards; drop lets the new page fall in while the old one sinks a little
            let (dx, dy) = if fx == "push" { (r[2] * if entering { 0.22 } else { -0.12 } * dir, 0.0) } else { (0.0, r[3] * if entering { -0.16 } else { 0.05 }) };
            let (rest, off) = (v3(r[0], r[1], 0.0), v3(r[0] + dx, r[1] + dy, 0.0));
            self.slide(v, h!("Offset"), Some(if entering { off } else { rest }), if entering { rest } else { off }, ms, &e)?;
        }
        if ms > 0 && (fx == "zoom" || fx == "pop") {
            let k = match (fx == "pop", entering) { (true, true) => 0.72, (true, false) => 1.18, (_, true) => 0.95, _ => 1.04 };
            let (a, b) = (v3(k, k, 1.0), v3(1.0, 1.0, 1.0));
            self.slide(v, h!("Scale"), Some(if entering { a } else { b }), if entering { b } else { a }, ms, &e)?;
        }
        Ok(())
    }
    /// The whole page layer steps back while you type an address over it.
    pub fn recede(&self, on: bool, k: f32, ms: i64, w: f32, h: f32) -> Result<()> {
        let e = self.ease(true)?;
        self.pages.SetCenterPoint(v3(w / 2.0, h / 2.0, 0.0))?;
        let s = if on { 1.0 - 0.08 * k } else { 1.0 };
        self.back.set(on.then_some(k));
        self.fade(&self.pages.cast()?, None, if on { 1.0 - k } else { 1.0 }, ms, &e, 1.0)?;
        self.slide(&self.pages, h!("Scale"), None, v3(s, s, 1.0), ms, &e)
    }
    /// A layer above everything, for extension pop-ups.
    pub fn popup(&self) -> Result<ContainerVisual> { let v = self.comp.CreateContainerVisual()?; v.SetOpacity(0.0)?; self.root.Children()?.InsertAtTop(&v)?; Ok(v) }
    pub fn show_popup(&self, v: &ContainerVisual, r: [f32; 4], radius: f32, first: bool) -> Result<()> {
        self.place(v, r)?;
        let (c, k) = (self.comp.CreateRectangleClip()?, Vector2 { X: radius, Y: radius });
        c.SetTopLeftRadius(k)?; c.SetTopRightRadius(k)?; c.SetBottomLeftRadius(k)?; c.SetBottomRightRadius(k)?;
        c.SetRight(r[2])?; c.SetBottom(r[3])?;
        v.SetClip(&c)?;
        if !first { return Ok(()); }
        let e = self.ease(true)?;
        self.fade(&v.cast()?, Some(0.0), 1.0, 180, &e, 1.0)?;
        self.slide(v, h!("Scale"), Some(v3(0.96, 0.96, 1.0)), v3(1.0, 1.0, 1.0), 220, &e)
    }
    pub fn hide_popup(&self, v: &ContainerVisual) { let _ = v.StopAnimation(h!("Opacity")); let _ = v.SetOpacity(0.0); }
    pub fn remove(&self, v: &ContainerVisual) { let _ = self.films(v, &[]); let _ = self.pages.Children().and_then(|c| c.Remove(v)); }
    pub fn raise(&self, v: &ContainerVisual) { if let Ok(c) = self.pages.Children() { let _ = c.Remove(v); let _ = c.InsertAtTop(v); } }
}

/// One of Direct2D's effects, described the way the compositor wants it.
enum P { F(f32), U(u32) }
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Effect { id: GUID, props: Vec<P>, src: IGraphicsEffectSource, name: std::cell::RefCell<HSTRING> }
impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> { Ok(self.name.borrow().clone()) }
    fn SetName(&self, n: &HSTRING) -> Result<()> { *self.name.borrow_mut() = n.clone(); Ok(()) }
}
impl IGraphicsEffectSource_Impl for Effect_Impl {}
impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> { Ok(self.id) }
    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> { Err(E_NOTIMPL.into()) }
    fn GetPropertyCount(&self) -> Result<u32> { Ok(self.props.len() as u32) }
    fn GetProperty(&self, i: u32) -> Result<IPropertyValue> { match self.props.get(i as usize) { Some(P::F(v)) => PropertyValue::CreateSingle(*v)?.cast(), Some(P::U(v)) => PropertyValue::CreateUInt32(*v)?.cast(), None => Err(windows::Win32::Foundation::E_INVALIDARG.into()) } }
    fn GetSource(&self, i: u32) -> Result<IGraphicsEffectSource> { if i == 0 { Ok(self.src.clone()) } else { Err(windows::Win32::Foundation::E_INVALIDARG.into()) } }
    fn GetSourceCount(&self) -> Result<u32> { Ok(1) }
}
