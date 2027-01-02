//! What can be changed in Nothing Browser.
use super::{common, home, opts::*};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;
const CLICKS: Pairs = &[("none", "Nothing"), ("close", "Close it"), ("dupe", "Duplicate it"), ("mute", "Mute it"), ("pin", "Pin it"), ("rename", "Rename it"), ("split", "Show it beside"), ("sleep", "Put it to sleep")];
fn hours(s: &Set) -> bool { s.s("dayNight") == "hours" || s.s("filterWhen") == "night" || s.s("glyphNight") != "same" }

fn lit(s: &Set) -> bool { s.b("glyphEdge") }
fn fam(s: &Set) -> bool { s.b("famOn") }
fn flat(s: &Set) -> bool { matches!(s.s("tabsEdge"), "top" | "bottom") }
fn tall(s: &Set) -> bool { !flat(s) }
fn face(s: &Set, k: &[&str]) -> bool { k.contains(&s.s("homeStyle")) }
fn board(s: &Set) -> bool { face(s, &["board", "split"]) }
fn poster(s: &Set) -> bool { face(s, &["poster"]) }
const TOYS_: Pairs = &[("same", "Same as the spine"), ("clock", "Clock"), ("hands", "Hands"), ("eyes", "Eyes"), ("weather", "Weather"), ("moon", "Moon"), ("sand", "Hourglass"), ("day", "Day"), ("planets", "Planets"), ("sound", "Sound"), ("dice", "Dice"), ("life", "Life"), ("rain", "Rain"), ("wave", "Wave"), ("radar", "Radar"), ("helix", "Helix"), ("pulse", "Heart"), ("own", "Your own")];

pub fn schema() -> &'static [Sec] {
    static X: OnceLock<Vec<Sec>> = OnceLock::new();
    let sec = |id: &'static str, name: &'static str, items: Vec<Opt>| Sec { id, name, icon: "", color: 0, items };
    X.get_or_init(|| { let mut l = vec![
        sec("look", "Look", vec![
            mk("theme", Ty::Themes, json!("black"), "Theme", ""),
            mk("accent", Ty::Accent, json!("theme"), "The one colour", "Everything else stays black, white and grey"),
            seg("wallColor", "off", "Take it from the wallpaper", "Follows along when that changes", &[("off", "No"), ("accent", "The colour"), ("all", "Everything")]), hid("wallPal", json!([])),
            seg("dayNight", "off", "Day and night", "Changes over by itself", &[("off", "No"), ("win", "With Windows"), ("hours", "By the hour")]),
            mk("dayTheme", Ty::Theme, json!("white"), "By day", "").when(|s| s.s("dayNight") != "off"), mk("nightTheme", Ty::Theme, json!("black"), "By night", "").when(|s| s.s("dayNight") != "off"),
            rng("nightFrom", 23.0, "Night starts at", "", 0.0, 23.0, 1.0, ":00").when(hours), rng("nightTo", 7.0, "Night ends at", "", 0.0, 23.0, 1.0, ":00").when(hours),
            head("Your own colours"),
            col("customBg", "Window", "Empty uses the theme's"), col("customInk", "Words and lights", ""), col("customCard", "Menus and widgets", ""), col("customFrame", "Around the page", ""), rng("inkDim", 56.0, "Quiet words", "How far they step back", 25.0, 90.0, 1.0, "%"), rng("lines", 100.0, "Fine lines", "", 0.0, 300.0, 10.0, "%"),
            head("Glass"),
            seg("glass", "blur", "Transparency", "See your wallpaper through the window", &[("off", "Off"), ("clear", "Clear"), ("blur", "Frosted")]),
            rng("tint", 40.0, "Tint", "How much of the theme covers it", 0.0, 100.0, 1.0, "%").when(|s| s.s("glass") != "off"), rng("menuAlpha", 60.0, "Menus", "Lower shows more of what lies behind", 40.0, 100.0, 1.0, "%").when(|s| s.s("glass") != "off"),
            rng("pageAlpha", 94.0, "Web pages", "For pages Zen leaves alone", 40.0, 100.0, 1.0, "%").when(|s| s.s("glass") != "off"), rng("idleAlpha", 88.0, "When not focused", "", 30.0, 100.0, 1.0, "%").when(|s| s.s("glass") != "off"),
            head("Shape"),
            rng("corners", 100.0, "Roundness", "Buttons, menus and widgets", 0.0, 100.0, 5.0, "%"), rng("radius", 22.0, "Page corners", "", 0.0, 48.0, 1.0, "px"), rng("frame", 10.0, "Space around the page", "", 0.0, 32.0, 1.0, "px"),
            seg("edge", "lit", "Edges", "Lit is liquid glass: light catches the rim of the page, menus and widgets", &[("lit", "Lit"), ("line", "Line"), ("none", "None")]),
            seg("winCorner", "round", "Window corners", "Drawn by Windows", &[("round", "Round"), ("small", "Small"), ("square", "Square")]), seg("winLine", "none", "Window outline", "Drawn by Windows", &[("auto", "Windows"), ("none", "None"), ("accent", "Colour"), ("ink", "Text")]),
            rng("shadow", 100.0, "Shadows", "", 0.0, 250.0, 10.0, "%"), seg("frameFx", "none", "Pattern around the page", "", &[("none", "None"), ("dots", "Dots"), ("lines", "Lines")]), rng("frameFxA", 12.0, "Pattern strength", "", 3.0, 50.0, 1.0, "%").when(|s| s.s("frameFx") != "none"),
            head("Dots and type"),
            seg("dotShape", "round", "Dots", "", &[("round", "Round"), ("square", "Square")]), rng("dotFill", 84.0, "Dot size", "Full makes them touch", 40.0, 100.0, 2.0, "%"), rng("dotOff", 10.0, "Dots that are off", "How much of them can be seen", 0.0, 40.0, 1.0, "%"), seg("bigType", "dots", "What you type", "Long addresses and other scripts always use letters", &[("dots", "Dots"), ("plain", "Letters")]),
            seg("tabIcons", "mono", "Site icons", "", &[("mono", "Grey"), ("original", "Original"), ("none", "None")]),
            rng("uiScale", 100.0, "Interface size", "", 70.0, 170.0, 5.0, "%"), txt("uiFont", "Font", "Any font installed on this PC", "Geist"), rng("letters", 0.0, "Letter spacing", "", -1.0, 3.0, 0.1, "px"), rng("uiWeight", 400.0, "Font weight", "", 300.0, 600.0, 100.0, ""), txt("capFont", "Font for small labels", "", "Geist Mono"), seg("capCase", "upper", "Small labels", "", &[("upper", "CAPITALS"), ("lower", "lowercase"), ("plain", "Written")]), rng("capSpace", 6.0, "Their spacing", "", 0.0, 30.0, 1.0, "%"),
            head("These settings"), tog("setMini", true, "The small window beside them", "Shows what every change does"), rng("setWide", 720.0, "Width", "", 480.0, 1100.0, 20.0, "px"), rng("setCover", 80.0, "They cover the page", "", 40.0, 100.0, 1.0, "%").when(|s| s.s("glass") != "off"),
        ]),
        sec("menus", "Menus", vec![
            seg("menuStyle", "deck", "Style", "", &[("deck", "Buttons first"), ("plain", "Plain"), ("index", "Numbered"), ("tiles", "Tiles")]),
            seg("menuMark", "fill", "Where you are", "", &[("fill", "Shaded"), ("ink", "Filled"), ("line", "Line"), ("dot", "Dot")]), tog("menuSigns", true, "Signs", "Small dot pictures in front of the words").when(|s| s.s("menuStyle") != "plain"), tog("menuKeys", true, "Shortcuts", ""),
            head("Size"), rng("menuRow", 34.0, "Row height", "", 24.0, 52.0, 1.0, "px"), rng("menuText", 13.0, "Text size", "", 11.0, 18.0, 0.5, "px"), rng("menuWide", 200.0, "Smallest width", "", 168.0, 360.0, 4.0, "px"),
            head("Hints"), tog("tips", true, "Hints", "What a button does, when you rest on it"), rng("tipAfter", 650.0, "They appear after", "", 100.0, 2500.0, 50.0, "ms").when(|s| s.b("tips")),
        ]),
        sec("spine", "Spine", vec![
            seg("spine", "always", "Spine", "Hidden slides it in when you touch the edge", &[("always", "There"), ("auto", "Hidden")]), seg("tabsEdge", "right", "Where it is", "Standing at a side, or lying along the top or bottom", &[("right", "Right"), ("left", "Left"), ("top", "Top"), ("bottom", "Bottom")]),
            rng("spineW", 64.0, "Width", "The display grows with it", 44.0, 100.0, 2.0, "px").when(tall), rng("barH", 48.0, "Height", "The display grows with it", 40.0, 76.0, 2.0, "px").when(flat),
            seg("spineBack", "none", "Behind it", "", &[("none", "Glass"), ("pill", "A panel"), ("ink", "Filled")]),
            head("Tabs"),
            seg("spineTabs", "lights", "Tabs", "", &[("lights", "Lights"), ("dots", "Dots"), ("icons", "Icons")]).when(tall), seg("spineAt", "top", "They sit", "", &[("top", "At the top"), ("mid", "In the middle"), ("low", "Above the plus")]).when(tall),
            seg("barTabs", "lights", "Tabs", "", &[("lights", "Lights"), ("names", "Names"), ("icons", "Icons")]).when(flat), seg("barAt", "start", "They sit", "", &[("start", "At the start"), ("mid", "In the middle"), ("end", "At the end")]).when(flat), tog("barTitle", true, "Your tab says its name", "Written above its light").when(|s| flat(s) && s.s("barTabs") == "lights"), rng("barMax", 220.0, "Widest tab", "", 90.0, 420.0, 10.0, "px").when(|s| flat(s) && s.s("barTabs") != "icons"),
            rng("segOn", 42.0, "Length of yours", "", 12.0, 120.0, 2.0, "px").when(|s| if flat(s) { s.s("barTabs") == "lights" } else { s.s("spineTabs") != "icons" }), rng("segOff", 16.0, "Length of the others", "", 4.0, 60.0, 1.0, "px").when(|s| if flat(s) { s.s("barTabs") == "lights" } else { s.s("spineTabs") == "lights" }), rng("segW", 4.0, "Thickness", "", 2.0, 14.0, 1.0, "px").when(|s| if flat(s) { s.s("barTabs") == "lights" } else { s.s("spineTabs") != "icons" }), rng("segGap", 7.0, "Space between", "", 1.0, 24.0, 1.0, "px"), rng("segDim", 42.0, "Brightness of the others", "", 8.0, 90.0, 2.0, "%").when(|s| if flat(s) { s.s("barTabs") == "lights" } else { s.s("spineTabs") != "icons" }),
            seg("segColor", "ink", "Your light is", "", &[("ink", "White"), ("accent", "The one colour"), ("site", "The site's")]).when(|s| if flat(s) { s.s("barTabs") == "lights" } else { s.s("spineTabs") != "icons" }),
            head("Pinned"),
            seg("pinCols", "2", "Side by side", "", &[("0", "Hidden"), ("1", "1"), ("2", "2"), ("3", "3")]), rng("pinSize", 15.0, "Icon size", "", 9.0, 30.0, 1.0, "px"),
            head("The rest"), tog("spinePlus", true, "Plus for a new tab", ""), tog("spineHost", true, "Address along the spine", "Click it to type another"), rng("hostSize", 10.0, "Its size", "", 8.0, 16.0, 1.0, "px").when(|s| s.b("spineHost")), seg("hostWay", "down", "It reads", "", &[("down", "Downwards"), ("up", "Upwards")]).when(|s| s.b("spineHost") && tall(s)), tog("spineNav", true, "Back, forward, reload", "Only there while they do something"),
            seg("winButtons", "dots", "Window buttons", "Dots turn into signs when you come near", &[("dots", "Dots"), ("signs", "Signs"), ("none", "None")]), seg("barWin", "right", "They are", "The display sits at the other end", &[("left", "Left"), ("right", "Right")]).when(flat), tog("barIndex", true, "Button for the index", "").when(flat), seg("dblTitle", "max", "Double-click on empty space", "", &[("max", "Maximise"), ("min", "Minimise"), ("none", "Nothing")]),
            head("Index"),
            seg("tabsShow", "auto", "Names of your tabs", "Ctrl+B keeps them open", &[("auto", "On touch"), ("always", "Always"), ("never", "Never")]), seg("barSide", "right", "It opens", "", &[("left", "Left"), ("right", "Right")]).when(flat), rng("indexW", 300.0, "Width", "", 220.0, 460.0, 10.0, "px"), rng("revealDelay", 120.0, "Opens after", "", 0.0, 800.0, 20.0, "ms"), rng("hideDelay", 260.0, "Stays for", "", 80.0, 2000.0, 20.0, "ms"), rng("rowH", 36.0, "Row height", "", 26.0, 60.0, 1.0, "px"), rng("rowText", 13.0, "Text size", "", 11.0, 18.0, 0.5, "px"), tog("rowNum", false, "Number the tabs", "Ctrl and that number jumps there"), tog("indexDo", true, "What you can do with this page", "Bookmark, Zen, reader, find and more"), tog("indexPins", true, "Pinned tabs", ""), tog("indexGo", true, "Places at the bottom", "Home, bookmarks, history and the rest"), tog("extIcons", true, "Extension icons", "Hidden ones keep working"),
            head("Mouse"),
            sel("midTab", "close", "Middle-click on a tab", "", CLICKS), sel("dblTab", "none", "Double-click on a tab", "", CLICKS), sel("midNew", "none", "Middle-click on plus", "", &[("none", "Nothing"), ("paste", "Goes to what you copied"), ("window", "New window"), ("private", "Private window"), ("reopen", "Reopens a tab")]),
            tog("wheelTabs", true, "Scroll on the spine to switch tabs", ""), tog("gest", false, "Mouse gestures", "Hold the right button and draw. A plain right-click still opens the menu"),
            own("gestMap", "gest", json!({"L":"back","R":"fwd","U":"newTab","DR":"close","UD":"reload","DL":"reopen","UL":"prev","UR":"next"}), "What each one does", "").when(|s| s.b("gest")), tog("gestLine", true, "Show the trail", "").when(|s| s.b("gest")),
        ]),
        sec("glyph", "Glyph", vec![
            own("glyphToy", "toys", json!("clock"), "Toy", ""), tog("glyphOn", true, "Display on the spine", "Click for the next toy, right-click for all of them"),
            seg("glyphDots", "auto", "Dots across", "Automatic uses as many as you can tell apart", &[("auto", "Automatic"), ("13", "13"), ("25", "25")]), rng("glyphLight", 100.0, "Brightness", "", 20.0, 100.0, 5.0, "%"), rng("glyphSize", 0.0, "Size", "0 fits it to the spine", 0.0, 96.0, 2.0, "px"), col("glyphInk", "Colour", "Empty uses the words' colour"), tog("glyphDisc", true, "Dark disc behind it", ""), seg("glyphFx", "dissolve", "Pictures change", "", &[("dissolve", "Dot by dot"), ("wipe", "Downwards"), ("round", "From the middle"), ("cut", "At once")]), rng("glyphMs", 340.0, "Which takes", "", 80.0, 1500.0, 20.0, "ms").when(|s| s.s("glyphFx") != "cut"),
            rng("glyphTurn", 0.0, "Another toy every", "0 keeps yours", 0.0, 120.0, 1.0, " min"),
            sel("glyphClick", "next", "A click", "", &[("next", "Next toy"), ("menu", "All toys"), ("home", "Start page"), ("type", "Start typing"), ("index", "Keeps the index open"), ("free", "Frees memory"), ("none", "Nothing")]), sel("glyphWheel", "toys", "Scrolling on it", "", &[("toys", "Changes the toy"), ("tabs", "Switches tabs"), ("zoom", "Zooms the page"), ("none", "Nothing")]),
            head("What it tells you"),
            tog("glyphLoad", true, "Pages loading", ""), tog("glyphDown", true, "Downloads", ""), tog("glyphTimer", true, "Focus timer", ""), tog("glyphSay", true, "Signs for messages", "A check, a copy, a bookmark"),
            seg("glyphNight", "dim", "At night", "The hours are under Look", &[("same", "The same"), ("dim", "Dim"), ("off", "Off")]),
            head("Lights around the page"),
            tog("glyphEdge", true, "Lights", "They run along the page when something happens"), tog("litDone", true, "Finished downloads", "").when(lit), tog("litTimer", true, "The timer runs out", "").when(lit), tog("litTab", false, "A new tab opens", "").when(lit), tog("litSay", false, "Every message", "").when(lit),
            seg("litWay", "run", "They", "", &[("run", "Run"), ("blink", "Blink"), ("breathe", "Breathe")]).when(lit), rng("litMs", 850.0, "For", "", 200.0, 3000.0, 50.0, "ms").when(lit), rng("litW", 5.0, "Thickness", "", 1.0, 14.0, 1.0, "px").when(lit), col("litColor", "Colour", "Empty uses white, and red when the timer ends").when(lit), mk("_lit", Ty::Button("Show me", "lights"), Value::Null, "Try them", "").when(lit),
            head("Your own"),
            own("glyphOwn", "compose", json!({}), "Draw a glyph", "Up to eight pictures, one after the other"), hid("glyphPen", json!(3)),
        ]),
        sec("home", "Start page", vec![
            seg("homeStyle", "poster", "Start page", "", super::faces::STYLES),
            sel("homeSites", "auto", "Sites on it", "", &[("auto", "Pinned, then most visited"), ("pins", "Pinned"), ("visited", "Most visited"), ("marks", "Bookmarks")]).when(|s| face(s, &["poster", "list", "orbit"])), rng("homeCount", 8.0, "How many", "", 3.0, 14.0, 1.0, "").when(|s| face(s, &["poster", "list", "orbit"])),
            sel("homeToy", "clock", "Large display", "Shows the site you point at", TOYS_).when(|s| face(s, &["list", "orbit"])),
            tog("factSky", true, "The weather in small", "").when(|s| !face(s, &["board"])), tog("factWeek", false, "The day of the year", "").when(|s| !face(s, &["board"])), tog("factTabs", false, "How many tabs are open", "").when(|s| !face(s, &["board"])),
            mk("", Ty::Head, Value::Null, "Poster", "").when(|s| face(s, &["poster", "split"])),
            sel("posterSays", "time", "It says", "", &[("time", "The time"), ("date", "The date"), ("day", "The day"), ("hello", "A greeting"), ("own", "Your own words")]).when(|s| face(s, &["poster", "split"])), txt("posterText", "Your words", "", "Nothing").when(|s| face(s, &["poster", "split"]) && s.s("posterSays") == "own"),
            rng("posterSize", 70.0, "Size", "Of the width there is", 20.0, 100.0, 1.0, "%").when(poster), seg("posterAt", "left", "Written from", "", &[("left", "The left"), ("mid", "The middle")]).when(poster), seg("posterY", "mid", "It stands", "", &[("top", "High"), ("mid", "Middle"), ("low", "Low")]).when(poster), tog("posterSites", true, "Sites as words", "").when(poster), rng("posterWords", 24.0, "Their size", "", 13.0, 56.0, 1.0, "px").when(|s| poster(s) && s.b("posterSites")),
            tog("posterGlyph", true, "A large picture behind it", "").when(poster), sel("posterToy", "moon", "Which", "", TOYS_).when(|s| poster(s) && s.b("posterGlyph")), rng("posterGlyphD", 78.0, "Its size", "", 30.0, 160.0, 2.0, "%").when(|s| poster(s) && s.b("posterGlyph")), rng("posterGlyphA", 20.0, "Its brightness", "", 5.0, 100.0, 1.0, "%").when(|s| poster(s) && s.b("posterGlyph")), seg("posterGlyphX", "right", "It rises", "", &[("left", "On the left"), ("right", "On the right")]).when(|s| poster(s) && s.b("posterGlyph")),
            mk("", Ty::Head, Value::Null, "List", "").when(|s| face(s, &["list"])), seg("listType", "dots", "Names in", "", &[("dots", "Dots"), ("plain", "Letters")]).when(|s| face(s, &["list"])), rng("listRow", 62.0, "Row height", "", 28.0, 96.0, 1.0, "px").when(|s| face(s, &["list"])), tog("listShow", true, "The large display", "").when(|s| face(s, &["list"])),
            mk("", Ty::Head, Value::Null, "Orbit", "").when(|s| face(s, &["orbit"])), rng("orbitIcon", 62.0, "Size of the sites", "", 34.0, 110.0, 2.0, "px").when(|s| face(s, &["orbit"])), rng("orbitCore", 76.0, "Size of the display", "", 40.0, 100.0, 2.0, "%").when(|s| face(s, &["orbit"])), rng("orbitTurn", 0.0, "Turned by", "", 0.0, 359.0, 1.0, "\u{b0}").when(|s| face(s, &["orbit"])),
            mk("", Ty::Head, Value::Null, "Halves", "").when(|s| face(s, &["split"])), seg("halfSide", "right", "The board is", "", &[("left", "Left"), ("right", "Right")]).when(|s| face(s, &["split"])), rng("halfAt", 40.0, "The other half takes", "", 22.0, 62.0, 1.0, "%").when(|s| face(s, &["split"])), tog("halfLine", true, "Dots between them", "").when(|s| face(s, &["split"])),
            mk("", Ty::Head, Value::Null, "Board", "").when(board),
            own("widgets", "board", home::first(), "Widgets", "Right-click the board to add one, drag to move").when(board), rng("cell", 92.0, "Size of a square", "", 64.0, 150.0, 2.0, "px").when(board), rng("cellGap", 14.0, "Space between", "", 0.0, 40.0, 1.0, "%").when(board), rng("tileAlpha", 46.0, "Widgets cover", "", 0.0, 100.0, 1.0, "%").when(board), rng("tileR", 34.0, "Widget corners", "", 0.0, 50.0, 1.0, "%").when(board), tog("tileLine", true, "Edge around widgets", "").when(board), tog("tileCircle", true, "Small ones are circles", "").when(board),
            seg("boardX", "mid", "The board sits", "", &[("left", "Left"), ("mid", "Middle"), ("right", "Right")]).when(board), seg("boardY", "mid", "And", "", &[("top", "Top"), ("mid", "Middle"), ("low", "Bottom")]).when(board), sel("boardFx", "wave", "Things appear", "", &[("wave", "One after the other"), ("all", "All together"), ("none", "At once")]),
            seg("plusOpens", "board", "A new tab opens", "", &[("board", "The start page"), ("type", "Ready to type")]), tog("homeHint", true, "The hint at the bottom", ""), txt("hintText", "The hint says", "", "Just type").when(|s| s.b("homeHint")),
            head("Clock and weather"),
            seg("clock24", "auto", "Hours", "", &[("auto", "Automatic"), ("h12", "12 h"), ("h24", "24 h")]), tog("clockSec", false, "Seconds", ""), seg("colon", "accent", "The colon is", "", &[("accent", "The one colour"), ("ink", "White"), ("none", "Not there")]), rng("clockDim", 62.0, "Minutes", "How bright they are next to the hours", 20.0, 100.0, 2.0, "%"), own("city", "city", json!(""), "City", "Empty uses the city set in DotBar"), seg("unit", "auto", "Temperature", "", &[("auto", "Automatic"), ("F", "°F"), ("C", "°C")]),
            head("For the widgets"),
            txt("greetName", "Your name", "For the greeting", "Leave empty for none"), txt("greetText", "Your own greeting", "{time}, {day}, {date} and {name} are filled in", "Automatic"), txt("countName", "Counting down to", "", "Holiday"), txt("countTo", "Date", "", "2027-01-01 18:30"), rng("timerMin", 25.0, "Focus timer", "", 1.0, 120.0, 1.0, " min"), mk("quotes", Ty::Area("One per line. A different one shows every hour"), json!(""), "Your own lines", ""),
            head("Behind it"),
            seg("field", "none", "Background", "", &[("none", "Empty"), ("dots", "Dots"), ("bar", "As DotBar"), ("image", "Photo")]), own("photo", "photo", json!(""), "Photo", "").when(|s| s.s("field") == "image"), seg("photoStyle", "mono", "Photo style", "", &[("original", "Original"), ("mono", "Grey")]).when(|s| s.s("field") == "image"), rng("fieldStrength", 70.0, "Strength", "", 10.0, 100.0, 1.0, "%").when(|s| s.s("field") == "image"), rng("photoBlur", 0.0, "Blur", "", 0.0, 60.0, 1.0, "px").when(|s| s.s("field") == "image"), rng("homeShade", 0.0, "Shade", "Calms the wallpaper", 0.0, 90.0, 1.0, "%"),
        ]),
        sec("dotbar", "DotBar and Wothing", vec![
            tog("followWothing", true, "Match Wothing OS", "Its colours, while it runs"),
            own("_bar", "bar", Value::Null, "DotBar", ""),
            tog("followDotbar", false, "Wear its colours", "Panel, cards, text and accent, live"), tog("dbShape", false, "Take its corners", "As round as the bar"), tog("dbMotion", false, "Move at its speed", "Also stands still when it does"), tog("dbIcons", false, "Take its icon style", "Glyph, mono or original"),
            tog("dbClock", true, "Tell the time its way", "12 or 24 hours"), tog("dbGrid", true, "Take its dot grid", "When the start page's background says As DotBar"), tog("dbPhoto", true, "Share its photo", "For photo widgets without a picture of their own"),
        ]),
        sec("family", "Nothing apps", vec![
            tog("famOn", false, "Work with your other Nothing apps", "Finds them in the Start menu and among installed programs"),
            own("famPaths", "family", json!({}), "Nothing apps", "").when(fam), mk("", Ty::Head, Value::Null, "Working together", "").when(fam),
            tog("famFolders", true, "Folders open in Files", "Download folders and folders you type").when(fam), tog("famText", true, "Texts open in Text", "Finished downloads like .txt, .md and .json. Scripts are shown there, never run").when(fam), tog("famIndex", true, "Show them in the index", "").when(fam), tog("famLook", true, "Share this look", "Leaves its colours in one small file for the others to follow").when(fam),
        ]),
        sec("addr", "Typing", { let mut v = vec![
            sel("engine", "google", "Search with", "", &[("google", "Google"), ("duckduckgo", "DuckDuckGo"), ("brave", "Brave"), ("bing", "Bing"), ("startpage", "Startpage"), ("ecosia", "Ecosia"), ("kagi", "Kagi"), ("custom", "Custom")]),
            txt("customEngine", "Custom search address", "Use %s where the words go", "https://example.com/?q=%s").when(|s| s.s("engine") == "custom"), own("searches", "engines", json!([]), "Your own site searches", "Type the short word, a space, then what to look for"),
            head("How it looks"),
            rng("typeMax", 10.0, "Largest dots", "Short words are written with these", 3.0, 18.0, 1.0, "px"), seg("typeCase", "plain", "Letters", "", &[("plain", "As typed"), ("upper", "CAPITALS")]), seg("typeCaret", "dot", "Cursor", "", &[("dot", "A dot"), ("bar", "A column of dots"), ("line", "An underline")]), rng("typeTop", 17.0, "Height on the page", "", 5.0, 45.0, 1.0, "%"), rng("typeCover", 66.0, "Covers the page", "", 0.0, 100.0, 1.0, "%"),
            tog("typeFace", true, "Large display beside it", "The site's icon in dots"), tog("typeNum", true, "Numbers", "Alt and the number opens that line"), tog("typeKeys", true, "Keys at the bottom", ""), txt("typeWord", "Before you type it says", "", "Type anything"), ]; v.extend(common::suggest()); v }),
        sec("motion", "Motion", vec![
            tog("motion", true, "Animations", ""), rng("speed", 1.0, "Speed", "", 0.5, 2.0, 0.05, "×"), seg("feel", "snappy", "Feel", "", &[("smooth", "Smooth"), ("snappy", "Exact"), ("bouncy", "Springy"), ("own", "Own")]),
            rng("bounce", 30.0, "Bounce", "", 0.0, 80.0, 1.0, "%").when(|s| s.s("feel") == "own"), rng("springMs", 460.0, "How long it takes", "", 120.0, 1400.0, 20.0, "ms").when(|s| s.s("feel") == "own"),
            sel("pageFx", "slide", "Switching tabs", "", &[("slide", "Slide"), ("push", "Push"), ("drop", "Drop"), ("fade", "Fade"), ("zoom", "Zoom"), ("pop", "Pop"), ("none", "None")]), rng("pageMs", 380.0, "Switching takes", "", 80.0, 1200.0, 20.0, "ms"),
            head("How much each part moves"),
            rng("kIndex", 100.0, "Index", "", 0.0, 300.0, 10.0, "%"), rng("kMenu", 100.0, "Menus", "", 0.0, 300.0, 10.0, "%"), rng("kPlate", 100.0, "Typing and settings", "", 0.0, 300.0, 10.0, "%"), rng("kHome", 100.0, "Widgets", "", 0.0, 300.0, 10.0, "%"),
            head("Sounds"),
            sel("sound", "nothing", "Little sounds", "While Wothing OS runs, its sound settings count", &[("nothing", "Nothing"), ("drops", "Drops"), ("wood", "Wood"), ("keys", "Switches"), ("none", "None")]), rng("soundVol", 50.0, "Volume", "", 5.0, 100.0, 1.0, "%").when(|s| s.s("sound") != "none"),
            tog("soundTabs", true, "Tabs opening and closing", "").when(|s| s.s("sound") != "none"), tog("soundTaps", true, "Buttons and switches", "").when(|s| s.s("sound") != "none"), tog("soundType", true, "Typing in this browser", "Not on web pages").when(|s| s.s("sound") != "none"), tog("soundDone", true, "Finished downloads", "").when(|s| s.s("sound") != "none"),
            head("Messages"),
            tog("messages", true, "Messages", "They come out of the display and say what just happened"), rng("sayTime", 1.9, "They stay for", "", 0.8, 8.0, 0.1, "s").when(|s| s.b("messages")),
        ]),
        sec("zen", "See-through", common::zen()), sec("film", "Video", common::film()), sec("pages", "Web pages", common::pages()), sec("privacy", "Privacy", common::privacy()),
        sec("keys", "Keys", vec![ own("keys", "keys", json!({}), "Shortcuts", "") ]),
        sec("system", "This browser", vec![
            own("_id", "id", Value::Null, crate::util::APP, ""), own("_looks", "looks", Value::Null, "Quick looks", "A starting point. Your widgets, shortcuts and city stay"), own("myLooks", "mine", json!([]), "Your looks", "Keep everything as it is now under a name"), own("_mix", "mix", Value::Null, "Share a look", "Copy yours as a short code, or try someone else's"),
            mk("_default", Ty::Button("Set default", "default"), Value::Null, "Default browser", "Opens Windows' settings, where you make the choice"), mk("_import", Ty::Button("Import…", "import"), Value::Null, "Bookmarks", "From Chrome, Edge, Brave and others, or a file"),
            mk("_file", Ty::Button("Save or load…", "file"), Value::Null, "Settings file", "Keep a copy, or bring one from another PC"), mk("_reset", Ty::Button("Reset…", "reset"), Value::Null, "Start over", "Puts every setting back"),
        ]),
    ];
    // what the shared parts ask for, and this browser has decided
    l[0].items.extend([hid("v", json!(40)), hid("layout", json!("side")), hid("addrStyle", json!("over")), hid("homeSearch", json!("none")), hid("slim", json!(false)), hid("railHide", json!([])), hid("extHidden", json!([])), hid("barShow", json!("never")), hid("marksBar", json!("none")), hid("uiCase", json!("none")), hid("iconWeight", json!(1.5)), hid("siteTint", json!("off")), hid("macMenus", json!(false)), hid("macColor", json!("off")), hid("macCalm", json!(false)), hid("greenDoes", json!("zoom")), hid("winSide", json!("right")), hid("myBtns", json!([])), hid("recede", json!(0)), hid("weather", json!(true)), hid("weatherIcon", json!(true)), hid("panelWidth", json!(640))]); l })
}
/// Options that decide how things look, so they can be shared or saved as a look.
pub fn is_look(k: &str) -> bool { let Some((o, sec)) = fields().get(k) else { return false }; matches!(*sec, "look" | "menus" | "spine" | "glyph" | "home" | "motion") && !matches!(o.ty, Ty::Head | Ty::Button(..) | Ty::Hidden) && !["famPaths", "famOn", "famFolders", "famText", "famIndex", "famLook", "photo", "city", "greetName", "greetText", "posterText", "homeSites", "homeCount", "countName", "countTo", "quotes", "timerMin", "gest", "gestMap", "gestLine", "midTab", "dblTab", "midNew", "unit", "widgets", "glyphOwn"].contains(&k) && !k.starts_with('_') }
/// Read a settings file. One from before this browser was rebuilt brings its habits along, not its looks.
pub fn load(raw: &Value) -> Set {
    let mut m: Map<String, Value> = defaults().clone(); let Some(o) = raw.as_object() else { return Set { m } }; let old = o.get("v").and_then(|v| v.as_i64()).unwrap_or(0) < 30; let word = |k: &str| o.get(k).and_then(|v| v.as_str()).unwrap_or("");
    const KEEP: &[&str] = &["glass", "tint", "pageAlpha", "idleAlpha", "extHidden", "extIcons", "midTab", "dblTab", "midNew", "gest", "gestMap", "gestLine", "clock24", "city", "unit", "greetName", "greetText", "countName", "countTo", "timerMin", "quotes", "motion", "speed", "pageFx", "sound", "soundVol", "soundTabs", "soundTaps", "soundDone", "messages", "sayTime", "wheelTabs", "uiScale"];
    for (k, v) in o { let Some((f, sec)) = fields().get(k.as_str()) else { continue }; if old && (f.ty == Ty::Hidden && k != "extHidden" || matches!(*sec, "look" | "spine" | "glyph" | "home" | "motion" | "dotbar" | "system") && !KEEP.contains(&k.as_str())) { continue; } if let Some(x) = check(f, v) { m.insert(k.clone(), x); } }
    if old && o.len() > 3 { let light = ["maclight", "white", "silver", "starlight", "nothing", "sakura", "sakuraglass", "matcha", "ocean", "sunset", "lavender", "mono", "mint", "coral", "paper", "solarized", "rosegold", "light"].contains(&word("theme")); if light { m.insert("theme".into(), json!("white")); } for k in ["zenPick", "zenAt"] { if let Some(v) = o.get(k) { m.insert(k.into(), v.clone()); } } }
    // 3.2 has sounds of its own making, on for everyone once
    if o.get("v").and_then(|v| v.as_i64()).is_none_or(|v| v < 32) { m.insert("sound".into(), json!(match word("sound") { "wood" => "wood", "glass" => "drops", "tick" => "keys", _ => "nothing" })); if o.get("soundVol").and_then(|v| v.as_f64()) == Some(40.0) { m.insert("soundVol".into(), json!(50.0)); } }
    // 3.1 is made of liquid glass: whatever was never changed moves over with it, once
    if o.get("v").and_then(|v| v.as_i64()) == Some(30) { for (k, was) in [("edge", json!("line")), ("tint", json!(52)), ("menuAlpha", json!(78)), ("tileAlpha", json!(72))] { if o.get(k).is_none_or(|v| *v == was || v.as_f64().is_some() && v.as_f64() == was.as_f64()) { m.insert(k.into(), defaults()[k].clone()); } } }
    m.insert("v".into(), json!(40)); Set { m }
}
pub const THEMES: &[Theme] = &[th("black", "Black", true, 0xD71921, 0x000000, 0x1A1A1A, 0xFFFFFF, "white"), th("graphite", "Dark", true, 0xD71921, 0x1B1B1B, 0x2B2B2B, 0xF3F3F3, "grey"), th("grey", "Grey", false, 0xD71921, 0xD8D8D6, 0xEDEDEB, 0x111111, "graphite"), th("white", "White", false, 0xD71921, 0xF2F2F2, 0xFFFFFF, 0x0A0A0A, "black"),
    th("red", "Red", true, 0xFFFFFF, 0xB3141B, 0xC4252C, 0xFFFFFF, "white"), th("clay", "Orange", true, 0xFF5A1F, 0x17110E, 0x2A1F1A, 0xFFF3EC, "sand"), th("sand", "Sand", false, 0xE0531F, 0xE9E2D6, 0xF6F1E8, 0x1C1712, "clay"), th("moss", "Green", true, 0xC6F24E, 0x10140C, 0x1D2416, 0xF1F6E8, "sand"), th("night", "Night", true, 0x5C8DFF, 0x0A0F1C, 0x151D30, 0xE9EFFF, "white"), th("ink", "Violet", true, 0xB79BFF, 0x120E1B, 0x201A2E, 0xF1ECFF, "white")];
/// Starting points: only what differs from the defaults.
pub const LOOKS: &[(&str, &str)] = &[("Nothing", r#"{}"#), ("White", r#"{"theme":"white"}"#), ("Plain glass", r#"{"tint":52,"menuAlpha":78,"tileAlpha":72,"edge":"line"}"#), ("Clear glass", r#"{"tint":24,"menuAlpha":62,"pageAlpha":84,"tileAlpha":40,"edge":"none"}"#), ("Only the page", r#"{"spine":"auto","frame":0,"radius":0}"#), ("Square", r##"{"corners":0,"radius":0,"dotShape":"square","winCorner":"square"}"##), ("Names", r#"{"tabsShow":"always","spineTabs":"icons"}"#), ("Solid", r#"{"glass":"off"}"#), ("Yellow", r##"{"accent":"#FFC700","segColor":"accent"}"##),
    ("Big light", r#"{"segOn":96,"segOff":10,"segW":8,"segGap":10,"spineAt":"mid","spineHost":false}"#), ("Pixels", r#"{"dotShape":"square","dotFill":100,"dotOff":0,"corners":20,"tileR":8,"radius":6}"#), ("Quiet", r#"{"spineHost":false,"spineNav":false,"homeHint":false,"glyphLight":55,"segDim":18,"inkDim":40,"lines":40}"#), ("Paper", r##"{"theme":"grey","glass":"off","dotFill":70,"tileAlpha":100,"shadow":0}"##), ("Red light", r##"{"customInk":"#FF3B3B","segColor":"accent","frameFx":"dots"}"##), ("Wide open", r#"{"frame":0,"radius":0,"spineBack":"none","tileAlpha":0,"tileLine":false,"tint":18}"#),
    ("Along the top", r#"{"tabsEdge":"top"}"#), ("Names on top", r#"{"tabsEdge":"top","barTabs":"names","barWin":"right"}"#), ("Row of lights", r#"{"tabsEdge":"bottom","barAt":"mid","barTitle":false,"segOn":46,"segOff":18,"segW":5,"spineHost":false,"spineBack":"pill"}"#), ("Orbit", r#"{"homeStyle":"orbit","tabsEdge":"bottom","barAt":"mid"}"#), ("Contents", r#"{"homeStyle":"list","menuStyle":"index","menuMark":"line","edge":"line"}"#), ("Halves", r#"{"homeStyle":"split","tabsEdge":"left"}"#), ("Widgets", r#"{"homeStyle":"board"}"#),
    ("Red room", r#"{"theme":"red","glass":"off","dotOff":16}"#), ("Orange", r#"{"theme":"clay","segColor":"accent","posterToy":"radar"}"#), ("Sandpaper", r#"{"theme":"sand","glass":"off","homeStyle":"list","shadow":0,"edge":"line"}"#), ("Rainy night", r#"{"theme":"night","posterToy":"rain","glyphToy":"rain","glass":"blur","tint":46}"#), ("Terminal", r##"{"customInk":"#7CFF6B","uiFont":"Geist Mono","corners":0,"radius":0,"dotShape":"square","winCorner":"square","menuStyle":"index","posterToy":"life","homeStyle":"poster"}"##), ("Only a cursor", r#"{"homeStyle":"blank","glyphOn":false,"spineHost":false,"spineNav":false,"spinePlus":false}"#), ("Tiles", r#"{"menuStyle":"tiles","menuMark":"ink","homeStyle":"board","tileR":18}"#)];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_other_look_stays_behind() {
        let old = json!({"v":20,"theme":"blank","accent":"#112233","tint":37,"engine":"brave","zenOff":["x.com"],"zenPick":{"a":{"b":true}},"keys":{"find":"Ctrl+J"},"radius":4,"feel":"bouncy","tabsEdge":"left","tabsShow":"always","tabIcons":"original","city":"{\"name\":\"X\",\"lat\":1,\"lon\":2}","weather":false,"layout":"top","addrStyle":"line","extHidden":["abc"],"wTL":"todo"});
        let s = load(&old); assert_eq!((s.s("theme"), s.s("accent"), s.n("tint"), s.s("engine")), ("black", "theme", 37.0, "brave")); assert_eq!(s.strs("zenOff"), ["x.com"]); assert_eq!(s.val("zenPick")["a"]["b"], true); assert_eq!(s.val("keys")["find"], "Ctrl+J"); assert_eq!((s.n("radius"), s.s("tabsEdge"), s.s("layout"), s.s("addrStyle"), s.b("weather")), (22.0, "right", "side", "over", true)); assert!(s.s("city").contains("lat")); assert_eq!(s.strs("extHidden"), ["abc"]); assert_eq!(s.n("v"), 40.0);
        assert!(load(&Value::Object(s.m.clone())) == s); assert!(load(&Value::Null).m == *defaults()); assert_eq!(load(&json!({"v":30,"theme":"mac","radius":"x","uiScale":9999})).s("theme"), "black"); assert_eq!(load(&json!({"theme":"white","a":1,"b":2,"c":3})).s("theme"), "white");
    }
}
