# Something Browser 1.0

A calm browser for Windows 11 in the design of a Mac: a sidebar, traffic lights, soft glass. Written in Rust: the whole interface is part of the app and drawn by the
graphics card. Websites use Microsoft's Chromium engine (WebView2), which is not Rust.

## New in 1.0
- **Tabs in a sidebar or on top,** with pinned tabs, groups, spaces and split view.
- **Traffic lights** that close, minimise and zoom.
- **See-through windows and websites,** with a switch for every site.
- **Over 230 options,** themes and ready looks to start from, and widgets on the start page.
- **Works with WacOS** (*Settings > WacOS*): real menus in its menu bar, its window layout menu on the green button, New Window and your sites in the Dock icon's menu.
- **Chrome extensions** from the Chrome Web Store, which can be hidden.
- **Videos that get along with Wallpaper Engine.** Videos stay solid while the rest of a page is see-through, and the processor reads them so that the graphics card's
  video reader isn't shared with a moving wallpaper. The wallpaper can also go quiet or stand still while something plays.
- **Careful with memory.** Pages you left give memory back, tabs go to sleep, and long videos keep at most 60 MB loaded ahead. If the web engine ever stops, the browser starts again with the same tabs.

## Keys
| | |
|---|---|
| Menu, Settings | **Alt+M**, **Ctrl+,** |
| New tab, close, reopen | **Ctrl+T**, **Ctrl+W**, **Ctrl+Shift+T** |
| Windows | **Ctrl+N**, private **Ctrl+Shift+N** |
| All tabs, split view | **Ctrl+Shift+A**, **Ctrl+Alt+S** |
| Bookmarks | **Ctrl+D** saves, **Ctrl+Shift+B** shows them. Import reads Chrome, Edge, Brave and others, or an HTML file |
| Zen: see-through websites | **Alt+Z** for this site's switches, **Ctrl+Shift+Z** on or off |
| Reader | **F9** |
| Quick search | `yt`, `gh`, `w`, `r`, `img`, `map`, `a`, `tw` before a search |

Every shortcut can be changed in *Settings*.

## Memory
- A page you left gives back what it can after 20 seconds, and everything does when the window is minimised.
- Tabs go to sleep, and an hour later are put away completely. Not when they play sound, are private, or have something typed in them. *Settings > Web pages* has the times.
- *Memory*: **Fastest**, **Balanced** (pages of one site share a process) or **Least**.

## Chrome extensions
Open the Chrome Web Store (Menu > Extensions), press **Add**, read what it may do, press **Add** again. Each download's signature is checked. They can be hidden.
Some can't work, because WebView2 lacks parts of Chrome: extensions that only act after a click on their icon, side panels, extension shortcuts, Chrome themes, and old Manifest V2 ones such as the original uBlock Origin.

## Install
Close the browser, then run `Something-Browser-Setup-1.0.exe` (for you only, no admin rights). It isn't code-signed, so Windows may warn the first time.
Updating keeps your tabs, bookmarks, history, sign-ins and settings. On its very first start it copies them from Nothing Browser 2 if that was there.

**Portable:** put the exe in a folder of its own with a folder called `Data` beside it. Everything then stays in there.

## Good to know
- Search suggestions send what you type to your search engine. Never in private windows. They can be turned off.
- Screen readers can read websites, but not yet the browser's own buttons and menus.
- No sync between computers.
- Files: `%APPDATA%\SomethingBrowser`; cache and sign-ins under the same name in `%LOCALAPPDATA%`.

## Pictures
![Start page](Screenshots/01-start-page.jpg)

![A page](Screenshots/02-page.jpg)

![Settings](Screenshots/03-settings.jpg)

![Tabs on top](Screenshots/05-tabs-on-top.jpg)

![All tabs](Screenshots/06-all-tabs.jpg)

![Light](Screenshots/08-light-start-page.jpg)

![Split view](Screenshots/07-split-view.jpg)

## Build from source
`build.bat something` in the source (needs Rust). The source also contains Nothing Browser, which shares everything except the interface.
