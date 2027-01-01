//! Drawing: a thin layer over Direct2D and DirectWrite. Everything is in logical pixels.
//! Shapes, text and pictures are kept once made, so a repaint only sends draw calls to the graphics card.
use crate::util::Within;
use super::icons;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::core::*;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct C { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
pub const CLEAR: C = C { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
pub const WHITE: C = C { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub const BLACK: C = C { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
impl C {
    pub const fn rgb(v: u32) -> C { C { r: ((v >> 16) & 255) as f32 / 255.0, g: ((v >> 8) & 255) as f32 / 255.0, b: (v & 255) as f32 / 255.0, a: 1.0 } }
    /// "#RRGGBB", "RGB" or DotBar's "#AARRGGBB"
    pub fn hex(s: &str) -> Option<C> {
        let h = s.trim().trim_start_matches('#');
        if !h.is_ascii() { return None; }
        let h = match h.len() { 3 => h.chars().flat_map(|c| [c, c]).collect(), 8 => h[2..].to_string(), _ => h.to_string() };
        if h.len() != 6 { return None; }
        u32::from_str_radix(&h, 16).ok().map(C::rgb)
    }
    pub fn to_hex(self) -> String { let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; format!("#{:02X}{:02X}{:02X}", q(self.r), q(self.g), q(self.b)) }
    pub const fn a(self, a: f32) -> C { C { a, ..self } }
    pub fn mul(self, k: f32) -> C { C { a: self.a * k, ..self } }
    pub fn mix(self, o: C, k: f32) -> C { let k = k.clamp(0.0, 1.0); let f = |a: f32, b: f32| a + (b - a) * k; C { r: f(self.r, o.r), g: f(self.g, o.g), b: f(self.b, o.b), a: f(self.a, o.a) } }
    pub fn lum(self) -> f32 { 0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b }
    /// the text colour that can be read on this
    pub fn on(self) -> C { if self.lum() > 0.62 { C::rgb(0x111111) } else { WHITE } }
    fn d2(self, k: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r: self.r, g: self.g, b: self.b, a: (self.a * k).clamp(0.0, 1.0) } }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
impl R {
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn cx(&self) -> f32 { self.x + self.w / 2.0 }
    pub fn cy(&self) -> f32 { self.y + self.h / 2.0 }
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    pub fn inset(&self, d: f32) -> R { R { x: self.x + d, y: self.y + d, w: (self.w - 2.0 * d).max(0.0), h: (self.h - 2.0 * d).max(0.0) } }
    pub fn pad(&self, x: f32, y: f32) -> R { R { x: self.x + x, y: self.y + y, w: (self.w - 2.0 * x).max(0.0), h: (self.h - 2.0 * y).max(0.0) } }
    pub fn to(&self, dx: f32, dy: f32) -> R { R { x: self.x + dx, y: self.y + dy, ..*self } }
    pub fn cut(&self, o: &R) -> R { let (x, y) = (self.x.max(o.x), self.y.max(o.y)); R { x, y, w: (self.right().min(o.right()) - x).max(0.0), h: (self.bottom().min(o.bottom()) - y).max(0.0) } }
    pub fn cut_left(&mut self, w: f32) -> R { let q = R { w, ..*self }; self.x += w; self.w -= w; q }
    pub fn cut_right(&mut self, w: f32) -> R { self.w -= w; R { x: self.right(), w, ..*self } }
    pub fn cut_top(&mut self, h: f32) -> R { let q = R { h, ..*self }; self.y += h; self.h -= h; q }
    pub fn cut_bottom(&mut self, h: f32) -> R { self.h -= h; R { y: self.bottom(), h, ..*self } }
    pub fn center(&self, w: f32, h: f32) -> R { R { x: self.x + (self.w - w) / 2.0, y: self.y + (self.h - h) / 2.0, w, h } }
    fn d2(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() } }
}

/// How text looks: size, weight, which font, and what to do when it doesn't fit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct T { pub size: f32, pub weight: u16, pub font: u8, pub align: u8, pub wrap: bool, pub space: f32 }
pub const UI: u8 = 0; pub const DISPLAY: u8 = 1; pub const TAB: u8 = 2; pub const MONO: u8 = 3;
pub const fn t(size: f32) -> T { T { size, weight: 400, font: UI, align: 0, wrap: false, space: 0.0 } }
impl T {
    pub const fn w(self, weight: u16) -> T { T { weight, ..self } }
    pub const fn f(self, font: u8) -> T { T { font, ..self } }
    pub const fn center(self) -> T { T { align: 1, ..self } }
    pub const fn right(self) -> T { T { align: 2, ..self } }
    pub const fn wrap(self) -> T { T { wrap: true, ..self } }
}
#[derive(PartialEq, Eq, Hash, Clone)]
struct Key { s: String, q: [i32; 4], font: u8, wrap: bool }
struct Lay { l: IDWriteTextLayout, w: f32, h: f32, used: u64 }
pub struct Img { pub bmp: ID2D1Bitmap1, pub w: f32, pub h: f32, used: u64 }

/// The fonts that travel inside the app.
#[cfg(not(feature = "nothing"))]
const FONTS: &[&[u8]] = &[
    include_bytes!("../../res/fonts/something/Inter-Light.otf"), include_bytes!("../../res/fonts/something/Inter-Regular.otf"), include_bytes!("../../res/fonts/something/Inter-Medium.otf"), include_bytes!("../../res/fonts/something/Inter-SemiBold.otf"), include_bytes!("../../res/fonts/something/Inter-Bold.otf"),
    include_bytes!("../../res/fonts/something/InterDisplay-Light.otf"), include_bytes!("../../res/fonts/something/InterDisplay-Medium.otf"), include_bytes!("../../res/fonts/something/InterDisplay-SemiBold.otf"), include_bytes!("../../res/fonts/something/InterDisplay-Bold.otf"),
];
#[cfg(not(feature = "nothing"))] const NAMES: [&str; 3] = ["Inter", "Inter Display", "Inter Mono"];
#[cfg(feature = "nothing")]
const FONTS: &[&[u8]] = &[
    include_bytes!("../../res/fonts/nothing/Geist-Light.ttf"), include_bytes!("../../res/fonts/nothing/Geist-Regular.ttf"), include_bytes!("../../res/fonts/nothing/Geist-Medium.ttf"), include_bytes!("../../res/fonts/nothing/Geist-SemiBold.ttf"),
    include_bytes!("../../res/fonts/nothing/GeistMono-Regular.ttf"), include_bytes!("../../res/fonts/nothing/GeistMono-Medium.ttf"),
];
#[cfg(feature = "nothing")] const NAMES: [&str; 3] = ["Geist", "Geist", "Geist Mono"];

pub struct G {
    pub d3: ID3D11Device,
    pub d2: ID2D1Device,
    pub f: ID2D1Factory1,
    dw: IDWriteFactory5,
    own: IDWriteFontCollection,
    sys: IDWriteFontCollection,
    ctx: ID2D1DeviceContext,
    brush: ID2D1SolidColorBrush,
    round: ID2D1StrokeStyle,
    names: [(String, bool); 4],
    pub letters: f32,
    lays: HashMap<Key, Lay>,
    cuts: HashMap<(String, [i32; 4], u8), (String, u64)>,
    geos: RefCell<HashMap<&'static str, ID2D1PathGeometry>>,
    imgs: HashMap<u64, Option<Img>>,
    /// shapes and shadows from earlier pictures; most of them are the same every time
    kept: RefCell<HashMap<[u32; 9], ID2D1PathGeometry>>,
    soft: RefCell<HashMap<[i32; 6], ID2D1Bitmap1>>,
    frame: u64,
    pub k: f32,
    base: (f32, f32),
    m: (f32, f32, f32),
    pub alpha: f32,
    stack: Vec<((f32, f32, f32), f32)>,
    pub clips: Vec<R>,
    /// Was anything drawn since `begin`?
    pub used: std::cell::Cell<bool>,
    blank: Option<ID2D1DeviceContext>,
    /// Dots of the matrix are square instead of round.
    pub square: bool,
    /// How much of its place a dot fills, and how small labels are written: 0 capitals, 1 lowercase, 2 like a sentence.
    pub fill: f32, pub caps: u8,
}

pub fn device() -> Result<(ID3D11Device, ID2D1Factory1, ID2D1Device)> {
    unsafe {
        let mut dev = None;
        let make = |kind, flags, d: &mut Option<ID3D11Device>| D3D11CreateDevice(None, kind, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | flags, None, D3D11_SDK_VERSION, Some(d), None, None);
        // without the driver's own helper threads: a browser frame is a few hundred shapes, they would only cost memory
        let lean = D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
        if make(D3D_DRIVER_TYPE_HARDWARE, lean, &mut dev).is_err() || dev.is_none() { if make(D3D_DRIVER_TYPE_HARDWARE, Default::default(), &mut dev).is_err() || dev.is_none() { make(D3D_DRIVER_TYPE_WARP, Default::default(), &mut dev)?; } }
        let dev = dev.ok_or(Error::from_thread())?;
        // one frame in the queue: what you do shows on the very next picture
        if let Ok(d) = dev.cast::<IDXGIDevice1>() { let _ = d.SetMaximumFrameLatency(1); }
        let f: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let d2 = f.CreateDevice(&dev.cast::<IDXGIDevice>()?)?;
        Ok((dev, f, d2))
    }
}

/// What every window shares: the graphics device and the fonts.
#[derive(Clone)]
struct Shared { d3: ID3D11Device, f: ID2D1Factory1, d2: ID2D1Device, dw: IDWriteFactory5, own: IDWriteFontCollection, sys: IDWriteFontCollection }
thread_local! { static SHARED: RefCell<Option<Shared>> = const { RefCell::new(None) }; }
impl Shared {
    fn get() -> Result<Shared> { if let Some(s) = SHARED.with(|s| s.borrow().clone()) { return Ok(s); } let s = Self::make()?; SHARED.with(|x| *x.borrow_mut() = Some(s.clone())); Ok(s) }
    fn make() -> Result<Shared> {
        unsafe {
            let (d3, f, d2) = device()?;
            let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let ld = dw.CreateInMemoryFontFileLoader()?;
            dw.RegisterFontFileLoader(&ld)?;
            let sb = dw.CreateFontSetBuilder()?;
            for d in FONTS { sb.AddFontFile(&ld.CreateInMemoryFontFileReference(&dw, d.as_ptr() as _, d.len() as u32, None)?)?; }
            let own: IDWriteFontCollection = dw.CreateFontCollectionFromFontSet(&sb.CreateFontSet()?)?.cast()?;
            let mut sys = None;
            dw.cast::<IDWriteFactory>()?.GetSystemFontCollection(&mut sys, false)?;
            Ok(Shared { d3, f, d2, dw, own, sys: sys.ok_or(Error::from_thread())? })
        }
    }
}
#[cfg(test)] thread_local! { pub static COST: RefCell<HashMap<&'static str, (u32, u128)>> = Default::default(); }
#[cfg(test)] pub struct Cost(&'static str, std::time::Instant);
#[cfg(test)] impl Cost { pub fn of(n: &'static str) -> Cost { Cost(n, std::time::Instant::now()) } }
#[cfg(test)] impl Drop for Cost { fn drop(&mut self) { let t = self.1.elapsed().as_nanos(); COST.with(|c| { let mut c = c.borrow_mut(); let e = c.entry(self.0).or_default(); e.0 += 1; e.1 += t; }); } }
#[cfg(test)] thread_local! { pub static DRY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
impl G {
    /// The graphics card was reset: forget everything that lived on it.
    pub fn renew(&mut self) -> Result<()> {
        // another window may have started over already
        let bad = SHARED.with(|s| s.borrow().as_ref().is_none_or(|s| s.d2 == self.d2)); if bad { let (d3, f, d2) = device()?; SHARED.with(|s| if let Some(s) = s.borrow_mut().as_mut() { s.d3 = d3; s.f = f; s.d2 = d2; }); }
        let n = G::new()?; self.d3 = n.d3; self.d2 = n.d2; self.f = n.f; self.ctx = n.ctx; self.brush = n.brush; self.round = n.round; self.blank = None; self.geos.borrow_mut().clear(); self.kept.borrow_mut().clear(); self.soft.borrow_mut().clear(); self.imgs.clear(); Ok(())
    }
    pub fn new() -> Result<G> {
        unsafe {
            let Shared { d3, f, d2, dw, own, sys } = Shared::get()?;
            let ctx = d2.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let brush = ctx.CreateSolidColorBrush(&WHITE.d2(1.0), None)?;
            let round = f.cast::<ID2D1Factory>()?.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default() }, None)?;
            let n = |s: &str, own| (s.to_string(), own);
            Ok(G { d3, d2, f, dw, own, sys, ctx, brush, round, names: [n(NAMES[0], true), n(NAMES[1], true), n(NAMES[0], true), if crate::util::NOTHING { n(NAMES[2], true) } else { n("Consolas", false) }], letters: 0.0, lays: HashMap::new(), cuts: HashMap::new(), geos: Default::default(), kept: Default::default(), soft: Default::default(), imgs: HashMap::new(), frame: 1, k: 1.0, base: (0.0, 0.0), m: (0.0, 0.0, 1.0), alpha: 1.0, stack: vec![], clips: vec![], used: Default::default(), blank: None, square: false, fill: 0.84, caps: 0 })
        }
    }
    /// Is this font installed (or one of ours)?
    fn font_there(&self, name: &str) -> Option<bool> {
        let w = HSTRING::from(name);
        let ask = |c: &IDWriteFontCollection| unsafe { let (mut i, mut e) = (0u32, BOOL(0)); c.FindFamilyName(&w, &mut i, &mut e).is_ok() && e.as_bool() };
        if ask(&self.own) { Some(true) } else if ask(&self.sys) { Some(false) } else { None }
    }
    /// Your own fonts where they exist; a name that isn't installed changes nothing.
    pub fn fonts(&mut self, ui: &str, tab: &str) {
        let u = Some(ui.trim()).filter(|x| !x.is_empty()).and_then(|x| self.font_there(x).map(|o| (x.to_string(), o)));
        let v = Some(tab.trim()).filter(|x| !x.is_empty()).and_then(|x| self.font_there(x).map(|o| (x.to_string(), o)));
        let new = [u.clone().unwrap_or((NAMES[0].into(), true)), u.clone().unwrap_or((NAMES[1].into(), true)), v.or(u).unwrap_or((NAMES[0].into(), true)), self.names[3].clone()];
        if new != self.names { self.names = new; self.lays.clear(); self.cuts.clear(); }
    }

    // ---------------------------------------------------------------- frames
    pub fn begin(&mut self, ctx: ID2D1DeviceContext, k: f32, off: (f32, f32), size: (f32, f32)) {
        unsafe { ctx.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); ctx.SetDpi(96.0, 96.0); }
        self.ctx = ctx; self.k = k; self.base = off; self.m = (0.0, 0.0, 1.0); self.alpha = 1.0; self.stack.clear(); self.clips.clear(); self.used.set(false);
        self.apply();
        // the surface may be a corner of a larger one: never touch what lies beyond
        self.clip(R { x: 0.0, y: 0.0, w: size.0, h: size.1 });
        unsafe { self.ctx.Clear(Some(&CLEAR.d2(1.0))); }
    }
    /// A picture of one pixel. Drawing into it costs next to nothing and tells whether there would be anything to see.
    pub fn blank(&mut self) -> Result<ID2D1DeviceContext> {
        if self.blank.is_none() { unsafe {
            let c = self.d2.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, colorContext: Default::default() };
            c.SetTarget(&c.CreateBitmap(D2D_SIZE_U { width: 1, height: 1 }, None, 0, &p)?); self.blank = Some(c);
        } }
        Ok(self.blank.clone().unwrap())
    }
    pub fn end(&mut self) { while !self.clips.is_empty() { self.unclip(); } self.stack.clear(); }
    /// Nothing has moved for a while: give back what the graphics card keeps ready for the next picture.
    pub fn rest(&mut self, all: bool) {
        self.kept.borrow_mut().clear(); let f = self.frame; self.lays.retain(|_, l| l.used + 30 > f); self.cuts.retain(|_, l| l.1 + 30 > f);
        unsafe { self.d2.ClearResources(if all { 0 } else { 2000 }); if let Ok(d) = self.d3.cast::<IDXGIDevice3>() { d.Trim(); } }
    }
    /// Once per picture: forget text and pictures that weren't shown for a while.
    pub fn tidy(&mut self) {
        self.frame += 1;
        let f = self.frame;
        if self.kept.borrow().len() > 500 { self.kept.borrow_mut().clear(); } if self.soft.borrow().len() > 80 { self.soft.borrow_mut().clear(); }
        if self.lays.len() > 1500 { self.lays.retain(|_, l| l.used + 90 > f); }
        if self.cuts.len() > 1500 { self.cuts.retain(|_, l| l.1 + 90 > f); }
        if self.imgs.len() > 400 { self.imgs.retain(|_, l| l.as_ref().is_some_and(|l| l.used + 600 > f)); }
    }
    fn apply(&self) {
        let (x, y, s) = self.m; let k = self.k;
        unsafe { self.ctx.SetTransform(&Matrix3x2 { M11: s * k, M12: 0.0, M21: 0.0, M22: s * k, M31: x * k + self.base.0, M32: y * k + self.base.1 }); }
    }
    /// Move, scale around a point and fade everything until `pop`.
    pub fn push(&mut self, dx: f32, dy: f32, scale: f32, cx: f32, cy: f32, alpha: f32) {
        self.stack.push((self.m, self.alpha));
        let (x, y, s) = self.m;
        self.m = (x + s * (dx + cx * (1.0 - scale)), y + s * (dy + cy * (1.0 - scale)), s * scale);
        self.alpha *= alpha.clamp(0.0, 1.0);
        self.apply();
    }
    pub fn pop(&mut self) { if let Some((m, a)) = self.stack.pop() { self.m = m; self.alpha = a; self.apply(); } }
    pub fn clip(&mut self, q: R) { let c = self.clips.last().map(|c| q.cut(c)).unwrap_or(q); self.clips.push(c); unsafe { self.ctx.PushAxisAlignedClip(&c.d2(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); } }
    pub fn unclip(&mut self) { if self.clips.pop().is_some() { unsafe { self.ctx.PopAxisAlignedClip(); } } }
    /// Nothing of this rectangle would be seen, so it needn't be drawn.
    pub fn away(&self, q: &R) -> bool { self.clips.last().is_some_and(|c| { let i = c.cut(q); i.w <= 0.0 || i.h <= 0.0 }) }
    /// One physical pixel.
    pub fn px(&self) -> f32 { 1.0 / self.k.max(0.5) }
    pub fn snap(&self, v: f32) -> f32 { (v * self.k).round() / self.k }

    // ---------------------------------------------------------------- shapes
    fn ink(&self, c: C) -> &ID2D1SolidColorBrush { self.used.set(true); unsafe { self.brush.SetColor(&c.d2(self.alpha)); } &self.brush }
    pub fn rect(&self, q: R, c: C) { if c.a > 0.0 { unsafe { self.ctx.FillRectangle(&q.d2(), self.ink(c)); } } }
    pub fn rr(&self, q: R, rad: f32, c: C) { if c.a <= 0.0 || q.w <= 0.0 || q.h <= 0.0 { return; } self.fill_shape(q, rad, self.ink(c)); }
    fn fill_shape(&self, q: R, rad: f32, b: &ID2D1SolidColorBrush) {
        #[cfg(test)] let _t = Cost::of("fill");
        #[cfg(test)] if DRY.get() { return; }
        let rad = rad.min(q.w / 2.0).min(q.h / 2.0).max(0.0);
        unsafe {
            if rad < 0.5 { self.ctx.FillRectangle(&q.d2(), b); return; }
            if let Some(g) = self.smooth(q, rad) { self.ctx.FillGeometry(&g, b, None); return; }
            self.ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q.d2(), radiusX: rad, radiusY: rad }, b);
        }
    }
    /// Corners that ease into the straight sides instead of starting abruptly. Capsules and small shapes stay plain circles.
    pub fn smooth(&self, q: R, rad: f32) -> Option<ID2D1PathGeometry> {
        let e = rad * 1.28; if rad < 7.0 || e > q.w / 2.0 || e > q.h / 2.0 { return None; }
        let key = [q.x.to_bits(), q.y.to_bits(), q.w.to_bits(), q.h.to_bits(), rad.to_bits(), 0, 0, 0, 0]; if let Some(g) = self.kept.borrow().get(&key) { return Some(g.clone()); }
        let c = rad * 0.354; let (l, t_, ri, b) = (q.x, q.y, q.right(), q.bottom()); let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
        unsafe {
            let g = self.f.cast::<ID2D1Factory>().ok()?.CreatePathGeometry().ok()?; let s = g.Open().ok()?;
            s.BeginFigure(v(l + e, t_), D2D1_FIGURE_BEGIN_FILLED);
            let mut turn = |a, p, q_: Vector2, e_: Vector2| { s.AddLine(a); s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p, point2: q_, point3: e_ }); };
            turn(v(ri - e, t_), v(ri - c, t_), v(ri, t_ + c), v(ri, t_ + e));
            turn(v(ri, b - e), v(ri, b - c), v(ri - c, b), v(ri - e, b));
            turn(v(l + e, b), v(l + c, b), v(l, b - c), v(l, b - e));
            turn(v(l, t_ + e), v(l, t_ + c), v(l + c, t_), v(l + e, t_));
            s.EndFigure(D2D1_FIGURE_END_CLOSED); s.Close().ok()?;
            self.kept.borrow_mut().insert(key, g.clone()); Some(g)
        }
    }
    /// An outline drawn just inside the rectangle.
    pub fn line(&self, q: R, rad: f32, w: f32, c: C) {
        #[cfg(test)] let _t = Cost::of("line");
        #[cfg(test)] if DRY.get() { return; }
        if c.a <= 0.0 || q.w <= 0.0 || q.h <= 0.0 { return; }
        let q = q.inset(w / 2.0); let rad = (rad - w / 2.0).min(q.w / 2.0).min(q.h / 2.0).max(0.0);
        unsafe {
            if rad < 0.5 { self.ctx.DrawRectangle(&q.d2(), self.ink(c), w, None); return; }
            if let Some(g) = self.smooth(q, rad) { self.ctx.DrawGeometry(&g, self.ink(c), w, None); return; }
            self.ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q.d2(), radiusX: rad, radiusY: rad }, self.ink(c), w, None);
        }
    }
    pub fn dot(&self, x: f32, y: f32, rad: f32, c: C) { unsafe { self.ctx.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: rad, radiusY: rad }, self.ink(c)); } }
    pub fn ring(&self, x: f32, y: f32, rad: f32, w: f32, c: C) { unsafe { self.ctx.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: rad, radiusY: rad }, self.ink(c), w, None); } }
    pub fn seg(&self, a: (f32, f32), b: (f32, f32), w: f32, c: C) { unsafe { self.ctx.DrawLine(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 }, self.ink(c), w, &self.round); } }
    /// A piece of a circle, for progress rings. Angles are parts of a whole turn, starting at the top.
    pub fn arc(&self, x: f32, y: f32, rad: f32, from: f32, len: f32, w: f32, c: C) {
        let n = ((len.abs() * 48.0).ceil() as usize).max(1); let p = |i: usize| { let a = (from + len * i as f32 / n as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; (x + rad * a.cos(), y + rad * a.sin()) };
        let pts: Vec<_> = (0..=n).map(p).collect(); self.poly(&pts, w, c);
    }
    pub fn poly(&self, pts: &[(f32, f32)], w: f32, c: C) {
        if pts.len() < 2 { return; }
        let go = || -> Result<()> { unsafe {
            let g = self.f.cast::<ID2D1Factory>()?.CreatePathGeometry()?; let s = g.Open()?;
            s.BeginFigure(Vector2 { X: pts[0].0, Y: pts[0].1 }, D2D1_FIGURE_BEGIN_HOLLOW);
            for p in &pts[1..] { s.AddLine(Vector2 { X: p.0, Y: p.1 }); }
            s.EndFigure(D2D1_FIGURE_END_OPEN); s.Close()?;
            self.ctx.DrawGeometry(&g, self.ink(c), w, &self.round); Ok(())
        } };
        let _ = go();
    }
    /// A soft shadow around (never under) a shape, so glass stays clear. It starts at the shape's own edge and sinks as it spreads.
    pub fn shadow(&self, q: R, rad: f32, blur: f32, dy: f32, a: f32) { self.used.set(true);
        #[cfg(test)] let _t = Cost::of("shadow");
        #[cfg(test)] if DRY.get() { return; }
        let k = self.k; if a <= 0.0 || blur <= 0.0 || q.w <= 0.0 || q.h <= 0.0 { return; }
        // drawn once in small, in real pixels, then its corners stay and its sides stretch
        let rad = rad.min(q.w / 2.0).min(q.h / 2.0).max(0.0); let m = ((blur + dy.abs()) * k).ceil() + 1.0; let c = ((rad * 1.3 + blur * 0.3 + dy.abs()) * k).ceil() + 2.0;
        let one = |v: f32| { let v = v * k; if v > 2.0 * c + 3.0 { (2.0 * c + 3.0, true) } else { ((v * 4.0).round() / 4.0, false) } }; let ((w, wide), (h, tall)) = (one(q.w), one(q.h));
        let key = [(w * 4.0) as i32, (h * 4.0) as i32, (rad * k * 8.0).round() as i32, (blur * k * 8.0).round() as i32, (dy * k * 8.0).round() as i32, 0];
        let (tw, th) = ((w + 2.0 * m).ceil(), (h + 2.0 * m).ceil());
        if !self.soft.borrow().contains_key(&key) { let Some(b) = self.mask(tw as u32, th as u32, m, (w, h), rad * k, blur * k, dy * k) else { return }; self.soft.borrow_mut().insert(key, b); }
        let soft = self.soft.borrow(); let b = &soft[&key];
        // where the picture is cut, and where the pieces go
        let cuts = |size: f32, total: f32, wide: bool, at: f32, len: f32| -> Vec<(f32, f32, f32, f32)> { let o = at - m / k; if !wide { return vec![(0.0, total, o, o + total / k)]; } let (e, far) = (m + c, at + len); vec![(0.0, e, o, at + c / k), (e, e + size - 2.0 * c, at + c / k, far - c / k), (e + size - 2.0 * c, total, far - c / k, far + m / k)] };
        let (xs, ys) = (cuts(w, tw, wide, q.x, q.w), cuts(h, th, tall, q.y, q.h));
        unsafe {
            // no softening at the cuts, or they would show as lines
            self.ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            for (i, x) in xs.iter().enumerate() { for (j, y) in ys.iter().enumerate() { if i == 1 && j == 1 { continue; } let (to, from) = (D2D_RECT_F { left: x.2, top: y.2, right: x.3, bottom: y.3 }, D2D_RECT_F { left: x.0, top: y.0, right: x.1, bottom: y.1 }); self.ctx.DrawBitmap(b, Some(&to), a * self.alpha, D2D1_INTERPOLATION_MODE_LINEAR, Some(&from), None); } }
            self.ctx.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
    }
    /// The shadow of a rounded rectangle of `z` pixels whose corner is at `m`, `m`: nothing under the shape, strongest at its edge.
    fn mask(&self, w: u32, h: u32, m: f32, z: (f32, f32), rad: f32, blur: f32, dy: f32) -> Option<ID2D1Bitmap1> {
        let (hx, hy) = (z.0 / 2.0, z.1 / 2.0); let far = |x: f32, y: f32| { let (a, b) = ((x - m - hx).abs() - hx + rad, (y - m - hy).abs() - hy + rad); (a.max(0.0).powi(2) + b.max(0.0).powi(2)).sqrt() + a.max(b).min(0.0) - rad };
        let mut d = vec![0u8; (w * h * 4) as usize];
        for y in 0..h { for x in 0..w { let (px, py) = (x as f32 + 0.5, y as f32 + 0.5); let e = far(px, py); if e <= -0.5 { continue; } let mut s = e.max(0.0); for _ in 0..4 { s = far(px, py - dy * (s / blur).min(1.0)).max(0.0); } let f = (1.0 - s / blur).max(0.0); d[((y * w + x) * 4 + 3) as usize] = (f * f * f * (e + 0.5).min(1.0) * 255.0 + 0.5) as u8; } }
        let bp = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        unsafe { self.ctx.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(d.as_ptr() as _), w * 4, &bp).ok() }
    }
    pub fn grad(&self, q: R, rad: f32, stops: &[(f32, C)], from: (f32, f32), to: (f32, f32)) { self.used.set(true);
        let go = || -> Result<()> { unsafe {
            let st: Vec<_> = stops.iter().map(|s| D2D1_GRADIENT_STOP { position: s.0, color: s.1.d2(self.alpha) }).collect();
            let sc = self.ctx.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let b = self.ctx.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: from.0, Y: from.1 }, endPoint: Vector2 { X: to.0, Y: to.1 } }, None, &sc)?;
            self.paint(q, rad, &b.cast()?); Ok(())
        } };
        let _ = go();
    }
    pub fn glow(&self, q: R, rad: f32, stops: &[(f32, C)], at: (f32, f32), size: (f32, f32)) { self.used.set(true);
        let go = || -> Result<()> { unsafe {
            let st: Vec<_> = stops.iter().map(|s| D2D1_GRADIENT_STOP { position: s.0, color: s.1.d2(self.alpha) }).collect();
            let sc = self.ctx.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let b = self.ctx.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: at.0, Y: at.1 }, gradientOriginOffset: Vector2::default(), radiusX: size.0, radiusY: size.1 }, None, &sc)?;
            self.paint(q, rad, &b.cast()?); Ok(())
        } };
        let _ = go();
    }
    unsafe fn paint(&self, q: R, rad: f32, b: &ID2D1Brush) {
        if rad < 0.5 { self.ctx.FillRectangle(&q.d2(), b); } else if let Some(g) = self.smooth(q, rad.min(q.w / 2.0).min(q.h / 2.0)) { self.ctx.FillGeometry(&g, b, None); } else { self.ctx.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q.d2(), radiusX: rad, radiusY: rad }, b); }
    }
    /// The frame: everything between two rounded rectangles, in one piece so no seam shows.
    pub fn around(&self, out: R, inn: R, rad: f32, c: C) { if c.a > 0.0 { let b = self.ink(c).clone(); self.around_(out, inn, rad, &b.into(), Some(c)); } }
    pub fn around_line(&self, out: R, inn: R, rad: f32, a: C, b: C, from: (f32, f32), to: (f32, f32)) { let st = [(0.0, a), (1.0, b)]; if let Ok(b) = self.lin(&st, from, to) { self.around_(out, inn, rad, &b, None); } }
    pub fn around_glow(&self, out: R, inn: R, rad: f32, c: C, at: (f32, f32), size: f32) { if let Ok(b) = self.radial(&[(0.0, c), (1.0, c.a(0.0))], at, (size, size)) { self.around_(out, inn, rad, &b, None); } }
    pub fn around_tile(&mut self, out: R, inn: R, rad: f32, i: u64, a: f32) { let f = self.frame; let Some(Some(im)) = self.imgs.get_mut(&i) else { return }; im.used = f; let k = 1.0 / self.k; let b = unsafe { self.ctx.CreateBitmapBrush(&im.bmp, Some(&D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_WRAP, extendModeY: D2D1_EXTEND_MODE_WRAP, interpolationMode: D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR }), Some(&D2D1_BRUSH_PROPERTIES { opacity: a * self.alpha, transform: Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 } })) }; if let Ok(b) = b { self.around_(out, inn, rad, &b.into(), None); } }
    fn lin(&self, st: &[(f32, C)], from: (f32, f32), to: (f32, f32)) -> Result<ID2D1Brush> { self.used.set(true); unsafe { let st: Vec<_> = st.iter().map(|s| D2D1_GRADIENT_STOP { position: s.0, color: { let c = s.1.d2(self.alpha); #[cfg(test)] let c = if std::env::var_os("WINEPREFIX").is_some() { D2D1_COLOR_F { r: c.r * c.a, g: c.g * c.a, b: c.b * c.a, a: c.a } } else { c }; c } }).collect(); let sc = self.ctx.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?; self.ctx.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: from.0, Y: from.1 }, endPoint: Vector2 { X: to.0, Y: to.1 } }, None, &sc)?.cast() } }
    fn radial(&self, st: &[(f32, C)], at: (f32, f32), size: (f32, f32)) -> Result<ID2D1Brush> { self.used.set(true); unsafe { let st: Vec<_> = st.iter().map(|s| D2D1_GRADIENT_STOP { position: s.0, color: s.1.d2(self.alpha) }).collect(); let sc = self.ctx.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&st, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?; self.ctx.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: at.0, Y: at.1 }, gradientOriginOffset: Vector2::default(), radiusX: size.0, radiusY: size.1 }, None, &sc)?.cast() } }
    /// An outline whose colour runs from one side to the other.
    pub fn line_grad(&self, q: R, rad: f32, w: f32, c: [C; 3], from: (f32, f32), to: (f32, f32)) { let Ok(b) = self.lin(&[(0.0, c[0]), (0.5, c[1]), (1.0, c[2])], from, to) else { return }; let q = q.inset(w / 2.0); unsafe { if let Some(g) = self.smooth(q, rad) { self.ctx.DrawGeometry(&g, &b, w, None); } else { self.ctx.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q.d2(), radiusX: rad, radiusY: rad }, &b, w, None); } } }
    /// A coloured glow outside a shape.
    pub fn halo(&self, q: R, rad: f32, blur: f32, c: C) { let n = 14; let st = blur / n as f32; for i in 0..n { let d = (i as f32 + 0.5) * st; let f = 1.0 - d / blur; self.line(q.inset(-d - st / 2.0), rad + d, st * 1.02, c.mul(f * f)); } }
    pub fn tri(&self, p: [(f32, f32); 3], c: C) { let go = || -> Result<()> { unsafe { let g = self.f.cast::<ID2D1Factory>()?.CreatePathGeometry()?; let s = g.Open()?; s.BeginFigure(Vector2 { X: p[0].0, Y: p[0].1 }, D2D1_FIGURE_BEGIN_FILLED); for q in &p[1..] { s.AddLine(Vector2 { X: q.0, Y: q.1 }); } s.EndFigure(D2D1_FIGURE_END_CLOSED); s.Close()?; self.ctx.FillGeometry(&g, self.ink(c), None); Ok(()) } }; let _ = go(); }
    fn around_(&self, out: R, inn: R, rad: f32, br: &ID2D1Brush, c: Option<C>) {
        #[cfg(test)] let _t = Cost::of("around");
        #[cfg(test)] if DRY.get() { return; }
        let go = || -> Result<()> { unsafe {
            let key = [inn.x.to_bits(), inn.y.to_bits(), inn.w.to_bits(), inn.h.to_bits(), rad.to_bits(), out.x.to_bits() ^ 1, out.y.to_bits(), out.w.to_bits(), out.h.to_bits()];
            if let Some(g) = self.kept.borrow().get(&key) { self.ctx.FillGeometry(g, br, None); return Ok(()); }
            let f = self.f.cast::<ID2D1Factory>()?;
            let a: ID2D1Geometry = f.CreateRectangleGeometry(&out.d2())?.cast()?;
            let b: ID2D1Geometry = match self.smooth(inn, rad) { Some(g) => g.cast()?, None => f.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect: inn.d2(), radiusX: rad, radiusY: rad })?.cast()? };
            let g = f.CreatePathGeometry()?; let s = g.Open()?;
            a.CombineWithGeometry(&b, D2D1_COMBINE_MODE_EXCLUDE, None, 0.1, &s)?; s.Close()?;
            self.ctx.FillGeometry(&g, br, None); self.kept.borrow_mut().insert(key, g); Ok(())
        } };
        // without that operation the four sides are drawn on their own
        if go().is_err() {
            let Some(c) = c else { unsafe { for q in [r(out.x, out.y, out.w, inn.y - out.y), r(out.x, inn.bottom(), out.w, out.bottom() - inn.bottom()), r(out.x, inn.y, inn.x - out.x, inn.h), r(inn.right(), inn.y, out.right() - inn.right(), inn.h)] { self.ctx.FillRectangle(&q.d2(), br); } } return };
            self.rect(r(out.x, out.y, out.w, inn.y - out.y), c); self.rect(r(out.x, inn.bottom(), out.w, out.bottom() - inn.bottom()), c);
            self.rect(r(out.x, inn.y, inn.x - out.x, inn.h), c); self.rect(r(inn.right(), inn.y, out.right() - inn.right(), inn.h), c);
        }
    }

    // ---------------------------------------------------------------- icons
    #[cfg(not(feature = "nothing"))] pub fn icon(&self, name: &str, cx: f32, cy: f32, size: f32, w: f32, c: C) { self.icon_(name, cx, cy, size, w, c, false) }
    #[cfg(not(feature = "nothing"))] pub fn icon_fill(&self, name: &str, cx: f32, cy: f32, size: f32, c: C) { self.icon_(name, cx, cy, size, 1.2, c, true) }
    #[cfg(not(feature = "nothing"))]
    fn icon_(&self, name: &str, cx: f32, cy: f32, size: f32, w: f32, c: C, fill: bool) {
        #[cfg(test)] let _t = Cost::of("icon");
        #[cfg(test)] if DRY.get() { return; }
        let Some((key, path)) = icons::find(name) else { return };
        if !self.geos.borrow().contains_key(key) { if let Ok(g) = self.path(path) { self.geos.borrow_mut().insert(key, g); } else { return; } }
        let geos = self.geos.borrow(); let g = &geos[key];
        let (x, y, s) = self.m; let (k, z) = (self.k, size / 24.0);
        unsafe {
            self.ctx.SetTransform(&Matrix3x2 { M11: s * k * z, M12: 0.0, M21: 0.0, M22: s * k * z, M31: (x + s * (cx - size / 2.0)) * k + self.base.0, M32: (y + s * (cy - size / 2.0)) * k + self.base.1 });
            if fill { self.ctx.FillGeometry(g, self.ink(c), None); }
            self.ctx.DrawGeometry(g, self.ink(c), w / z, &self.round);
        }
        self.apply();
    }
    /// SVG path data to a shape. Arcs become curves, which every Direct2D can draw.
    fn path(&self, d: &str) -> Result<ID2D1PathGeometry> {
        unsafe {
            let g = self.f.cast::<ID2D1Factory>()?.CreatePathGeometry()?; let s = g.Open()?;
            let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
            let mut open = false;
            for p in icons::parse(d) {
                match p {
                    icons::P::Move(x, y) => { if open { s.EndFigure(D2D1_FIGURE_END_OPEN); } s.BeginFigure(v(x, y), D2D1_FIGURE_BEGIN_FILLED); open = true; }
                    icons::P::Line(x, y) => s.AddLine(v(x, y)),
                    icons::P::Curve(a) => s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v(a[0], a[1]), point2: v(a[2], a[3]), point3: v(a[4], a[5]) }),
                    icons::P::Close => if open { s.EndFigure(D2D1_FIGURE_END_CLOSED); open = false; },
                }
            }
            if open { s.EndFigure(D2D1_FIGURE_END_OPEN); }
            s.Close()?; Ok(g)
        }
    }

    // ---------------------------------------------------------------- text
    fn make(&self, s: &str, st: T, w: f32) -> Result<IDWriteTextLayout> {
        unsafe {
            let (name, own) = &self.names[st.font as usize & 3];
            let f = self.dw.cast::<IDWriteFactory>()?;
            let tf = f.CreateTextFormat(&HSTRING::from(name.as_str()), if *own { &self.own } else { &self.sys }, DWRITE_FONT_WEIGHT(st.weight as i32), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, st.size.max(1.0), w!("en-us"))?;
            tf.SetWordWrapping(if st.wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            if st.wrap { let _ = tf.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, st.size * 1.42, st.size * 1.08); let _ = tf.SetTextAlignment(match st.align { 1 => DWRITE_TEXT_ALIGNMENT_CENTER, 2 => DWRITE_TEXT_ALIGNMENT_TRAILING, _ => DWRITE_TEXT_ALIGNMENT_LEADING }); }
            let u: Vec<u16> = s.encode_utf16().collect();
            let l = f.CreateTextLayout(&u, &tf, w.max(1.0), 100_000.0)?;
            let sp = st.space + if st.font == UI || st.font == TAB { self.letters } else { 0.0 };
            if sp != 0.0 { if let Ok(x) = l.cast::<IDWriteTextLayout1>() { let _ = x.SetCharacterSpacing(0.0, sp, 0.0, DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 }); } }
            Ok(l)
        }
    }
    fn lay(&mut self, s: &str, st: T, w: f32) -> Option<&Lay> {
        #[cfg(test)] let _t = Cost::of("lay");
        let w = if st.wrap { w } else { 100_000.0 };
        let k = Key { s: s.to_string(), q: [(st.size * 8.0) as i32, st.weight as i32, if st.wrap { w as i32 * 4 + st.align as i32 } else { -1 }, (st.space * 100.0) as i32], font: st.font, wrap: st.wrap };
        let f = self.frame;
        if !self.lays.contains_key(&k) {
            let l = self.make(s, st, w).ok()?;
            let mut m = DWRITE_TEXT_METRICS::default();
            unsafe { l.GetMetrics(&mut m).ok()?; }
            self.lays.insert(k.clone(), Lay { l, w: m.widthIncludingTrailingWhitespace, h: m.height, used: f });
        }
        let l = self.lays.get_mut(&k)?; l.used = f; Some(l)
    }
    /// Small labels are written in capitals; this gives them the case somebody asked for.
    fn cased<'a>(&self, s: &'a str, st: T) -> std::borrow::Cow<'a, str> { if self.caps == 0 || st.font != MONO || st.space <= 0.0 { return s.into(); } let l = s.to_lowercase(); if self.caps == 1 { return l.into(); } let mut c = l.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default().into() }
    /// The font for small labels.
    pub fn mono(&mut self, name: &str) { let n = Some(name.trim()).filter(|x| !x.is_empty()).and_then(|x| self.font_there(x).map(|o| (x.to_string(), o))).unwrap_or((NAMES[2].into(), true)); if n != self.names[3] { self.names[3] = n; self.lays.clear(); self.cuts.clear(); } }
    pub fn tw(&mut self, s: &str, st: T) -> f32 { let s = &*self.cased(s, st).into_owned(); self.lay(s, st, 0.0).map(|l| l.w).unwrap_or(0.0) }
    /// How tall wrapped text gets in this width.
    pub fn th(&mut self, s: &str, st: T, w: f32) -> f32 { self.lay(s, st.wrap(), w).map(|l| l.h).unwrap_or(0.0) }
    /// The text, shortened with an ellipsis when it is wider than `w`.
    pub fn fit(&mut self, s: &str, st: T, w: f32) -> String {
        if s.is_empty() || w <= 0.0 { return String::new(); }
        if self.tw(s, st) <= w { return s.to_string(); }
        let k = (s.to_string(), [(st.size * 8.0) as i32, st.weight as i32, (w * 4.0) as i32, 0], st.font);
        let f = self.frame;
        if let Some(c) = self.cuts.get_mut(&k) { c.1 = f; return c.0.clone(); }
        let c: Vec<char> = s.chars().take(400).collect();
        let (mut lo, mut hi) = (0, c.len());
        while lo < hi { let mid = (lo + hi).div_ceil(2); let x: String = c[..mid].iter().collect::<String>() + "…"; let wide = self.make(&x, st, 100_000.0).ok().map(|l| { let mut m = DWRITE_TEXT_METRICS::default(); unsafe { let _ = l.GetMetrics(&mut m); } m.width }).unwrap_or(0.0); if wide <= w { lo = mid } else { hi = mid - 1 } }
        let x = c[..lo].iter().collect::<String>().trim_end().to_string() + "…";
        self.cuts.insert(k, (x.clone(), f)); x
    }
    #[cfg_attr(not(feature = "nothing"), allow(dead_code))]
    /// One line that runs from top to bottom, like the title on a book. Gives back how long it is.
    pub fn text_down_(&mut self, s: &str, cx: f32, y: f32, h: f32, st: T, c: C, up: bool) -> f32 {
        let s = self.fit(&self.cased(s, st).into_owned(), st, h); if s.is_empty() { return 0.0; }
        let Some(l) = self.lay(&s, st, 0.0) else { return 0.0 }; let (l, lw, lh) = (l.l.clone(), l.w, l.h);
        #[cfg(test)] if DRY.get() { return lw; }
        let (mx, my, ms) = self.m; let k = self.k; let s = ms * k; let (cx, y) = (self.snap(cx), self.snap(if up { y + lw } else { y })); let d = if up { -s } else { s };
        unsafe { self.ctx.SetTransform(&Matrix3x2 { M11: 0.0, M12: d, M21: -d, M22: 0.0, M31: (mx + ms * cx) * k + self.base.0, M32: (my + ms * y) * k + self.base.1 }); self.ctx.DrawTextLayout(Vector2 { X: 0.0, Y: -lh / 2.0 }, &l, self.ink(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
        self.apply(); lw
    }
    /// One line, centred on `cy`, cut to `w`. Gives back how wide it came out.
    pub fn text(&mut self, s: &str, x: f32, cy: f32, w: f32, st: T, c: C) -> f32 {
        #[cfg(test)] let _t = Cost::of("text");
        let s = self.fit(&self.cased(s, st).into_owned(), st, w); if s.is_empty() { return 0.0; }
        let Some(l) = self.lay(&s, st, 0.0) else { return 0.0 };
        let (l, lw, lh) = (l.l.clone(), l.w, l.h);
        let x = x + match st.align { 1 => (w - lw) / 2.0, 2 => w - lw, _ => 0.0 };
        let y = cy - lh / 2.0;
        let (x, y) = if self.m.2 == 1.0 { (self.snap(x), self.snap(y)) } else { (x, y) };
        #[cfg(test)] if DRY.get() { return lw; }
        unsafe { self.ctx.DrawTextLayout(Vector2 { X: x, Y: y }, &l, self.ink(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
        lw
    }
    /// Several lines from the top left. Gives back their height.
    pub fn para(&mut self, s: &str, x: f32, y: f32, w: f32, st: T, c: C) -> f32 {
        #[cfg(test)] let _t = Cost::of("para");
        let Some(l) = self.lay(s, st.wrap(), w) else { return 0.0 };
        let (l, h) = (l.l.clone(), l.h);
        unsafe { self.ctx.DrawTextLayout(Vector2 { X: self.snap(x), Y: self.snap(y) }, &l, self.ink(c), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
        h
    }
    /// For text fields: where a character sits. Positions count UTF-16 units.
    pub fn caret(&mut self, s: &str, st: T, w: f32, pos: usize) -> (f32, f32, f32) {
        let Some(l) = self.lay(s, st, w) else { return (0.0, 0.0, st.size * 1.2) };
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        let len = s.encode_utf16().count();
        let ok = unsafe { if pos >= len && len > 0 { l.l.HitTestTextPosition(len as u32 - 1, true, &mut x, &mut y, &mut m) } else { l.l.HitTestTextPosition(pos as u32, false, &mut x, &mut y, &mut m) } }.is_ok();
        if !ok { let c = clusters(&l.l); let e = c.iter().rev().find(|c| c.0 <= pos).copied(); return match e { None => (0.0, 0.0, st.size * 1.2), Some((at, n, x, y, cw, h)) => if pos >= at + n { if s.ends_with('\n') { (0.0, y + h, h) } else { (x + cw, y, h) } } else { (x, y, h) } }; }
        // a line break at the very end puts the caret on a new line
        if pos >= len && s.ends_with('\n') { x = 0.0; let mut t_ = DWRITE_TEXT_METRICS::default(); unsafe { let _ = l.l.GetMetrics(&mut t_); } y = (t_.height - m.height).max(y); }
        (x, y, if m.height > 0.0 { m.height } else { st.size * 1.2 })
    }
    pub fn pos_at(&mut self, s: &str, st: T, w: f32, x: f32, y: f32) -> usize {
        let Some(l) = self.lay(s, st, w) else { return 0 };
        let (mut tr, mut ins, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        if unsafe { l.l.HitTestPoint(x, y, &mut tr, &mut ins, &mut m) }.is_err() { let c = clusters(&l.l); let row = c.iter().map(|c| c.3).filter(|t| *t <= y).fold(0.0, f32::max); let mut p = 0; for (at, n, cx, cy, cw, _) in c { if cy != row { continue; } if x >= cx + cw / 2.0 { p = at + n; } else if p < at { p = at; break; } } return p; }
        (m.textPosition + if tr.as_bool() { m.length } else { 0 }) as usize
    }

    // ---------------------------------------------------------------- pictures
    pub fn has_img(&self, id: u64) -> bool { self.imgs.contains_key(&id) }
    pub fn put_img(&mut self, id: u64, px: Option<Pixels>) {
        let im = px.and_then(|p| unsafe {
            let bp = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
            self.ctx.CreateBitmap(D2D_SIZE_U { width: p.w, height: p.h }, Some(p.d.as_ptr() as _), p.w * 4, &bp).ok().map(|bmp| Img { bmp, w: p.w as f32, h: p.h as f32, used: self.frame })
        });
        self.imgs.insert(id, im);
    }
    pub fn drop_img(&mut self, id: u64) { self.imgs.remove(&id); }
    pub fn img_size(&self, id: u64) -> Option<(f32, f32)> { self.imgs.get(&id)?.as_ref().map(|i| (i.w, i.h)) }
    /// A picture that fills the shape and keeps its proportions.
    pub fn img(&mut self, id: u64, q: R, rad: f32, alpha: f32) -> bool { self.used.set(true);
        #[cfg(test)] let _t = Cost::of("img");
        let f = self.frame; let a = self.alpha * alpha;
        let Some(Some(im)) = self.imgs.get_mut(&id) else { return false }; im.used = f;
        let (b, w, h) = (im.bmp.clone(), im.w, im.h);
        let s = (q.w / w).max(q.h / h); let (ox, oy) = (q.x + (q.w - w * s) / 2.0, q.y + (q.h - h * s) / 2.0);
        let go = || -> Result<()> { unsafe {
            let br = self.ctx.cast::<ID2D1DeviceContext>()?.CreateBitmapBrush(&b, Some(&D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: if s * self.k < 0.6 { D2D1_INTERPOLATION_MODE_MULTI_SAMPLE_LINEAR } else { D2D1_INTERPOLATION_MODE_LINEAR } }), Some(&D2D1_BRUSH_PROPERTIES { opacity: a, transform: Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: ox, M32: oy } }))?;
            self.paint(q, rad, &br.cast()?); Ok(())
        } };
        go().is_ok()
    }
}

/// Each character group: position, length, left, top, width, height. Only used where the system can't answer itself.
fn clusters(l: &IDWriteTextLayout) -> Vec<(usize, usize, f32, f32, f32, f32)> {
    unsafe {
        let mut n = 0u32; let _ = l.GetLineMetrics(None, &mut n); let mut li = vec![DWRITE_LINE_METRICS::default(); n as usize]; if l.GetLineMetrics(Some(&mut li), &mut n).is_err() { return vec![]; }
        let mut n = 0u32; let _ = l.GetClusterMetrics(None, &mut n); let mut cl = vec![DWRITE_CLUSTER_METRICS::default(); n as usize]; if l.GetClusterMetrics(Some(&mut cl), &mut n).is_err() { return vec![]; }
        let (mut o, mut at, mut y, mut i) = (vec![], 0usize, 0.0, 0usize); for q in li { let end = at + q.length as usize; let mut x = 0.0; while at < end && i < cl.len() { let c = &cl[i]; o.push((at, c.length as usize, x, y, c.width, q.height)); x += c.width; at += c.length as usize; i += 1; } y += q.height; } o
    }
}
/// A decoded picture, ready for the graphics card.
pub struct Pixels { pub w: u32, pub h: u32, pub d: Vec<u8> }
impl Pixels {
    pub fn grey(mut self) -> Pixels { for p in self.d.chunks_exact_mut(4) { let l = (p[0] as u32 * 18 + p[1] as u32 * 183 + p[2] as u32 * 55) >> 8; p[0] = l as u8; p[1] = l as u8; p[2] = l as u8; } self }
    /// Three quick box blurs, which together look like a real soft one.
    pub fn blur(mut self, rad: usize) -> Pixels {
        if rad == 0 { return self; }
        let (w, h) = (self.w as usize, self.h as usize);
        for _ in 0..3 { self.d = boxed(&self.d, w, h, rad); }
        self
    }
    /// The strongest colour in it, for bars that follow a site's icon.
    pub fn colour(&self) -> Option<C> {
        let mut b: HashMap<u16, (u32, [u32; 3], f32)> = HashMap::new();
        for p in self.d.chunks_exact(4) { if p[3] < 140 { continue; } let (r_, g, bl) = (p[2] as u32, p[1] as u32, p[0] as u32); let (mx, mn) = (r_.max(g).max(bl), r_.min(g).min(bl)); if mx - mn < 28 { continue; } let k = ((r_ >> 5) << 6 | (g >> 5) << 3 | bl >> 5) as u16; let e = b.entry(k).or_default(); e.0 += 1; e.1[0] += r_; e.1[1] += g; e.1[2] += bl; e.2 += (mx - mn) as f32 / 255.0; }
        let e = b.values().max_by(|a, b| a.2.total_cmp(&b.2))?; let n = e.0.max(1) as f32 * 255.0;
        Some(C { r: e.1[0] as f32 / n, g: e.1[1] as f32 / n, b: e.1[2] as f32 / n, a: 1.0 })
    }
}
fn boxed(s: &[u8], w: usize, h: usize, rad: usize) -> Vec<u8> {
    let pass = |src: &[u8], w: usize, h: usize| { // blurs rows and turns the picture on its side
        let mut out = vec![0u8; src.len()]; let n = (2 * rad + 1) as u32;
        for y in 0..h { for c in 0..4 { let at = |x: isize| src[(y * w + x.within(0, w as isize - 1) as usize) * 4 + c] as u32; let mut sum: u32 = (-(rad as isize)..=rad as isize).map(at).sum(); for x in 0..w { out[(x * h + y) * 4 + c] = (sum / n) as u8; sum = sum + at(x as isize + rad as isize + 1) - at(x as isize - rad as isize); } } }
        out
    };
    let a = pass(s, w, h); pass(&a, h, w)
}
/// Any picture Windows can read, no larger than `max` on its long side. Safe to run on another thread.
pub fn decode(bytes: &[u8], max: u32) -> Option<Pixels> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let st = f.CreateStream().ok()?; st.InitializeFromMemory(bytes).ok()?;
        let d = f.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        // an .ico holds several sizes: take the largest
        let n = d.GetFrameCount().ok()?.min(12); let mut best: Option<(u32, IWICBitmapFrameDecode)> = None;
        for i in 0..n { if let Ok(fr) = d.GetFrame(i) { let (mut w, mut h) = (0, 0); let _ = fr.GetSize(&mut w, &mut h); if best.as_ref().is_none_or(|b| w * h > b.0) { best = Some((w * h, fr)); } } if n > 1 && best.as_ref().is_some_and(|b| b.0 > 1 << 20) { break; } }
        let fr = best?.1; let (mut w, mut h) = (0, 0); fr.GetSize(&mut w, &mut h).ok()?; if w == 0 || h == 0 { return None; }
        let cv = f.CreateFormatConverter().ok()?; cv.Initialize(&fr, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let mut src: IWICBitmapSource = cv.cast().ok()?;
        if w.max(h) > max { let k = max as f32 / w.max(h) as f32; let (nw, nh) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1)); let sc = f.CreateBitmapScaler().ok()?; sc.Initialize(&src, nw, nh, WICBitmapInterpolationModeFant).ok()?; src = sc.cast().ok()?; w = nw; h = nh; }
        let mut px = vec![0u8; (w * h * 4) as usize]; src.CopyPixels(std::ptr::null(), w * 4, &mut px).ok()?;
        Some(Pixels { w, h, d: px })
    }
}
#[allow(dead_code)] const _: u32 = GENERIC_READ.0;

/// Draws into memory instead of a window; used for tests.
#[cfg(test)]
pub struct Paper { t: ID3D11Texture2D, bmp: ID2D1Bitmap1, w: u32, h: u32 }
#[cfg(test)]
impl Paper {
    pub fn new(g: &G, w: u32, h: u32) -> Result<Paper> { unsafe {
        let td = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, ..Default::default() };
        let mut t = None; g.d3.CreateTexture2D(&td, None, Some(&mut t))?; let t = t.unwrap();
        let bmp = g.ctx.CreateBitmapFromDxgiSurface(&t.cast::<IDXGISurface>()?, Some(&D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, ..Default::default() }))?;
        Ok(Paper { t, bmp, w, h })
    } }
    pub fn start(&self, g: &G) -> ID2D1DeviceContext { unsafe { let c = g.d2.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE).unwrap(); c.SetTarget(&self.bmp); c.BeginDraw(); c } }
    /// premultiplied BGRA
    pub fn read(&self, g: &G, c: &ID2D1DeviceContext) -> Vec<u8> { unsafe {
        c.EndDraw(None, None).expect("draw");
        let mut td = D3D11_TEXTURE2D_DESC::default(); self.t.GetDesc(&mut td); td.Usage = D3D11_USAGE_STAGING; td.BindFlags = 0; td.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let mut q = None; g.d3.CreateTexture2D(&td, None, Some(&mut q)).unwrap(); let q = q.unwrap(); let x = g.d3.GetImmediateContext().unwrap(); x.CopyResource(&q, &self.t);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default(); x.Map(&q, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
        let mut o = Vec::with_capacity((self.w * self.h * 4) as usize); for y in 0..self.h { o.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize), self.w as usize * 4)); }
        x.Unmap(&q, 0); o
    } }
}
