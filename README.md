<p align="center"><img src="res/logo256.png" width="128" alt="Brust logo"></p>

<h1 align="center">Brust</h1>

<p align="center">A small, private web browser for Windows, written in Rust.</p>

Brust is a plain, fast browser with privacy features switched on from the start. It has a built-in ad blocker, a free built-in VPN, and it can import your sign-ins from other browsers.

## Download

Get `Brust.exe` from the [Releases](../../releases) page and run it. It is a single file. Nothing else needs to be installed on Windows 10 or 11.

On first run, Brust asks whether to install itself for your user. Installing adds it to the Start menu. Choose No to run it from its folder without installing. To make it your default browser, go to Settings, then General, then Make default.

## Features

**Privacy and security**
- uBlock Origin Lite blocks ads and trackers, and it updates every week. It starts in Complete mode with extra lists on: AdGuard mobile and URL tracking, LAN blocking, and the notification, overlay and social annoyance lists.
- Tracking prevention has three levels: Basic, Balanced and Strict.
- HTTPS-only mode upgrades `http://` pages to `https://`.
- Tracking tags such as `utm_`, `fbclid` and `gclid` are stripped from links before they load.
- Sends Global Privacy Control and Do Not Track.
- Optional fingerprint protection adds noise to canvas, audio and graphics readouts.
- Stops WebRTC from leaking your IP address.
- Optional blocking of third-party cookies.
- Optional Microsoft SmartScreen warnings for dangerous sites and downloads.
- Optional deletion of cookies and history when the browser closes.
- Warns before you open lookalike scam addresses such as paypa1.com or discord-nitro-gift.com.
- Clipboard guard stops pages from swapping what you copy.
- Warns when a password you sign in with has appeared in a data breach. Only the first 5 characters of its SHA-1 hash are sent (k-anonymity, Have I Been Pwned).
- Cookie banners can be rejected or accepted automatically.
- Sites you choose are forgotten when you close their tabs, so you are signed out next time.
- Private tabs.
- Websites can't talk to the browser's own pages. Only Brust's own pages can change settings.

**VPN**
- The built-in VPN runs over Tor. It's free, and you can pick the country websites see you in.
- You can also route traffic through your own SOCKS or HTTP proxy.
- Includes a one-click IP check and a link to a leak test.

**Everyday**
- Tabs open instantly, because a new tab is kept ready in the background.
- Closing a tab takes you back to the tab you were on before.
- Twenty themes, a custom accent colour and a custom logo colour.
- The new tab page has your shortcuts, a "Jump back in" row and seasonal decorations: snow and lights at Christmas, plus New Year, Easter and Halloween.
- Search with DuckDuckGo, Google, Bing, Brave, Startpage, Ecosia, Qwant, Mojeek, Kagi, Perplexity, Yahoo, YouTube or Wikipedia. Any search can also use a different engine just for that search.
- Imports sign-ins, history and bookmarks from LibreWolf, Firefox, Waterfox, Floorp, Zen, Mullvad Browser, Chrome, Edge, Brave, Vivaldi, Opera and Opera GX.
- Split view shows two tabs side by side, with a draggable divider.
- Hover over a tab to see a preview of the page.
- Sign in with Google, Apple, Microsoft, Discord and other accounts in a proper popup window, as on any other browser.
- Updates itself: when a new release is published here, Brust downloads it in the background (checking its SHA-256), then asks you to restart. You can turn this off in Settings > About.
- Pin tabs from the right-click menu. Pinned tabs stay on the left, survive Close other tabs, and come back every time Brust starts.
- Right-click a tab to make a QR code of its address. Scan it with a phone to open the same page, or save it as an image.
- A downloads button next to the VPN button shows progress. Its list has pause, resume, cancel and retry, and keeps your past downloads.
- Brust Wrapped: every December, a look back at your year: time spent, top sites, your browsing hours, ads blocked and achievements. It stays on your computer.
- Extensions from the Chrome Web Store: open an extension there and press Add to Brust.
- Live wallpapers and widgets on the new tab page, a recently closed list, and achievements.
- Any font for the browser (including your own font files), optionally on websites too, and a custom cursor.
- Optional Discord status that shows you are using Brust.
- Bookmarks, history, find on page, zoom, screenshots and full screen.
- Shortcuts:

| Action | Keys |
|---|---|
| New tab | Ctrl+T |
| Reopen closed tab | Ctrl+Shift+T |
| Close tab | Ctrl+W |
| Downloads | Ctrl+J |
| Split view | Ctrl+Shift+S |
| Duplicate tab | Alt+Shift+D |
| Mute tab | Ctrl+M |
| Reload, skipping the cache | Ctrl+Shift+R |
| Full screen | F11 |

## How it works

The browser itself, meaning the window, tabs, settings, VPN, importer and privacy features, is written in Rust. Web pages are drawn by Microsoft Edge WebView2, which is the Chromium engine that ships with Windows. Writing a new web engine from scratch is a project of many years, so Brust uses the one already on every Windows PC.

## Building from source

You need:
- Rust (stable), from https://rustup.rs
- llvm-mingw (ucrt, x86_64), from https://github.com/mstorsjo/llvm-mingw/releases

Put the llvm-mingw `bin` folder on your `PATH`, or unpack it into `%USERPROFILE%\.cargo\tools\`. Then run:

```powershell
rustup target add x86_64-pc-windows-gnullvm
cargo build --release
```

The exe is written to `target\x86_64-pc-windows-gnullvm\release\Brust.exe`.

`build.ps1` builds the exe and installs it for the current user.

Brust keeps its data in `%LOCALAPPDATA%\Brust`.

## Credits

- [wry](https://github.com/tauri-apps/wry) and [tao](https://github.com/tauri-apps/tao) for the webview and window.
- [uBlock Origin Lite](https://github.com/uBlockOrigin/uBOL-home), GPL-3.0. It is downloaded on first run and is not bundled.
- [Tor](https://www.torproject.org/). It is downloaded when you first turn on the VPN.
- Microsoft Edge WebView2. `WebView2Loader.dll` is redistributed under the WebView2 SDK licence.

The logo is inspired by the Rust logo. Brust is not affiliated with the Rust Foundation or the Rust Project.

## Licence

MIT. See [LICENSE](LICENSE).
