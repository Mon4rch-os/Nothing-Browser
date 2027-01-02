//! What only this browser has: the spine, the plate, the board and the display.
use super::*; use super::tests::{file, Rig, QUICK};
fn wx() -> Value { json!({"t":"got","tag":"weather","body":"{\"current\":{\"temperature_2m\":41,\"weather_code\":2,\"is_day\":1},\"daily\":{\"temperature_2m_max\":[47,52],\"temperature_2m_min\":[30,33]}}"}) }
fn with(v: Value) -> Value { let mut b = json!({"v":32,"homeStyle":"board","city":"{\"name\":\"London\",\"lat\":51.5,\"lon\":-0.12}","unit":"F","suggestWeb":false}); for (k, x) in v.as_object().unwrap() { b[k] = x.clone(); } b }
fn bar() -> Value { json!({"theme":{"id":"Dark","dark":true,"accent":"#D71921","panel":"#121212","pill":"#202020","card":"#1E1E1E","text":"#F3F3F3"},"set":{"round":1.0,"icons":"Glyph","speed":1.0,"anim":true,"clock":"HH:mm","grid":true,"photo":""},"weather":{"city":"London","lat":51.5,"lon":-0.12,"unit":"F"}}) }

fn mates(u: &mut Ui) { let m = |id: &str, name: &str, opens: &[&str]| crate::family::Mate { id: id.into(), name: name.into(), exe: format!("C:\\Apps\\{name}\\{name}.exe"), opens: opens.iter().map(|x| x.to_string()).collect(), ..Default::default() }; u.own.mates = vec![crate::family::Mate { folder: "\"{path}\"".into(), ..m("files", "Nothing Files", &[]) }, m("terminal", "Nothing Terminal", &[]), crate::family::Mate { file: "\"{path}\"".into(), ..m("text", "Nothing Text", &[".txt", ".md"]) }, m("dotbar", "DotBar", &[]), m("paint", "Nothing Paint", &[])]; }
/// Typing a name offers the app, new apps are treated like the old ones, and pages can't choose what gets started.
#[test]
fn the_family_is_reachable() { let mut r = Rig::new(with(json!({})), 1100.0, 720.0, 1.0); r.dry = true; mates(&mut r.u); assert_eq!(r.u.suggest("terminal")[0].label, "Nothing Terminal"); assert!(r.u.suggest("paint").iter().any(|s| s.label == "Nothing Paint")); assert!(r.u.suggest("ho").iter().all(|s| s.sub != "Open app")); assert_eq!(r.u.menu_own()[0].kids.len(), 5); r.u.hover_tabs = true; r.u.redraw(); r.settle(); assert!(r.u.hits[1].iter().any(|h| h.tip == "Nothing Paint")); assert!(!r.u.takes("open", &json!({"path":"C:\\nowhere\\a.exe"}))); assert!(!r.u.takes("nav", &json!({"path":"C:\\"}))); let l = r.u.page_extra("some words"); assert_eq!(l.len(), 2); r.u.open_settings("family", ""); r.settle(); }

#[test]
fn pictures() {
    if std::env::var("SHOTS").unwrap_or_default().is_empty() { return; } let k = 2.0; let only = std::env::var("ONLY").unwrap_or_default(); QUICK.set(true); let want = |n: &str| only.is_empty() || only.split(',').any(|o| n.starts_with(o)); let rig = |s: Value| { let mut r = Rig::new(s, 1280.0, 800.0, k); if std::env::var_os("LOUD").is_some() { mates(&mut r.u); } for t in r.u.tabs.iter_mut() { t.loading = false; } r.on(wx()); r };
    if want("face") { for f in ["poster", "list", "orbit", "split", "blank"] { if !want(&format!("face-{f}")) && only != "face" { continue; } let mut r = rig(with(json!({"homeStyle":f}))); r.u.new_tab("", false); r.wait(1500.0); r.shot(&format!("face-{f}")); if let Some((x, y)) = r.centre(id(("face-site", 1usize))) { r.u.mouse_move(x, y); r.wait(500.0); r.shot(&format!("face-{f}-on")); } } }
    if want("bar") { for (n, v) in [("top", json!({"tabsEdge":"top"})), ("names", json!({"tabsEdge":"top","barTabs":"names"})), ("low", json!({"tabsEdge":"bottom","barTabs":"icons","barAt":"mid","spineBack":"pill","barWin":"left"})), ("poster", json!({"tabsEdge":"top","homeStyle":"poster"}))] { let mut r = rig(with(v)); if n == "poster" { r.u.new_tab("", false); r.wait(1500.0); } r.shot(&format!("bar-{n}")); if n == "top" { r.click(id("bar-index")); r.shot("bar-index"); } } }
    if want("mclear") { let mut r = rig(with(json!({"menuAlpha":40,"tint":0,"theme":"black"}))); r.u.main_menu(None); r.settle(); r.shot("mclear"); }
    if want("mstyle") { for st in ["deck", "plain", "index", "tiles"] { let mut r = rig(with(json!({"menuStyle":st}))); r.u.mouse_move(400.0, 200.0); r.u.page_menu(&json!({"x":400,"y":200,"token":1,"about":{},"items":[{"name":"back","label":"Back","on":true,"id":1},{"name":"forward","label":"Forward","on":false,"id":2},{"name":"reload","label":"Reload","on":true,"id":3,"key":"Ctrl+R"},{"sep":true},{"name":"saveAs","label":"Save As…","on":true,"id":4},{"name":"print","label":"Print…","on":true,"id":5}]})); r.wait(300.0); r.u.mouse_move(430.0, 230.0); r.wait(200.0); r.shot(&format!("mstyle-{st}")); r.key("Escape"); r.u.main_menu(None); r.wait(300.0); r.u.mouse_move(120.0, 90.0); r.wait(200.0); r.shot(&format!("mstyle-{st}-main")); } }
    if want("all-set") { for (n, v) in [("", json!({})), ("-top", json!({"tabsEdge":"top","theme":"clay","homeStyle":"poster","segColor":"accent"})), ("-white", json!({"theme":"white","homeStyle":"list"}))] { let mut r = rig(with(v)); r.u.open_settings("", ""); r.settle(); r.shot(&format!("all-set{n}")); } let mut r = rig(with(json!({"tint":20,"radius":30}))); r.u.open_settings("", ""); r.settle(); r.click(id("set-changed")); r.shot("all-set-changed"); }
    if want("page") { let mut r = rig(with(json!({}))); r.shot("page"); r.u.hover_tabs = true; r.u.redraw(); r.settle(); r.shot("page-index"); }
    if want("home") { let mut r = rig(with(json!({}))); r.u.new_tab("", false); r.on(json!({"t":"mem","data":{"app":61,"all":684,"n":9,"ram":32600}})); r.wait(1100.0); r.shot("home"); }
    if want("mine") { let mut r = rig(file("settings")); r.shot("mine"); r.u.new_tab("", false); r.wait(1100.0); r.shot("mine-home"); }
    if want("type") { let mut r = rig(with(json!({}))); r.key("Ctrl+L"); r.wait(500.0); r.shot("type0"); r.type_("mod"); r.wait(500.0); r.shot("type"); r.key("Escape"); r.u.open_address(Some(""), true); r.wait(400.0); r.shot("type-new"); r.type_("how tall is a red panda"); r.wait(400.0); r.shot("type-long"); }
    if want("menu") { let mut r = rig(with(json!({}))); r.u.hover_tabs = true; r.u.redraw(); r.settle(); let i = r.u.active.clone(); let (x, y) = r.centre(id(("row", &i))).unwrap(); r.click_at(x, y, 1); r.u.mouse_move(x + 60.0, y + 120.0); r.wait(400.0); r.shot("menu"); }
    if want("edit") { let mut r = rig(with(json!({}))); r.u.edit_home(true); r.wait(1100.0); r.shot("edit"); }
    if want("more") { let mut l = vec![]; let (mut x, mut y, mut hh) = (0, 0, 0); for (k, _, s) in home::WIDGETS { for (w, h) in s.iter().take(1) { if x + w > 10 { x = 0; y += hh; hh = 0; } l.push(json!({"k":k,"x":x,"y":y,"w":w,"h":h})); x += w; hh = hh.max(*h); } } let mut r = Rig::new(with(json!({"widgets":l,"quotes":"Less, but better","countTo":"2027-06-01","countName":"summer","homeHint":false,"cell":92})), 1400.0, 1500.0, 1.5); r.on(wx()); r.u.new_tab("", false); r.on(json!({"t":"mem","data":{"app":61,"all":684,"n":9,"ram":32600}})); let d = local(ms_now()); let day = format!("{}-{:02}-{:02}", d.y, d.mo, d.d); r.u.notes["time"] = json!({"day":day,"sites":{"youtube.com":4210.0,"github.com":1980.0,"x.com":620.0,"wikipedia.org":240.0}}); r.wait(1200.0); r.shot("more"); }
    if want("small") { let mut l = vec![]; let (mut x, mut y) = (0, 0); for (k, _, s) in home::WIDGETS { for (w, h) in s.iter().skip(1) { if *h > 1 && *w > 2 { continue; } if x + w > 12 { x = 0; y += 2; } l.push(json!({"k":k,"x":x,"y":y,"w":w,"h":h,"v":(if *k == "site" { json!({"url":"https://github.com/"}) } else { json!({}) })})); x += w; } } let mut r = Rig::new(with(json!({"widgets":l,"quotes":"Less, but better","countTo":"2027-06-01","countName":"summer","homeHint":false})), 1400.0, 1000.0, 1.5); r.on(wx()); r.u.new_tab("", false); r.on(json!({"t":"mem","data":{"app":61,"all":684,"n":9,"ram":32600}})); r.wait(1200.0); r.shot("small"); }
    if want("set") { let mut r = rig(with(json!({}))); r.on(json!({"t":"dotbar","data":bar()})); for s in schema() { if only != "set" && !only.is_empty() && !want(&format!("set-{}", s.id)) { continue; } r.u.open_settings(s.id, ""); r.settle(); r.shot(&format!("set-{}", s.id)); } }
    if want("lib") { let mut r = rig(with(json!({}))); for s in ["bookmarks", "history", "downloads", "exts"] { r.u.open_library(s); r.settle(); r.shot(&format!("lib-{s}")); } }
    if want("fam") { let mut r = rig(with(json!({"widgets":[{"k":"family","x":0,"y":0,"w":4,"h":1},{"k":"clock","x":0,"y":1,"w":4,"h":2}]}))); r.key("Ctrl+L"); r.type_("term"); r.wait(400.0); r.shot("fam-type"); r.key("Escape"); r.u.new_tab("", false); r.wait(900.0); r.shot("fam-home"); r.u.run("menu"); r.wait(300.0); r.shot("fam-menu"); }
    if want("light") { let mut r = rig(with(json!({"theme":"white"}))); r.shot("light"); r.u.new_tab("", false); r.wait(1100.0); r.shot("light-home"); r.type_("git"); r.wait(400.0); r.shot("light-type"); r.key("Escape"); r.u.open_settings("glyph", ""); r.settle(); r.shot("light-set"); }
    if want("box") { let mut r = rig(with(json!({}))); r.u.open_clear(); r.settle(); r.shot("box-clear"); r.key("Escape"); r.u.ask_yes("Close 6 tabs?", "They come back the next time you open the browser.", "Close", true, |_| {}); r.settle(); r.shot("box-yes"); r.key("Escape"); let i = r.u.active.clone(); r.on(json!({"t":"perm","token":9,"id":i,"host":"meet.google.com","kind":2})); r.shot("box-perm"); }
    if want("pop") { let mut r = rig(with(json!({}))); let i = r.u.active.clone(); r.u.open_site(); r.settle(); r.on(json!({"t":"site","id":i,"cookies":12,"perms":[{"kind":4,"ok":true}]})); r.shot("pop-site"); }
    if want("all") { let mut r = rig(with(json!({}))); r.u.open_over(); r.wait(700.0); assert!(r.centre(id("over-new")).is_some()); r.shot("all"); }
    if want("say") { let mut r = rig(with(json!({}))); r.u.toast_do("aseprite-brushes.zip saved", "download", "Open", |_| {}); r.u.light_up(0); r.wait(330.0); r.shot("say"); }
    if want("find") { let mut r = rig(with(json!({}))); r.key("Ctrl+F"); r.type_("shaku"); r.on(json!({"t":"found","n":12,"i":2})); r.shot("find"); }
    if want("split") { let mut r = rig(with(json!({}))); let l = r.u.loose(); r.u.split_with(&l[2]); r.settle(); r.shot("split"); }
    if want("icons") { let mut r = rig(with(json!({"spineTabs":"icons","tabsShow":"always","tabIcons":"original"}))); r.shot("icons"); }
    if want("square") { let mut r = rig(with(json!({"corners":0,"radius":0,"dotShape":"square"}))); r.u.new_tab("", false); r.wait(1100.0); r.shot("square"); }
}
/// The user's own files open; how the browser behaves comes along, how it looked stays in the other one.
#[test]
fn my_files_come_along() { let (s, d) = (file("settings"), file("data")); if s.is_null() { return; } let mut u = Ui::new().unwrap(); u.size(1200.0, 800.0, 1.0); u.on(&json!({"t":"init","settings":s,"data":d,"bookmarks":file("bookmarks"),"history":file("history"),"sites":file("sites"),"downloads":file("downloads"),"dotbar":bar(),"file":"data"})); let n = d["tabs"].as_array().map(|l| l.len()).unwrap_or(0); assert!(u.tabs.len() >= n); assert_eq!(u.s.s("theme"), "black"); assert_eq!(u.s.n("tint"), s["tint"].as_f64().unwrap_or(52.0) as f32); assert_eq!(u.s.s("engine"), s["engine"].as_str().unwrap_or("google")); assert_eq!(u.widgets().len(), 7); }
#[test]
fn typing_goes_places() {
    let mut r = Rig::new(with(json!({})), 1100.0, 720.0, 1.0); r.dry = true; let n = r.u.tabs.len(); r.click(id("new-tab")); assert!(r.u.at_home()); assert_eq!(r.u.focus, None); r.sent.clear(); r.type_("example.org/x"); assert!(r.u.omni.on); assert_eq!(r.u.field_text(id("omni")), "example.org/x"); r.key("Enter"); assert_eq!(r.u.url(), "https://example.org/x"); assert!(!r.u.omni.on); assert_eq!(r.msgs("newTab").len() + r.msgs("nav").len(), 1);
    r.key("Ctrl+L"); r.type_("how tall is a cat"); r.key("Enter"); assert_eq!(r.u.url(), "https://www.google.com/search?q=how%20tall%20is%20a%20cat"); let i = r.u.active.clone(); r.on(json!({"t":"tab","id":i,"loading":false,"title":"Cats","back":true})); r.sent.clear(); r.click(id(("nav", "back"))); assert_eq!(r.msgs("back")[0]["id"], i.as_str());
    // the number in front of a line picks it
    r.key("Ctrl+L"); r.type_("github"); let u = r.u.omni.items.len(); assert!(u > 1); r.key("Alt+1"); assert!(!r.u.omni.on); assert!(r.u.url().contains("github"), "{}", r.u.url());
    r.key("Ctrl+W"); r.wait(400.0); r.key("Ctrl+Shift+T"); assert_eq!(r.u.tabs.len(), n + 1); r.key("Ctrl+L"); r.click_at(300.0, 600.0, 0); assert!(!r.u.omni.on, "a click beside the words closes them");
}
#[test]
fn the_index_opens_and_goes() {
    let mut r = Rig::new(with(json!({})), 1100.0, 720.0, 1.0); r.dry = true; let q = r.u.geo.spine; let y = r.u.geo.rows[0].1.cy(); r.u.mouse_move(q.cx(), y); r.wait(700.0); assert!(r.u.hover_tabs); let i = r.u.loose()[1].clone(); let (x, y) = r.centre(id(("row", &i))).unwrap(); r.u.mouse_move(x, y); r.wait(900.0); assert!(r.u.hover_tabs, "still over it"); r.click_at(x, y, 0); assert_eq!(r.u.active, i); r.u.mouse_move(200.0, 300.0); r.wait(1200.0); assert!(!r.u.hover_tabs);
    r.key("Ctrl+B"); r.wait(600.0); let w = r.u.page_rect().w; r.key("Ctrl+B"); r.wait(600.0); assert!(r.u.page_rect().w > w + 200.0);
    // the display and the window buttons don't open it
    r.u.mouse_move(q.cx(), q.bottom() - 30.0); r.wait(900.0); assert!(!r.u.hover_tabs); let was = r.u.s.s("glyphToy").to_string(); r.click(id("glyph")); assert_ne!(r.u.s.s("glyphToy"), was); r.sent.clear(); r.click(id(("winbtn", "close"))); assert_eq!(r.msgs("win")[0]["op"], "close");
}
#[test]
fn widgets_come_move_and_go() {
    let mut r = Rig::new(with(json!({})), 1280.0, 800.0, 1.0); r.dry = true; r.u.edit_home(true); r.wait(900.0); let n = r.u.widgets().len(); r.click(id(("add", "dice"))); assert_eq!(r.u.widgets().len(), n + 1); let l = r.u.widgets(); for (i, a) in l.iter().enumerate() { for b in l.iter().skip(i + 1) { assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{a:?} {b:?}"); } }
    let (x, y) = r.centre(id(("tile", 1usize))).unwrap(); let was = r.u.widgets()[1].clone(); r.u.mouse_move(x, y); r.frame(); r.u.mouse_down(x, y, 0, Mods::default()); for k in 1..=10 { r.u.mouse_move(x + 26.0 * k as f32, y + 22.0 * k as f32); r.frame(); } r.u.mouse_up(x + 260.0, y + 220.0, 0, Mods::default()); r.settle(); let now = r.u.widgets()[1].clone(); assert_ne!((was.x, was.y), (now.x, now.y)); r.click(id(("tile-s", 0usize))); assert_eq!((r.u.widgets()[0].w, r.u.widgets()[0].h), (2, 2)); r.click(id(("tile-x", 0usize))); assert_eq!(r.u.widgets().len(), n);
    r.key("Escape"); assert!(!r.u.own.edit); assert_eq!(r.u.widgets().iter().map(|w| w.x).min(), Some(0)); r.u.free_memory(); r.settle();
}
#[test]
fn every_toy_and_state_shows_something() { QUICK.set(true); let mut r = Rig::new(with(json!({})), 900.0, 640.0, 1.0); r.on(wx()); for n in [13, 25] { for (k, _) in glyph::TOYS { let b = r.u.picture(k, n); let on = b.v.iter().filter(|v| **v > 0.3).count(); assert!(*k == "off" || *k == "sound" || on > 1, "{k} {n} {on}"); } for k in ["load", "down", "timer", "sign:check"] { let b = r.u.picture(k, n); assert!(b.v.iter().any(|v| *v > 0.5), "{k}"); } } let i = r.u.active.clone(); r.on(json!({"t":"tab","id":i,"loading":true})); r.wait(400.0); assert_eq!(r.u.own.gl.what, "load"); r.on(json!({"t":"tab","id":i,"loading":false})); r.wait(60.0); assert_eq!(r.u.own.gl.what, "clock"); }
#[test]
fn dotbar_is_followed() { let mut r = Rig::new(with(json!({"followDotbar":true,"dbShape":true,"dbIcons":true,"clock24":"auto"})), 900.0, 640.0, 1.0); let mut b = bar(); b["set"]["round"] = json!(0.0); r.on(json!({"t":"dotbar","data":b})); assert_eq!(r.u.z.bg.to_hex(), "#121212"); assert_eq!(r.u.round(), 0.0); assert_eq!(r.u.icon_style(), "dots"); assert!(r.u.auto_24()); }

/// Every widget in every size, one at a time, with how long it takes.
#[test]
fn every_widget_draws() { QUICK.set(true); for (k, _, s) in home::WIDGETS { for (w, h) in s.iter() { println!("{k} {w}x{h}"); let t0 = std::time::Instant::now(); let mut r = Rig::new(with(json!({"widgets":[{"k":k,"x":0,"y":0,"w":w,"h":h}],"homeHint":false,"quotes":"Less, but better"})), 700.0, 500.0, 1.0); r.on(wx()); r.u.new_tab("", false); r.wait(120.0); assert_eq!(r.u.widgets().len(), 1); println!("   {} ms", t0.elapsed().as_millis()); } } }
/// 3.1: what was never touched becomes liquid glass, what was chosen stays, and Wothing's colours are worn only while it runs.
#[test]
fn glass_and_wothing() {
    let s = load(&json!({"v":30,"edge":"line","tint":52.0,"menuAlpha":90,"theme":"white"})); assert_eq!((s.s("edge"), s.n("tint"), s.n("menuAlpha"), s.n("tileAlpha")), ("lit", 40.0, 90.0, 46.0)); let s = load(&json!({"v":31,"edge":"line","tint":52.0,"sound":"none"})); assert_eq!((s.s("edge"), s.n("tint"), s.s("sound")), ("line", 52.0, "nothing")); assert_eq!(load(&json!({"v":32,"sound":"none"})).s("sound"), "none"); assert_eq!(load(&json!({"v":30,"edge":"none"})).s("edge"), "none");
    let mut r = Rig::new(with(json!({})), 900.0, 640.0, 1.0); let was = r.u.z.bg; r.on(json!({"t":"mac","look":{"on":true,"dark":false,"base":"#F0E8E0","ink":"#101010","card":"#FFFFFF","accent":"#1E88E5"}})); assert_eq!((r.u.z.bg.to_hex(), r.u.z.accent.to_hex(), r.u.z.dark), ("#F0E8E0".into(), "#1E88E5".into(), false)); r.settle(); r.on(json!({"t":"mac","look":null})); assert!(r.u.z.bg == was); r.on(json!({"t":"mac","look":{"on":true,"dark":false,"base":"#F0E8E0"}})); r.u.set("theme", json!("black")); assert!(r.u.z.bg == was);
}

/// The spine lying along the top or the bottom does all the standing one does.
#[test]
fn the_lying_spine_works() {
    for edge in ["top", "bottom"] { for look in ["lights", "names", "icons"] {
        let mut r = Rig::new(with(json!({"tabsEdge":edge,"barTabs":look})), 1200.0, 720.0, 1.0); r.dry = true; let pg = r.u.page_rect(); assert!(pg.w > 1150.0, "{edge} {look} {}", pg.w); assert!(if edge == "top" { pg.y > 30.0 } else { pg.bottom() < 690.0 }); assert!(r.u.geo.cells.len() > 5);
        let l = r.u.loose(); r.click(id(("tab", &l[1]))); assert_eq!(r.u.active, l[1]); let n = r.u.tabs.len(); r.click(id("new-tab")); assert_eq!(r.u.tabs.len(), n + 1); r.key("Ctrl+W"); r.wait(400.0); assert_eq!(r.u.tabs.len(), n);
        // carry the second one past the third
        let l = r.u.loose(); let (x, y) = r.centre(id(("tab", &l[0]))).unwrap(); let (x2, _) = r.centre(id(("tab", &l[1]))).unwrap(); r.u.mouse_move(x, y); r.frame(); r.u.mouse_down(x, y, 0, Mods::default()); r.frame(); for k in 1..=20 { r.u.mouse_move(x + (x2 + 14.0 - x) * k as f32 / 20.0, y); r.frame(); } r.u.mouse_up(x2 + 14.0, y, 0, Mods::default()); r.settle(); let m = r.u.loose(); assert_eq!(m.len(), l.len()); assert_eq!((&m[0], &m[1]), (&l[1], &l[0]), "{edge} {look}");
        r.click(id("bar-index")); r.wait(500.0); assert!(r.centre(id(("row", &m[2]))).is_some(), "the index is open"); r.click(id(("row", &m[2]))); assert_eq!(r.u.active, m[2]);
        r.sent.clear(); r.click(id(("winbtn", "close"))); assert_eq!(r.msgs("win")[0]["op"], "close");
    } }
}
/// Each start page opens what stands on it, and typing starts anywhere.
#[test]
fn every_start_page_opens_things() {
    for face in ["poster", "list", "orbit"] { let mut r = Rig::new(with(json!({"homeStyle":face})), 1200.0, 760.0, 1.0); r.dry = true; r.u.new_tab("", false); r.wait(900.0); assert!(r.u.at_home()); r.click(id(("face-site", 0usize))); assert!(r.u.url().contains("youtube"), "{face}: {}", r.u.url()); }
    for face in ["poster", "list", "orbit", "split", "board", "blank"] { let mut r = Rig::new(with(json!({"homeStyle":face})), 1200.0, 760.0, 1.0); r.dry = true; r.u.new_tab("", false); r.wait(900.0); r.type_("example.org/x"); assert!(r.u.omni.on, "{face}"); r.key("Enter"); assert_eq!(r.u.url(), "https://example.org/x"); r.sound(); }
}
/// The overview leads into every part and back, and what was changed can be put back.
#[test]
fn the_settings_find_their_way() {
    let mut r = Rig::new(with(json!({})), 1280.0, 800.0, 1.0); r.dry = true; r.u.open_settings("", ""); r.settle(); assert_eq!(r.u.sheet.as_ref().unwrap().sec, "all");
    for s in schema() { if s.items.is_empty() { continue; } let i = id(("sec", s.id)); if r.centre(i).is_none() { panic!("{} has no tile", s.id); } r.click(i); assert_eq!(r.u.sheet.as_ref().unwrap().sec, s.id); r.click(id("sheet-back")); assert_eq!(r.u.sheet.as_ref().unwrap().sec, "all"); }
    r.u.set("radius", json!(3)); r.settle(); r.click(id("set-changed")); r.settle(); let i = id(("undo", "radius")); r.click(i); r.settle(); assert_eq!(r.u.s.n("radius"), defaults()["radius"].as_f64().unwrap() as f32);
    r.key("Escape"); r.key("Escape"); r.key("Escape"); assert!(r.u.sheet.is_none());
    r.u.open_settings("home", ""); r.settle(); r.click(id(("pic", "homeStyle", "list"))); assert_eq!(r.u.s.s("homeStyle"), "list");
}
/// Every kind of menu can be used with the mouse and with the arrows.
#[test]
fn every_kind_of_menu_works() {
    for m in ["deck", "plain", "index", "tiles"] { let mut r = Rig::new(with(json!({"menuStyle":m})), 1200.0, 760.0, 1.0); r.dry = true; let n = r.u.tabs.len();
        r.u.main_menu(None); r.settle(); assert!(r.u.menu.is_some()); let l = &r.u.menu.as_ref().unwrap().lv[0]; let sp: Vec<R> = (0..l.items.len()).map(|i| l.spot(i)).collect(); for (i, a) in sp.iter().enumerate() { for b in &sp[i + 1..] { assert!(a.w < 1.0 || b.w < 1.0 || a.right() <= b.x + 0.6 || b.right() <= a.x + 0.6 || a.bottom() <= b.y + 0.6 || b.bottom() <= a.y + 0.6, "{m}: two entries over each other"); } }
        r.key("Down"); r.key("Enter"); assert!(r.u.menu.is_none(), "{m}"); assert_eq!(r.u.tabs.len(), n + 1, "{m}: the first one is New Tab"); r.sound();
        r.u.main_menu(None); r.settle(); for _ in 0..40 { r.key("Down"); } for _ in 0..6 { r.key("Right"); r.key("Left"); } for _ in 0..4 { r.key("Escape"); } assert!(r.u.menu.is_none());
    }
}

/// When the engine is gone, the browser starts again once, and asks first if it only just started.
#[test]
fn a_stopped_engine_brings_the_browser_back() {
    let mut r = Rig::new(with(json!({})), 1200.0, 760.0, 1.0); r.dry = true; r.sent.clear(); for _ in 0..3 { r.on(json!({"t":"engineGone","soon":false})); } assert_eq!(r.msgs("restart").len(), 1);
    let mut r = Rig::new(with(json!({})), 1200.0, 760.0, 1.0); r.dry = true; r.sent.clear(); r.on(json!({"t":"engineGone","soon":true})); assert!(r.msgs("restart").is_empty());
}
