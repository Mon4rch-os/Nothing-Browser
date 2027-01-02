//! What can be changed in Something Browser.
use super::{common, opts::*};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;
const WID: Pairs = &[("none", "Nothing"), ("clock", "Clock"), ("date", "Date"), ("month", "Calendar"), ("notes", "Notes"), ("todo", "To-do list"), ("recent", "Recently closed"), ("system", "Tabs and downloads"), ("count", "Countdown"), ("timer", "Focus timer"), ("quote", "Your own lines")];
const CLICKS: Pairs = &[("none", "Nothing"), ("close", "Close it"), ("dupe", "Duplicate it"), ("mute", "Mute it"), ("pin", "Pin it"), ("rename", "Rename it"), ("split", "Show it beside"), ("sleep", "Put it to sleep")];
fn top(s: &Set) -> bool { s.s("layout") == "top" }
fn side(s: &Set) -> bool { !top(s) }
fn wid(s: &Set, w: &str) -> bool { ["wTL", "wTR", "wBL", "wBR"].iter().any(|k| s.s(k) == w) }

pub fn schema() -> &'static [Sec] {
    static X: OnceLock<Vec<Sec>> = OnceLock::new();
    X.get_or_init(|| vec![
        Sec { id: "look", name: "Appearance", icon: "paint", color: 0x0A84FF, items: vec![
            mk("theme", Ty::Themes, json!("mac"), "Theme", ""),
            own("myLooks", "mine", json!([]), "Your looks", "Keep everything as it is now under a name"),
            head("Colours"),
            mk("accent", Ty::Accent, json!("theme"), "Accent", "Buttons, switches and the current choice"),
            seg("wallColor", "off", "Colours from your wallpaper", "Follows along when the wallpaper changes", &[("off", "No"), ("accent", "Accent"), ("all", "Everything")]), hid("wallPal", json!([])),
            seg("siteTint", "off", "Bars take on the site's colour", "Each site brings its own", &[("off", "No"), ("soft", "A little"), ("full", "Fully")]),
            seg("dayNight", "off", "Day and night themes", "Changes over by itself", &[("off", "No"), ("win", "With Windows"), ("hours", "By the hour")]),
            mk("dayTheme", Ty::Theme, json!("maclight"), "By day", "").when(|s| s.s("dayNight") != "off"), mk("nightTheme", Ty::Theme, json!("mac"), "By night", "").when(|s| s.s("dayNight") != "off"),
            rng("nightFrom", 19.0, "Night starts at", "", 0.0, 23.0, 1.0, ":00").when(|s| s.s("dayNight") == "hours" || s.s("filterWhen") == "night"), rng("nightTo", 7.0, "Night ends at", "", 0.0, 23.0, 1.0, ":00").when(|s| s.s("dayNight") == "hours" || s.s("filterWhen") == "night"),
            hid("followDotbar", json!(false)),
            head("Your own colours"),
            col("customBg", "Window", "Empty uses the theme's"), col("customInk", "Text", ""), col("customFrame", "Frame", "Behind the sidebar and around pages"), col("customCard", "Menus", ""),
            col("cTab", "Current tab", ""), col("cTabInk", "Current tab's text", ""), col("cAddr", "Address", ""), col("cPanel", "Windows and cards", "Settings, bookmarks and the like"), col("cHover", "Under the mouse", ""),
            seg("wash", "none", "Gradient", "Two colours over the frame. A space can have its own: right-click it", &[("none", "None"), ("line", "Straight"), ("round", "Round")]),
            col("washA", "First colour", "").when(|s| s.s("wash") != "none"), col("washB", "Second colour", "").when(|s| s.s("wash") != "none"),
            rng("washTurn", 135.0, "Direction", "", 0.0, 360.0, 5.0, "°").when(|s| s.s("wash") == "line"),
            rng("washForce", 35.0, "Gradient strength", "", 5.0, 100.0, 1.0, "%"),
            head("Glass"),
            seg("glass", "blur", "Transparency", "See your wallpaper through the window", &[("off", "Off"), ("clear", "Clear"), ("blur", "Blur")]),
            rng("tint", 62.0, "Tint", "How much of the theme's colour covers it", 0.0, 100.0, 1.0, "%"),
            rng("pageAlpha", 94.0, "Web page opacity", "For pages Zen leaves alone", 40.0, 100.0, 1.0, "%"),
            rng("idleAlpha", 88.0, "Opacity when not focused", "", 30.0, 100.0, 1.0, "%"),
            rng("menuAlpha", 72.0, "Menus and windows", "Lower shows more of what is behind them, softly blurred", 40.0, 100.0, 1.0, "%"),
            sel("grain", "none", "Texture", "Laid over the glass", &[("none", "None"), ("grain", "Film grain"), ("lines", "Fine lines"), ("dots", "Dots"), ("grid", "Grid")]),
            rng("grainForce", 35.0, "Texture strength", "", 5.0, 100.0, 1.0, "%").when(|s| s.s("grain") != "none"),
            head("Frame"),
            seg("sideStyle", "float", "Sidebar", "A panel of its own, or part of the window", &[("float", "Floating"), ("flat", "Part of the window")]).when(side),
            seg("edge", "line", "Edge around pages", "", &[("none", "None"), ("line", "Line"), ("glow", "Accent"), ("flow", "Flowing")]),
            col("edgeColor", "Edge colour", "Empty uses the accent").when(|s| matches!(s.s("edge"), "glow" | "flow")),
            rng("edgeWidth", 2.0, "Edge thickness", "", 1.0, 8.0, 1.0, "px").when(|s| matches!(s.s("edge"), "glow" | "flow")),
            rng("edgeSpeed", 7.0, "One lap takes", "", 2.0, 30.0, 1.0, "s").when(|s| s.s("edge") == "flow"),
            rng("frame", 8.0, "Space around pages", "", 0.0, 28.0, 1.0, "px"),
            rng("gapTop", 0.0, "Extra space above", "", 0.0, 120.0, 1.0, "px"), rng("gapRight", 0.0, "Extra space right", "", 0.0, 200.0, 1.0, "px"), rng("gapBottom", 0.0, "Extra space below", "", 0.0, 120.0, 1.0, "px"), rng("gapLeft", 0.0, "Extra space left", "", 0.0, 200.0, 1.0, "px"),
            rng("radius", 12.0, "Page corners", "", 0.0, 48.0, 1.0, "px"),
            seg("winCorner", "round", "Window corners", "Drawn by Windows", &[("round", "Round"), ("small", "Small"), ("square", "Square")]),
            seg("winLine", "auto", "Window outline", "Drawn by Windows", &[("auto", "Windows"), ("none", "None"), ("accent", "Accent"), ("ink", "Text")]),
            head("Shapes and type"),
            rng("corners", 50.0, "Roundness", "Menus, buttons, rows and windows", 0.0, 100.0, 1.0, "%"),
            tog("ownCorners", false, "Roundness for each part", "Set them one by one"),
            rng("kTab", 50.0, "Tabs", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")), rng("kAddr", 100.0, "Address", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")), rng("kMenuC", 50.0, "Menus", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")), rng("kBox", 50.0, "Windows", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")), rng("kCtl", 50.0, "Switches and buttons", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")), rng("kTile", 50.0, "Icons on the start page", "", 0.0, 100.0, 1.0, "%").when(|s| s.b("ownCorners")),
            seg("hoverFx", "fill", "Under the mouse", "", &[("fill", "Fill"), ("line", "Outline"), ("none", "Nothing")]),
            rng("shadow", 100.0, "Shadows", "Under menus and windows", 0.0, 250.0, 5.0, "%"),
            rng("glow", 0.0, "Glow", "Around the current tab", 0.0, 100.0, 1.0, "%"),
            rng("uiScale", 100.0, "Interface size", "", 70.0, 170.0, 5.0, "%"),
            txt("uiFont", "Interface font", "Any font installed on this PC", "Inter"),
            rng("uiWeight", 400.0, "Font weight", "", 300.0, 700.0, 50.0, ""),
            rng("letters", 0.0, "Letter spacing", "", -1.0, 3.0, 0.1, "px"),
            seg("uiCase", "none", "Letters", "", &[("none", "As written"), ("lowercase", "lowercase"), ("uppercase", "CAPITALS")]),
            rng("iconSize", 16.0, "Icon size", "", 12.0, 24.0, 1.0, "px"),
            rng("iconWeight", 1.5, "Icon line", "", 0.8, 3.0, 0.1, "px"),
        ] },
        Sec { id: "tabs", name: "Tabs and Sidebar", icon: "sidebar", color: 0x5E5CE6, items: vec![
            seg("layout", "side", "Tabs", "Down the side, or along the top", &[("side", "Sidebar"), ("top", "Along the top")]),
            seg("marksBar", "none", "Bookmarks bar", "", &[("none", "Off"), ("home", "On the start page"), ("always", "Always")]),
            tog("marksNames", true, "Names in the bookmarks bar", "").when(|s| s.s("marksBar") != "none"),
            mk("", Ty::Head, Value::Null, "Sidebar", "").when(side),
            seg("tabsShow", "always", "Sidebar", "Hidden slides it in when you touch the edge. Ctrl+B switches", &[("always", "Open"), ("auto", "Hidden"), ("never", "Never")]).when(side),
            seg("tabsEdge", "left", "Side", "", &[("left", "Left"), ("right", "Right")]).when(side),
            tog("slim", false, "Icons only", "A narrow sidebar without names").when(side),
            rng("tabsWidth", 250.0, "Width", "You can also drag its edge", 180.0, 480.0, 5.0, "px").when(|s| side(s) && !s.b("slim")),
            rng("shade", 40.0, "Shade", "Darkens or lightens the glass behind the sidebar, so names stay readable", 0.0, 100.0, 1.0, "%"),
            tog("halo", true, "Keep names readable", "A soft edge behind text when the glass is thin"),
            own("railOrder", "parts", json!([]), "Parts of the sidebar", "Move them, or switch them off").when(side), hid("railHide", json!([])),
            tog("extIcons", true, "Extension icons", "Hidden ones keep working"),
            mk("", Ty::Head, Value::Null, "Tabs along the top", "").when(top),
            rng("topTabWidth", 220.0, "Widest tab", "", 80.0, 400.0, 5.0, "px").when(top), rng("topTabHeight", 32.0, "Tab height", "", 26.0, 52.0, 1.0, "px").when(top),
            tog("oneLine", false, "Everything in one line", "Buttons, address and tabs side by side").when(top), tog("tabFill", true, "Tabs fill the whole line", "").when(top), tog("topHide", false, "Hide until you touch the edge", "").when(top),
            head("Every tab"),
            seg("tabLook", "pill", "Current tab", "", &[("pill", "Filled"), ("accent", "Accent"), ("outline", "Outline"), ("bar", "Bar"), ("plain", "Plain")]),
            rng("tabsSize", 100.0, "Text size", "", 70.0, 180.0, 5.0, "%"),
            rng("tabsGap", 32.0, "Row height", "", 22.0, 64.0, 1.0, "px").when(side), rng("tabSpace", 2.0, "Space between tabs", "", 0.0, 16.0, 1.0, "px"),
            txt("tabFont", "Tab font", "", "Same as the interface"),
            seg("tabIcons", "original", "Site icons", "", &[("none", "None"), ("glyph", "Symbols"), ("mono", "Grey"), ("original", "Original")]),
            tog("tabNum", false, "Number the tabs", "Ctrl and that number jumps there"), tog("tabCenter", false, "Names in the middle", ""),
            rng("tabDim", 0.0, "Fade the other tabs", "", 0.0, 80.0, 1.0, "%"),
            seg("tabClose", "hover", "Close button", "", &[("hover", "On hover"), ("always", "Always"), ("never", "Never")]),
            seg("newTabAt", "below", "New tab button", "", &[("above", "Above"), ("below", "Below"), ("none", "Hidden")]).when(side),
            rng("favCols", 0.0, "Essentials in a row", "0 fits as many as there is room for", 0.0, 8.0, 1.0, "").when(side), rng("favHeight", 44.0, "Essentials height", "", 28.0, 80.0, 1.0, "px").when(side),
            tog("previews", true, "Preview on hover", "A picture of the page next to its name"), rng("previewSize", 300.0, "Preview size", "", 160.0, 560.0, 10.0, "px").when(|s| s.b("previews")),
            tog("wheelTabs", true, "Scroll to switch tabs", "With the pointer over the tab list"),
            hid("extHidden", json!([])), hid("v", json!(20)),
        ] },
        Sec { id: "bar", name: "Toolbar and Mouse", icon: "slider", color: 0x8E8E93, items: vec![
            own("btnTop", "buttons", json!(["sidebar", "back", "fwd", "reload"]), "First buttons", "Top of the sidebar, or left of the address when tabs are along the top"),
            own("btnFoot", "buttons", json!(["menu", "exts", "downloads"]), "Last buttons", "Bottom of the sidebar, or right of the address"),
            own("btnAddr", "buttons", json!(["zen", "reader"]), "Inside the address", ""),
            own("myBtns", "mybtns", json!([]), "Your own buttons", "Open a page, run any command, or run your own script in the page. Then add them to a row above"),
            head("Window buttons"),
            seg("winButtons", "mac", "Style", "", &[("mac", "Mac"), ("icons", "Windows"), ("none", "None")]), seg("winSide", "left", "Side", "", &[("left", "Left"), ("right", "Right")]),
            rng("lightSize", 12.0, "Size", "", 9.0, 20.0, 1.0, "px").when(|s| s.s("winButtons") == "mac"), rng("lightGap", 8.0, "Space between", "", 3.0, 20.0, 1.0, "px").when(|s| s.s("winButtons") == "mac"),
            seg("lightColor", "color", "Colours", "", &[("color", "Traffic light"), ("grey", "Grey"), ("accent", "Accent"), ("ink", "Text")]).when(|s| s.s("winButtons") == "mac"),
            tog("lightSigns", false, "Always show their symbols", "").when(|s| s.s("winButtons") == "mac"),
            seg("greenDoes", "zoom", "The green button", "Alt-click does the other one", &[("zoom", "Fills the desktop"), ("full", "Full screen")]),
            seg("dblTitle", "max", "Double-click on empty space", "", &[("max", "Maximise"), ("min", "Minimise"), ("none", "Nothing")]),
            head("Clicks and gestures"),
            sel("midTab", "close", "Middle-click on a tab", "", CLICKS), sel("dblTab", "none", "Double-click on a tab", "", CLICKS),
            sel("midNew", "none", "Middle-click on New tab", "", &[("none", "Nothing"), ("paste", "Goes to what you copied"), ("window", "New window"), ("private", "Private window"), ("reopen", "Reopens a tab")]),
            tog("gest", false, "Mouse gestures", "Hold the right button and draw. A plain right-click still opens the menu"),
            own("gestMap", "gest", json!({"L":"back","R":"fwd","U":"newTab","DR":"close","UD":"reload","DL":"reopen","UL":"prev","UR":"next"}), "What each one does", "").when(|s| s.b("gest")), tog("gestLine", true, "Draw the line", "").when(|s| s.b("gest")),
            mk("", Ty::Head, Value::Null, "Toolbar above the page", "").when(side),
            seg("barShow", "auto", "Show", "Automatic only opens it while the sidebar is hidden, which has the same buttons", &[("auto", "Automatic"), ("always", "Always"), ("never", "Never")]).when(side),
            seg("barEdge", "top", "Edge", "", &[("top", "Top"), ("bottom", "Bottom")]), rng("barSize", 44.0, "Height", "", 32.0, 80.0, 1.0, "px"),
            seg("barText", "address", "Text", "", &[("address", "Address"), ("title", "Page title")]).when(side), tog("barNav", true, "Back, forward, reload", "").when(side),
            head("Behaviour"),
            seg("lights", "bar", "Loading progress", "", &[("bar", "In the address"), ("edge", "Along the page"), ("both", "Both"), ("none", "None")]),
            tog("messages", true, "Messages", "A small note says what just happened"), rng("sayTime", 1.9, "Messages stay for", "", 0.8, 8.0, 0.1, "s").when(|s| s.b("messages")),
            rng("revealDelay", 60.0, "Reveal delay", "How long to rest on the edge before it opens", 0.0, 600.0, 20.0, "ms"), rng("hideDelay", 240.0, "Hide delay", "How long it stays after you leave", 80.0, 2000.0, 20.0, "ms"),
            rng("panelWidth", 780.0, "Window width", "Settings, bookmarks, history and the like", 620.0, 1100.0, 10.0, "px"),
        ] },
        Sec { id: "addr", name: "Search", icon: "search", color: 0x30B0C7, items: vec![
            sel("engine", "google", "Search with", "", &[("google", "Google"), ("duckduckgo", "DuckDuckGo"), ("brave", "Brave"), ("bing", "Bing"), ("startpage", "Startpage"), ("ecosia", "Ecosia"), ("kagi", "Kagi"), ("custom", "Custom")]),
            txt("customEngine", "Custom search address", "Use %s where the words go", "https://example.com/?q=%s").when(|s| s.s("engine") == "custom"),
            own("searches", "engines", json!([]), "Your own site searches", "Type the short word, a space, then what to look for"),
            seg("addrStyle", "auto", "Typing an address", "In a panel over the page, or in the address itself. Automatic uses the panel with the sidebar", &[("auto", "Automatic"), ("over", "Over the page"), ("line", "In place")]),
            seg("addrShows", "site", "Shows", "", &[("site", "Site"), ("full", "Full address"), ("title", "Page title")]), seg("addrAlign", "center", "Text", "", &[("left", "Left"), ("center", "Centred")]),
            rng("addrHeight", 32.0, "Height", "", 26.0, 56.0, 1.0, "px"), rng("addrMax", 720.0, "Widest", "", 260.0, 1600.0, 20.0, "px").when(top),
            head("Suggestions"),
            tog("suggestWeb", true, "From your search engine", "Sends what you type to it as you type, like other browsers. Never in private tabs"),
            tog("suggestTabs", true, "Open tabs", ""), tog("suggestMarks", true, "Bookmarks", ""), tog("suggestPast", true, "History", ""), tog("suggestDo", true, "Commands and settings", ""),
            rng("suggestN", 8.0, "How many", "", 3.0, 14.0, 1.0, ""), tog("stripUrls", true, "Clean copied addresses", "Leaves out the parts that only track you"),
        ] },
        Sec { id: "home", name: "Start Page", icon: "apps", color: 0xFF9F0A, items: vec![
            seg("homeStyle", "greeting", "Shows", "", &[("greeting", "Greeting"), ("clock", "Clock"), ("date", "Date"), ("blank", "Nothing")]),
            txt("greetName", "Your name", "Good evening, …", "Leave empty for none"), txt("greetText", "Custom greeting", "{time}, {day}, {date} and {name} are filled in", "Automatic"),
            rng("homeSize", 100.0, "Size", "", 60.0, 220.0, 5.0, "%"),
            seg("homePos", "center", "Position", "", &[("top", "Top"), ("center", "Centre"), ("bottom", "Bottom")]), seg("homeAlign", "center", "Side", "", &[("left", "Left"), ("center", "Centre"), ("right", "Right")]),
            own("homeOrder", "homeparts", json!([]), "Order", "From top to bottom"),
            rng("homeShade", 0.0, "Shade", "Calms the wallpaper behind the start page", 0.0, 90.0, 1.0, "%"),
            seg("clock24", "auto", "Clock", "", &[("auto", "Automatic"), ("h12", "12 h"), ("h24", "24 h")]), tog("clockSec", false, "Seconds", ""),
            seg("homeSearch", "pill", "Search field", "You can always just start typing", &[("none", "None"), ("line", "Line"), ("pill", "Field")]),
            head("Weather"),
            tog("weather", true, "Weather sentence", "From Open-Meteo, no account needed"), tog("weatherIcon", true, "Weather icon and temperature", ""),
            own("city", "city", json!(""), "City", "For the weather"), seg("unit", "auto", "Temperature", "", &[("auto", "Automatic"), ("F", "°F"), ("C", "°C")]),
            head("Favourites"),
            tog("speedDial", true, "Links under the greeting", ""), seg("dialKind", "marks", "Which", "", &[("marks", "Bookmarks"), ("visited", "Most visited"), ("mine", "Your own")]).when(|s| s.b("speedDial")), hid("dialMine", json!([])),
            rng("dialCount", 12.0, "How many", "", 2.0, 32.0, 1.0, "").when(|s| s.b("speedDial")), rng("dialCols", 6.0, "In a row", "", 2.0, 16.0, 1.0, "").when(|s| s.b("speedDial")), rng("dialSize", 64.0, "Size", "", 40.0, 160.0, 2.0, "px").when(|s| s.b("speedDial")),
            tog("dialNames", true, "Names", "").when(|s| s.b("speedDial")), tog("dialTiles", true, "Tiles behind them", "").when(|s| s.b("speedDial")),
            head("Widgets in the corners"),
            sel("wTL", "none", "Top left", "", WID), sel("wTR", "none", "Top right", "", WID), sel("wBL", "none", "Bottom left", "", WID), sel("wBR", "none", "Bottom right", "", WID),
            txt("countName", "Counting down to", "", "Holiday").when(|s| wid(s, "count")), txt("countTo", "Date", "", "2027-01-01 or 2027-01-01 18:30").when(|s| wid(s, "count")), rng("timerMin", 25.0, "Focus timer", "", 1.0, 120.0, 1.0, " min").when(|s| wid(s, "timer")),
            mk("quotes", Ty::Area("One per line. A different one shows every hour"), json!(""), "Your own lines", "").when(|s| wid(s, "quote")),
            head("Background"),
            sel("field", "none", "Background", "", &[("none", "None"), ("mesh", "Soft colours"), ("image", "Photo")]),
            col("fieldColor", "Colour", "Empty uses the accent").when(|s| s.s("field") == "mesh"),
            rng("fieldStrength", 60.0, "Strength", "", 10.0, 100.0, 1.0, "%").when(|s| s.s("field") != "none"), rng("fieldSpeed", 0.0, "Movement", "0 keeps it still, which also uses no power", 0.0, 300.0, 10.0, "%").when(|s| s.s("field") == "mesh"),
            own("photo", "photo", json!(""), "Photo", ""), seg("photoStyle", "original", "Photo style", "", &[("original", "Original"), ("mono", "Grey")]).when(|s| s.s("field") == "image"), rng("photoBlur", 0.0, "Photo blur", "", 0.0, 60.0, 1.0, "px").when(|s| s.s("field") == "image"),
        ] },
        Sec { id: "zen", name: "Zen", icon: "leaf", color: 0x30D158, items: common::zen() },
        Sec { id: "motion", name: "Motion and Sound", icon: "wave", color: 0xFF375F, items: vec![
            tog("motion", true, "Animations", ""), rng("speed", 1.0, "Speed", "", 0.5, 2.0, 0.05, "×"),
            seg("feel", "smooth", "Feel", "", &[("smooth", "Smooth"), ("snappy", "Snappy"), ("bouncy", "Bouncy"), ("own", "Own")]),
            rng("bounce", 30.0, "Bounce", "", 0.0, 80.0, 1.0, "%").when(|s| s.s("feel") == "own"), rng("springMs", 460.0, "How long it takes", "", 120.0, 1400.0, 20.0, "ms").when(|s| s.s("feel") == "own"),
            head("How much each part moves"),
            rng("kRail", 100.0, "Sidebar and tabs", "", 0.0, 300.0, 10.0, "%"), rng("kMenu", 100.0, "Menus", "", 0.0, 300.0, 10.0, "%"), rng("kPanel", 100.0, "Windows", "", 0.0, 300.0, 10.0, "%"), rng("kHome", 100.0, "Start page", "", 0.0, 300.0, 10.0, "%"),
            head("Pages"),
            sel("pageFx", "slide", "Switching tabs", "", &[("slide", "Slide"), ("push", "Push"), ("drop", "Drop"), ("fade", "Fade"), ("zoom", "Zoom"), ("pop", "Pop"), ("none", "None")]), rng("pageMs", 420.0, "Switching takes", "", 80.0, 1200.0, 20.0, "ms"),
            sel("greetFx", "rise", "Greeting", "", &[("rise", "Rise"), ("fade", "Fade"), ("type", "Type"), ("none", "None")]), rng("recede", 30.0, "Page steps back by", "When you type an address over it", 0.0, 100.0, 1.0, "%"),
            head("Sounds"),
            sel("sound", "none", "Sounds", "Small ones, made on the spot", &[("none", "None"), ("tick", "Tick"), ("wood", "Wood"), ("glass", "Glass"), ("bit", "8-bit")]), rng("soundVol", 40.0, "Volume", "", 5.0, 100.0, 1.0, "%").when(|s| s.s("sound") != "none"),
            tog("soundTabs", true, "Tabs opening and closing", "").when(|s| s.s("sound") != "none"), tog("soundTaps", true, "Buttons and switches", "").when(|s| s.s("sound") != "none"), tog("soundDone", true, "Finished downloads", "").when(|s| s.s("sound") != "none"),
        ] },
        Sec { id: "pages", name: "Web Pages", icon: "globe", color: 0x0A84FF, items: { let mut l = common::pages(); l.push(head("Videos")); l.extend(common::film()); l } },
        Sec { id: "privacy", name: "Privacy", icon: "hand", color: 0x0A84FF, items: common::privacy() },
        Sec { id: "mac", name: "WacOS", icon: "window", color: 0x8E8E93, items: vec![
            own("_mac", "mac", Value::Null, "WacOS", "A Mac-style desktop for Windows"),
            tog("macMenus", true, "Menus in the menu bar", "File, Edit, View and the rest, at the top of the screen"),
            tog("macGreen", true, "Resting on the green button", "Opens the menu for halves and quarters"),
            seg("macColor", "accent", "Take its colours", "While WacOS is running", &[("off", "No"), ("accent", "Accent"), ("all", "Light or dark too")]),
            tog("macCalm", true, "Leave the glass to WacOS", "Keeps this window a little firmer so the two don't blur each other"),
        ] },
        Sec { id: "keys", name: "Keyboard", icon: "keyboard", color: 0x8E8E93, items: vec![ own("keys", "keys", json!({}), "Shortcuts", "") ] },
        Sec { id: "system", name: "General", icon: "gear", color: 0x8E8E93, items: vec![
            own("_looks", "looks", Value::Null, "Quick looks", "A starting point. Your shortcuts, links and city stay"),
            own("_mix", "mix", Value::Null, "Share a look", "Copy yours as a short code, or try someone else's"),
            mk("_default", Ty::Button("Set default", "default"), Value::Null, "Default browser", "Opens Windows' settings, where you make the choice"),
            mk("_import", Ty::Button("Import…", "import"), Value::Null, "Bookmarks", "From Chrome, Edge, Brave and others, or a file"),
            mk("_file", Ty::Button("Save or load…", "file"), Value::Null, "Settings file", "Keep a copy, or bring one from another PC"),
            mk("_reset", Ty::Button("Reset…", "reset"), Value::Null, "Start over", "Puts every setting back"),
            own("_about", "about", Value::Null, crate::util::APP, ""),
        ] },
    ])
}
/// Options that decide how things look, so they can be shared or saved as a look.
pub fn is_look(k: &str) -> bool {
    let Some((o, sec)) = fields().get(k) else { return false };
    matches!(*sec, "look" | "tabs" | "bar" | "home" | "motion") && !matches!(o.ty, Ty::Head | Ty::Button(..)) && !["myBtns", "myLooks", "photo", "city", "dialMine", "greetName", "greetText", "countName", "countTo", "quotes", "timerMin", "gest", "gestMap", "gestLine", "midTab", "dblTab", "midNew", "extHidden", "v", "wallPal", "followDotbar", "weather", "unit"].contains(&k) && !k.starts_with('_')
}
/// Read a settings file, from this version or an older one.
pub fn load(raw: &Value) -> Set {
    let mut m = defaults().clone();
    let Some(o) = raw.as_object() else { return Set { m } };
    let old = o.get("v").and_then(|v| v.as_i64()).unwrap_or(0) < 20;
    let word = |k: &str| o.get(k).and_then(|v| v.as_str()).unwrap_or("");
    for (k, v) in o {
        let Some((f, _)) = fields().get(k.as_str()) else { continue };
        if let Some(x) = check(f, v) { m.insert(k.clone(), x); }
    }
    m.insert("followDotbar".into(), json!(false));
    if old {
        // the dot-matrix look goes; layout, glass, behaviour and everything you made yourself stay
        for k in ["theme", "accent", "customBg", "customInk", "customFrame", "customCard", "cTab", "cTabInk", "cAddr", "cPanel", "cHover", "menuAlpha", "edge", "edgeColor", "edgeWidth", "radius", "frame", "corners", "ownCorners", "kTab", "kAddr", "kMenuC", "kBox", "kCtl", "kTile", "hoverFx", "shadow", "glow", "uiScale", "uiFont", "uiWeight", "letters", "uiCase", "iconSize", "iconWeight", "gapTop", "shade", "tabLook", "tabsSize", "tabsGap", "tabSpace", "tabFont", "tabCenter", "tabNum", "tabIcons", "favHeight", "lightSize", "lightGap", "lightColor", "lightSigns", "barSize", "lights", "panelWidth", "addrAlign", "addrHeight", "homeSize", "homeSearch", "homeOrder", "greetFx", "recede", "field", "fieldSpeed", "photoStyle", "dayTheme", "nightTheme", "macColor", "topTabWidth", "topTabHeight", "tabFill", "speedDial", "dialSize", "dialTiles", "dialNames", "dialCols", "dialCount"] { if let Some(d) = defaults().get(k) { m.insert(k.into(), d.clone()); } }
        let light = THEMES.iter().find(|t| t.id == word("theme")).map(|t| !t.dark).unwrap_or(false);
        if light { m.insert("theme".into(), json!("maclight")); }
        if word("winButtons") == "dots" { m.insert("winButtons".into(), json!("mac")); }
        if word("field") == "image" && !word("photo").is_empty() { m.insert("field".into(), json!("image")); }
        if o.get("tabsWidth").and_then(|v| v.as_f64()).is_some_and(|w| w < 210.0) { m.insert("tabsWidth".into(), json!(230)); }
        // keep the old numbers under a name, so nothing you set up is lost
        let set: Map<String, Value> = o.iter().filter(|(k, _)| is_look(k)).filter_map(|(k, v)| check(fields().get(k.as_str())?.0, v).map(|x| (k.clone(), x))).collect();
        if !set.is_empty() && o.len() > 20 { let l = m.entry("myLooks").or_insert(json!([])); if let Some(a) = l.as_array_mut() { a.push(json!({"name":"Before 2.0","set":set})); } }
    }
    m.insert("v".into(), json!(20));
    Set { m }
}

pub const THEMES: &[Theme] = &[
    th("mac", "Dark", true, 0x0A84FF, 0x1E1E20, 0x2C2C2E, 0xFFFFFF, "maclight"), th("maclight", "Light", false, 0x007AFF, 0xF5F5F7, 0xFFFFFF, 0x1D1D1F, "mac"),
    th("graphite", "Graphite", true, 0x98989D, 0x242426, 0x323234, 0xF5F5F7, "silver"), th("silver", "Silver", false, 0x6E6E73, 0xE9E9EC, 0xF8F8FA, 0x1D1D1F, "graphite"),
    th("midnight", "Midnight", true, 0x7C9CFF, 0x10141F, 0x1C2338, 0xE8EDF7, "ocean"), th("starlight", "Starlight", false, 0xC08A3E, 0xF5F0E8, 0xFFFBF5, 0x2A241C, "gold"),
    th("blank", "Black", true, 0x0A84FF, 0x0C0C0D, 0x1C1C1E, 0xFFFFFF, "white"), th("white", "White", false, 0x007AFF, 0xFFFFFF, 0xF4F4F6, 0x0B0B0B, "blank"),
    th("nothingdark", "Ember", true, 0xFF453A, 0x121213, 0x232325, 0xFFFFFF, "nothing"), th("nothing", "Ember light", false, 0xD71921, 0xF2F2F2, 0xFFFFFF, 0x111111, "nothingdark"),
    th("sakura", "Sakura", false, 0xDB5584, 0xF9E9EF, 0xFFF8FA, 0x3B2230, "sakuranight"), th("sakuranight", "Sakura night", true, 0xF06C9B, 0x1C1016, 0x2B1922, 0xF7E4EB, "sakura"), th("sakuraglass", "Blossom", false, 0xDB5584, 0xFBF1F4, 0xFFFFFF, 0x33202A, "sakuranight"),
    th("forest", "Forest", true, 0x6FBF73, 0x101812, 0x1D2A20, 0xE6F0E6, "matcha"), th("matcha", "Matcha", false, 0x7A9A3A, 0xE8EDDC, 0xF8FAF2, 0x1F2A14, "forest"),
    th("ocean", "Ocean", false, 0x1E88E5, 0xE6F0F9, 0xF8FBFE, 0x132235, "midnight"), th("sunset", "Sunset", false, 0xFF7A45, 0xFAECE2, 0xFFF9F4, 0x2E1C12, "gold"), th("lavender", "Lavender", false, 0x9C7BE8, 0xEFEAF9, 0xFBF9FF, 0x251D38, "dracula"),
    th("mono", "Mono", false, 0x111111, 0xFAFAFA, 0xFFFFFF, 0x111111, "monodark"), th("monodark", "Mono dark", true, 0xF5F5F5, 0x0A0A0A, 0x1C1C1C, 0xFFFFFF, "mono"),
    th("gold", "Gold", true, 0xE2B355, 0x15120B, 0x262115, 0xF3EBDA, "starlight"), th("mint", "Mint", false, 0x2BB59A, 0xE4F3EE, 0xF7FCFA, 0x12302A, "neon"), th("cherry", "Cherry", true, 0xFF3355, 0x190B0E, 0x2A141A, 0xF6E6E9, "coral"), th("coral", "Coral", false, 0xFF6B6B, 0xF9E8E5, 0xFFF9F8, 0x2E1614, "cherry"),
    th("misty", "Misty forest", true, 0x9FB8A8, 0x1C201D, 0x2A2F2C, 0xE6ECE8, "matcha"), th("paper", "Paper", false, 0xC0392B, 0xEFEADF, 0xFAF6EE, 0x1C1A17, "graphite"), th("nord", "Nord", true, 0x88C0D0, 0x2A2F3A, 0x3B4252, 0xECEFF4, "ocean"), th("dracula", "Dracula", true, 0xBD93F9, 0x22232D, 0x343746, 0xF8F8F2, "lavender"),
    th("solarized", "Solarized", false, 0x268BD2, 0xF0EAD8, 0xFDF6E3, 0x073642, "nord"), th("neon", "Neon", true, 0x00E5A0, 0x070A09, 0x141B18, 0xE8FFF6, "mint"), th("rosegold", "Rose gold", false, 0xC9826B, 0xF1E5DF, 0xFCF7F4, 0x2E1E18, "cherry"),
];
/// Starting points: only what differs from the defaults.
pub const LOOKS: &[(&str, &str)] = &[
    ("Mac", r#"{}"#), ("Mac light", r#"{"theme":"maclight"}"#), ("Clear glass", r#"{"tint":28,"shade":22,"pageAlpha":86,"edge":"none"}"#),
    ("Tabs on top", r#"{"layout":"top","marksBar":"always","frame":0,"radius":0}"#), ("Focus", r#"{"tabsShow":"auto","barShow":"auto","frame":0,"radius":0,"homeStyle":"blank","speedDial":false}"#), ("Compact", r#"{"slim":true,"tabsGap":28,"uiScale":90,"frame":6}"#),
    ("Midnight", r#"{"theme":"midnight","wash":"line","washA":"","washB":"","field":"mesh"}"#), ("Sakura", r#"{"theme":"sakuraglass","corners":80,"field":"mesh"}"#), ("Mono", r#"{"theme":"monodark","tabIcons":"mono","edge":"none"}"#), ("Solid", r#"{"glass":"off","sideStyle":"flat"}"#),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_settings_come_along() {
        let old = json!({"v":14,"theme":"monodark","uiCase":"lowercase","tabsWidth":250,"tint":37,"railHide":["space","exts"],"btnTop":["back","reload","fwd"],"zenOff":["x.com"],"keys":{"find":"Ctrl+J"},"radius":19,"wash":"turn","lights":"comet","corners":900,"a1":1,"a2":1,"a3":1,"a4":1,"a5":1,"a6":1,"a7":1,"a8":1,"a9":1});
        let s = load(&old);
        assert_eq!(s.s("theme"), "mac"); assert_eq!(s.s("uiCase"), "none"); assert_eq!(s.n("tint"), 37.0); assert_eq!(s.strs("railHide"), ["space", "exts"]); assert_eq!(s.strs("zenOff"), ["x.com"]); assert_eq!(s.s("lights"), "bar"); assert_eq!(s.s("wash"), "none"); assert_eq!(s.n("v"), 20.0);
        let l = s.list("myLooks"); assert_eq!(l[0]["name"], "Before 2.0"); assert_eq!(l[0]["set"]["radius"], 19.0);
        // a second start changes nothing
        assert!(load(&Value::Object(s.m.clone())) == s);
        assert!(load(&Value::Null).m == *defaults()); assert_eq!(load(&json!({"v":20,"theme":5,"radius":"x","uiScale":9999})).n("uiScale"), 170.0);
    }
}
