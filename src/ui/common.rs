//! Options both browsers have: pages, privacy, see-through websites, searching.
use super::opts::*;
use serde_json::{json, Value};
const ASK: Pairs = &[("ask", "Ask"), ("block", "Block")];
pub fn privacy() -> Vec<Opt> { vec![
            seg("tracking", "balanced", "Block trackers", "", &[("off", "Off"), ("basic", "Basic"), ("balanced", "Balanced"), ("strict", "Strict")]), tog("keepHistory", true, "Remember history", ""), rng("historyDays", 0.0, "Forget history after", "0 keeps it", 0.0, 365.0, 5.0, " days").when(|s| s.b("keepHistory")),
            tog("passwords", false, "Offer to save passwords", ""), tog("autofill", true, "Fill in forms", "Names and addresses"), tog("clearOnExit", false, "Clear everything on exit", "History, cookies and cache"), mk("_clear", Ty::Button("Clear…", "clear"), Value::Null, "Clear browsing data", "Choose what, and how far back"),
            head("When a site asks for"),
            seg("pCamera", "ask", "Camera", "", ASK), seg("pMic", "ask", "Microphone", "", ASK), seg("pPlace", "ask", "Your location", "", ASK), seg("pNotify", "ask", "Notifications", "", ASK), seg("pClip", "ask", "Reading what you copied", "", ASK), seg("pFiles", "ask", "Files on this PC", "", ASK), seg("pMidi", "ask", "MIDI devices", "", ASK),
            head("Downloads"),
            tog("askDownload", false, "Ask where to save each file", ""), own("downloadDir", "folder", json!(""), "Download folder", ""), tog("openDone", false, "Open files when they're done", "Not programs, only documents, pictures, music and video"),
] }
pub fn pages() -> Vec<Opt> { vec![
            tog("restore", true, "Reopen tabs on start", ""), mk("startPages", Ty::Area("https://"), json!(""), "Also open on start", "One address per line"), txt("newTabUrl", "New tabs open", "Leave empty for the start page", "Start page"),
            tog("nextToCurrent", true, "Open new tabs next to the current one", ""), tog("openBg", false, "Links open behind", "New tabs from links stay in the background"),
            seg("lastTab", "home", "Closing the last tab", "", &[("home", "Shows the start page"), ("close", "Closes the window")]), tog("closeWarn", false, "Ask before closing several tabs", "When you close a window"),
            rng("sleep", 20.0, "Sleep unused tabs after", "0 keeps them all awake", 0.0, 240.0, 5.0, " min"), txt("sleepNever", "Never sleep", "Sites, with commas between them", "music.youtube.com"), rng("unload", 60.0, "Unload sleeping tabs after", "Gives all of their memory back. They load again when you open them. 0 keeps them", 0.0, 480.0, 10.0, " min"), tog("autoPip", false, "Keep videos in view", "A playing video floats when you go to another tab"),
            head("Appearance"),
            sel("scheme", "theme", "Ask sites for", "", &[("theme", "Match the theme"), ("auto", "Windows' choice"), ("light", "Light"), ("dark", "Dark")]), rng("pageZoom", 100.0, "Default zoom", "", 50.0, 200.0, 5.0, "%"), tog("zoomSites", true, "Remember zoom for each site", ""),
            txt("pageFont", "Page font", "Used in place of every site's own", "Leave sites alone"), rng("minFont", 0.0, "Smallest text", "0 leaves it to the site", 0.0, 24.0, 1.0, "px"),
            seg("scrollbars", "thin", "Scrollbars", "", &[("thin", "Thin"), ("hidden", "Hidden"), ("normal", "Normal")]), rng("scrollW", 8.0, "Scrollbar width", "", 3.0, 18.0, 1.0, "px").when(|s| s.s("scrollbars") == "thin"), col("scrollColor", "Scrollbar colour", "").when(|s| s.s("scrollbars") == "thin"),
            sel("pageFilter", "none", "Page filter", "", &[("none", "None"), ("mono", "Grey"), ("dim", "Dim"), ("warm", "Warm"), ("sharp", "More contrast"), ("soft", "Less contrast"), ("pale", "Pale"), ("vivid", "Vivid")]), seg("filterWhen", "always", "Page filter is on", "", &[("always", "Always"), ("night", "At night")]).when(|s| s.s("pageFilter") != "none"),
            col("selColor", "Selected text", "The colour behind text you select"), own("siteCss", "sitecss", json!([]), "Your own CSS for single sites", "Added only there"), mk("pageCss", Ty::Area("body { … }"), json!(""), "Your own CSS", "Added to every page"),
            tog("menus", true, "Matching right-click menus", "Off uses the standard ones"),
            head("Reader"),
            seg("readFont", "serif", "Font", "", &[("serif", "Serif"), ("sans", "Sans"), ("mono", "Mono"), ("ui", "Interface")]), rng("readSize", 19.0, "Text size", "", 13.0, 34.0, 1.0, "px"), rng("readWidth", 680.0, "Width", "", 420.0, 1100.0, 20.0, "px"), rng("readLine", 1.65, "Line height", "", 1.2, 2.4, 0.05, ""), seg("readTheme", "match", "Paper", "", &[("match", "Match"), ("light", "White"), ("paper", "Cream"), ("dark", "Black")]),
            head("Engine (after a restart)"),
            seg("memory", "balanced", "Memory", "Balanced shares processes and loads videos less far ahead. Least does more of both", &[("speed", "Fastest"), ("balanced", "Balanced"), ("least", "Least")]), tog("smooth", true, "Smooth scrolling", ""), tog("gpu", true, "Use the graphics card", "Turn off only if pages flicker or stay black"), seg("autoplay", "auto", "Videos start by themselves", "", &[("allow", "Always"), ("auto", "Automatic"), ("block", "Never")]), txt("proxy", "Proxy", "", "host:port"),
            mk("_restart", Ty::Button("Restart", "restart"), Value::Null, "Restart the browser", "Your tabs come back"),
] }
/// Videos, and the wallpaper that moves behind them.
pub fn film() -> Vec<Opt> { vec![
            seg("videoSolid", "video", "Videos stay solid", "Your wallpaper no longer plays through them", &[("video", "Only the video"), ("page", "The whole page"), ("off", "See-through")]).when(|s| s.s("glass") != "off"),
            tog("videoFull", true, "Nothing behind full screen", "Glass is switched off while a video fills the screen").when(|s| s.s("glass") != "off"),
            head("Wallpaper Engine"),
            own("_wall", "wall", Value::Null, "Wallpaper Engine", ""),
            seg("wallPlay", "run", "While something plays here", "The wallpaper goes on by itself afterwards", &[("run", "Keeps moving"), ("mute", "Goes quiet"), ("pause", "Stands still")]),
            seg("wallFull", "run", "While a video fills the screen", "Standing still leaves the graphics card to the video", &[("run", "Keeps moving"), ("pause", "Stands still")]),
            seg("videoRead", "auto", "Who reads videos", "A moving wallpaper keeps the graphics card's video reader busy. Automatic then uses the processor instead. After a restart", &[("auto", "Automatic"), ("gpu", "Graphics card"), ("cpu", "Processor")]),
            seg("videoPath", "auto", "Way to the screen", "Videos with a plane of their own can flicker over a moving wallpaper. Automatic avoids that where Wallpaper Engine is used. After a restart", &[("auto", "Automatic"), ("normal", "Own plane"), ("plain", "With the page")]),
            mk("_restart2", Ty::Button("Restart", "restart"), Value::Null, "Restart the browser", "Your tabs come back"),
] }
pub fn zen() -> Vec<Opt> { vec![
            tog("zen", true, "See-through websites", "Takes away site backgrounds so the glass shows through"),
            seg("zenAuto", "smart", "Sites without a style", "Automatic finds the background by itself", &[("off", "Leave"), ("smart", "Automatic")]),
            seg("zenLevel", "clear", "Site tweaks", "Clear only restyles. Tidy also hides footers and clutter. All adds layout changes", &[("clear", "Clear"), ("clean", "Tidy"), ("all", "All")]),
            rng("zenVeil", 8.0, "Veil", "A little of the site's own colour behind its text", 0.0, 90.0, 1.0, "%"), tog("zenGuard", true, "Keep text readable", "Adds more veil when a site's text would get lost"),
            tog("zenFrost", true, "Melting headers", "Bars are clear at the top of a page and firm up as you scroll"), tog("fluid", true, "Fluid pages", "Pages fade in, buttons ease, jumps inside a page glide"),
            own("zenOff", "offlist", json!([]), "Left alone", "Sites where Zen is off"), hid("zenPick", json!({})), hid("zenAt", json!(0)),
            tog("zenUpdate", false, "Update styles daily", "From the Zen Internet project on GitHub"), own("_zenup", "zenup", Value::Null, "Site styles", "Hand-made by the Zen Internet project"),
] }
pub fn suggest() -> Vec<Opt> { vec![
            head("Suggestions"),
            tog("suggestWeb", true, "From your search engine", "Sends what you type to it as you type, like other browsers. Never in private tabs"),
            tog("suggestTabs", true, "Open tabs", ""), tog("suggestMarks", true, "Bookmarks", ""), tog("suggestPast", true, "History", ""), tog("suggestDo", true, "Commands and settings", ""),
            rng("suggestN", 8.0, "How many", "", 3.0, 14.0, 1.0, ""), tog("stripUrls", true, "Clean copied addresses", "Leaves out the parts that only track you"),
] }
