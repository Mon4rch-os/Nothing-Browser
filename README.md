# Two browsers, one engine room 3.2.0

**Nothing Browser 3.2.0**: black, dots, one line of light at the side, now in liquid glass. It follows Wothing OS and DotBar.
**Something Browser 1.0.0** is the Mac design that used to be Nothing Browser 2.0. It follows WacOS.

They are separate programs. Each has its own tabs, history, settings, sign-ins, icon and installer, and they can run side by side.
Both are written in Rust: the whole interface is part of the app and drawn by the graphics card. Websites use Microsoft's Chromium
engine (WebView2), which is not Rust and is where most of the memory goes in both.

## Download

- `Nothing-Browser-Setup-3.2.0.exe`
- `Nothing-Browser-3.2.0-portable.exe`

Get it from [Releases](https://github.com/Mon4rch-os/Nothing-Browser/releases/latest). It isn't code-signed, so Windows may warn the first time.

## Measured on Mon4rch's PC
Same three pages open (example.com, a Wikipedia article, a GitHub project), memory in use by all processes together, as the Task Manager counts it:

| | 2.0.0 | Nothing 3.0.0 | Something 1.0.0 |
|---|---|---|---|
| Right after opening them | 333 MB | 294 to 340 MB | 299 to 315 MB |
| Half a minute later | not measured | 261 MB | 271 MB |
| Minimised | 283 MB | 184 MB | 189 MB |
| The app without the web engine | 32 MB | 26 to 35 MB | 29 to 30 MB |
| Window drawn after | 182 ms | 127 to 221 ms | 132 to 224 ms |

One or two starts each, so differences of 20 or 30 MB between runs mean nothing. The saving is real for pages you aren't looking at and
for a minimised window. With a page in front, all three need about the same, because the page itself is the largest part.

---

# Nothing Browser 3.2.0

**New in 3.2.** Little sounds for tabs, menus, saving, downloads and typing in the browser's own fields, in four kits. They are switched on once; *Settings* has
the kit, or none. While Wothing OS runs, its volume and kit count.

**New in 3.1.** Liquid glass: light catches the rim of the page, menus and widgets, and more of your wallpaper comes through. While Wothing OS runs, the
browser wears its colours (*Settings > DotBar and Wothing*). Settings you had changed stay as they were; the old look is *Quick looks > Plain glass*.
The settings from before are kept once as `settings-3.0`.

## The spine
One strip at the side holds everything. No toolbar, no address bar, no tab bar.
| | |
|---|---|
| Three dots | Close, minimise, zoom |
| Segments | Your tabs. The bright one is open. Drag to reorder, middle-click closes |
| Rest the pointer on them | The index opens, with names. **Ctrl+B** keeps it open |
| Plus | A new tab |
| The site's name | Click it, or **Ctrl+L**, to type an address or a search |
| Display at the bottom | The Glyph |

## Typing
On the start page, just type. Anywhere else **Ctrl+L**. What you type becomes large dots, answers are numbered: **Alt+1** to **Alt+9** picks one,
**Enter** opens, **Ctrl+Enter** opens behind. It finds tabs, history, bookmarks, settings and commands.

## The Glyph
A small round display of 13 or 25 dots across. Most of the time it shows a toy: clock, hands, eyes, weather, moon, hourglass, day, planets, sound, tabs,
memory, dice, or one you draw yourself, also moving. When something happens it tells you instead: a page loading, a download's progress, a timer.
- Click it for the next toy, turn the wheel over it, or right-click it for the whole list. What a click and the wheel do can be changed.
- *Settings > Glyph* has the editor. Drawings can be shared as a code.
- The edge of the page can light up too: for downloads, timers, messages, or the music.

## The Board
The start page is a grid of 24 widgets: clocks, date, world time, weather, sites, a Glyph, what's playing, focus timer, notes, to do, calendar, the year in dots,
time on sites, memory, downloads, moon, photo, your own lines and more.
Right-click the board and choose **Edit**. Drag to move, press the corner for another size, add from the tray at the bottom.
Every widget can have its own colour and face.

## DotBar
*Settings > DotBar and Wothing* chooses what to take from it: colours, corners, icons, speed, clock, weather, pinned sites and photo. It reads DotBar's own settings file and never writes to it.

## Make it yours
Over 230 options in thirteen sections, and *Look* starts with fourteen ready ones. Four themes, any one colour, or a colour of your own for each part. Dot shape and size,
corners, lines, glass, what each part of the spine shows and where, how the index and typing page look, how much every part moves.

## Nothing apps (off)
*Settings > Nothing apps* can put your Nothing Explorer, Terminal and Text one click away. It is **off until you turn it on**. When on, it looks through the Start menu
for apps with those names, can start them when you ask, and leaves its colours in `%APPDATA%\Nothing\apps` for them to read.

---

# Something Browser 1.0.0
The 2.0 design with its sidebar, traffic lights and themes, over 230 options, plus the memory work above.

- **First start:** it copies tabs, bookmarks, history, settings and sign-ins from Nothing Browser 2.0. Nothing Browser keeps its own. Close Nothing Browser before that first start, or some sign-ins may not come along.
- **WacOS** (*Settings > WacOS*): real menus in its menu bar, its window layout menu on the green button, New Window and your sites in the Dock icon's menu.
- DotBar's options are gone from here.

---

# Both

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
Run the two Setup files (for you only, no admin rights). They aren't code-signed, so Windows may warn the first time. Close Nothing Browser 2.0 first: 3.0 replaces it and keeps your tabs, bookmarks,
history and sign-ins. The look starts fresh; your old settings stay beside the new ones as `settings-2.0.json`.

**Portable:** put an exe in a folder of its own with a folder called `Data` beside it. Everything then stays in there.

## Good to know
- Search suggestions send what you type to your search engine. Never in private windows. They can be turned off.
- Screen readers can read websites, but not yet the browsers' own buttons and menus.
- No sync between computers.
- Files: `%APPDATA%\NothingBrowser` and `%APPDATA%\SomethingBrowser`; cache and sign-ins in the same names under `%LOCALAPPDATA%`.

## Build from source
`build.bat nothing` or `build.bat something` (needs Rust). `src\ui\nothing` and `src\ui\something` are the two interfaces, everything else is shared.
`cargo test` runs an interface without a window: every setting, every command, and thousands of random clicks.

## Licence

MIT, see `LICENSE.txt`. Other people's work in it is listed in `THIRD-PARTY.txt`.

## The family

[Wothing OS](https://github.com/Mon4rch-os/Wothing-OS) · [Nothing Explorer](https://github.com/Mon4rch-os/Nothing-Explorer) · [Nothing Terminal](https://github.com/Mon4rch-os/Nothing-Terminal) · [Nothing Text](https://github.com/Mon4rch-os/Nothing-Text) · [DotBar](https://github.com/Mon4rch-os/Dot-Bar)

Website: https://mon4rch-os.github.io/

This is an independent fan project. It is not affiliated with Nothing Technology or Microsoft.
