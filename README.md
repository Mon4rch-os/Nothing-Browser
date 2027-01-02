# Nothing Browser 1.0

Black, dots, one line of light. Written in Rust: the whole interface is part of the app and drawn by the graphics card. Websites use Microsoft's Chromium
engine (WebView2), which is not Rust.

![Start page poster](docs/01-start-page-poster.jpg)

## Download

- **Nothing-Browser-Setup-1.0.exe** (1.6 MB): Installer for Nothing Browser 1.0. Run it and it sets everything up.
- **Nothing-Browser-1.0-portable.exe** (3.9 MB): Nothing Browser 1.0 in one file. Nothing to install, just run it.

Get it from [Releases](https://github.com/Mon4rch-os/Nothing-Browser/releases/latest). It isn't code-signed, so Windows may warn the first time.

## New in 1.0

**Videos that get along with Wallpaper Engine.** Videos stay solid while the rest of a page can be see-through. Where Wallpaper Engine is used, the processor reads videos,
so that the graphics card's video reader isn't shared with a moving wallpaper (*Settings > Video > Who reads videos*). The wallpaper can also go quiet or stand still while something plays.

**Settings with an overview.** A small live picture of your browser and a tile for every part. *Changed* lists only what you changed; the red dot in front of an option puts it back.

**Six start pages.** Poster, List, Orbit, Halves, Board and Blank. Right-click the start page to switch.

**A spine that can stand or lie.** On a side, along the top or along the bottom, with your tabs as lights, names or icons.

**Four kinds of menus.** Buttons first, Plain, Numbered, Tiles.

**Over 300 options,** 10 themes, 29 ready looks, 34 widgets and a Glyph with many toys.

**Careful with memory.** Long videos keep at most 60 MB loaded ahead, 30 MB with *Memory > Least*. If the web engine ever stops, the browser starts again with the same tabs.

## The spine
One strip holds everything. No toolbar, no address bar.
| | |
|---|---|
| Three dots | Close, minimise, zoom |
| Segments | Your tabs. The bright one is open. Drag to reorder, middle-click closes |
| Rest the pointer on them | The index opens, with names. **Ctrl+B** keeps it open. On a lying spine, the small list button opens it |
| Plus | A new tab |
| The site's name | Click it, or **Ctrl+L**, to type an address or a search |
| The round display | The Glyph |

## Typing
On the start page, just type. Anywhere else **Ctrl+L**. What you type becomes large dots, answers are numbered: **Alt+1** to **Alt+9** picks one,
**Enter** opens, **Ctrl+Enter** opens behind. It finds tabs, history, bookmarks, settings and commands.

## The Glyph
A small round display of 13 or 25 dots across. Most of the time it shows a toy: clock, hands, eyes, weather, moon, hourglass, day, planets, sound, tabs,
memory, dice, life, rain, wave, radar, helix, heart, or one you draw yourself, also moving. When something happens it tells you instead: a page loading, a download's progress, a timer.
- Click it for the next toy, turn the wheel over it, or right-click it for the whole list. What a click and the wheel do can be changed.
- *Settings > Glyph* has the editor. Drawings can be shared as a code.
- The edge of the page can light up too: for downloads, timers, messages, or the music.

## The Board
A grid of 34 widgets: clocks, date, world time, weather, sites, a Glyph, what's playing, focus timer, stopwatch, notes, to do, calendar, week, the year in dots,
search, bookmarks, lately visited, a habit, a tally, breathing, time on sites, memory, downloads, moon, photo and more.
Right-click the board and choose **Edit**. Drag to move, press the corner for another size, add from the tray at the bottom.
Every widget can have its own colour and face.

## DotBar
*Settings > DotBar and Wothing* chooses what to take from it: colours, corners, icons, speed, clock, weather, pinned sites and photo. It reads DotBar's own settings file and never writes to it.

## Make it yours
*Settings > This browser* starts with 29 ready looks. After that: any colour, or one for each part, dot shape and size, corners, lines, glass, what the spine shows
and where, how the index and typing page look, how much every part moves. *Surprise Me* on the overview mixes one for you. A look can be shared as a short code.

## Nothing apps (off)
*Settings > Nothing apps* can put your Nothing Explorer, Terminal and Text one click away. It is **off until you turn it on**. When on, it looks through the Start menu
for apps with those names, can start them when you ask, and leaves its colours in `%APPDATA%\Nothing\apps` for them to read.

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
Close the browser, then run `Nothing-Browser-Setup-1.0.exe` (for you only, no admin rights). It isn't code-signed, so Windows may warn the first time.
It replaces any Nothing Browser installed before, whatever its number, and keeps your tabs, bookmarks, history, sign-ins and settings.

**Portable:** put the exe in a folder of its own with a folder called `Data` beside it. Everything then stays in there.

## Good to know
- Search suggestions send what you type to your search engine. Never in private windows. They can be turned off.
- Screen readers can read websites, but not yet the browser's own buttons and menus.
- No sync between computers.
- Files: `%APPDATA%\NothingBrowser`; cache and sign-ins under the same name in `%LOCALAPPDATA%`.

## Measured
Windows 11, Radeon RX 7600. Short test runs next to a moving wallpaper, on a 75 Hz screen: window drawn 117 to 225 ms after the start, a new picture every 13.4 ms while menus and
panels move, 1 to 5 ms to draw one, the app itself 24 to 33 MB. The web engine needs 180 to 500 MB on top, depending on the page.

## Build from source
`build.bat nothing` in the source (needs Rust). The source also contains Something Browser, which shares the engine room: `src\ui\nothing` and `src\ui\something` are the two interfaces.
`cargo test` runs an interface without a window: every setting, every command, and thousands of random clicks.

## Pictures

![Start page list](docs/02-start-page-list.jpg)

![Start page orbit](docs/03-start-page-orbit.jpg)

![Start page halves](docs/04-start-page-halves.jpg)

![Start page board](docs/05-start-page-board.jpg)

![Settings](docs/06-settings.jpg)

![Look settings](docs/07-look-settings.jpg)

![Spine settings](docs/08-spine-settings.jpg)

![Menu](docs/11-menu.jpg)

![Menu tiles](docs/12-menu-tiles.jpg)

![Orange](docs/14-orange.jpg)

![White](docs/15-white.jpg)

## Licence

MIT, see `LICENSE.txt`. Other people's work in it is listed in `THIRD-PARTY.txt`.

## The family

[Wothing OS](https://github.com/Mon4rch-os/Wothing-OS) · [Something Browser](https://github.com/Mon4rch-os/Something-Browser) · [Hearth](https://github.com/Mon4rch-os/Hearth) · [Nothing Explorer](https://github.com/Mon4rch-os/Nothing-Explorer) · [Nothing Terminal](https://github.com/Mon4rch-os/Nothing-Terminal) · [Nothing Text](https://github.com/Mon4rch-os/Nothing-Text) · [DotBar](https://github.com/Mon4rch-os/Dot-Bar)

Website: https://mon4rch-os.github.io/

This is an independent fan project. It is not affiliated with Nothing Technology or Microsoft.
