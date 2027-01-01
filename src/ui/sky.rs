//! Clock, weather, counters and the picture behind the start page.
use super::*;
#[derive(Clone, Default, Debug, PartialEq)] pub struct Wx { pub t: i32, pub kind: u8, pub day: bool, pub hi: [i32; 2] }
#[derive(Default)] pub struct Weather { pub now: Option<Wx>, pub at: f64, pub busy: bool, pub tries: u32 }
/// Words and icons for a kind of weather: words, icon by day, icon by night.
pub const WX: [(&str, &str, &str); 7] = [("Clear skies", "sun", "moon"), ("Partly cloudy", "cloudsun", "cloud"), ("Cloudy", "cloud", "cloud"), ("Foggy", "fog", "fog"), ("Rainy", "rain", "rain"), ("Snowy", "snow", "snow"), ("Thunderstorms", "storm", "storm")];
pub fn wx_kind(c: i64) -> u8 { match c { 0 | 1 => 0, 2 => 1, 3 => 2, 45 | 48 => 3, 71..=77 | 85 | 86 => 5, 95..=99 => 6, 51..=67 | 80..=82 => 4, _ => 2 } }
/// Turn a colour round the wheel.
pub fn shift(c: C, deg: f32) -> C { let (h, s, v) = hsv(c); from_hsv((h + deg / 360.0).rem_euclid(1.0), s.max(0.35), v) }
pub fn hsv(c: C) -> (f32, f32, f32) { let (mx, mn) = (c.r.max(c.g).max(c.b), c.r.min(c.g).min(c.b)); let d = mx - mn; let h = if d == 0.0 { 0.0 } else if mx == c.r { ((c.g - c.b) / d).rem_euclid(6.0) } else if mx == c.g { (c.b - c.r) / d + 2.0 } else { (c.r - c.g) / d + 4.0 } / 6.0; (h, if mx == 0.0 { 0.0 } else { d / mx }, mx) }
pub fn from_hsv(h: f32, s: f32, v: f32) -> C { let f = |n: f32| { let k = (n + h * 6.0).rem_euclid(6.0); v - v * s * k.min(4.0 - k).clamp(0.0, 1.0) }; C { r: f(5.0), g: f(3.0), b: f(1.0), a: 1.0 } }
pub fn info(k: u32) -> String { let mut b = [0u16; 16]; let n = unsafe { windows::Win32::Globalization::GetLocaleInfoEx(windows::core::PCWSTR::null(), k, Some(&mut b)) }; String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]) }
pub fn sys_24h() -> bool { info(0x23) == "1" }
pub fn is_24h() -> bool { sys_24h() }
/// 0 is Sunday. Windows counts from Monday.
pub fn week_start() -> i32 { info(0x100C).parse::<i32>().map(|d| (d + 1) % 7).unwrap_or(0) }
impl Ui {
    pub fn clock_text(&self) -> String { let d = local(ms_now()); let k = self.s.s("clock24"); let h24 = k == "h24" || k == "auto" && self.auto_24(); let h = if h24 { format!("{:02}", d.h) } else { format!("{}", if d.h % 12 == 0 { 12 } else { d.h % 12 }) }; if self.s.b("clockSec") { format!("{h}:{:02}:{:02}", d.m, d.s) } else { format!("{h}:{:02}", d.m) } }
    pub fn greeting(&self) -> String {
        let d = local(ms_now()); let n = self.s.s("greetName"); let c = self.s.s("greetText"); if !c.is_empty() { return c.replace("{time}", &self.clock_text()).replace("{day}", DAYS[d.wd]).replace("{date}", &format!("{} {}", MONTHS[d.mo as usize - 1], d.d)).replace("{name}", n); }
        let g = match d.h { 0..=4 | 22.. => "Good night", 5..=11 => "Good morning", 12..=16 => "Good afternoon", _ => "Good evening" }; if n.is_empty() { g.into() } else { format!("{g}, {n}") }
    }
    /// Draw again only when something the start page shows has changed.
    /// Look at the clock again soon: something that counts has just appeared.
    pub fn wind(&mut self) { if self.booted { self.later("clock", 60.0, |u| u.clockwork()); } }
    pub fn place(&self) -> Option<(f64, f64, String)> { let c = self.s.s("city"); if !c.is_empty() { let v: Value = serde_json::from_str(c).ok()?; return Some((v["lat"].as_f64()?, v["lon"].as_f64()?, sv(&v, "name").into())); } let w = self.dotbar.get("weather")?; Some((w["lat"].as_f64()?, w["lon"].as_f64()?, sv(w, "city").into())) }
    pub fn fahrenheit(&self) -> bool { let u = match self.s.s("unit") { "auto" => self.dotbar.get("weather").map(|w| sv(w, "unit").to_uppercase()).unwrap_or_default(), x => x.to_string() }; match u.as_str() { "F" => true, "C" => false, _ => { let mut b = [0u16; 85]; let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut b) }; let s = String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]); ["US", "BS", "BZ", "KY", "PW", "LR"].iter().any(|c| s.ends_with(&format!("-{c}"))) } } }
    pub fn load_weather(&mut self, force: bool) {
        if !(self.s.b("weather") || self.s.b("weatherIcon")) { self.weather.now = None; return; } let Some((lat, lon, _)) = self.place() else { self.weather.now = None; return }; if force { self.weather.at = 0.0; self.weather.tries = 0; } if self.weather.busy || !force && ms_now() - self.weather.at < 18e5 { return; } self.weather.busy = true; let u = if self.fahrenheit() { "fahrenheit" } else { "celsius" };
        self.send("get", json!({"tag":"weather","host":"api.open-meteo.com","path":format!("/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code,is_day&daily=temperature_2m_max,temperature_2m_min&forecast_days=2&timezone=auto&temperature_unit={u}"),"max":100_000}));
    }
    pub fn on_got(&mut self, tag: &str, body: &str) {
        match tag {
            "styles" => self.got_styles(body),
            "weather" => { self.weather.busy = false; let j: Value = serde_json::from_str(body).unwrap_or(Value::Null); if let Some(x) = j["current"]["temperature_2m"].as_f64() { let h = |n: usize| j["daily"]["temperature_2m_max"][n].as_f64().unwrap_or(x).round() as i32; self.weather.now = Some(Wx { t: x.round() as i32, kind: wx_kind(j["current"]["weather_code"].as_i64().unwrap_or(3)), day: j["current"]["is_day"].as_i64() != Some(0), hi: [h(0), h(1)] }); self.weather.at = ms_now(); self.weather.tries = 0; } else if self.weather.tries < 4 { self.weather.tries += 1; let d = 20_000.0 * self.weather.tries as f64; self.later("weather", d, |u| u.load_weather(true)); } }
            "geo" => { let j: Value = serde_json::from_str(body).unwrap_or(Value::Null); let l = j["results"].as_array().cloned().unwrap_or_default(); if l.is_empty() { return self.toast("City not found", "pin"); } let pick = |x: &Value| { let v = json!({"name":x["name"],"lat":x["latitude"],"lon":x["longitude"]}).to_string(); act(move |u: &mut Ui| u.set("city", json!(v))) }; if l.len() == 1 { pick(&l[0])(self); return; } let m = l.iter().map(|x| menu::it([sv(x, "name"), sv(x, "admin1"), sv(x, "country")].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(", "), "pin", pick(x))).collect(); let (x, y) = self.mouse; self.open_menu(m, x, y); }
            _ => {}
        }
    }
    pub fn load_photo(&mut self) { let p = self.s.s("photo").to_string(); let i = id("photo"); if self.s.s("field") != "image" || p.is_empty() { self.g.drop_img(i); return; } let (grey, b) = (self.s.s("photoStyle") == "mono", self.s.n("photoBlur")); let tx = self.jobs.0.clone(); let wake = self.wake.clone(); std::thread::spawn(move || { let d = if p.starts_with("data:") { p.split_once(',').map(|x| crate::util::unbase64(x.1)) } else { std::fs::read(&p).ok() }; let px = d.and_then(|d| gfx::decode(&d, if b > 0.0 { 960 } else { 2560 })).map(|x| if grey { x.grey() } else { x }).map(|x| { let k = x.w as f32 / 1920.0; x.blur((b * k) as usize) }); let _ = tx.send(Job::Img(i, px)); if let Some(w) = wake { w(); } }); }
    pub fn on_wall(&mut self, data: &str) { let Some(p) = data.split_once(',').map(|x| crate::util::unbase64(x.1)).and_then(|b| gfx::decode(&b, 96)) else { return }; let n = (p.d.len() / 4).max(1) as f32; let mut a = [0f32; 3]; for x in p.d.chunks_exact(4) { a[0] += x[2] as f32; a[1] += x[1] as f32; a[2] += x[0] as f32; } let avg = C { r: a[0] / n / 255.0, g: a[1] / n / 255.0, b: a[2] / n / 255.0, a: 1.0 }; let live = p.colour().unwrap_or(avg); let v = json!([avg.to_hex(), live.to_hex()]); if *self.s.val("wallPal") != v { self.s.put("wallPal", v); self.save_settings(); self.apply("wallColor_"); } }
    pub fn until(&self) -> Option<f64> { let s = self.s.s("countTo"); let (d, tm) = s.split_once([' ', 'T']).unwrap_or((s, "00:00")); let mut p = d.split('-').map(|x| x.trim().parse::<i32>().ok()); let (y, m, dd) = (p.next()??, p.next()??, p.next()??); let mut q = tm.split(':').map(|x| x.trim().parse::<i32>().unwrap_or(0)); let (h, mi) = (q.next().unwrap_or(0), q.next().unwrap_or(0)); if !(1..=12).contains(&m) || !(1..=31).contains(&dd) { return None; } let n = local(ms_now()); let a = day_no(y, m as u32, dd as u32) as f64 * 86400.0 + h as f64 * 3600.0 + mi as f64 * 60.0; let b = day_no(n.y, n.mo, n.d) as f64 * 86400.0 + n.h as f64 * 3600.0 + n.m as f64 * 60.0 + n.s as f64; Some(a - b) }
    pub fn count_text(&self) -> (String, String) { let nm = self.s.s("countName"); let nm = if nm.is_empty() { "then" } else { nm }; match self.until() { None => ("–".into(), "Set a date in Settings, Start Page".into()), Some(s) => { let s = s.max(0.0); if s >= 86400.0 { let d = (s / 86400.0).floor(); (format!("{d}"), format!("{} until {nm}", if d == 1.0 { "day" } else { "days" })) } else { (format!("{:02}:{:02}:{:02}", (s / 3600.0) as i32, (s / 60.0) as i32 % 60, s as i32 % 60), format!("until {nm}")) } } } }
    pub fn time_left(&self) -> f64 { if self.timer.0 > 0.0 { (self.timer.0 - ms_now()).max(0.0) } else if self.timer.1 > 0.0 { self.timer.1 } else { self.s.n("timerMin") as f64 * 6e4 } }
    pub fn timer_text(&self) -> String { let s = (self.time_left() / 1000.0).ceil() as i32; format!("{:02}:{:02}", s / 60, s % 60) }
    pub fn quote_text(&self) -> String { let l: Vec<&str> = self.s.s("quotes").lines().map(|x| x.trim()).filter(|x| !x.is_empty()).collect(); if l.is_empty() { "Write your own lines in Settings, Start Page".into() } else { l[(ms_now() / 36e5) as usize % l.len()].into() } }
    pub fn sync_notes(&mut self) { let n = sv(&self.notes, "text").to_string(); if self.focus != Some(id("notes")) { if let Some(f) = self.fields.get_mut(&id("notes")) { f.set(&n); } } }
}
