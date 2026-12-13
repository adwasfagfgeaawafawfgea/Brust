#![recursion_limit = "256"]
#![windows_subsystem = "windows"]

mod adblock;
mod discord;
mod downloads;
mod updater;
mod extstore;
mod guard;
mod import;
mod look;
mod net;
mod pages;
mod perms;
mod privacy;
mod stats;
mod store;
mod sys;
mod ui;
mod vpn;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use serde_json::{json, Value};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{ElementState, Event, MouseButton, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{CursorIcon, Icon, ResizeDirection, Theme as WinTheme, Window, WindowBuilder},
};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2Settings2, ICoreWebView2Profile3, ICoreWebView2_13, ICoreWebView2_15, ICoreWebView2_8,
    COREWEBVIEW2_TRACKING_PREVENTION_LEVEL, COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED, COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
    COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
};
use webview2_com::{take_pwstr, FaviconChangedEventHandler, HistoryChangedEventHandler, IsDocumentPlayingAudioChangedEventHandler, WebMessageReceivedEventHandler};
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::BOOL;
use windows::Win32::System::WinRT::EventRegistrationToken;
use wry::{
    dpi::{LogicalPosition, LogicalSize as WebSize},
    http::{header::CONTENT_TYPE, Request, Response},
    MemoryUsageLevel, PageLoadEvent, Rect, Theme, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows,
};

use adblock::{host_of, Blocker, Shared, TabShield};
use store::Store;

const BAR_H: f64 = 85.0;
const BM_H: f64 = 32.0;
const EDGE: f64 = 5.0;
const SPLIT_GAP: f64 = 6.0;
const INTERNAL: &str = "http://rb.localhost/";
const NEWTAB: &str = "http://rb.localhost/newtab";
const BASE_ARGS: &str = "--process-per-site --disable-features=msWebOOUI,msPdfOOUI,SpareRendererForSitePerProcess";
const WHITE: (u8, u8, u8, u8) = (255, 255, 255, 255);

pub enum Ev {
    Ui(String),
    Pop(String),
    Page(u32, String, bool),
    Title(u32, String),
    Load(u32, bool, String),
    Fav(u32, String),
    FavPng(u32, Vec<u8>),
    Hist(u32, bool, bool),
    Audio(u32, bool),
    NewWindow(String, bool),
    Open(String),
    ListFailed,
    ExtReady(PathBuf, bool),
    ExtInstalled(String),
    Vpn(String, u8, String),
    VpnSwitched,
    Shot(String),
    FindCount(i64),
    Daily,
    BlurHide,
    Deactivated(u8),
    Imported(Box<import::Imported>),
    IpInfo(String),
    Redirect(u32, String),
    Warm,
    Sweep,
    HttpsFallback(u32, String),
    ExtFetched(Result<(PathBuf, String), String>),
    ExtDone(Result<String, String>),
    ExtList(Value),
    Breach(String, u64),
    Focus(u32),
    Forget(String, String),
    DlStart(u64, String, String, i64, bool),
    DlProg(u64, i64, i64),
    DlState(u64, String, String, i64),
    Thumb(u32, bool),
    Capture(u32),
    Update(String, u8),
    Perm(u32, u64),
    ImportDone(Box<Value>, usize, usize),
}

impl From<(u32, u64)> for Ev {
    fn from(v: (u32, u64)) -> Self {
        Ev::Perm(v.0, v.1)
    }
}

const SETTING_KEYS: &[&str] = &[
    "identity", "theme", "accent", "bookmarksBar", "forceDark", "adblock", "cosmetic", "youtube", "vpn", "country", "proxy", "search", "startup", "tracking",
    "httpsOnly", "stripTracking", "gpc", "fingerprint", "webrtc", "block3p", "clearOnExit", "historyOnExit", "seasonal", "logoColor", "tabSearch", "smoothScroll",
    "verticalTabs", "compact", "closeLast", "spellcheck", "smartscreen", "blockTelemetry", "cookieBanners", "clipGuard", "breachCheck", "lookalike", "forgetSites",
    "uiFont", "pageFont", "cursor", "discordRpc", "discordId", "discordText", "discordState", "achievements", "autoUpdate", "perms", "permDefaults", "memorySaver",
];

struct Closed {
    url: String,
    title: String,
    private: bool,
}

struct Core {
    store: RefCell<Store>,
    blocker: Shared,
    vpn: RefCell<(String, u8, String)>,
    logo: String,
    https_exempt: Rc<RefCell<HashSet<String>>>,
    upgraded: Rc<RefCell<HashSet<String>>>,
    stats: RefCell<stats::Stats>,
    ads: Rc<Cell<u64>>,
    look_ok: RefCell<HashSet<String>>,
}

struct Tab {
    id: u32,
    view: Option<WebView>,
    title: String,
    url: String,
    fav: String,
    loading: bool,
    private: bool,
    audio: bool,
    muted: bool,
    back: bool,
    fwd: bool,
    video: bool,
    pinned: bool,
    thumb: u64,
    shield: Rc<TabShield>,
}

struct Sugg {
    kind: &'static str,
    title: String,
    url: String,
    fill: String,
}

struct App {
    window: Window,
    bar: WebView,
    pop_win: Window,
    pop: WebView,
    pop_kind: String,
    pop_pending: Option<bool>,
    pop_geom: (i32, i32, f64, bool),
    pop_ctx: usize,
    perm_data: Option<Value>,
    was_min: bool,
    sugg: Vec<Sugg>,
    sugg_sel: i32,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u32,
    ctx: WebContext,
    proxy: EventLoopProxy<Ev>,
    closed: Vec<Closed>,
    split: Option<(u32, u32)>,
    split_ratio: f64,
    split_drag: bool,
    split_hover: bool,
    dls: Vec<downloads::Dl>,
    dl_ops: downloads::Ops,
    dl_seq: u64,
    dl_ok: u64,
    dl_pct: i64,
    pw_seen: HashSet<String>,
    forget_dirty: HashSet<String>,
    presence: String,
    started: u64,
    mru: Vec<u32>,
    seen: std::collections::HashMap<u32, std::time::Instant>,
    asleep: HashSet<u32>,
    spare: Option<(u32, WebView, Rc<TabShield>)>,
    core: Rc<Core>,
    args: String,
    fullscreen: bool,
    quit: bool,
    restart: bool,
    vpn_reloaded: bool,
    find_q: String,
    last_shot: String,
    zoom: f64,
    last_hide: (String, std::time::Instant),
    done: bool,
}

fn dbg(msg: &str) {
    let dir = sys::data_dir();
    if dir.join("debug.on").exists() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("debug.log")) {
            let _ = writeln!(f, "{} {}", store::now(), msg);
        }
    }
}

fn is_internal(url: &str) -> bool {
    url.starts_with(INTERNAL) || url.starts_with("rb://") || url.starts_with("brust://")
}

fn is_newtab(url: &str) -> bool {
    url == INTERNAL || url.starts_with(NEWTAB)
}

fn internal_path(url: &str) -> String {
    let rest = url.strip_prefix(INTERNAL).or_else(|| url.strip_prefix("rb://")).or_else(|| url.strip_prefix("brust://")).unwrap_or("");
    rest.split(['?', '#']).next().unwrap_or("").trim_end_matches('/').to_string()
}

fn display_url(url: &str) -> String {
    if is_newtab(url) {
        String::new()
    } else if is_internal(url) {
        format!("brust://{}", internal_path(url))
    } else {
        url.to_string()
    }
}

fn looks_like_url(t: &str) -> bool {
    let lower = t.to_ascii_lowercase();
    if ["http://", "https://", "file:", "about:", "edge:", "data:", "view-source:", "rb://", "brust://"].iter().any(|p| lower.starts_with(p)) {
        return true;
    }
    !t.contains(' ')
        && (lower.starts_with("localhost")
            || t.split('/').next().map(|h| {
                let h = h.split(':').next().unwrap_or(h);
                h.contains('.') && h.rsplit('.').next().map(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphanumeric())).unwrap_or(false)
            }).unwrap_or(false))
}

fn to_url(store: &Store, input: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return NEWTAB.to_string();
    }
    let lower = t.to_ascii_lowercase();
    if let Some(p) = lower.strip_prefix("rb://").or_else(|| lower.strip_prefix("brust://")) {
        return format!("{}{}", INTERNAL, p);
    }
    if ["http://", "https://", "file:", "about:", "edge:", "data:", "view-source:"].iter().any(|p| lower.starts_with(p)) {
        return t.to_string();
    }
    let p = std::path::Path::new(t);
    if p.is_absolute() && p.exists() {
        return format!("file:///{}", t.replace('\\', "/"));
    }
    if looks_like_url(t) {
        let scheme = if lower.starts_with("localhost") || lower.starts_with("127.") || lower.starts_with("192.168.") { "http" } else { "https" };
        return format!("{}://{}", scheme, t);
    }
    store.search_url(t)
}

fn script_json(v: &Value) -> String {
    v.to_string().replace("</", "<\\/").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

fn unbase64(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        } as u32;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

fn tracking_level(s: &str) -> COREWEBVIEW2_TRACKING_PREVENTION_LEVEL {
    match s {
        "basic" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BASIC,
        "balanced" => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_BALANCED,
        _ => COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
    }
}

fn core_of(v: &WebView) -> Option<ICoreWebView2> {
    unsafe { v.controller().CoreWebView2().ok() }
}

fn theme_css(store: &Store) -> String {
    ui::css_vars(ui::theme(&store.s("theme")), &store.s("accent")) + &look::font_vars(store)
}

fn font_file(name: &str) -> Option<(&'static str, Vec<u8>)> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return None;
    }
    let mime = match name.rsplit('.').next().map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        _ => return None,
    };
    std::fs::read(look::fonts_dir(&sys::data_dir()).join(name)).ok().map(|b| (mime, b))
}

fn tiles(store: &Store) -> Vec<(String, String)> {
    const DEFAULTS: &[(&str, &str)] = &[
        ("youtube.com", "https://www.youtube.com/"),
        ("discord.com", "https://discord.com/app"),
        ("github.com", "https://github.com/"),
        ("reddit.com", "https://www.reddit.com/"),
        ("twitch.tv", "https://www.twitch.tv/"),
        ("open.spotify.com", "https://open.spotify.com/"),
        ("roblox.com", "https://www.roblox.com/home"),
        ("wikipedia.org", "https://www.wikipedia.org/"),
    ];
    let mut v: Vec<(&String, &store::Site)> = store.sites.iter().filter(|(_, s)| s.count > 0).collect();
    v.sort_by(|a, b| b.1.count.cmp(&a.1.count).then(a.0.cmp(b.0)));
    let mut out: Vec<(String, String)> = v.into_iter().take(8).map(|(h, s)| (h.clone(), s.url.clone())).collect();
    for (h, u) in DEFAULTS {
        if out.len() >= 8 {
            break;
        }
        if !store.sites.contains_key(*h) && !out.iter().any(|(x, _)| x == h) {
            out.push((h.to_string(), u.to_string()));
        }
    }
    out
}

fn core_store_logo_color(c: &(String, bool)) -> String {
    let v = c.0.trim().to_string();
    let ok = v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|x| x.is_ascii_hexdigit());
    let v = if ok { v } else { "#ffffff".into() };
    if c.1 && v.eq_ignore_ascii_case("#ffffff") {
        "#1c1b22".into()
    } else {
        v
    }
}

fn recent(store: &Store) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for h in store.history.iter().rev() {
        let host = host_of(&h.url);
        if host.is_empty() || host == "rb.app" || host == "rb.localhost" || h.title.is_empty() || !seen.insert(host.clone()) {
            continue;
        }
        let fav = store.favs.get(&host).cloned().unwrap_or_else(|| format!("https://{}/favicon.ico", host));
        out.push(json!([h.title, h.url, host, fav]));
        if out.len() >= 4 {
            break;
        }
    }
    out
}

fn page(tpl: &str, store: &Store, logo: &str, data: Value) -> Vec<u8> {
    tpl.replace("%BASE%", &format!("{}{}", pages::BASE_CSS, look::internal_css(store)))
        .replace("%THEME%", &theme_css(store))
        .replace("%LOGO%", logo)
        .replace("%DATA%", &script_json(&data))
        .into_bytes()
}

fn static_page(path: &str, html: &'static str) -> Response<Cow<'static, [u8]>> {
    if let Some((mime, body)) = path.trim_start_matches('/').strip_prefix("font/").and_then(font_file) {
        return Response::builder().status(200).header(CONTENT_TYPE, mime).body(Cow::Owned(body)).unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])));
    }
    let clean = path.trim_start_matches('/').split(['?', '#']).next().unwrap_or("");
    if let Some(id) = clean.strip_prefix("thumb/").and_then(|v| v.parse::<u32>().ok()) {
        let body = std::fs::read(sys::data_dir().join("thumbs").join(format!("{}.jpg", id))).unwrap_or_default();
        return Response::builder()
            .status(if body.is_empty() { 404 } else { 200 })
            .header(CONTENT_TYPE, "image/jpeg")
            .header("Cache-Control", "no-store")
            .body(Cow::Owned(body))
            .unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])));
    }
    if let Some(host) = clean.strip_prefix("fav/") {
        let ok = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
        let body = if ok { std::fs::read(sys::data_dir().join("favs").join(format!("{}.png", host))).unwrap_or_default() } else { Vec::new() };
        return Response::builder()
            .status(if body.is_empty() { 404 } else { 200 })
            .header(CONTENT_TYPE, "image/png")
            .body(Cow::Owned(body))
            .unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])));
    }
    let ok = path.trim_matches('/') == "toolbar" || path.trim_matches('/') == "popup";
    Response::builder()
        .status(if ok { 200 } else { 404 })
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .header("Cache-Control", "no-store")
        .body(Cow::Borrowed(if ok { html.as_bytes() } else { &b""[..] }))
        .unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])))
}

fn serve(core: &Core, path: &str, private: bool) -> (u16, &'static str, Vec<u8>) {
    let Ok(store) = core.store.try_borrow() else { return (503, "text/plain", b"busy".to_vec()) };
    let path = path.trim_start_matches('/').split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
    let html = "text/html; charset=utf-8";
    match path {
        "" | "newtab" => {
            let top: Vec<Value> = tiles(&store).into_iter().map(|(h, u)| json!([h, u])).collect();
            let b = core.blocker.borrow();
            let wrapped = {
                let (y, m, _, _) = stats::today();
                if m == 12 && store.cfg["wrappedSeen"].as_i64() != Some(y) { json!(y) } else { Value::Null }
            };
            let data = json!({
                "newtab": store.cfg["newtab"],
                "top": top,
                "engine": store.search_name(),
                "search": store.search_tpl(),
                "engineId": store.s("search"),
                "engines": store::ENGINES.iter().map(|e| json!([e.0, e.1, e.2, store::search_with(e.0, "QQQ").replace("QQQ", "%s")])).collect::<Vec<_>>(),
                "logo": core.logo,
                "today": store::now() / 86400,
                "private": private,
                "stats": {"on": b.enabled, "version": b.version},
                "recent": recent(&store),
                "favs": store.favs,
                "ach": core.stats.try_borrow().map(|s| s.json()).unwrap_or(Value::Null),
                "wrapped": wrapped,
                "vpn": {"mode": store.s("vpn"), "state": core.vpn.borrow().0, "cc": vpn::COUNTRIES.iter().find(|c| c.0 == store.s("country")).map(|c| c.1).unwrap_or("Fastest")},
            });
            (200, html, page(pages::NEWTAB, &store, &core.logo, data))
        }
        "settings" => {
            let mut cfg = serde_json::Map::new();
            for k in SETTING_KEYS.iter().copied().chain(["allow"]) {
                cfg.insert(k.to_string(), store.cfg[k].clone());
            }
            let themes: Vec<Value> = ui::THEMES.iter().map(|t| json!({"id": t.id, "name": t.name, "bg": t.bg, "tab": t.tab, "fg": t.fg})).collect();
            let b = core.blocker.borrow();
            let updated = std::fs::metadata(store.dir.join("blocklist.txt"))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|e| {
                    let d = e.as_secs() / 86400;
                    if d == 0 { "today".to_string() } else if d == 1 { "yesterday".to_string() } else { format!("{} days ago", d) }
                })
                .unwrap_or_default();
            let v = core.vpn.borrow();
            let countries: Vec<Value> = vpn::COUNTRIES.iter().map(|(c, n)| json!([c, n])).collect();
            let data = json!({
                "cfg": cfg,
                "themes": themes,
                "blocker": {"version": b.version, "ready": !b.ext_id.is_empty(), "updated": updated},
                "vpn": {"state": v.0, "pct": v.1, "msg": v.2},
                "countries": countries,
                "version": env!("CARGO_PKG_VERSION"),
                "sources": import::sources().into_iter().map(|(n, _)| json!([n.clone(), import::is_chromium(&n)])).collect::<Vec<_>>(),
                "lastImport": std::fs::read_to_string(store.dir.join("last-import.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null),
                "engines": store::ENGINES.iter().take(6).map(|e| json!([e.0, e.1])).collect::<Vec<_>>(),
                "engine": engine_version(),
                "logo": core.logo,
                "fonts": look::system_fonts(),
                "imported": look::imported(&store.dir).into_iter().map(|(n, _)| n).collect::<Vec<_>>(),
                "hasCursor": store.dir.join("cursor.png").exists(),
                "permKinds": perms::KINDS.iter().map(|k| json!([k.0, k.1, k.2, perms::default_for(k.0)])).collect::<Vec<_>>(),
            });
            (200, html, page(pages::SETTINGS, &store, &core.logo, data))
        }
        "history" => {
            let items: Vec<Value> = store.history.iter().rev().take(5000).map(|h| json!([h.url, h.title, h.t])).collect();
            (200, html, page(pages::HISTORY, &store, &core.logo, json!({"items": items})))
        }
        "bookmarks" => {
            let items: Vec<Value> = store.bookmarks.iter().map(|b| json!({"t": b.title, "u": b.url})).collect();
            (200, html, page(pages::BOOKMARKS, &store, &core.logo, json!({"items": items})))
        }
        "achievements" => {
            let s = core.stats.try_borrow().map(|s| s.json()).unwrap_or(Value::Null);
            (200, html, page(pages::ACHIEVEMENTS, &store, &core.logo, json!({"ach": s, "sites": store.sites.len()})))
        }
        "warn" => (200, html, page(pages::WARN, &store, &core.logo, json!({}))),
        "wrapped" => {
            let (y, _, _, _) = stats::today();
            let w = core.stats.try_borrow().map(|s| s.year_json(y)).unwrap_or(Value::Null);
            (200, html, page(pages::WRAPPED, &store, &core.logo, json!({"w": w, "logo": core.logo})))
        }
        p if p.starts_with("font/") => match font_file(&p[5..]) {
            Some((mime, b)) => (200, mime, b),
            None => (404, "text/plain", Vec::new()),
        },
        p if p.starts_with("fav/") => {
            let host = &p[4..];
            if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
                return (404, "text/plain", Vec::new());
            }
            match std::fs::read(store.dir.join("favs").join(format!("{}.png", host))) {
                Ok(b) => (200, "image/png", b),
                Err(_) => (404, "text/plain", Vec::new()),
            }
        }
        "bg.jpg" | "daily.jpg" => match std::fs::read(store.dir.join(path)) {
            Ok(b) => (200, "image/jpeg", b),
            Err(_) => (404, "text/plain", Vec::new()),
        },
        _ => (404, html, b"<!doctype html><body style='font:16px Segoe UI;background:#111;color:#ddd;padding:40px'>Page not found".to_vec()),
    }
}

fn engine_version() -> String {
    let mut p = PWSTR::null();
    unsafe {
        if webview2_com::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString(None, &mut p).is_ok() {
            return take_pwstr(p);
        }
    }
    String::new()
}

fn fetch_daily(dir: PathBuf, proxy: EventLoopProxy<Ev>) {
    let file = dir.join("daily.jpg");
    let today = store::now() / 86400;
    let fresh = std::fs::metadata(&file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() / 86400 == today)
        .unwrap_or(false);
    if fresh {
        return;
    }
    std::thread::spawn(move || {
        use std::os::windows::process::CommandExt;
        let run = |args: &[&str]| {
            std::process::Command::new("curl.exe").args(["-sSLf", "--max-time", "40"]).args(args).creation_flags(0x0800_0000).output().ok().filter(|o| o.status.success()).map(|o| o.stdout)
        };
        let Some(meta) = run(&["https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=1&mkt=en-US"]) else { return };
        let Ok(v) = serde_json::from_slice::<Value>(&meta) else { return };
        let Some(base) = v["images"][0]["urlbase"].as_str() else { return };
        let url = format!("https://www.bing.com{}_1920x1080.jpg", base);
        let tmp = dir.join("daily.download");
        let t = tmp.to_string_lossy().to_string();
        if run(&["-o", &t, &url]).is_some() && std::fs::rename(&tmp, &file).is_ok() {
            let _ = proxy.send_event(Ev::Daily);
        }
    });
}

impl App {
    fn store(&self) -> std::cell::RefMut<'_, Store> {
        self.core.store.borrow_mut()
    }

    fn scale(&self) -> f64 {
        self.window.scale_factor()
    }

    fn logical(&self) -> (f64, f64) {
        let s = self.window.inner_size().to_logical::<f64>(self.scale());
        (s.width, s.height)
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { position: LogicalPosition::new(x, y).into(), size: WebSize::new(w.max(1.0), h.max(1.0)).into() }
    }

    fn top_h(&self) -> f64 {
        BAR_H + if self.core.store.borrow().b("bookmarksBar") { BM_H } else { 0.0 }
    }

    fn content_box(&self) -> (f64, f64, f64, f64) {
        let (w, h) = self.logical();
        if self.fullscreen {
            return (0.0, 0.0, w, h);
        }
        let m = if self.window.is_maximized() { 0.0 } else { EDGE };
        let top = self.top_h();
        (m, top, w - m * 2.0, h - top - m)
    }

    fn content_rect(&self) -> Rect {
        let (x, y, w, h) = self.content_box();
        Self::rect(x, y, w, h)
    }

    fn split_live(&self) -> Option<(u32, u32)> {
        let (a, b) = self.split?;
        let cur = self.cur()?.id;
        ((cur == a || cur == b) && !self.fullscreen).then_some((a, b))
    }

    fn split_rects(&self) -> (Rect, Rect, f64) {
        let (x, y, w, h) = self.content_box();
        let lw = ((w - SPLIT_GAP) * self.split_ratio).round();
        (Self::rect(x, y, lw, h), Self::rect(x + lw + SPLIT_GAP, y, w - lw - SPLIT_GAP, h), x + lw)
    }

    fn layout(&self) {
        let (w, _) = self.logical();
        let _ = self.bar.set_visible(!self.fullscreen);
        let _ = self.bar.set_bounds(Self::rect(0.0, 0.0, w, self.top_h()));
        if let Some((a, b)) = self.split_live() {
            let (ra, rb, _) = self.split_rects();
            for t in &self.tabs {
                if let Some(v) = t.view.as_ref() {
                    if t.id == a {
                        let _ = v.set_bounds(ra);
                    } else if t.id == b {
                        let _ = v.set_bounds(rb);
                    }
                }
            }
        } else if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
            let _ = v.set_bounds(self.content_rect());
        }
    }

    fn min_check(&mut self) {
        let m = self.window.is_minimized();
        if m == self.was_min {
            return;
        }
        self.was_min = m;
        let cur = self.cur().map(|t| t.id);
        let pair = self.split_live();
        for t in &self.tabs {
            let shown = Some(t.id) == cur || pair.map(|(a, b)| t.id == a || t.id == b).unwrap_or(false);
            if let (true, Some(v)) = (shown, t.view.as_ref()) {
                let _ = v.set_visible(!m);
                let _ = v.set_memory_usage_level(if m { MemoryUsageLevel::Low } else { MemoryUsageLevel::Normal });
            }
        }
        if !m {
            self.layout();
        }
    }

    fn cur(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    fn cur_core(&self) -> Option<ICoreWebView2> {
        self.cur().and_then(|t| t.view.as_ref()).and_then(core_of)
    }

    fn build_view(&mut self, id: u32, url: &str, private: bool, shield: Rc<TabShield>) -> Option<WebView> {
        let (p1, p2, p3, p4) = (self.proxy.clone(), self.proxy.clone(), self.proxy.clone(), self.proxy.clone());
        let core = self.core.clone();
        let nav_shield = shield.clone();
        let flags = {
            let store = self.core.store.borrow();
            let b = self.core.blocker.borrow();
            adblock::page_flags(store.b("cosmetic") && b.enabled, store.b("youtube") && b.enabled, &b.allow)
        };
        let (gpc, fp, https, strip, extra) = {
            let s = self.core.store.borrow();
            let mut extra = String::from(ui::MEDIA);
            let ck = s.s("cookieBanners");
            if ck == "reject" || ck == "accept" {
                extra.push_str(&format!("\nwindow.__rbck='{}';\n{}", ck, ui::COOKIES));
            }
            if s.b("clipGuard") {
                extra.push('\n');
                extra.push_str(ui::CLIPGUARD);
            }
            if s.b("breachCheck") && !private {
                extra.push('\n');
                extra.push_str(ui::PWCHECK);
            }
            extra.push('\n');
            extra.push_str(&look::web_script(&s));
            (s.b("gpc"), s.b("fingerprint"), s.b("httpsOnly"), s.b("stripTracking"), extra)
        };
        let script = format!("{}\n{}\n{}\n{}\n{}", flags, if gpc { ui::GPC } else { "" }, if fp { ui::FINGERPRINT } else { "" }, ui::PAGE, extra);
        let proto_shield = shield.clone();
        let look_core = self.core.clone();
        let p6 = self.proxy.clone();
        let p5 = self.proxy.clone();
        let exempt = self.core.https_exempt.clone();
        let upg = self.core.upgraded.clone();
        let dark_bg = ui::hex_rgba(ui::theme(&self.core.store.borrow().s("theme")).bg);
        let rect = self.content_rect();
        let built = WebViewBuilder::with_web_context(&mut self.ctx)
            .with_additional_browser_args(&self.args)
            .with_browser_extensions_enabled(true)
            .with_incognito(private)
            .with_theme(Theme::Dark)
            .with_background_color(if is_internal(url) { dark_bg } else { WHITE })
            .with_bounds(rect)
            .with_url(url)
            .with_initialization_script(&script)
            .with_custom_protocol("rb".into(), move |_, req: Request<Vec<u8>>| {
                let host = req.uri().host().unwrap_or("");
                let top = proto_shield.main_host.borrow().clone();
                let internal_top = top.is_empty() || top == "rb.localhost" || top == "localhost" || top == "app";
                let path = req.uri().path();
                let font = path.starts_with("/font/");
                let (code, mime, body) = if (host == "localhost" || host == "rb.localhost" || host == "app") && (internal_top || font) { serve(&core, path, private) } else { (404, "text/plain", Vec::new()) };
                Response::builder()
                    .status(code)
                    .header(CONTENT_TYPE, mime)
                    .header("Access-Control-Allow-Origin", if font { "*" } else { "null" })
                    .header("Cache-Control", "no-store")
                    .header("X-Frame-Options", "DENY")
                    .body(Cow::Owned(body))
                    .unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])))
            })
            .with_navigation_handler(move |u| {
                let clean = privacy::clean(&u, strip, https, &exempt.borrow());
                if clean != u {
                    if clean.starts_with("https://") && u.get(..7).map(|s| s.eq_ignore_ascii_case("http://")).unwrap_or(false) {
                        upg.borrow_mut().insert(host_of(&clean));
                    }
                    let _ = p5.send_event(Ev::Redirect(id, clean));
                    return false;
                }
                let h = host_of(&u);
                if !h.is_empty() && (u.starts_with("https://") || u.starts_with("http://")) && h != "rb.localhost" && h != "localhost" {
                    if let Ok(s) = look_core.store.try_borrow() {
                        if s.b("lookalike") && !look_core.look_ok.borrow().contains(&guard::registrable(&h)) {
                            let known: Vec<String> = s.sites.iter().filter(|(_, v)| v.count >= 3).map(|(k, _)| guard::registrable(k)).collect();
                            if let Some(like) = guard::lookalike(&h, &known) {
                                if !known.contains(&guard::registrable(&h)) {
                                    let warn = format!("{}warn?u={}&like={}", INTERNAL, privacy::encode(&u), privacy::encode(&like));
                                    let _ = p6.send_event(Ev::Redirect(id, warn));
                                    return false;
                                }
                            }
                        }
                    }
                }
                *nav_shield.main_host.borrow_mut() = h;
                nav_shield.blocked.set(0);
                true
            })
            .with_document_title_changed_handler(move |t| {
                let _ = p1.send_event(Ev::Title(id, t));
            })
            .with_on_page_load_handler(move |ev, url| {
                let _ = p2.send_event(Ev::Load(id, matches!(ev, PageLoadEvent::Started), url));
            })
            .with_new_window_req_handler(move |url| {
                if auth_popup(&url) {
                    return true;
                }
                let _ = p3.send_event(Ev::NewWindow(url, private));
                false
            })
            .build_as_child(&self.window);
        let view = built.ok()?;
        if let Some(c) = core_of(&view) {
            unsafe {
                let mut token = EventRegistrationToken::default();
                let _ = c.add_WebMessageReceived(
                    &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                        let Some(args) = args else { return Ok(()) };
                        let mut s = PWSTR::null();
                        let src = if args.Source(&mut s).is_ok() { take_pwstr(s) } else { String::new() };
                        let mut m = PWSTR::null();
                        if args.TryGetWebMessageAsString(&mut m).is_err() {
                            return Ok(());
                        }
                        let body = take_pwstr(m);
                        let _ = p4.send_event(Ev::Page(id, body, ipc_trusted(&src)));
                        Ok(())
                    })),
                    &mut token,
                );
                if let Ok(rx) = c.GetDevToolsProtocolEventReceiver(windows::core::w!("Network.loadingFailed")) {
                    let (cnt, all) = (shield.clone(), self.core.ads.clone());
                    let _ = rx.add_DevToolsProtocolEventReceived(
                        &webview2_com::DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |_, a| {
                            if let Some(a) = a {
                                let mut p = PWSTR::null();
                                if a.ParameterObjectAsJson(&mut p).is_ok() && take_pwstr(p).contains("BLOCKED_BY_CLIENT") {
                                    cnt.blocked.set(cnt.blocked.get() + 1);
                                    all.set(all.get() + 1);
                                }
                            }
                            Ok(())
                        })),
                        &mut token,
                    );
                    let _ = c.CallDevToolsProtocolMethod(windows::core::w!("Network.enable"), windows::core::w!("{\"maxTotalBufferSize\":65536,\"maxResourceBufferSize\":8192}"), None);
                }
                if let Ok(ctrl) = view.controller().cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller>() {
                    let p = self.proxy.clone();
                    let _ = ctrl.add_GotFocus(
                        &webview2_com::FocusChangedEventHandler::create(Box::new(move |_, _| {
                            let _ = p.send_event(Ev::Focus(id));
                            Ok(())
                        })),
                        &mut token,
                    );
                }
                downloads::hook(&c, self.proxy.clone(), self.dl_ops.clone(), private);
                {
                    let pc = self.core.clone();
                    let decide: Rc<dyn Fn(&str, &str) -> &'static str> =
                        Rc::new(move |o: &str, k: &str| pc.store.try_borrow().map(|s| perms::decision(&s.cfg, o, k)).unwrap_or("ask"));
                    perms::hook(&c, id, decide, self.proxy.clone(), private);
                    perms::reset_profile(&c, private);
                }
                let p = self.proxy.clone();
                let _ = c.add_HistoryChanged(
                    &HistoryChangedEventHandler::create(Box::new(move |s, _| {
                        if let Some(s) = s {
                            let (mut b, mut f) = (BOOL(0), BOOL(0));
                            let _ = s.CanGoBack(&mut b);
                            let _ = s.CanGoForward(&mut f);
                            let _ = p.send_event(Ev::Hist(id, b.as_bool(), f.as_bool()));
                        }
                        Ok(())
                    })),
                    &mut token,
                );
                {
                    let p = self.proxy.clone();
                    let up = self.core.upgraded.clone();
                    let _ = c.add_NavigationCompleted(
                        &webview2_com::NavigationCompletedEventHandler::create(Box::new(move |s, a| {
                            if let (Some(s), Some(a)) = (s, a) {
                                let mut ok = BOOL(0);
                                let _ = a.IsSuccess(&mut ok);
                                let mut u = PWSTR::null();
                                let url = if s.Source(&mut u).is_ok() { take_pwstr(u) } else { String::new() };
                                let h = host_of(&url);
                                if ok.as_bool() {
                                    if !h.is_empty() {
                                        up.borrow_mut().remove(&h);
                                    }
                                } else {
                                    let mut st = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_ERROR_STATUS::default();
                                    let _ = a.WebErrorStatus(&mut st);
                                    if st != webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED && url.starts_with("https://") && up.borrow_mut().remove(&h) {
                                        let _ = p.send_event(Ev::HttpsFallback(id, url));
                                    }
                                }
                            }
                            Ok(())
                        })),
                        &mut token,
                    );
                }
                if let Ok(c15) = c.cast::<ICoreWebView2_15>() {
                    let p = self.proxy.clone();
                    let _ = c15.add_FaviconChanged(
                        &FaviconChangedEventHandler::create(Box::new(move |s, _| {
                            if let Some(s) = s.and_then(|s| s.cast::<ICoreWebView2_15>().ok()) {
                                let mut u = PWSTR::null();
                                if s.FaviconUri(&mut u).is_ok() {
                                    let _ = p.send_event(Ev::Fav(id, take_pwstr(u)));
                                }
                                let p2 = p.clone();
                                let _ = s.GetFavicon(
                                    webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG,
                                    &webview2_com::GetFaviconCompletedHandler::create(Box::new(move |_hr, stream| {
                                        if let Some(st) = stream {
                                            let mut out = Vec::new();
                                            let mut buf = [0u8; 8192];
                                            loop {
                                                let mut n = 0u32;
                                                let hr = st.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut n));
                                                if hr.is_err() || n == 0 || out.len() > 200_000 {
                                                    break;
                                                }
                                                out.extend_from_slice(&buf[..n as usize]);
                                            }
                                            if out.len() > 8 {
                                                let _ = p2.send_event(Ev::FavPng(id, out));
                                            }
                                        }
                                        Ok(())
                                    })),
                                );
                            }
                            Ok(())
                        })),
                        &mut token,
                    );
                }
                if let Ok(c8) = c.cast::<ICoreWebView2_8>() {
                    let p = self.proxy.clone();
                    let _ = c8.add_IsDocumentPlayingAudioChanged(
                        &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |s, _| {
                            if let Some(s) = s.and_then(|s| s.cast::<ICoreWebView2_8>().ok()) {
                                let mut b = BOOL(0);
                                let _ = s.IsDocumentPlayingAudio(&mut b);
                                let _ = p.send_event(Ev::Audio(id, b.as_bool()));
                            }
                            Ok(())
                        })),
                        &mut token,
                    );
                }
            }
            self.apply_tracking_with(&c);
            self.apply_identity(&c);
        }
        Some(view)
    }

    fn apply_identity(&self, c: &ICoreWebView2) {
        let id = self.core.store.borrow().s("identity");
        if id.is_empty() || id == "default" {
            return;
        }
        unsafe {
            let Ok(s) = c.Settings().and_then(|s| s.cast::<ICoreWebView2Settings2>()) else { return };
            let mut p = PWSTR::null();
            if s.UserAgent(&mut p).is_err() {
                return;
            }
            let cur = take_pwstr(p);
            let chrome_ver = cur.split("Chrome/").nth(1).and_then(|v| v.split(' ').next()).unwrap_or("140.0.0.0").to_string();
            let ua = match id.as_str() {
                "chrome" => cur.split(" Edg/").next().unwrap_or(&cur).to_string(),
                "firefox" => "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:146.0) Gecko/20100101 Firefox/146.0".to_string(),
                "safari" => "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Safari/605.1.15".to_string(),
                "mobile" => format!("Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{} Mobile Safari/537.36", chrome_ver),
                _ => return,
            };
            let w = sys::wide(&ua);
            let _ = s.SetUserAgent(windows::core::PCWSTR(w.as_ptr()));
        }
    }

    fn check_ip(&self) {
        let store = self.core.store.borrow();
        let mode = store.s("vpn");
        let custom = store.s("proxy");
        drop(store);
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            use std::os::windows::process::CommandExt;
            let mut base: Vec<String> = vec!["-s".into(), "--max-time".into(), "30".into()];
            if mode == "tor" {
                base.push("--socks5-hostname".into());
                base.push(format!("127.0.0.1:{}", vpn::SOCKS_PORT));
            } else if mode == "proxy" && !custom.is_empty() {
                base.push("--proxy".into());
                base.push(custom.replace("socks5://", "socks5h://"));
            }
            let get = |url: &str, via: bool| {
                let mut c = std::process::Command::new("curl.exe");
                if via {
                    c.args(&base);
                } else {
                    c.args(["-s", "--max-time", "15"]);
                }
                c.arg(url).creation_flags(0x0800_0000).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            };
            let ip = get("https://api.ipify.org", true).map(|s| s.trim().to_string()).filter(|s| s.parse::<std::net::IpAddr>().is_ok());
            let text = match ip {
                Some(ip) => {
                    let place = get(&format!("http://ip-api.com/json/{}?fields=country,city", ip), false)
                        .and_then(|j| serde_json::from_str::<Value>(&j).ok())
                        .map(|v| {
                            let city = v["city"].as_str().unwrap_or("");
                            let country = v["country"].as_str().unwrap_or("");
                            if city.is_empty() { country.to_string() } else { format!("{}, {}", city, country) }
                        })
                        .unwrap_or_default();
                    if place.is_empty() { ip } else { format!("{} · {}", ip, place) }
                }
                None => "Could not check".into(),
            };
            let _ = p.send_event(Ev::IpInfo(text));
        });
    }

    fn start_import(&mut self, which: Option<&str>) {
        self.start_import_only(which, None);
    }

    fn start_import_only(&mut self, which: Option<&str>, site: Option<String>) {
        let found = import::sources();
        let pick = match which {
            Some(w) => found.into_iter().find(|(n, _)| n == w),
            None => found.into_iter().next(),
        };
        let Some((name, profile)) = pick else {
            self.toast("No LibreWolf or Firefox profile found");
            return;
        };
        self.toast(&format!("Importing from {}...", name));
        let data = self.core.store.borrow().dir.clone();
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let mut r = import::run(&name, &profile, &data);
            if let Some(site) = site {
                let site = site.trim().trim_start_matches('.').to_ascii_lowercase();
                r.cookies.retain(|c| {
                    let h = c.host.trim_start_matches('.').to_ascii_lowercase();
                    h == site || h.ends_with(&format!(".{}", site))
                });
                r.history.clear();
                r.sites.clear();
                r.bookmarks.clear();
                r.passwords = 0;
            }
            let _ = p.send_event(Ev::Imported(Box::new(r)));
        });
    }

    fn finish_import(&mut self, imp: import::Imported) {
        let list: Vec<Value> = imp
            .cookies
            .iter()
            .filter(|c| !c.name.is_empty() && !c.host.is_empty())
            .map(|c| {
                let path = if c.path.is_empty() { "/".to_string() } else { c.path.clone() };
                let same = match c.same_site {
                    0 if c.secure => "None",
                    2 => "Strict",
                    _ => "Lax",
                };
                let mut o = json!({
                    "name": c.name,
                    "value": c.value,
                    "path": path,
                    "secure": c.secure || c.name.starts_with("__Secure-") || c.name.starts_with("__Host-"),
                    "httpOnly": c.http_only,
                    "sameSite": same,
                    "expires": c.expires,
                });
                if c.host.starts_with('.') && !c.name.starts_with("__Host-") {
                    o["domain"] = json!(c.host);
                } else {
                    let host = c.host.trim_start_matches('.');
                    let scheme = if c.secure || c.name.starts_with("__") { "https" } else { "http" };
                    o["url"] = json!(format!("{}://{}{}", scheme, host, if c.name.starts_with("__Host-") { "/" } else { &path }));
                }
                o
            })
            .collect();
        let bm = self.store().merge_import(&imp.history, &imp.sites, &imp.bookmarks);
        let meta = json!({"history": imp.history.len(), "bookmarks": bm, "passwords": imp.passwords, "source": imp.source, "error": imp.error, "notes": imp.notes, "found": list.len()});
        let Some(core) = core_of(&self.bar).filter(|_| !list.is_empty()) else {
            let n = list.len();
            self.import_report(meta, 0, n);
            return;
        };
        let tally = Rc::new(Cell::new((0usize, 0usize, 0usize)));
        let finish = {
            let (t, p) = (tally.clone(), self.proxy.clone());
            Rc::new(move |ok: usize, bad: usize| {
                let (a, f, n) = t.get();
                let n = n.saturating_sub(1);
                t.set((a + ok, f + bad, n));
                if n == 0 {
                    let _ = p.send_event(Ev::ImportDone(Box::new(meta.clone()), a + ok, f + bad));
                }
            })
        };
        let chunks: Vec<Vec<Value>> = list.chunks(100).map(|c| c.to_vec()).collect();
        tally.set((0, 0, chunks.len()));
        for chunk in chunks {
            let params = sys::wide(&json!({ "cookies": chunk }).to_string());
            let size = chunk.len();
            let (c2, fin, tl) = (core.clone(), finish.clone(), tally.clone());
            let handler = webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |hr, _| {
                if hr.is_ok() {
                    fin(chunk.len(), 0);
                    return Ok(());
                }
                let (a, f, n) = tl.get();
                tl.set((a, f, n + chunk.len()));
                fin(0, 0);
                for one in chunk {
                    let w = sys::wide(&one.to_string());
                    let f2 = fin.clone();
                    let h = webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |hr, res| {
                        let ok = hr.is_ok() && !res.contains("\"success\":false");
                        if ok { f2(1, 0) } else { f2(0, 1) }
                        Ok(())
                    }));
                    unsafe {
                        if c2.CallDevToolsProtocolMethod(windows::core::w!("Network.setCookie"), windows::core::PCWSTR(w.as_ptr()), &h).is_err() {
                            fin(0, 1);
                        }
                    }
                }
                Ok(())
            }));
            unsafe {
                if core.CallDevToolsProtocolMethod(windows::core::w!("Network.setCookies"), windows::core::PCWSTR(params.as_ptr()), &handler).is_err() {
                    finish(0, size);
                }
            }
        }
    }

    fn import_report(&mut self, meta: Value, added: usize, failed: usize) {
        let mut detail = meta;
        detail["cookies"] = json!(added);
        detail["failed"] = json!(failed);
        let source = detail["source"].as_str().unwrap_or("").to_string();
        let history = detail["history"].as_u64().unwrap_or(0);
        let bm = detail["bookmarks"].as_u64().unwrap_or(0);
        let pw = detail["passwords"].as_u64().unwrap_or(0);
        let mut parts = vec![format!("{} sign-in cookie{}", added, if added == 1 { "" } else { "s" }), format!("{} history entr{}", history, if history == 1 { "y" } else { "ies" })];
        if bm > 0 {
            parts.push(format!("{} bookmark{}", bm, if bm == 1 { "" } else { "s" }));
        }
        let mut msg = format!("Imported from {}: {}", source, parts.join(", "));
        if failed > 0 {
            msg.push_str(&format!(". {} cookie{} could not be saved", failed, if failed == 1 { "" } else { "s" }));
        }
        if pw > 0 {
            msg.push_str(&format!(". {} saved password{} found but not imported", pw, if pw == 1 { " was" } else { "s were" }));
        }
        let err = detail["error"].as_str().unwrap_or("").to_string();
        if !err.is_empty() {
            msg.push_str(&format!(". Problem: {}", err));
        } else if let Some(n) = detail["notes"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()) {
            msg.push_str(&format!(". {}", n));
        }
        if added == 0 && history == 0 && bm == 0 && err.is_empty() && detail["notes"].as_array().map(|a| a.is_empty()).unwrap_or(true) {
            msg = format!("Nothing to import from {}: it has no saved sign-ins, history or bookmarks", source);
        }
        let _ = std::fs::write(self.core.store.borrow().dir.join("last-import.json"), detail.to_string());
        self.toast(&msg);
        for t in &self.tabs {
            if let Some(v) = t.view.as_ref() {
                if internal_path(&t.url) == "settings" {
                    let _ = v.evaluate_script(&format!("typeof imported==='function'&&imported({})", detail));
                } else if !is_internal(&t.url) && added > 0 {
                    if let Some(c) = core_of(v) {
                        unsafe {
                            let _ = c.Reload();
                        }
                    }
                }
            }
        }
        self.sync();
    }

    fn apply_tracking_with(&self, c: &ICoreWebView2) {
        let level = tracking_level(&self.core.store.borrow().s("tracking"));
        unsafe {
            if let Ok(p) = c.cast::<ICoreWebView2_13>().and_then(|c| c.Profile()) {
                if let Ok(p3) = p.cast::<ICoreWebView2Profile3>() {
                    let _ = p3.SetPreferredTrackingPreventionLevel(level);
                }
            }
        }
    }

    fn sleep_tabs(&mut self) {
        let now = std::time::Instant::now();
        let active = self.cur().map(|t| t.id);
        let mut sleepers = Vec::new();
        for t in &self.tabs {
            let paired = self.split.map(|(a, b)| t.id == a || t.id == b).unwrap_or(false);
            if Some(t.id) == active || t.audio || paired || self.asleep.contains(&t.id) || t.view.is_none() || is_internal(&t.url) {
                continue;
            }
            let idle = self.seen.get(&t.id).map(|s| now.duration_since(*s)).unwrap_or(Duration::from_secs(0));
            if idle >= sleep_after() {
                sleepers.push(t.id);
            }
        }
        self.discard_tabs(now, active);
        for id in sleepers {
            if let Some(v) = self.tabs.iter().find(|t| t.id == id).and_then(|t| t.view.as_ref()) {
                let _ = v.set_memory_usage_level(MemoryUsageLevel::Low);
                if let Some(c3) = core_of(v).and_then(|c| c.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3>().ok()) {
                    unsafe {
                        let _ = c3.TrySuspend(None);
                    }
                }
            }
            self.asleep.insert(id);
        }
    }

    fn discard_tabs(&mut self, now: std::time::Instant, active: Option<u32>) {
        if !self.core.store.borrow().cfg["memorySaver"].as_bool().unwrap_or(true) {
            return;
        }
        let pair = self.split.map(|(a, b)| [a, b]).unwrap_or([0, 0]);
        let mut gone = Vec::new();
        for t in self.tabs.iter_mut() {
            if Some(t.id) == active || t.view.is_none() || t.private || t.audio || pair.contains(&t.id) || !self.asleep.contains(&t.id) {
                continue;
            }
            let idle = self.seen.get(&t.id).map(|s| now.duration_since(*s)).unwrap_or(Duration::from_secs(0));
            if idle >= discard_after() {
                t.view = None;
                t.loading = false;
                gone.push(t.id);
            }
        }
        for id in &gone {
            self.asleep.remove(id);
            perms::drop_tab(*id);
        }
        if !gone.is_empty() {
            dbg(&format!("discarded {} tabs", gone.len()));
            self.sync();
        }
    }

    fn warm_spare(&mut self) {
        if self.spare.is_some() || self.quit {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let shield = Rc::new(TabShield { blocked: Cell::new(0), main_host: RefCell::new(String::new()) });
        if let Some(v) = self.build_view(id, NEWTAB, false, shield.clone()) {
            let _ = v.set_visible(false);
            self.spare = Some((id, v, shield));
        }
    }

    fn schedule_warm(&self) {
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            let _ = p.send_event(Ev::Warm);
        });
    }

    fn new_tab_at(&mut self, url: &str, title: &str, private: bool, at: usize, lazy: bool) -> usize {
        let spare = if !lazy && !private && is_newtab(url) { self.spare.take() } else { None };
        let (id, view, shield) = match spare {
            Some((id, v, s)) => {
                let _ = v.set_bounds(self.content_rect());
                (id, Some(v), s)
            }
            None => {
                let id = self.next_id;
                self.next_id += 1;
                let shield = Rc::new(TabShield { blocked: Cell::new(0), main_host: RefCell::new(host_of(url)) });
                let view = if lazy { None } else { self.build_view(id, url, private, shield.clone()) };
                (id, view, shield)
            }
        };
        let used_spare = view.is_some() && self.spare.is_none() && is_newtab(url) && !private && !lazy;
        let fav = if is_internal(url) {
            self.core.logo.clone()
        } else {
            let host = host_of(url);
            let ok = !private && !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
            match ok.then(|| std::fs::read(self.core.store.borrow().dir.join("favs").join(format!("{}.png", host))).ok()).flatten() {
                Some(png) if png.len() < 60_000 => format!("data:image/png;base64,{}", base64(&png)),
                _ => String::new(),
            }
        };
        let at = at.min(self.tabs.len());
        self.tabs.insert(
            at,
            Tab { id, view, title: title.to_string(), url: url.to_string(), fav, loading: !lazy && !is_internal(url), private, audio: false, muted: false, back: false, fwd: false, video: false, pinned: false, thumb: 0, shield },
        );
        if at <= self.active && self.tabs.len() > 1 && at != self.active {
            self.active += 1;
        }
        if used_spare {
            self.schedule_warm();
        }
        at
    }

    fn new_tab(&mut self, url: &str, private: bool) {
        let at = if self.tabs.is_empty() { 0 } else { self.active + 1 };
        let i = self.new_tab_at(url, "", private, at, false);
        self.select(i);
        self.save_session();
        self.at_least("maxtabs", self.tabs.len() as u64);
    }

    fn ensure_view(&mut self, i: usize) {
        if i >= self.tabs.len() || self.tabs[i].view.is_some() {
            return;
        }
        let (id, url, private, shield) = (self.tabs[i].id, self.tabs[i].url.clone(), self.tabs[i].private, self.tabs[i].shield.clone());
        let v = self.build_view(id, &url, private, shield);
        if let Some(t) = self.tabs.get_mut(i) {
            t.loading = v.is_some() && !is_internal(&url);
            t.view = v;
        }
    }

    fn select(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        self.ensure_view(i);
        self.active = i;
        let tid = self.tabs[i].id;
        if let Some((a, b)) = self.split {
            if tid == a || tid == b {
                let other = if tid == a { b } else { a };
                if let Some(j) = self.tabs.iter().position(|t| t.id == other) {
                    self.ensure_view(j);
                }
            }
        }
        let now = std::time::Instant::now();
        if let Some(prev) = self.mru.last().copied() {
            self.seen.insert(prev, now);
        }
        self.seen.insert(tid, now);
        self.asleep.remove(&tid);
        self.mru.retain(|x| *x != tid);
        self.mru.push(tid);
        if self.mru.len() > 200 {
            self.mru.remove(0);
        }
        let rect = self.content_rect();
        let pair = self.split_live();
        let rects = pair.map(|_| self.split_rects());
        for (k, t) in self.tabs.iter().enumerate() {
            let Some(v) = t.view.as_ref() else { continue };
            let side = match (pair, rects) {
                (Some((a, _)), Some((ra, _, _))) if t.id == a => Some(ra),
                (Some((_, b)), Some((_, rb, _))) if t.id == b => Some(rb),
                _ => None,
            };
            if k == i || side.is_some() {
                let _ = v.set_bounds(side.unwrap_or(rect));
                let _ = v.set_visible(true);
                let _ = v.set_memory_usage_level(MemoryUsageLevel::Normal);
                if k == i {
                    let _ = v.focus();
                }
            } else {
                let _ = v.set_visible(false);
                let _ = v.set_memory_usage_level(MemoryUsageLevel::Low);
            }
        }
        if self.pop_kind == "find" {
            self.pop_hide();
        }
        self.read_zoom();
        self.sync();
        self.schedule_capture(tid, 900);
        if self.pop_kind == "perm" {
            self.pop_hide();
        }
        if perms::pending_for(tid).is_some() {
            self.perm_show();
        }
    }

    fn perm_show(&mut self) {
        let Some(tid) = self.cur().map(|t| t.id) else { return };
        let Some((pid, origin, kind)) = perms::pending_for(tid) else {
            if self.pop_kind == "perm" {
                self.pop_hide();
            }
            return;
        };
        if self.pop_kind == "perm" || self.perm_data.is_some() {
            self.sync();
            return;
        }
        let host = origin.split_once("://").map(|x| x.1.to_string()).unwrap_or(origin.clone());
        let d = json!({"id": pid, "host": host, "l": perms::label(&kind), "i": perms::icon(&kind), "k": kind});
        self.sync();
        let _ = self.bar.evaluate_script("send('panel:perm:'+at('perm'))");
        self.perm_data = Some(d);
    }

    fn perm_answer(&mut self, pid: u64, how: &str) {
        let allow = how != "block";
        let mut done = None;
        for id in perms::same_request(pid) {
            if let Some(p) = perms::answer(id, allow) {
                done = Some(p);
            }
        }
        if let Some(p) = done {
            if how != "once" && !self.tabs.iter().any(|t| t.id == p.tab && t.private) {
                let mut s = self.store();
                let mut all = s.cfg["perms"].as_object().cloned().unwrap_or_default();
                let site = all.entry(p.origin.clone()).or_insert_with(|| json!({}));
                site[p.kind.as_str()] = json!(if allow { "allow" } else { "block" });
                s.set("perms", Value::Object(all));
            }
        }
        self.pop_hide();
        self.sync();
        if self.cur().map(|t| perms::pending_for(t.id).is_some()).unwrap_or(false) {
            self.perm_show();
        }
    }

    fn site_perm_cycle(&mut self, kind: &str) {
        let Some(origin) = self.cur().map(|t| perms::origin_of(&t.url)).filter(|o| !o.is_empty()) else { return };
        let mut s = self.store();
        let mut all = s.cfg["perms"].as_object().cloned().unwrap_or_default();
        let site = all.entry(origin.clone()).or_insert_with(|| json!({}));
        let next = match site[kind].as_str() {
            Some("allow") => Some("block"),
            Some("block") => None,
            _ => Some("allow"),
        };
        if let Some(obj) = site.as_object_mut() {
            match next {
                Some(v) => {
                    obj.insert(kind.to_string(), json!(v));
                }
                None => {
                    obj.remove(kind);
                }
            }
            if obj.is_empty() {
                all.remove(&origin);
            }
        }
        s.set("perms", Value::Object(all));
    }

    fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        perms::drop_tab(self.tabs[i].id);
        let was_active = i == self.active;
        let t = self.tabs.remove(i);
        if t.thumb > 0 {
            let _ = std::fs::remove_file(self.core.store.borrow().dir.join("thumbs").join(format!("{}.jpg", t.id)));
        }
        self.mru.retain(|x| *x != t.id);
        if self.split.map(|(a, b)| a == t.id || b == t.id).unwrap_or(false) {
            self.split = None;
        }
        self.remember_closed(&t);
        drop(t);
        self.check_forget();
        if self.tabs.is_empty() {
            self.quit = true;
            return;
        }
        let back = if was_active { self.mru.iter().rev().find_map(|id| self.tabs.iter().position(|x| x.id == *id)) } else { None };
        let a = match back {
            Some(p) => p,
            None if i < self.active || self.active >= self.tabs.len() => self.active.saturating_sub(1),
            None => self.active,
        };
        self.select(a.min(self.tabs.len() - 1));
        self.save_session();
    }

    fn close_cleanup(&mut self) {
        let alive: HashSet<u32> = self.tabs.iter().map(|t| t.id).collect();
        if self.split.map(|(a, b)| !alive.contains(&a) || !alive.contains(&b)).unwrap_or(false) {
            self.split = None;
        }
        self.mru.retain(|x| alive.contains(x));
        self.check_forget();
    }

    fn remember_closed(&mut self, t: &Tab) {
        if is_newtab(&t.url) || t.url.is_empty() {
            return;
        }
        self.closed.push(Closed { url: t.url.clone(), title: t.title.clone(), private: t.private });
        if self.closed.len() > 25 {
            self.closed.remove(0);
        }
        self.save_closed();
    }

    fn save_closed(&self) {
        let list: Vec<Value> = self.closed.iter().filter(|c| !c.private).map(|c| json!([c.url, c.title])).collect();
        store::write_atomic(&self.core.store.borrow().dir.join("closed.json"), Value::Array(list).to_string().as_bytes());
    }

    fn reopen_closed(&mut self, idx: Option<usize>) {
        let i = match idx {
            Some(i) if i < self.closed.len() => i,
            None if !self.closed.is_empty() => self.closed.len() - 1,
            _ => return,
        };
        let c = self.closed.remove(i);
        self.save_closed();
        self.new_tab(&c.url, c.private);
    }

    fn forget_list(&self) -> Vec<String> {
        self.core.store.borrow().cfg["forgetSites"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.trim().to_ascii_lowercase())).filter(|s| !s.is_empty()).collect()).unwrap_or_default()
    }

    fn check_forget(&mut self) {
        let list = self.forget_list();
        if list.is_empty() {
            return;
        }
        let open: Vec<String> = self.tabs.iter().map(|t| host_of(&t.url)).collect();
        for d in list {
            let used = open.iter().any(|h| *h == d || h.ends_with(&format!(".{}", d)));
            if used {
                self.forget_dirty.insert(d);
            } else if self.forget_dirty.remove(&d) {
                self.clear_site(&d);
            }
        }
    }

    fn clear_site(&self, domain: &str) {
        let Some(core) = core_of(&self.bar) else { return };
        for origin in [format!("https://{}", domain), format!("https://www.{}", domain), format!("http://{}", domain), format!("http://www.{}", domain)] {
            let params = json!({"origin": origin, "storageTypes": "all"}).to_string();
            let w = sys::wide(&params);
            unsafe {
                let _ = core.CallDevToolsProtocolMethod(windows::core::w!("Storage.clearDataForOrigin"), windows::core::PCWSTR(w.as_ptr()), None);
            }
        }
        let p = self.proxy.clone();
        let d = domain.to_string();
        unsafe {
            let _ = core.CallDevToolsProtocolMethod(
                windows::core::w!("Network.getAllCookies"),
                windows::core::w!("{}"),
                &webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |_, json| {
                    let _ = p.send_event(Ev::Forget(d.clone(), json));
                    Ok(())
                })),
            );
        }
    }

    fn delete_cookies(&self, domain: &str, json: &str) {
        let Some(core) = core_of(&self.bar) else { return };
        let Ok(v) = serde_json::from_str::<Value>(json) else { return };
        for c in v["cookies"].as_array().into_iter().flatten() {
            let cd = c["domain"].as_str().unwrap_or("").trim_start_matches('.').to_ascii_lowercase();
            if cd == domain || cd.ends_with(&format!(".{}", domain)) {
                let params = json!({"name": c["name"], "domain": c["domain"], "path": c["path"]}).to_string();
                let w = sys::wide(&params);
                unsafe {
                    let _ = core.CallDevToolsProtocolMethod(windows::core::w!("Network.deleteCookies"), windows::core::PCWSTR(w.as_ptr()), None);
                }
            }
        }
    }


    fn split_mouse_move(&mut self, px: f64, py: f64) {
        if self.split_live().is_none() {
            if self.split_hover {
                self.split_hover = false;
                self.window.set_cursor_icon(CursorIcon::Default);
            }
            return;
        }
        let s = self.scale();
        let (x, y) = (px / s, py / s);
        let (bx, by, bw, bh) = self.content_box();
        if self.split_drag {
            self.split_ratio = ((x - bx - SPLIT_GAP / 2.0) / (bw - SPLIT_GAP)).clamp(0.15, 0.85);
            self.layout();
            return;
        }
        let (_, _, gx) = self.split_rects();
        let over = px >= 0.0 && x >= gx - 2.0 && x <= gx + SPLIT_GAP + 2.0 && y >= by && y <= by + bh;
        if over != self.split_hover {
            self.split_hover = over;
            self.window.set_cursor_icon(if over { CursorIcon::ColResize } else { CursorIcon::Default });
        }
    }

    fn split_mouse_button(&mut self, down: bool) {
        if down && self.split_hover {
            self.split_drag = true;
            self.pop_hide();
        } else if !down && self.split_drag {
            self.split_drag = false;
            let r = (self.split_ratio * 1000.0).round() / 1000.0;
            self.store().set("splitRatio", json!(r));
        }
    }

    fn split_toggle(&mut self) {
        if self.split_live().is_some() {
            self.split = None;
            self.select(self.active);
            self.sync();
            return;
        }
        let Some(cur) = self.cur().map(|t| t.id) else { return };
        let partner = self.mru.iter().rev().copied().find(|x| *x != cur && self.tabs.iter().any(|t| t.id == *x));
        let pid = match partner {
            Some(p) => p,
            None => {
                let i = self.new_tab_at(NEWTAB, "", false, self.active + 1, false);
                self.tabs[i].id
            }
        };
        self.split_with(cur, pid);
    }

    fn split_with(&mut self, left: u32, right: u32) {
        if left == right {
            return;
        }
        self.split = Some((left, right));
        self.bump("splits", 1);
        if let Some(i) = self.tabs.iter().position(|t| t.id == left) {
            self.select(i);
        }
    }

    fn bump(&self, stat: &str, n: u64) {
        let got = self.core.stats.borrow_mut().bump(stat, n);
        self.celebrate(got);
    }

    fn at_least(&self, stat: &str, v: u64) {
        let got = self.core.stats.borrow_mut().at_least(stat, v);
        self.celebrate(got);
    }

    fn celebrate(&self, got: Vec<&'static stats::Ach>) {
        if got.is_empty() || !self.core.store.borrow().b("achievements") {
            return;
        }
        let names: Vec<&str> = got.iter().map(|a| a.name).collect();
        self.toast(&format!("Achievement unlocked: {}", names.join(", ")));
    }

    fn flush_stats(&self) {
        let n = self.core.ads.replace(0);
        if n > 0 {
            self.bump("ads", n);
        }
        self.core.stats.borrow_mut().save();
    }

    fn presence(&mut self) {
        let store = self.core.store.borrow();
        let id = store.s("discordId");
        if !store.b("discordRpc") || id.trim().is_empty() {
            if !self.presence.is_empty() {
                self.presence.clear();
                discord::send(discord::Msg::Clear);
            }
            return;
        }
        let text = store.s("discordText");
        let text = if text.trim().len() < 2 { "Browsing with Brust".to_string() } else { text.chars().take(120).collect() };
        let t = self.cur();
        let site = t.filter(|t| !t.private && !is_internal(&t.url)).map(|t| host_of(&t.url)).unwrap_or_default();
        let state = match store.s("discordState").as_str() {
            "site" if !site.is_empty() => format!("On {}", site),
            "tabs" => format!("{} tab{} open", self.tabs.len(), if self.tabs.len() == 1 { "" } else { "s" }),
            _ => String::new(),
        };
        let mut act = json!({"details": text, "timestamps": {"start": self.started}, "assets": {"large_image": "brust", "large_text": "Brust"}});
        if !state.is_empty() {
            act["state"] = json!(state);
        }
        let key = format!("{}|{}", id, act);
        drop(store);
        if key != self.presence {
            self.presence = key;
            discord::send(discord::Msg::Set(id.trim().to_string(), act));
            self.at_least("discord", 1);
        }
    }

    fn breach(&mut self, tab: u32, hash: &str) {
        if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) || !self.pw_seen.insert(hash.to_string()) {
            return;
        }
        let host = self.tabs.iter().find(|t| t.id == tab).map(|t| host_of(&t.url)).unwrap_or_default();
        let store = self.core.store.borrow();
        let route = net::Route::new(&store.s("vpn"), &store.s("proxy"));
        drop(store);
        let (pre, suf) = (hash[..5].to_ascii_uppercase(), hash[5..].to_ascii_uppercase());
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            let Some(body) = route.get(&format!("https://api.pwnedpasswords.com/range/{}", pre), 20, &["Add-Padding: true"]) else { return };
            let text = String::from_utf8_lossy(&body);
            let n = text.lines().find_map(|l| l.trim().split_once(':').filter(|(s, _)| *s == suf).and_then(|(_, c)| c.trim().parse::<u64>().ok())).unwrap_or(0);
            let _ = p.send_event(Ev::Breach(host, n));
        });
    }

    fn save_session(&self) {
        let tabs: Vec<(String, String, bool)> = self.tabs.iter().filter(|t| !t.private).map(|t| (t.url.clone(), t.title.clone(), t.pinned)).collect();
        let active = self.tabs.iter().take(self.active + 1).filter(|t| !t.private).count().saturating_sub(1);
        self.core.store.borrow().save_session(&tabs, active);
    }

    fn vpn_json(&self) -> Value {
        let store = self.core.store.borrow();
        let v = self.core.vpn.borrow();
        let cc = store.s("country");
        let name = vpn::COUNTRIES.iter().find(|(c, _)| *c == cc).map(|(_, n)| *n).unwrap_or("Fastest");
        json!({"mode": store.s("vpn"), "state": v.0, "pct": v.1, "msg": v.2, "cc": cc, "name": name, "proxy": store.s("proxy")})
    }

    fn sync(&self) {
        let store = self.core.store.borrow();
        let b = self.core.blocker.borrow();
        let pair = self.split_live();
        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|t| {
                let sp = pair.map(|(a, b)| t.id == a || t.id == b).unwrap_or(false);
                let title = if !t.title.is_empty() && !t.title.starts_with("http://rb.") {
                    t.title.clone()
                } else if is_newtab(&t.url) {
                    if t.private { "Private tab".into() } else { "New tab".into() }
                } else {
                    display_url(&t.url)
                };
                json!({"t": title, "f": t.fav, "l": t.loading, "p": t.private, "a": t.audio, "m": t.muted, "s": sp, "pn": t.pinned})
            })
            .collect();
        let t = self.cur();
        let url = t.map(|t| display_url(&t.url)).unwrap_or_default();
        let internal = t.map(|t| is_internal(&t.url)).unwrap_or(true);
        let host = t.map(|t| host_of(&t.url)).unwrap_or_default();
        let bm = if store.b("bookmarksBar") {
            Value::Array(
                store
                    .bookmarks
                    .iter()
                    .map(|b| {
                        let h = host_of(&b.url);
                        json!({"t": b.title, "u": b.url, "h": h, "f": format!("https://{}/favicon.ico", h)})
                    })
                    .collect(),
            )
        } else {
            Value::Null
        };
        let data = json!({
            "tabs": tabs,
            "active": self.active,
            "url": url,
            "loading": t.map(|t| t.loading).unwrap_or(false),
            "max": self.window.is_maximized(),
            "back": t.map(|t| t.back).unwrap_or(false),
            "fwd": t.map(|t| t.fwd).unwrap_or(false),
            "star": t.map(|t| store.is_bookmarked(&t.url)).unwrap_or(false),
            "shield": {"on": b.enabled && !b.allowed_site(&host)},
            "internal": internal,
            "bm": bm,
            "theme": theme_css(&store),
            "engine": store.search_name(),
            "split": pair.is_some(),
            "look": look::internal_css(&store),
            "dl": self.dl_status(),
            "perm": t.and_then(|t| perms::pending_for(t.id)).map(|(_, _, k)| json!({"i": perms::icon(&k), "l": perms::label(&k)})).unwrap_or(Value::Null),
        });
        drop(b);
        let mut v = self.vpn_json();
        if let Value::Object(m) = &mut v {
            m.remove("proxy");
        }
        let mut data = data;
        data["vpn"] = v;
        let _ = self.bar.evaluate_script(&format!("render({})", data));
        let title = match t {
            Some(t) if !t.title.is_empty() && !is_internal(&t.url) => format!("{} - Brust", t.title),
            _ => "Brust".to_string(),
        };
        self.window.set_title(&title);
    }

    fn toast(&self, text: &str) {
        let _ = self.bar.evaluate_script(&format!("toast({})", Value::String(text.to_string())));
    }

    fn screen_pt(&self, x: f64, y: f64) -> (i32, i32) {
        let s = self.scale();
        let p = self.window.inner_position().unwrap_or(PhysicalPosition::new(0, 0));
        (p.x + (x * s).round() as i32, p.y + (y * s).round() as i32)
    }

    fn pop_open(&mut self, kind: &str, data: Value, x: i32, y: i32, width: f64, right_align: bool, activate: bool) {
        self.pop_kind = kind.to_string();
        self.pop_geom = (x, y, width, right_align);
        self.pop_pending = Some(activate);
        let theme = theme_css(&self.core.store.borrow());
        sys::set_noactivate(self.pop_win.hwnd(), !activate);
        let _ = self.pop.evaluate_script(&format!("show({},{},{})", Value::String(kind.to_string()), data, Value::String(theme)));
    }

    fn pop_resize(&mut self, h: f64) {
        dbg(&format!("pop_resize h={} kind={} pending={:?} geom={:?}", h, self.pop_kind, self.pop_pending, self.pop_geom));
        let s = self.scale();
        let (x, y, w, right) = self.pop_geom;
        let h = h.clamp(20.0, 660.0) + 2.0;
        let pw = (w * s).round() as i32;
        let ph = (h * s).round() as i32;
        let px = if right { x - pw } else { x };
        sys::place(self.pop_win.hwnd(), px, y, pw, ph);
        let _ = self.pop.set_bounds(Self::rect(0.0, 0.0, w, h));
        if let Some(activate) = self.pop_pending.take() {
            if activate {
                sys::show_activate(self.pop_win.hwnd());
                let _ = self.pop.focus();
            } else {
                sys::show_noactivate(self.pop_win.hwnd());
            }
        }
    }

    fn pop_hide(&mut self) {
        dbg(&format!("pop_hide kind={}", self.pop_kind));
        if self.pop_kind.is_empty() {
            return;
        }
        if self.pop_kind == "find" {
            if let Some(c) = self.cur().and_then(|t| t.view.as_ref()) {
                let _ = c.evaluate_script("window.getSelection().removeAllRanges()");
            }
        }
        self.last_hide = (self.pop_kind.clone(), std::time::Instant::now());
        self.pop_kind.clear();
        self.pop_pending = None;
        self.sugg.clear();
        sys::hide(self.pop_win.hwnd());
    }

    fn panel(&mut self, kind: &str, left: f64, right: f64, bottom: f64, extra: usize) {
        dbg(&format!("panel {} {} {} {} cur={}", kind, left, right, bottom, self.pop_kind));
        if self.pop_kind == kind && kind != "tab" && kind != "bm" {
            self.pop_hide();
            return;
        }
        if self.last_hide.0 == kind && self.last_hide.1.elapsed() < Duration::from_millis(300) && kind != "tab" && kind != "bm" && kind != "perm" {
            return;
        }
        self.pop_ctx = extra;
        match kind {
            "menu" => {
                let (x, y) = self.screen_pt(right, bottom);
                let mut items = json!([
                    {"id": "new", "l": "New tab", "i": "\u{E710}", "k": "Ctrl+T"},
                    {"id": "private", "l": "New private tab", "i": "\u{E727}", "k": "Ctrl+Shift+N"},
                    {"sep": 1},
                    {"id": "history", "l": "History", "i": "\u{E81C}", "k": "Ctrl+H"},
                    {"id": "bookmarks", "l": "Bookmarks", "i": "\u{E728}"},
                    {"id": "downloads", "l": "Downloads", "i": "\u{E896}", "k": "Ctrl+J"},
                    {"sep": 1},
                    {"zoom": (self.zoom * 100.0).round() as i64},
                    {"sep": 1},
                    {"id": "find", "l": "Find on page", "i": "\u{E721}", "k": "Ctrl+F"},
                    {"id": "print", "l": "Print", "i": "\u{E749}", "k": "Ctrl+P"},
                    {"id": "shot", "l": "Screenshot", "i": "\u{E722}"},
                    {"id": "customize", "l": "Customize new tab", "i": "\u{E771}"},
                    {"sep": 1},
                    {"id": "split", "l": if self.split_live().is_some() { "Exit split view" } else { "Split view" }, "i": "\u{E89A}", "k": "Ctrl+Shift+S"},
                    {"id": "closedlist", "l": "Recently closed", "i": "\u{E7A7}", "k": "Ctrl+Shift+T"},
                    {"id": "extensions", "l": "Extensions", "i": "\u{EA86}"},
                    {"id": "achievements", "l": "Achievements", "i": "\u{E734}"},
                    {"sep": 1},
                    {"id": "settings", "l": "Settings", "i": "\u{E713}"},
                    {"id": "quit", "l": "Exit", "i": "\u{E7E8}"}
                ]);
                let (year, month, _, _) = stats::today();
                if month == 12 {
                    if let Some(a) = items.as_array_mut() {
                        let at = a.iter().position(|x| x["id"] == "achievements").map(|p| p + 1).unwrap_or(a.len());
                        a.insert(at, json!({"id": "wrapped", "l": format!("Brust Wrapped {}", year), "i": "\u{E9F9}"}));
                    }
                }
                self.pop_open("menu", json!({"items": items}), x, y, 270.0, true, true);
            }
            "dl" => {
                let (x, y) = self.screen_pt(right, bottom);
                let d = self.dl_json(true);
                self.pop_open("dl", d, x, y, 370.0, true, true);
            }
            "vpn" => {
                let (x, y) = self.screen_pt(right, bottom);
                let mut d = self.vpn_json();
                d["countries"] = json!(vpn::COUNTRIES.iter().map(|(c, n)| json!([c, n])).collect::<Vec<_>>());
                self.pop_open("vpn", d, x, y, 320.0, true, true);
            }
            "perm" => {
                let (x, y) = self.screen_pt(right + 4.0, bottom + 2.0);
                if let Some(d) = self.perm_data.take() {
                    self.pop_open("perm", d, x, y, 320.0, true, false);
                } else if let Some(tid) = self.cur().map(|t| t.id) {
                    if perms::pending_for(tid).is_some() {
                        self.perm_show();
                    }
                }
            }
            "shield" => {
                let (x, y) = self.screen_pt(right + 120.0, bottom + 2.0);
                let t = self.cur();
                let host = t.map(|t| host_of(&t.url)).unwrap_or_default();
                let b = self.core.blocker.borrow();
                let mut d = json!({"host": host, "enabled": b.enabled, "ready": !b.ext_id.is_empty(), "version": b.version});
                drop(b);
                self.shield_extra(&mut d);
                self.pop_open("shield", d, x, y, 300.0, true, true);
            }
            "tab" => {
                let (x, y) = self.screen_pt(left, bottom);
                let t = self.tabs.get(extra);
                let muted = t.map(|t| t.muted).unwrap_or(false);
                let tid = t.map(|t| t.id);
                let split_here = self.split.map(|(a, b)| Some(a) == tid || Some(b) == tid).unwrap_or(false);
                let split_item = if split_here {
                    json!({"id": "t_unsplit", "l": "Exit split view", "i": "\u{E89A}"})
                } else if extra != self.active {
                    json!({"id": "t_split", "l": "Split with current tab", "i": "\u{E89A}"})
                } else {
                    json!({"id": "t_split", "l": "Split view", "i": "\u{E89A}"})
                };
                let pinned = t.map(|t| t.pinned).unwrap_or(false);
                let items = json!([
                    {"id": "t_new", "l": "New tab to the right", "i": "\u{E710}"},
                    {"id": "t_reload", "l": "Reload", "i": "\u{E72C}"},
                    {"id": "t_dup", "l": "Duplicate", "i": "\u{E8C8}"},
                    {"id": "t_pin", "l": if pinned { "Unpin tab" } else { "Pin tab" }, "i": if pinned { "\u{E77A}" } else { "\u{E718}" }},
                    {"id": "t_mute", "l": if muted { "Unmute site" } else { "Mute site" }, "i": if muted { "\u{E767}" } else { "\u{E74F}" }},
                    {"id": "t_bm", "l": "Bookmark this tab", "i": "\u{E734}"},
                    split_item,
                    {"id": "t_qr", "l": "Generate QR code", "i": "\u{ED14}"},
                    {"id": "t_copy", "l": "Copy link", "i": "\u{E71B}"},
                    {"sep": 1},
                    {"id": "t_close", "l": "Close", "i": "\u{E8BB}", "k": "Ctrl+W"},
                    {"id": "t_others", "l": "Close other tabs", "i": ""},
                    {"id": "t_left", "l": "Close tabs to the left", "i": ""},
                    {"id": "t_right", "l": "Close tabs to the right", "i": ""},
                    {"sep": 1},
                    {"id": "t_reopen", "l": "Reopen closed tab", "i": "\u{E7A7}", "k": "Ctrl+Shift+T"}
                ]);
                self.pop_open("tab", json!({"items": items}), x, y, 250.0, false, true);
            }
            "bm" => {
                let (x, y) = self.screen_pt(left, bottom);
                let items = json!([
                    {"id": "b_open", "l": "Open", "i": "\u{E8A7}"},
                    {"id": "b_new", "l": "Open in new tab", "i": "\u{E710}"},
                    {"id": "b_private", "l": "Open in private tab", "i": "\u{E727}"},
                    {"sep": 1},
                    {"id": "b_manage", "l": "Manage bookmarks", "i": "\u{E728}"},
                    {"id": "b_del", "l": "Delete", "i": "\u{E74D}"}
                ]);
                self.pop_open("bm", json!({"items": items}), x, y, 230.0, false, true);
            }
            _ => {}
        }
    }

    fn open_find(&mut self) {
        if self.cur().map(|t| t.view.is_none()).unwrap_or(true) {
            return;
        }
        let (w, _) = self.logical();
        let (x, y) = self.screen_pt(w - 16.0, self.top_h() + 8.0);
        let q = self.find_q.clone();
        self.pop_open("find", json!({"q": q}), x, y, 380.0, true, true);
        if !q.is_empty() {
            self.find(&q, 0);
        }
    }

    fn find(&mut self, q: &str, dir: i32) {
        self.find_q = q.to_string();
        let Some(v) = self.cur().and_then(|t| t.view.as_ref()) else { return };
        let qj = Value::String(q.to_string());
        let js = if dir == 0 {
            format!(
                "(()=>{{const q={qj};window.getSelection().removeAllRanges();if(!q)return -1;window.find(q,false,false,true,false,false,false);let n=0;try{{const t=document.body.innerText.toLowerCase(),s=q.toLowerCase();let i=0;while((i=t.indexOf(s,i))>=0){{n++;i+=s.length}}}}catch(e){{}}return n}})()"
            )
        } else {
            format!("(()=>{{window.find({qj},false,{},true,false,false,false);return -2}})()", dir < 0)
        };
        let p = self.proxy.clone();
        let _ = v.evaluate_script_with_callback(&js, move |r| {
            if let Ok(n) = r.trim().parse::<i64>() {
                if n != -2 {
                    let _ = p.send_event(Ev::FindCount(n));
                }
            }
        });
    }

    fn read_zoom(&mut self) {
        if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
            let mut z = 1.0;
            unsafe {
                let _ = v.controller().ZoomFactor(&mut z);
            }
            self.zoom = z;
        }
    }

    fn zoom_by(&mut self, f: f64) {
        if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
            let c = v.controller();
            let mut z = 1.0;
            unsafe {
                let _ = c.ZoomFactor(&mut z);
                let steps = [0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0];
                let nz = if f > 1.0 {
                    *steps.iter().find(|s| **s > z + 0.001).unwrap_or(&5.0)
                } else if f < 1.0 {
                    *steps.iter().rev().find(|s| **s < z - 0.001).unwrap_or(&0.25)
                } else {
                    1.0
                };
                let _ = c.SetZoomFactor(nz);
                self.zoom = nz;
            }
        }
    }

    fn suggest(&mut self, left: f64, width: f64, bottom: f64, q: &str) {
        let q = q.trim().to_string();
        if q.is_empty() {
            if self.pop_kind == "suggest" {
                self.pop_hide();
            }
            return;
        }
        let store = self.core.store.borrow();
        let lq = q.to_lowercase();
        let mut out: Vec<Sugg> = Vec::new();
        if looks_like_url(&q) {
            let u = to_url(&store, &q);
            out.push(Sugg { kind: "u", title: q.clone(), url: u.clone(), fill: q.clone() });
        } else {
            out.push(Sugg { kind: "s", title: q.clone(), url: format!("Search {}", store.search_name()), fill: q.clone() });
        }
        let mut seen: HashSet<String> = HashSet::new();
        for (path, name) in [("settings", "Settings"), ("history", "History"), ("bookmarks", "Bookmarks"), ("newtab", "New tab")] {
            if name.to_lowercase().starts_with(&lq) || format!("brust://{}", path).starts_with(&lq) {
                out.push(Sugg { kind: "r", title: name.into(), url: format!("brust://{}", path), fill: format!("brust://{}", path) });
            }
        }
        for b in store.bookmarks.iter() {
            if out.len() >= 4 {
                break;
            }
            if b.title.to_lowercase().contains(&lq) || b.url.to_lowercase().contains(&lq) {
                seen.insert(b.url.clone());
                out.push(Sugg { kind: "b", title: if b.title.is_empty() { b.url.clone() } else { b.title.clone() }, url: b.url.clone(), fill: b.url.clone() });
            }
        }
        let mut hist: Vec<(i32, &store::Hist)> = Vec::new();
        for h in store.history.iter().rev().take(4000) {
            if seen.contains(&h.url) {
                continue;
            }
            let host = host_of(&h.url);
            let score = if host.starts_with(&lq) {
                3
            } else if h.url.to_lowercase().contains(&lq) {
                2
            } else if h.title.to_lowercase().contains(&lq) {
                1
            } else {
                0
            };
            if score > 0 {
                seen.insert(h.url.clone());
                hist.push((score, h));
            }
            if hist.len() > 40 {
                break;
            }
        }
        hist.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, h) in hist.into_iter().take(8usize.saturating_sub(out.len())) {
            out.push(Sugg { kind: "h", title: if h.title.is_empty() { h.url.clone() } else { h.title.clone() }, url: display_url(&h.url), fill: h.url.clone() });
        }
        drop(store);
        self.sugg = out;
        self.sugg_sel = 0;
        let (x, y) = self.screen_pt(left, bottom + 4.0);
        let showing = self.pop_kind == "suggest";
        self.pop_kind = "suggest".into();
        self.pop_geom = (x, y, width, false);
        if !showing {
            self.pop_pending = Some(false);
            sys::set_noactivate(self.pop_win.hwnd(), true);
        }
        self.push_sugg(&q);
    }

    fn push_sugg(&self, q: &str) {
        let items: Vec<Value> = self.sugg.iter().map(|s| json!({"k": s.kind, "t": s.title, "u": s.url})).collect();
        let theme = theme_css(&self.core.store.borrow());
        let _ = self.pop.evaluate_script(&format!(
            "show('suggest',{},{})",
            json!({"items": items, "sel": self.sugg_sel, "q": q, "engines": store::ENGINES.iter().map(|e| json!([e.0, e.1, e.2])).collect::<Vec<_>>(), "cur": self.core.store.borrow().s("search")}),
            Value::String(theme)
        ));
    }

    fn pick_sugg(&mut self, i: usize, new_tab: bool) {
        let Some(s) = self.sugg.get(i) else { return };
        let target = if s.kind == "s" { self.core.store.borrow().search_url(&s.title) } else { to_url(&self.core.store.borrow(), &s.fill) };
        self.pop_hide();
        if new_tab {
            self.new_tab(&target, false);
        } else {
            self.go(&target);
        }
    }

    fn go(&mut self, url: &str) {
        if self.tabs.is_empty() {
            self.new_tab(url, false);
            return;
        }
        self.ensure_view(self.active);
        let bg = ui::hex_rgba(ui::theme(&self.core.store.borrow().s("theme")).bg);
        if let Some(t) = self.tabs.get_mut(self.active) {
            t.url = url.to_string();
            *t.shield.main_host.borrow_mut() = host_of(url);
            if let Some(v) = t.view.as_ref() {
                let _ = v.set_background_color(if is_internal(url) { bg } else { WHITE });
                let _ = v.load_url(url);
                let _ = v.focus();
            }
        }
        self.sync();
    }

    fn open_internal(&mut self, path: &str) {
        let url = format!("{}{}", INTERNAL, path);
        let base = url.split('#').next().unwrap_or(&url).to_string();
        if let Some(i) = self.tabs.iter().position(|t| t.url.split('#').next() == Some(base.as_str())) {
            self.select(i);
            if url.contains('#') {
                self.go(&url);
            }
            return;
        }
        if self.cur().map(|t| is_newtab(&t.url)).unwrap_or(false) {
            self.go(&url);
        } else {
            self.new_tab(&url, false);
        }
    }

    fn with_core(&self, f: impl FnOnce(&ICoreWebView2)) {
        if let Some(c) = self.cur_core() {
            f(&c);
        }
    }

    fn command(&mut self, m: &str) {
        match m {
            "ready" => self.sync(),
            "drag" => {
                self.pop_hide();
                let _ = self.window.drag_window();
            }
            "dismiss" => {
                if !self.pop_kind.is_empty() {
                    self.pop_hide();
                }
            }
            "min" => self.window.set_minimized(true),
            "max" => {
                if self.fullscreen {
                    self.set_fullscreen(false);
                } else {
                    self.window.set_maximized(!self.window.is_maximized());
                }
            }
            "quit" => self.quit = true,
            "back" => self.with_core(|c| unsafe {
                let _ = c.GoBack();
            }),
            "fwd" => self.with_core(|c| unsafe {
                let _ = c.GoForward();
            }),
            "reload" => {
                let loading = self.cur().map(|t| t.loading).unwrap_or(false);
                self.with_core(|c| unsafe {
                    let _ = if loading { c.Stop() } else { c.Reload() };
                });
            }
            "hardreload" => self.with_core(|c| unsafe {
                let _ = c.CallDevToolsProtocolMethod(windows::core::w!("Page.reload"), windows::core::w!("{\"ignoreCache\":true}"), None);
            }),
            "dup" => {
                if let Some(t) = self.cur() {
                    let (u, p) = (t.url.clone(), t.private);
                    self.new_tab(&u, p);
                }
            }
            "mute" => {
                let a = self.active;
                self.command(&format!("mute:{}", a));
            }
            "home" => self.go(NEWTAB),
            "new" => self.new_tab(NEWTAB, false),
            "private" => self.new_tab(NEWTAB, true),
            "reopen" => self.reopen_closed(None),
            "split" => self.split_toggle(),
            "closedlist" => {
                let (x, y, _, _) = self.pop_geom;
                let items: Vec<Value> = self.closed.iter().enumerate().rev().take(15).map(|(i, c)| {
                    let h = host_of(&c.url);
                    json!({"i": i, "t": if c.title.is_empty() { display_url(&c.url) } else { c.title.clone() }, "h": h, "p": c.private})
                }).collect();
                self.pop_open("closed", json!({"items": items}), x, y, 340.0, true, true);
            }
            "achievements" => self.open_internal("achievements"),
            "extensions" => self.open_internal("settings#extensions"),
            "closecur" => self.close(self.active),
            "update:restart" => {
                self.restart = true;
                self.quit = true;
            }
            "next" if !self.tabs.is_empty() => self.select((self.active + 1) % self.tabs.len()),
            "prev" if !self.tabs.is_empty() => self.select((self.active + self.tabs.len() - 1) % self.tabs.len()),
            "focus" => {
                self.pop_hide();
                let _ = self.bar.focus();
                let _ = self.bar.evaluate_script("focusAddr()");
            }
            "fs" => self.set_fullscreen(!self.fullscreen),
            "esc" => {
                if self.pop_kind == "find" || self.pop_kind == "suggest" {
                    self.pop_hide();
                } else if self.fullscreen {
                    self.set_fullscreen(false);
                }
            }
            "star" => self.toggle_star(self.active),
            "bmbar" => {
                let on = !self.core.store.borrow().b("bookmarksBar");
                self.store().set("bookmarksBar", json!(on));
                self.layout();
                self.sync();
            }
            "history" => self.open_internal("history"),
            "bookmarks" => self.open_internal("bookmarks"),
            "settings" => self.open_internal("settings"),
            "customize" => self.open_internal("newtab#customize"),
            "cleardata" => self.open_internal("settings#privacy"),
            "downloads" => {
                let _ = self.bar.evaluate_script("openDl()");
            }
            "wrapped" => self.new_tab("http://rb.localhost/wrapped", false),
            "tabhovx" => {
                if self.pop_kind == "tabprev" {
                    self.pop_hide();
                }
            }
            "find" => self.open_find(),
            "print" => {
                if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
                    let _ = v.evaluate_script("window.print()");
                }
            }
            "shot" => {
                if let Some(c) = self.cur_core() {
                    let dir = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Pictures").join("Brust");
                    let name = format!("screenshot-{}.png", store::now());
                    sys::screenshot(&c, dir.join(name), self.proxy.clone());
                }
            }
            "zoomin" => self.zoom_by(1.1),
            "zoomout" => self.zoom_by(0.9),
            "zoomreset" => self.zoom_by(1.0),
            "toast" => {
                if !self.last_shot.is_empty() {
                    if let Some(d) = PathBuf::from(&self.last_shot).parent() {
                        sys::open_path(d);
                    }
                }
            }
            "blur" => {
                let p = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(150));
                    let _ = p.send_event(Ev::BlurHide);
                });
            }
            "esc_addr" => self.pop_hide(),
            "import" => self.start_import(None),
            c if c.starts_with("importsite:") => {
                let site = c["importsite:".len()..].to_string();
                if !site.is_empty() && site.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-') {
                    self.start_import_only(Some("LibreWolf"), Some(site));
                }
            }
            "vpnpanel" => {
                let _ = self.bar.evaluate_script("document.getElementById('vpn').click()");
            }
            _ => self.command_args(m),
        }
    }

    fn command_args(&mut self, m: &str) {
        if m == "esc" {
            return;
        }
        if let Some(q) = m.strip_prefix("go:").or_else(|| m.strip_prefix("gonew:")) {
            let new = m.starts_with("gonew:");
            if self.pop_kind == "suggest" && self.sugg_sel >= 0 && (self.sugg_sel as usize) < self.sugg.len() && self.sugg_sel > 0 {
                self.pick_sugg(self.sugg_sel as usize, new);
                return;
            }
            self.pop_hide();
            let url = to_url(&self.core.store.borrow(), q);
            if new {
                self.new_tab(&url, false);
            } else {
                self.go(&url);
            }
        } else if let Some(rest) = m.strip_prefix("type:") {
            let mut p = rest.splitn(5, ':');
            let l: f64 = p.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let _t: f64 = p.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let w: f64 = p.next().and_then(|v| v.parse().ok()).unwrap_or(400.0);
            let b: f64 = p.next().and_then(|v| v.parse().ok()).unwrap_or(80.0);
            let q = p.next().unwrap_or("").to_string();
            self.suggest(l, w, b, &q);
        } else if let Some(d) = m.strip_prefix("sel:") {
            if self.pop_kind == "suggest" && !self.sugg.is_empty() {
                let n = self.sugg.len() as i32;
                let step: i32 = d.parse().unwrap_or(1);
                self.sugg_sel = (self.sugg_sel + step).rem_euclid(n);
                let fill = self.sugg[self.sugg_sel as usize].fill.clone();
                let q = self.sugg[0].title.clone();
                self.push_sugg(&q);
                let _ = self.bar.evaluate_script(&format!("setSel({})", Value::String(display_url(&fill).if_empty(&fill))));
            }
        } else if m == "esc" {
            self.pop_hide();
        } else if let (Some(id), false) = (m.strip_prefix("click:"), sys::suffix().is_empty()) {
            let _ = self.bar.evaluate_script(&format!("document.getElementById({}).click()", Value::String(id.to_string())));
        } else if let (Some(a), false) = (m.strip_prefix("popact:"), sys::suffix().is_empty()) {
            let a = a.to_string();
            self.pop_action(&a);
        } else if let (Some(js), false) = (m.strip_prefix("bareval:"), sys::suffix().is_empty()) {
            let _ = self.bar.evaluate_script(js);
        } else if let (Some(js), false) = (m.strip_prefix("eval:"), sys::suffix().is_empty()) {
            if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
                let dir = self.core.store.borrow().dir.clone();
                let _ = v.evaluate_script_with_callback(js, move |r| {
                    let _ = std::fs::write(dir.join("eval.txt"), r);
                });
            }

        } else if let Some(i) = m.strip_prefix("tab:").and_then(|s| s.parse().ok()) {
            self.pop_hide();
            self.select(i);
        } else if let Some(i) = m.strip_prefix("close:").and_then(|s| s.parse().ok()) {
            self.close(i);
        } else if let Some(i) = m.strip_prefix("mute:").and_then(|s| s.parse::<usize>().ok()) {
            self.toggle_mute(i);
        } else if let Some(rest) = m.strip_prefix("move:") {
            let mut p = rest.split(':').filter_map(|v| v.parse::<usize>().ok());
            if let (Some(a), Some(b)) = (p.next(), p.next()) {
                if a < self.tabs.len() && b < self.tabs.len() {
                    let active_id = self.cur().map(|t| t.id);
                    let t = self.tabs.remove(a);
                    self.tabs.insert(b, t);
                    if let Some(id) = active_id {
                        self.active = self.tabs.iter().position(|t| t.id == id).unwrap_or(0);
                    }
                    self.pin_order();
                    self.sync();
                    self.save_session();
                }
            }
        } else if let Some(n) = m.strip_prefix("tabn:").and_then(|s| s.parse::<usize>().ok()) {
            let i = if n == 9 { self.tabs.len().saturating_sub(1) } else { n.saturating_sub(1) };
            self.select(i);
        } else if let Some(d) = m.strip_prefix("resize:") {
            let dir = match d {
                "n" => ResizeDirection::North,
                "w" => ResizeDirection::West,
                "e" => ResizeDirection::East,
                "nw" => ResizeDirection::NorthWest,
                _ => ResizeDirection::NorthEast,
            };
            let _ = self.window.drag_resize_window(dir);
        } else if let Some(rest) = m.strip_prefix("panel:") {
            let mut p = rest.split(':');
            let kind = p.next().unwrap_or("").to_string();
            let nums: Vec<f64> = p.filter_map(|v| v.parse().ok()).collect();
            if nums.len() >= 3 {
                let extra = nums.get(3).map(|v| *v as usize).unwrap_or(0);
                self.panel(&kind, nums[0], nums[1], nums[2], extra);
            }
        } else if let Some(u) = m.strip_prefix("open:") {
            let u = u.to_string();
            self.go(&u);
        } else if let Some(u) = m.strip_prefix("opennew:") {
            let u = u.to_string();
            self.new_tab(&u, false);
        } else if let Some(rest) = m.strip_prefix("tabhov:") {
            let v: Vec<f64> = rest.split(':').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 {
                self.tab_preview(v[0] as usize, v[1], v[2]);
            }
        }
    }

    fn tab_preview(&mut self, i: usize, x: f64, y: f64) {
        if !self.pop_kind.is_empty() && self.pop_kind != "tabprev" {
            return;
        }
        let Some(t) = self.tabs.get(i) else { return };
        let title = if t.title.is_empty() { display_url(&t.url) } else { t.title.clone() };
        let u = if is_newtab(&t.url) { String::from("New tab") } else if is_internal(&t.url) { display_url(&t.url) } else { host_of(&t.url).trim_start_matches("www.").to_string() };
        let img = if t.thumb > 0 && !t.private { format!("/thumb/{}?v={}", t.id, t.thumb) } else { String::new() };
        let sleep = t.view.is_none() || self.asleep.contains(&t.id);
        let d = json!({"t": title, "u": u, "f": t.fav, "img": img, "sleep": sleep && img.is_empty(), "p": t.private, "a": t.audio && !t.muted});
        let (sx, sy) = self.screen_pt(x, y);
        self.pop_open("tabprev", d, sx, sy, 270.0, false, false);
    }

    fn schedule_capture(&self, id: u32, ms: u64) {
        let p = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let _ = p.send_event(Ev::Capture(id));
        });
    }

    fn capture(&self, id: u32) {
        if self.window.is_minimized() || !self.window.is_visible() {
            return;
        }
        let visible = self.cur().map(|t| t.id) == Some(id) || self.split_live().map(|(a, b)| a == id || b == id).unwrap_or(false);
        let Some(t) = self.tabs.iter().find(|t| t.id == id) else { return };
        if !visible || t.private || t.loading {
            return;
        }
        let Some(v) = t.view.as_ref() else { return };
        let Ok(c) = (unsafe { v.controller().CoreWebView2() }) else { return };
        let path = self.core.store.borrow().dir.join("thumbs").join(format!("{}.tmp", id));
        sys::thumb(&c, path, id, self.proxy.clone());
    }

    fn pin_order(&mut self) {
        let active_id = self.cur().map(|t| t.id);
        let (mut pinned, rest): (Vec<Tab>, Vec<Tab>) = self.tabs.drain(..).partition(|t| t.pinned);
        pinned.extend(rest);
        self.tabs = pinned;
        if let Some(id) = active_id {
            self.active = self.tabs.iter().position(|t| t.id == id).unwrap_or(0);
        }
    }

    fn dl_status(&self) -> Value {
        let going: Vec<&downloads::Dl> = self.dls.iter().filter(|d| d.state == "going").collect();
        let show = !going.is_empty() || self.dls.iter().any(|d| d.at >= self.started && d.state != "cancelled") || self.dls.iter().any(|d| d.state == "paused");
        json!({"show": show, "act": going.len(), "pct": self.dl_pct, "seq": self.dl_seq, "ok": self.dl_ok, "auto": true})
    }

    fn dl_json(&self, fresh: bool) -> Value {
        json!({"items": self.dls.iter().map(|d| d.json()).collect::<Vec<_>>(), "fresh": fresh})
    }

    fn dl_progress(&mut self) -> bool {
        let (mut g, mut t) = (0i64, 0i64);
        let mut any = false;
        for d in self.dls.iter().filter(|d| d.state == "going") {
            any = true;
            if d.total > 0 {
                g += d.got;
                t += d.total;
            }
        }
        let pct = if !any { -1 } else if t > 0 { (g * 100 / t).clamp(0, 100) } else { 0 };
        let changed = pct != self.dl_pct;
        self.dl_pct = pct;
        changed
    }

    fn dl_save(&self) {
        downloads::save(&self.core.store.borrow().dir, &self.dls);
    }

    fn dl_action(&mut self, rest: &str) {
        let (act, id) = match rest.split_once(':') {
            Some((a, i)) => (a, i.parse::<u64>().unwrap_or(0)),
            None => (rest, 0),
        };
        let pos = self.dls.iter().position(|d| d.id == id);
        match act {
            "dir" => sys::open_path(&downloads::folder()),
            "clear" => {
                self.dls.retain(|d| d.state == "going" || d.state == "paused");
                self.dl_save();
            }
            "open" | "folder" => {
                let Some(d) = pos.map(|i| &self.dls[i]) else { return };
                let p = PathBuf::from(&d.path);
                if !p.exists() {
                    self.toast("That file was moved or deleted");
                } else if act == "open" {
                    let _ = std::process::Command::new("cmd").args(["/c", "start", ""]).arg(&p).creation_flags_hidden().spawn();
                } else {
                    sys::show_in_folder(&p);
                }
            }
            "remove" => {
                if let Some(i) = pos {
                    if self.dls[i].state != "going" {
                        self.dls.remove(i);
                        self.dl_save();
                    }
                }
            }
            "retry" => {
                if let Some(u) = pos.map(|i| self.dls[i].url.clone()) {
                    if u.starts_with("http") {
                        if let Some(v) = self.cur().and_then(|t| t.view.as_ref()) {
                            let _ = v.evaluate_script(&format!("(()=>{{const a=document.createElement('a');a.href={};a.download='';document.body.appendChild(a);a.click();a.remove()}})()", Value::String(u)));
                        }
                    }
                }
            }
            "pause" | "resume" | "cancel" => {
                let op = self.dl_ops.borrow().get(&id).cloned();
                if let Some(op) = op {
                    unsafe {
                        let _ = match act {
                            "pause" => op.Pause(),
                            "resume" => op.Resume(),
                            _ => op.Cancel(),
                        };
                    }
                    if let Some(i) = pos {
                        match act {
                            "pause" => self.dls[i].state = "paused".into(),
                            "resume" => self.dls[i].state = "going".into(),
                            _ => {}
                        }
                    }
                } else if act == "cancel" {
                    if let Some(i) = pos {
                        self.dls[i].state = "cancelled".into();
                    }
                }
            }
            _ => return,
        }
        self.dl_progress();
        self.panel_refresh("dl");
        self.sync();
    }

    fn toggle_star(&mut self, i: usize) {
        let Some(t) = self.tabs.get(i) else { return };
        if is_internal(&t.url) || t.url.is_empty() {
            return;
        }
        let (u, title) = (t.url.clone(), t.title.clone());
        let added = self.store().toggle_bookmark(&u, &title);
        self.toast(if added { "Bookmarked" } else { "Bookmark removed" });
        self.sync();
    }

    fn toggle_mute(&mut self, i: usize) {
        let Some(t) = self.tabs.get_mut(i) else { return };
        t.muted = !t.muted;
        let m = t.muted;
        if let Some(c) = t.view.as_ref().and_then(core_of) {
            unsafe {
                if let Ok(c8) = c.cast::<ICoreWebView2_8>() {
                    let _ = c8.SetIsMuted(m);
                }
            }
        }
        self.sync();
    }

    fn set_fullscreen(&mut self, on: bool) {
        if self.fullscreen == on {
            return;
        }
        self.pop_hide();
        self.fullscreen = on;
        if on {
            self.window.set_undecorated_shadow(false);
        }
        sys::fullscreen(self.window.hwnd(), on);
        if !on {
            self.window.set_undecorated_shadow(true);
        }
        self.layout();
    }

    fn reload_tabs(&self) {
        for t in &self.tabs {
            if let Some(v) = t.view.as_ref() {
                if !is_internal(&t.url) {
                    if let Some(c) = core_of(v) {
                        unsafe {
                            let _ = c.Reload();
                        }
                    }
                }
            }
        }
    }

    fn reload_active(&self) {
        self.with_core(|c| unsafe {
            let _ = c.Reload();
        });
    }

    fn set_adblock(&mut self, on: bool) {
        self.core.blocker.borrow_mut().enabled = on;
        self.store().set("adblock", json!(on));
        if let Some(c) = core_of(&self.bar) {
            adblock::enable(&c, on);
        }
        self.sync();
    }

    fn apply_theme(&mut self) {
        let t = ui::theme(&self.core.store.borrow().s("theme"));
        self.window.set_background_color(Some(ui::hex_rgba(t.tab)));
        self.pop_win.set_background_color(Some(ui::hex_rgba(t.tab)));
        let _ = self.pop.set_background_color(ui::hex_rgba(t.tab));
        let _ = self.bar.set_background_color(ui::hex_rgba(t.bg));
        self.sync();
    }

    fn pop_action(&mut self, id: &str) {
        let kind = self.pop_kind.clone();
        let ctx = self.pop_ctx;
        let first_sugg = self.sugg.first().map(|s| s.title.clone());
        let keep = id.starts_with("zoom") || id == "fs" || id.starts_with("vpn:") || id.starts_with("shield:") || id.starts_with("find") || id.starts_with("qr:") || (id.starts_with("dl:") && !["dl:open", "dl:folder", "dl:dir", "dl:retry"].iter().any(|p| id.starts_with(p)));
        if !keep || id == "shield:settings" || id == "shield:dash" || id == "shield:perms" {
            self.pop_hide();
        }
        if let Some(rest) = id.strip_prefix("dl:") {
            let rest = rest.to_string();
            self.dl_action(&rest);
            return;
        }
        if let Some(rest) = id.strip_prefix("perm:") {
            if let Some((how, pid)) = rest.split_once(':') {
                if let Ok(pid) = pid.parse::<u64>() {
                    let how = how.to_string();
                    self.perm_answer(pid, &how);
                }
            }
            return;
        }
        if let Some(kind) = id.strip_prefix("shield:perm:") {
            let kind = kind.to_string();
            self.site_perm_cycle(&kind);
            self.panel_refresh("shield");
            return;
        }
        if id == "shield:perms" {
            self.open_internal("settings#perms");
            return;
        }
        if let Some(b64) = id.strip_prefix("qr:save:") {
            let bytes = unbase64(b64);
            if bytes.len() > 100 && bytes.len() < 4_000_000 {
                let host = self.tabs.get(ctx).map(|t| host_of(&t.url)).unwrap_or_default().replace(['.', ':'], "-");
                let path = downloads::folder().join(format!("QR {}.png", if host.is_empty() { "code".to_string() } else { host }));
                if std::fs::write(&path, &bytes).is_ok() {
                    self.toast("QR code saved to your Downloads folder");
                }
            }
            return;
        }
        match id {
            "close" => self.pop_hide(),
            "zoomin" | "zoomout" | "fs" => {
                if id == "fs" {
                    self.pop_hide();
                }
                self.command(id);
                if kind == "menu" && id != "fs" {
                    let z = (self.zoom * 100.0).round() as i64;
                    let _ = self.pop.evaluate_script(&format!("document.querySelector('.zp').textContent='{}%'", z));
                }
            }
            "findnext" => {
                let q = self.find_q.clone();
                self.find(&q, 1);
            }
            "findprev" => {
                let q = self.find_q.clone();
                self.find(&q, -1);
            }
            "findclose" => self.pop_hide(),
            "shield:dash" => {
                self.pop_hide();
                let id = self.core.blocker.borrow().ext_id.clone();
                if !id.is_empty() {
                    self.new_tab(&format!("chrome-extension://{}/dashboard.html", id), false);
                }
            }
            "shield:forget" => {
                let site = self.cur().map(|t| guard::registrable(&host_of(&t.url))).unwrap_or_default();
                if !site.is_empty() {
                    let mut list = self.forget_list();
                    if list.contains(&site) {
                        list.retain(|s| *s != site);
                        self.toast(&format!("{} will be remembered again", site));
                    } else {
                        list.push(site.clone());
                        self.forget_dirty.insert(site.clone());
                        self.at_least("forget", 1);
                        self.toast(&format!("{} will be forgotten when you close its tabs", site));
                    }
                    self.store().set("forgetSites", json!(list));
                    self.panel_refresh("shield");
                }
            }
            "shield:all" => {
                let on = !self.core.blocker.borrow().enabled;
                self.set_adblock(on);
                self.reload_active();
                self.panel_refresh("shield");
            }            "shield:settings" => self.open_internal("settings#adblock"),
            "vpn:toggle" => {
                let mode = self.core.store.borrow().s("vpn");
                self.store().set("vpn", json!(if mode == "off" { "tor" } else { "off" }));
                self.restart = true;
                self.quit = true;
            }
            "vpn:ip" => self.check_ip(),
            "vpn:new" => {
                if self.core.store.borrow().s("vpn") == "tor" {
                    vpn::new_identity(self.core.store.borrow().dir.clone(), self.proxy.clone());
                    self.toast("Getting a new IP…");
                }
            }
            _ => {
                if let Some(e) = id.strip_prefix("eng:") {
                    let q = first_sugg.unwrap_or_default();
                    if !q.is_empty() {
                        let url = store::search_with(e, &q);
                        self.go(&url);
                    }
                    return;
                }
                if let Some(i) = id.strip_prefix("rc:").and_then(|v| v.parse::<usize>().ok()) {
                    self.pop_hide();
                    self.reopen_closed(Some(i));
                    return;
                }
                if let Some(cc) = id.strip_prefix("vpn:cc:") {
                    let cc = cc.to_string();
                    self.store().set("country", json!(cc));
                    let mode = self.core.store.borrow().s("vpn");
                    if mode == "tor" {
                        vpn::set_country(self.core.store.borrow().dir.clone(), cc, self.proxy.clone());
                        *self.core.vpn.borrow_mut() = ("connecting".into(), 99, "Switching country".into());
                        self.panel_refresh("vpn");
                        self.sync();
                    } else {
                        self.store().set("vpn", json!("tor"));
                        self.restart = true;
                        self.quit = true;
                    }
                    return;
                }
                self.menu_action(id, kind.as_str(), ctx);
            }
        }
    }

    fn shield_extra(&self, d: &mut Value) {
        let t = self.cur();
        let host = t.map(|t| host_of(&t.url)).unwrap_or_default();
        let reg = guard::registrable(&host);
        d["blocked"] = json!(t.map(|t| t.shield.blocked.get()).unwrap_or(0));
        d["forget"] = json!(self.forget_list().contains(&reg));
        d["site"] = json!(reg);
        let origin = t.map(|t| perms::origin_of(&t.url)).unwrap_or_default();
        if !origin.is_empty() {
            d["perms"] = json!(perms::site_list(&self.core.store.borrow().cfg, &origin));
        }
    }

    fn panel_refresh(&mut self, kind: &str) {
        if self.pop_kind != kind {
            return;
        }
        let (x, y, w, r) = self.pop_geom;
        let data = match kind {
            "shield" => {
                let t = self.cur();
                let host = t.map(|t| host_of(&t.url)).unwrap_or_default();
                let b = self.core.blocker.borrow();
                let mut d = json!({"host": host, "enabled": b.enabled, "ready": !b.ext_id.is_empty(), "version": b.version});
                drop(b);
                self.shield_extra(&mut d);
                d
            }
            "vpn" => {
                let mut d = self.vpn_json();
                d["countries"] = json!(vpn::COUNTRIES.iter().map(|(c, n)| json!([c, n])).collect::<Vec<_>>());
                d
            }
            "dl" => self.dl_json(false),
            _ => return,
        };
        let theme = theme_css(&self.core.store.borrow());
        let _ = self.pop.evaluate_script(&format!("show({},{},{})", Value::String(kind.into()), data, Value::String(theme)));
        self.pop_geom = (x, y, w, r);
    }

    fn menu_action(&mut self, id: &str, kind: &str, ctx: usize) {
        match (kind, id) {
            ("tab", "t_new") => {
                let i = self.new_tab_at(NEWTAB, "", false, ctx + 1, false);
                self.select(i);
            }
            ("tab", "t_reload") => {
                if let Some(c) = self.tabs.get(ctx).and_then(|t| t.view.as_ref()).and_then(core_of) {
                    unsafe {
                        let _ = c.Reload();
                    }
                }
            }
            ("tab", "t_dup") => {
                if let Some(t) = self.tabs.get(ctx) {
                    let (u, p) = (t.url.clone(), t.private);
                    let i = self.new_tab_at(&u, "", p, ctx + 1, false);
                    self.select(i);
                }
            }
            ("tab", "t_mute") => self.toggle_mute(ctx),
            ("tab", "t_bm") => self.toggle_star(ctx),
            ("tab", "t_close") => self.close(ctx),
            ("tab", "t_pin") => {
                if let Some(t) = self.tabs.get_mut(ctx) {
                    t.pinned = !t.pinned;
                    if t.pinned {
                        self.bump("pins", 1);
                    }
                    self.pin_order();
                    self.sync();
                    self.save_session();
                }
            }
            ("tab", "t_qr") => {
                let Some(t) = self.tabs.get(ctx) else { return };
                let url = t.url.clone();
                let title = t.title.clone();
                if !(url.starts_with("http://") || url.starts_with("https://")) || is_internal(&url) {
                    self.toast("Brust pages can't be opened on another device");
                    return;
                }
                match qr_svg(&url) {
                    Some(svg) => {
                        let (x, y, _, _) = self.pop_geom;
                        self.pop_open("qr", json!({"svg": svg, "url": url, "title": title}), x, y, 290.0, false, true);
                        self.bump("qr", 1);
                    }
                    None => self.toast("That address is too long for a QR code"),
                }
            }
            ("tab", "t_copy") => {
                if let Some(u) = self.tabs.get(ctx).map(|t| t.url.clone()) {
                    let u = if is_internal(&u) { display_url(&u) } else { u };
                    let _ = self.bar.evaluate_script(&format!("navigator.clipboard.writeText({}).then(()=>toast('Link copied'))", Value::String(u)));
                }
            }
            ("tab", "t_others") => {
                if ctx < self.tabs.len() {
                    let keep_id = self.tabs[ctx].id;
                    let (kept, gone): (Vec<Tab>, Vec<Tab>) = self.tabs.drain(..).partition(|t| t.id == keep_id || t.pinned);
                    self.tabs = kept;
                    for t in &gone {
                        self.remember_closed(t);
                    }
                    drop(gone);
                    self.close_cleanup();
                    let i = self.tabs.iter().position(|t| t.id == keep_id).unwrap_or(0);
                    self.active = i;
                    self.select(i);
                    self.save_session();
                }
            }
            ("tab", "t_left") => {
                if ctx < self.tabs.len() {
                    let keep_id = self.tabs[ctx].id;
                    let active_id = self.cur().map(|t| t.id);
                    let mut gone = Vec::new();
                    let mut kept = Vec::new();
                    for (j, t) in self.tabs.drain(..).enumerate() {
                        if j < ctx && !t.pinned {
                            gone.push(t);
                        } else {
                            kept.push(t);
                        }
                    }
                    self.tabs = kept;
                    for t in &gone {
                        self.remember_closed(t);
                    }
                    drop(gone);
                    self.close_cleanup();
                    let i = active_id.and_then(|a| self.tabs.iter().position(|t| t.id == a)).or_else(|| self.tabs.iter().position(|t| t.id == keep_id)).unwrap_or(0);
                    self.active = i;
                    self.select(i);
                    self.save_session();
                }
            }
            ("tab", "t_right") => {
                if ctx + 1 < self.tabs.len() {
                    let gone: Vec<Tab> = self.tabs.drain(ctx + 1..).collect();
                    for t in &gone {
                        self.remember_closed(t);
                    }
                    drop(gone);
                    self.close_cleanup();
                    let a = self.active.min(self.tabs.len() - 1);
                    self.select(a);
                    self.save_session();
                }
            }
            ("tab", "t_reopen") => self.command("reopen"),
            ("tab", "t_unsplit") => {
                self.split = None;
                self.select(self.active);
            }
            ("tab", "t_split") => {
                let (cur, other) = (self.cur().map(|t| t.id), self.tabs.get(ctx).map(|t| t.id));
                match (cur, other) {
                    (Some(c), Some(o)) if c != o => {
                        self.split = None;
                        self.split_with(c, o);
                    }
                    _ => self.split_toggle(),
                }
            }
            ("bm", _) => {
                let bm = self.core.store.borrow().bookmarks.get(ctx).map(|b| b.url.clone());
                if let Some(u) = bm {
                    match id {
                        "b_open" => self.go(&u),
                        "b_new" => self.new_tab(&u, false),
                        "b_private" => self.new_tab(&u, true),
                        "b_manage" => self.open_internal("bookmarks"),
                        "b_del" => {
                            self.store().bookmarks.retain(|b| b.url != u);
                            self.core.store.borrow().save_bookmarks();
                            self.sync();
                        }
                        _ => {}
                    }
                }
            }
            (_, other) => self.command(other),
        }
    }

    fn internal_msg(&mut self, id: u32, m: &str) {
        let from_internal = self.tabs.iter().find(|t| t.id == id).map(|t| is_internal(&t.url)).unwrap_or(false);
        if !from_internal {
            return;
        }
        let private = self.tabs.iter().find(|t| t.id == id).map(|t| t.private).unwrap_or(false);
        if let Some(rest) = m.strip_prefix("set:") {
            self.spare = None;
            let Some((key, val)) = rest.split_once(':') else { return };
            let Ok(v) = serde_json::from_str::<Value>(val) else { return };
            if !SETTING_KEYS.contains(&key) {
                return;
            }
            self.store().set(key, v.clone());
            match key {
                "theme" | "accent" => {
                    if key == "theme" {
                        self.bump("themes", 1);
                    }
                    self.apply_theme();
                    self.apply_look();
                }
                "uiFont" | "pageFont" | "cursor" => self.apply_look(),
                "forgetSites" => {
                    if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                        self.at_least("forget", 1);
                    }
                    self.check_forget();
                }
                "discordRpc" | "discordId" | "discordText" | "discordState" => self.presence(),
                "bookmarksBar" => {
                    self.layout();
                    self.sync();
                }
                "adblock" => self.set_adblock(v.as_bool().unwrap_or(true)),
                "tracking" => {
                    if let Some(c) = self.cur_core() {
                        self.apply_tracking_with(&c);
                    }
                }
                "country" => {
                    if self.core.store.borrow().s("vpn") == "tor" {
                        let cc = v.as_str().unwrap_or("any").to_string();
                        vpn::set_country(self.core.store.borrow().dir.clone(), cc, self.proxy.clone());
                    }
                }
                "search" => self.sync(),
                "identity" => {
                    let cores: Vec<ICoreWebView2> = self.tabs.iter().filter_map(|t| t.view.as_ref()).filter_map(core_of).collect();
                    for c in cores {
                        self.apply_identity(&c);
                    }
                    self.toast("Reload a page to use the new browser identity");
                }
                _ => {}
            }
        } else if let Some(h) = m.strip_prefix("unallow:") {
            self.store().set_allowed(h, false);
            self.core.blocker.borrow_mut().allow.remove(h);
        } else if m == "restart" {
            self.restart = true;
            self.quit = true;
        } else if m == "import" || m.starts_with("import:") {
            let w = m.strip_prefix("import:").map(String::from);
            self.start_import(w.as_deref());
        } else if m == "ubdash" {
            self.pop_action("shield:dash");
        } else if m == "listupdate" {
            adblock::ensure(self.core.store.borrow().dir.clone(), self.proxy.clone(), true);
        } else if m == "cleardata" {
            let _ = self.bar.clear_all_browsing_data();
            self.store().clear_history();
            self.toast("Browsing data cleared");
        } else if m == "histclear" {
            self.store().clear_history();
        } else if let Some(rest) = m.strip_prefix("histdel:") {
            if let Some((ts, url)) = rest.split_once(':') {
                if let Ok(ts) = ts.parse::<u64>() {
                    self.store().delete_history(url, ts);
                }
            }
        } else if let Some(u) = m.strip_prefix("bmdel:") {
            let u = u.to_string();
            self.store().bookmarks.retain(|b| b.url != u);
            self.core.store.borrow().save_bookmarks();
            self.sync();
        } else if let Some(j) = m.strip_prefix("bmedit:") {
            if let Ok(v) = serde_json::from_str::<Value>(j) {
                let (old, t, u) = (v["old"].as_str().unwrap_or(""), v["t"].as_str().unwrap_or(""), v["u"].as_str().unwrap_or(""));
                if !u.is_empty() {
                    let mut s = self.store();
                    if let Some(b) = s.bookmarks.iter_mut().find(|b| b.url == old) {
                        b.url = u.to_string();
                        b.title = t.to_string();
                    }
                    s.save_bookmarks();
                }
                self.sync();
            }
        } else if let Some(j) = m.strip_prefix("newtab:") {
            if !private {
                if let Ok(v) = serde_json::from_str::<Value>(j) {
                    self.store().set("newtab", v);
                }
            }
        } else if let Some(b) = m.strip_prefix("bg:") {
            let bytes = unbase64(b);
            if bytes.len() > 100 {
                let path = self.core.store.borrow().dir.join("bg.jpg");
                store::write_atomic(&path, &bytes);
            }
        } else if m == "daily" {
            fetch_daily(self.core.store.borrow().dir.clone(), self.proxy.clone());
        } else if m == "default" {
            let _ = std::process::Command::new("explorer.exe").arg("ms-settings:defaultapps?registeredAppUser=Brust").spawn();
        } else if m == "downloads" {
            self.command("downloads");
        } else if m == "update" {
            let store = self.core.store.borrow();
            updater::check(net::Route::new(&store.s("vpn"), &store.s("proxy")), store.dir.clone(), self.proxy.clone(), true);
            drop(store);
            self.toast("Checking for updates\u{2026}");
        } else if m == "datafolder" {
            let d = self.core.store.borrow().dir.clone();
            sys::open_path(&d);
        } else if m == "wrappedseen" {
            let (y, _, _, _) = stats::today();
            self.store().set("wrappedSeen", json!(y));
        } else if let Some(h) = m.strip_prefix("allowsite:") {
            self.core.look_ok.borrow_mut().insert(guard::registrable(h));
        } else if let Some(rest) = m.strip_prefix("font:") {
            let Some((name, b64)) = rest.split_once(':') else { return };
            let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "ttf"));
            let ext = ext.to_ascii_lowercase();
            let stem = look::safe_name(stem);
            let bytes = unbase64(b64);
            if stem.is_empty() || !matches!(ext.as_str(), "ttf" | "otf" | "woff" | "woff2") || bytes.len() < 100 || bytes.len() > 8_000_000 {
                self.toast("That font file could not be used");
                return;
            }
            let dir = look::fonts_dir(&self.core.store.borrow().dir);
            let _ = std::fs::create_dir_all(&dir);
            store::write_atomic(&dir.join(format!("{}.{}", stem, ext)), &bytes);
            self.store().set("uiFont", json!(stem));
            self.apply_look();
            self.reload_internal(id);
        } else if let Some(name) = m.strip_prefix("fontdel:") {
            let dir = look::fonts_dir(&self.core.store.borrow().dir);
            for (n, file) in look::imported(&self.core.store.borrow().dir) {
                if n == name {
                    let _ = std::fs::remove_file(dir.join(file));
                }
            }
            if self.core.store.borrow().s("uiFont") == name {
                self.store().set("uiFont", json!(""));
            }
            self.apply_look();
            self.reload_internal(id);
        } else if let Some(b64) = m.strip_prefix("cursorfile:") {
            let bytes = unbase64(b64);
            if bytes.len() < 50 || bytes.len() > 96_000 {
                self.toast("Pick a small PNG image, 32 by 32 pixels works best");
                return;
            }
            store::write_atomic(&self.core.store.borrow().dir.join("cursor.png"), &bytes);
            self.store().set("cursor", json!("custom"));
            self.apply_look();
            self.reload_internal(id);
        } else if m == "extlist" {
            if let Some(c) = core_of(&self.bar) {
                extstore::list(&c, self.core.store.borrow().dir.clone(), self.proxy.clone());
            }
        } else if let Some(rest) = m.strip_prefix("ext:") {
            let Some((act, eid)) = rest.split_once(':') else { return };
            let act: &'static str = match act {
                "on" => "on",
                "off" => "off",
                "remove" => "remove",
                _ => return,
            };
            if let Some(c) = core_of(&self.bar) {
                extstore::act(&c, self.core.store.borrow().dir.clone(), eid.to_string(), act, self.proxy.clone());
            }
        } else if let Some(rest) = m.strip_prefix("extopen:") {
            if let Some((eid, page)) = rest.split_once(':') {
                if eid.len() == 32 && eid.bytes().all(|b| b.is_ascii_lowercase()) && !page.contains("..") && !page.is_empty() {
                    self.new_tab(&format!("chrome-extension://{}/{}", eid, page.trim_start_matches('/')), false);
                }
            }
        } else if let Some(rest) = m.strip_prefix("extfile:") {
            let Some((name, b64)) = rest.split_once(':') else { return };
            let bytes = unbase64(b64);
            let key = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name).to_string();
            let res = extstore::unpack(&self.core.store.borrow().dir, &key, &bytes);
            let _ = self.proxy.send_event(Ev::ExtFetched(res));
        } else if m == "breach" {
            self.at_least("breach", 1);
        } else if m == "webstore" {
            self.new_tab("https://chromewebstore.google.com/category/extensions", false);
        } else if m == "discordportal" {
            self.new_tab("https://discord.com/developers/applications", false);
        }
    }

    fn store_button(&self, text: &str) {
        let js = format!("(()=>{{const b=document.getElementById('rb-add');if(b){{b.textContent={};b.disabled=false}}}})()", Value::String(text.to_string()));
        for t in &self.tabs {
            if t.url.starts_with("https://chromewebstore.google.com/") {
                if let Some(v) = t.view.as_ref() {
                    let _ = v.evaluate_script(&js);
                }
            }
        }
    }

    fn reload_internal(&self, id: u32) {
        if let Some(v) = self.tabs.iter().find(|t| t.id == id).and_then(|t| t.view.as_ref()) {
            let _ = v.evaluate_script("location.reload()");
        }
    }

    fn apply_look(&mut self) {
        self.spare = None;
        let (internal, web) = {
            let s = self.core.store.borrow();
            (look::internal_css(&s), look::update_script(&s))
        };
        let js = format!("setLook({})", Value::String(internal));
        let _ = self.bar.evaluate_script(&js);
        let _ = self.pop.evaluate_script(&js);
        for t in &self.tabs {
            if let Some(v) = t.view.as_ref() {
                let _ = v.evaluate_script(&web);
            }
        }
        self.sync();
        self.schedule_warm();
    }

    fn page_msg(&mut self, id: u32, m: &str, trusted: bool) {
        let active = self.cur().map(|t| t.id) == Some(id);
        if let Some(k) = m.strip_prefix("key:") {
            const WEB_KEYS: &[&str] = &["dismiss", "esc", "new", "private", "reopen", "closecur", "focus", "fs", "star", "bmbar", "history", "bookmarks", "downloads", "find", "print", "zoomin", "zoomout", "zoomreset", "reload", "hardreload", "back", "fwd", "home", "next", "prev", "settings", "dup", "mute", "pin", "split"];
            let ok = trusted || WEB_KEYS.contains(&k) || (k.starts_with("tabn:") && k.len() == 6);
            if active && ok {
                if k == "dismiss" {
                    self.command("dismiss");
                } else {
                    self.command(k);
                }
            }
        } else if let Some(v) = m.strip_prefix("fs:") {
            if active {
                self.set_fullscreen(v == "1");
            }
        } else if m == "ck:1" {
            self.bump("banners", 1);
        } else if m == "clip:block" {
            let host = self.tabs.iter().find(|t| t.id == id).map(|t| host_of(&t.url)).unwrap_or_default();
            self.toast(&format!("Brust stopped {} from changing what you copied", if host.is_empty() { "a page".to_string() } else { host }));
            self.bump("guard", 1);
        } else if let Some(h) = m.strip_prefix("pw:") {
            if self.core.store.borrow().b("breachCheck") {
                let h = h.to_string();
                self.breach(id, &h);
            }
        } else if let Some(v) = m.strip_prefix("vid:") {
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                t.video = v == "1";
            }
        } else if let Some(eid) = m.strip_prefix("ext:add:") {
            let on_store = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.starts_with("https://chromewebstore.google.com/")).unwrap_or(false);
            if on_store && extstore::valid_id(eid) {
                let store = self.core.store.borrow();
                let route = net::Route::new(&store.s("vpn"), &store.s("proxy"));
                let dir = store.dir.clone();
                drop(store);
                self.toast("Downloading the extension…");
                extstore::fetch(dir, eid.to_string(), route, self.proxy.clone());
            }
        } else if let (Some(r), true) = (m.strip_prefix("rb:"), trusted) {
            self.internal_msg(id, r);
        }
    }

    fn handle(&mut self, ev: Ev) {
        match ev {
            Ev::Ui(m) => self.command(&m),
            Ev::Pop(m) => {
                dbg(&format!("pop msg {}", m.chars().take(80).collect::<String>()));
                if let Some(h) = m.strip_prefix("h:").and_then(|v| v.parse::<f64>().ok()) {
                    if !self.pop_kind.is_empty() {
                        self.pop_resize(h);
                    }
                } else if let Some(i) = m.strip_prefix("pick:").and_then(|v| v.parse::<usize>().ok()) {
                    self.pick_sugg(i, false);
                } else if let Some(a) = m.strip_prefix("act:") {
                    let a = a.to_string();
                    self.pop_action(&a);
                } else if let Some(q) = m.strip_prefix("find:") {
                    let q = q.to_string();
                    self.find(&q, 0);
                } else if m == "findnext" || m == "findprev" || m == "findclose" {
                    self.pop_action(&m);
                } else if m == "vpn:toggle" {
                    self.pop_action("vpn:toggle");
                }
            }
            Ev::Page(id, m, trusted) => self.page_msg(id, &m, trusted),
            Ev::Title(id, t) => {
                let mut url = None;
                if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                    tab.title = t.clone();
                    if !tab.private && !is_internal(&tab.url) {
                        url = Some(tab.url.clone());
                    }
                }
                if let Some(u) = url {
                    self.store().title_for(&u, &t);
                }
                self.sync();
            }
            Ev::Load(id, started, url) => {
                let logo = self.core.logo.clone();
                let mut record = None;
                if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                    if started && !is_internal(&url) && is_internal(&tab.url) {
                        if let Some(v) = tab.view.as_ref() {
                            let _ = v.set_background_color(WHITE);
                        }
                    }
                    if started && host_of(&url) != host_of(&tab.url) && !is_internal(&url) {
                        tab.fav.clear();
                    }
                    if started && perms::origin_of(&url) != perms::origin_of(&tab.url) {
                        perms::drop_tab(id);
                    }
                    if is_internal(&url) {
                        tab.fav = logo;
                    }
                    tab.url = url.clone();
                    tab.loading = started;
                    if !started && !tab.private && !is_internal(&url) && (url.starts_with("http://") || url.starts_with("https://")) {
                        record = Some((url.clone(), tab.title.clone()));
                    }
                }
                if let Some((u, _)) = record.as_ref() {
                    let h = host_of(u);
                    if !h.is_empty() && !h.starts_with("localhost") && !h.starts_with("127.") {
                        self.core.stats.borrow_mut().visit(&h);
                    }
                }
                if !started && self.cur().map(|t| t.id) == Some(id) {
                    self.schedule_capture(id, 1200);
                }
                if record.is_some() {
                    self.bump("pages", 1);
                    let hour = (store::now() % 86400) / 3600;
                    let local = (hour as i64 + sys::utc_offset_hours()).rem_euclid(24);
                    if (2..5).contains(&local) {
                        self.at_least("night", 1);
                    }
                }
                if started {
                    self.check_forget();
                }
                if let Some((u, t)) = record {
                    let mut s = self.store();
                    s.add_history(&u, &t);
                    let host = host_of(&u);
                    if !host.is_empty() && !host.starts_with("localhost") && !host.starts_with("127.") {
                        let origin = u.splitn(4, '/').take(3).collect::<Vec<_>>().join("/") + "/";
                        s.visit_site(host, origin);
                    }
                    let n = s.sites.len() as u64;
                    drop(s);
                    self.at_least("sites", n);
                    self.save_session();
                }
                if !started && self.cur().map(|t| t.id) == Some(id) {
                    self.read_zoom();
                }
                self.sync();
            }
            Ev::FavPng(id, png) => {
                if png.len() < 60_000 {
                    if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                        if !is_internal(&tab.url) {
                            tab.fav = format!("data:image/png;base64,{}", base64(&png));
                        }
                    }
                    self.sync();
                }
                if let Some(tab) = self.tabs.iter().find(|x| x.id == id) {
                    let host = host_of(&tab.url);
                    if !tab.private && !is_internal(&tab.url) && !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
                        let dir = self.core.store.borrow().dir.join("favs");
                        let _ = std::fs::create_dir_all(&dir);
                        let file = dir.join(format!("{}.png", host));
                        let fresh = !file.exists();
                        if std::fs::metadata(&file).map(|m| m.len() as usize != png.len()).unwrap_or(true) {
                            store::write_atomic(&file, &png);
                        }
                        if fresh && self.spare.is_some() {
                            self.spare = None;
                            self.schedule_warm();
                        }
                    }
                }
            }
            Ev::Fav(id, u) => {
                let mut remember = None;
                if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                    if !is_internal(&tab.url) && (u.starts_with("http") || u.starts_with("data:")) {
                        if !tab.private {
                            remember = Some(host_of(&tab.url));
                        }
                        tab.fav = u.clone();
                    }
                }
                if let Some(host) = remember {
                    self.store().set_fav(&host, &u);
                }
                self.sync();
            }
            Ev::Hist(id, b, f) => {
                if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                    tab.back = b;
                    tab.fwd = f;
                }
                self.sync();
            }
            Ev::Audio(id, playing) => {
                if let Some(tab) = self.tabs.iter_mut().find(|x| x.id == id) {
                    tab.audio = playing;
                }
                self.sync();
            }
            Ev::NewWindow(u, private) => self.new_tab(&u, private),
            Ev::Imported(imp) => self.finish_import(*imp),
            Ev::Warm => self.warm_spare(),
            Ev::ExtFetched(res) => match res {
                Ok((dir, name)) => {
                    if let Some(c) = core_of(&self.bar) {
                        extstore::add(&c, self.core.store.borrow().dir.clone(), dir, name, self.proxy.clone());
                    }
                }
                Err(e) => {
                    self.toast(&e);
                    self.store_button(&format!("Could not add"));
                }
            },
            Ev::ExtDone(res) => match res {
                Ok(name) => {
                    self.toast(&format!("Added {} to Brust", name));
                    self.store_button("Added to Brust");
                    let n = extstore::index(&self.core.store.borrow().dir).len() as u64;
                    self.at_least("extensions", n);
                    if let Some(c) = core_of(&self.bar) {
                        extstore::list(&c, self.core.store.borrow().dir.clone(), self.proxy.clone());
                    }
                }
                Err(e) => {
                    self.toast(&e);
                    self.store_button("Could not add");
                }
            },
            Ev::ExtList(list) => {
                for t in &self.tabs {
                    if internal_path(&t.url) == "settings" {
                        if let Some(v) = t.view.as_ref() {
                            let _ = v.evaluate_script(&format!("window.extList&&extList({})", list));
                        }
                    }
                }
            }
            Ev::Breach(host, n) => {
                self.at_least("breach", 1);
                if n > 0 {
                    let site = if host.is_empty() { String::from("this site") } else { host };
                    self.toast(&format!("Warning: the password you just used on {} has appeared in {} data breaches. Change it.", site, n));
                }
            }
            Ev::Focus(id) => {
                if let Some((a, b)) = self.split_live() {
                    if (id == a || id == b) && self.cur().map(|t| t.id) != Some(id) {
                        if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
                            self.active = i;
                            self.read_zoom();
                            self.sync();
                        }
                    }
                }
            }
            Ev::Forget(domain, json) => self.delete_cookies(&domain, &json),
            Ev::DlStart(id, url, path, total, private) => {
                let name = downloads::name_of(&path);
                self.dls.insert(0, downloads::Dl { id, name, path, url, total, got: 0, state: "going".into(), at: store::now(), private });
                self.dls.truncate(300);
                self.dl_seq += 1;
                self.dl_progress();
                self.dl_save();
                if self.tabs.len() > 1 {
                    if let Some(i) = self.tabs.iter().position(|t| (t.url.is_empty() || t.url == "about:blank") && !t.back && !t.loading) {
                        self.close(i);
                    }
                }
                self.sync();
                self.panel_refresh("dl");
            }
            Ev::DlProg(id, got, total) => {
                if let Some(d) = self.dls.iter_mut().find(|d| d.id == id) {
                    d.got = got;
                    if total > 0 {
                        d.total = total;
                    }
                    if d.state == "paused" {
                        d.state = "going".into();
                    }
                }
                if self.pop_kind == "dl" {
                    let _ = self.pop.evaluate_script(&format!("dlProg({},{},{})", id, got, total));
                }
                if self.dl_progress() {
                    self.sync();
                }
            }
            Ev::DlState(id, state, path, got) => {
                let mut finished = false;
                if let Some(d) = self.dls.iter_mut().find(|d| d.id == id) {
                    if !path.is_empty() {
                        d.name = downloads::name_of(&path);
                        d.path = path;
                    }
                    if got > 0 {
                        d.got = got;
                    }
                    if state == "done" && d.total <= 0 {
                        d.total = d.got;
                    }
                    finished = state == "done" && d.state != "done";
                    d.state = state;
                }
                if finished {
                    self.dl_ok += 1;
                    self.bump("downloads", 1);
                }
                self.dl_progress();
                self.dl_save();
                self.sync();
                self.panel_refresh("dl");
            }
            Ev::Capture(id) => self.capture(id),
            Ev::ImportDone(meta, added, failed) => self.import_report(*meta, added, failed),
            Ev::Perm(tab, _) => {
                if self.cur().map(|t| t.id) == Some(tab) {
                    self.perm_show();
                } else {
                    self.sync();
                }
            }
            Ev::Update(tag, st) => {
                let js = match st {
                    0 => format!("utoast({},'')", Value::String(format!("Updating Brust to {}\u{2026}", tag))),
                    1 => format!("utoast({},'Restart')", Value::String(format!("Brust {} is ready", tag))),
                    2 => format!("utoastHide();toast({})", Value::String("The update didn't finish. Brust will try again later".into())),
                    3 => format!("toast({})", Value::String("Couldn't reach GitHub to check for updates".into())),
                    _ => format!("toast({})", Value::String(format!("Brust is up to date (v{})", tag))),
                };
                let _ = self.bar.evaluate_script(&js);
            }
            Ev::Thumb(id, ok) => {
                let dir = self.core.store.borrow().dir.join("thumbs");
                let tmp = dir.join(format!("{}.tmp", id));
                if ok && std::fs::rename(&tmp, dir.join(format!("{}.jpg", id))).is_ok() {
                    let v = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(1);
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                        t.thumb = v;
                    }
                } else {
                    let _ = std::fs::remove_file(tmp);
                }
            }
            Ev::Sweep => {
                self.sleep_tabs();
                if sys::is_foreground(self.window.hwnd()) && !self.window.is_minimized() {
                    self.bump("minutes", 1);
                }
                if let Some(id) = self.cur().map(|t| t.id) {
                    self.capture(id);
                }
                self.flush_stats();
            }
            Ev::HttpsFallback(id, url) => {
                let h = host_of(&url);
                self.core.https_exempt.borrow_mut().insert(h);
                let plain = format!("http://{}", &url[8..]);
                if let Some(v) = self.tabs.iter().find(|t| t.id == id).and_then(|t| t.view.as_ref()) {
                    let _ = v.load_url(&plain);
                }
                self.toast("This site has no secure version, so it was opened over plain http");
            }
            Ev::Redirect(id, url) => {
                if let Some(v) = self.tabs.iter().find(|t| t.id == id).and_then(|t| t.view.as_ref()) {
                    let _ = v.load_url(&url);
                }
            }
            Ev::IpInfo(s) => {
                let _ = self.pop.evaluate_script(&format!("setIp({})", Value::String(s)));
            }
            Ev::Open(u) if u.starts_with("--") => {
                let c = u.trim_start_matches("--cmd:").trim_start_matches("--").to_string();
                self.command(&c);
            }
            Ev::Open(u) => {
                self.window.set_minimized(false);
                self.window.set_visible(true);
                self.window.set_focus();
                let url = to_url(&self.core.store.borrow(), &u);
                self.new_tab(&url, false);
            }
            Ev::ExtReady(path, updated) => {
                let on = self.core.blocker.borrow().enabled;
                if let Some(c) = core_of(&self.bar) {
                    adblock::install(&c, path, updated, on, self.proxy.clone());
                }
            }
            Ev::ExtInstalled(id) => {
                let v = adblock::installed_version(&self.core.store.borrow().dir);
                {
                    let mut b = self.core.blocker.borrow_mut();
                    b.ext_id = id;
                    b.version = v;
                }
                self.sync();
                self.panel_refresh("shield");
            }            Ev::ListFailed => {}
            Ev::Vpn(state, pct, msg) => {
                let first_on = state == "on" && self.core.vpn.borrow().0 != "on";
                if state == "on" {
                    self.at_least("vpn", 1);
                    let cc = self.core.store.borrow().s("country");
                    let got = self.core.stats.borrow_mut().country(&cc);
                    self.celebrate(got);
                }
                *self.core.vpn.borrow_mut() = (state, pct, msg);
                if first_on && !self.vpn_reloaded {
                    self.vpn_reloaded = true;
                    self.reload_tabs();
                }
                self.sync();
                self.panel_refresh("vpn");
            }
            Ev::VpnSwitched => {
                *self.core.vpn.borrow_mut() = ("on".into(), 100, String::new());
                self.reload_active();
                self.toast("VPN location changed");
                self.sync();
                self.panel_refresh("vpn");
            }
            Ev::Shot(p) => {
                if p.is_empty() {
                    self.toast("Screenshot failed");
                } else {
                    self.last_shot = p;
                    self.toast("Screenshot saved to Pictures\\Brust - click to open");
                }
            }
            Ev::FindCount(n) => {
                let _ = self.pop.evaluate_script(&format!("setFind({})", n));
            }
            Ev::Daily => {
                for t in &self.tabs {
                    if is_newtab(&t.url) {
                        if let Some(v) = t.view.as_ref() {
                            let _ = v.evaluate_script("RB.today=RB.today+'.'+Date.now();applyBg()");
                        }
                    }
                }
            }
            Ev::Deactivated(which) => {
                dbg(&format!("deactivated {} kind={}", which, self.pop_kind));
                if which == 1 && self.pop_kind != "suggest" && self.pop_kind != "perm" && !self.pop_kind.is_empty() {
                    self.pop_hide();
                } else if which == 0 && self.pop_kind == "suggest" {
                    self.pop_hide();
                }
            }
            Ev::BlurHide => {
                if self.pop_kind == "suggest" {
                    self.pop_hide();
                }
            }
        }
    }

    fn save_window(&self) {
        if self.fullscreen || self.window.is_minimized() {
            return;
        }
        let max = self.window.is_maximized();
        let p = self.window.outer_position().unwrap_or(PhysicalPosition::new(100, 100));
        let s = self.window.inner_size();
        let dir = self.core.store.borrow().dir.clone();
        let _ = std::fs::write(dir.join("window.txt"), format!("{} {} {} {} {}", p.x, p.y, s.width, s.height, max as u8));
    }
}

fn auth_popup(url: &str) -> bool {
    if url == "about:blank" {
        return true;
    }
    let Some((scheme, rest)) = url.split_once("://") else { return false };
    if !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    let (host, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let host = host.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("").to_ascii_lowercase();
    let path = path.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
    const HOSTS: &[&str] = &[
        "accounts.google.com", "accounts.youtube.com", "appleid.apple.com", "login.microsoftonline.com", "login.live.com",
        "login.microsoft.com", "id.twitch.tv", "accounts.spotify.com", "login.yahoo.com", "auth.riotgames.com",
        "account.xbox.com", "api.login.yahoo.com", "www.paypal.com", "checkout.paypal.com", "js.stripe.com", "hooks.stripe.com",
    ];
    if HOSTS.contains(&host.as_str()) || host.ends_with(".auth0.com") || host.ends_with(".okta.com") || host.ends_with(".b2clogin.com") {
        return true;
    }
    let hostp = |h: &str, p: &str| (host == h || host.ends_with(&format!(".{}", h))) && path.starts_with(p);
    if hostp("discord.com", "/oauth2") || hostp("discord.com", "/api/oauth2") || hostp("github.com", "/login") || hostp("steamcommunity.com", "/openid")
        || hostp("facebook.com", "/dialog") || hostp("facebook.com", "/v") || hostp("facebook.com", "/login") || hostp("x.com", "/i/oauth2")
        || hostp("twitter.com", "/i/oauth2") || hostp("twitter.com", "/oauth") || hostp("roblox.com", "/oauth")
    {
        return true;
    }
    ["/oauth", "/oauth2/", "/authorize", "/openid", "/sso/", "/saml"].iter().any(|k| path.starts_with(k) || path.contains(&format!("{}", k)) && path.contains("auth"))
}

fn test_secs(name: &str) -> Option<u64> {
    if sys::suffix().is_empty() {
        return None;
    }
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn sleep_after() -> Duration {
    Duration::from_secs(test_secs("BRUST_SLEEP_SECS").unwrap_or(300))
}

fn discard_after() -> Duration {
    Duration::from_secs(test_secs("BRUST_DISCARD_SECS").unwrap_or(20 * 60))
}

fn ipc_trusted(src: &str) -> bool {
    let Some((scheme, rest)) = src.split_once("://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    (scheme.eq_ignore_ascii_case("rb") || scheme.eq_ignore_ascii_case("http")) && (host == "rb.localhost" || host == "app")
}

fn qr_svg(text: &str) -> Option<String> {
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M).ok()?;
    let w = code.width();
    let colors = code.to_colors();
    let q = 2;
    let n = w + q * 2;
    let mut path = String::with_capacity(w * w * 6);
    for y in 0..w {
        for x in 0..w {
            if colors[y * w + x] == qrcode::Color::Dark {
                path.push_str(&format!("M{} {}h1v1h-1z", x + q, y + q));
            }
        }
    }
    Some(format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n} {n}" shape-rendering="crispEdges"><rect width="{n}" height="{n}" fill="#fff"/><path d="{path}" fill="#000"/></svg>"##))
}

trait HiddenSpawn {
    fn creation_flags_hidden(&mut self) -> &mut Self;
}

impl HiddenSpawn for std::process::Command {
    fn creation_flags_hidden(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(0x0800_0000)
    }
}

trait IfEmpty {
    fn if_empty(self, other: &str) -> String;
}

impl IfEmpty for String {
    fn if_empty(self, other: &str) -> String {
        if self.is_empty() { other.to_string() } else { self }
    }
}

fn saved_window(dir: &std::path::Path) -> Option<(i32, i32, u32, u32, bool)> {
    let t = std::fs::read_to_string(dir.join("window.txt")).ok()?;
    let v: Vec<i64> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if v.len() < 5 || v[2] < 400 || v[3] < 300 {
        return None;
    }
    Some((v[0] as i32, v[1] as i32, v[2] as u32, v[3] as u32, v[4] == 1))
}

fn build_retry<F: FnMut() -> wry::Result<WebView>>(mut f: F) -> WebView {
    for _ in 0..60 {
        if let Ok(v) = f() {
            return v;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    match f() {
        Ok(v) => v,
        Err(e) => {
            sys::tell(&format!("Brust could not start the web engine: {}", e));
            std::process::exit(1);
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        use std::io::Write;
        let bt = std::backtrace::Backtrace::force_capture();
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(sys::data_dir().join("crash.log")) {
            let _ = writeln!(f, "{} {}\n{}\n", store::now(), info, bt);
        }
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.iter().any(|a| a == "--install" || a == "--uninstall") {
        sys::prepare_loader();
    }
    if args.iter().any(|a| a == "--install") {
        match sys::install() {
            Ok(exe) => {
                if !args.iter().any(|a| a == "--quiet") {
                    let _ = std::process::Command::new(exe).spawn();
                }
            }
            Err(e) => sys::tell(&format!("Install failed: {}", e)),
        }
        return;
    }
    if args.iter().any(|a| a == "--uninstall") {
        if sys::ask(0, "Remove Brust from this PC?") {
            sys::uninstall();
        }
        return;
    }
    if sys::suffix().is_empty() && !args.iter().any(|a| a.starts_with("--")) {
        let inst = sys::install_dir().join(format!("{}.exe", sys::APP));
        let me = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok());
        if !inst.exists() && me.is_some() && me != inst.canonicalize().ok() {
            let marker = sys::data_dir().join("portable");
            if !marker.exists() {
                if sys::ask(0, "Install Brust for this user?\n\nThis adds Brust to the Start menu and lets you make it your default browser.\nChoose No to run it from this folder without installing.") {
                    match sys::install() {
                        Ok(exe) => {
                            let mut c = std::process::Command::new(exe);
                            if let Some(u) = args.iter().find(|a| !a.starts_with("--")) {
                                c.arg(u);
                            }
                            let _ = c.spawn();
                            return;
                        }
                        Err(e) => sys::tell(&format!("Install failed: {}", e)),
                    }
                } else {
                    let _ = std::fs::create_dir_all(sys::data_dir());
                    let _ = std::fs::write(&marker, b"1");
                }
            }
        } else if inst.exists() && me.is_some() && me != inst.canonicalize().ok() {
            let mine = env!("CARGO_PKG_VERSION");
            if let Some(have) = sys::file_version(&inst) {
                if updater::newer(mine, &have)
                    && sys::ask(0, &format!("Update the installed Brust from {} to {}?\n\nYour tabs, settings and sign-ins are kept.", have, mine))
                {
                    match sys::install() {
                        Ok(exe) => {
                            let _ = std::process::Command::new(exe).spawn();
                            return;
                        }
                        Err(e) => sys::tell(&format!("Update failed: {}", e)),
                    }
                }
            }
        }
    }
    let relaunch = args.iter().any(|a| a == "--relaunch");
    let target = args.iter().find(|a| !a.starts_with("--")).cloned().unwrap_or_default();
    let cmd_arg = args.iter().find(|a| a.starts_with("--cmd:") || *a == "--import").cloned();
    let mut first = sys::first_instance();
    if relaunch && !first {
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(150));
            sys::release_instance();
            if sys::first_instance() {
                first = true;
                break;
            }
        }
    }
    if !first && sys::forward(cmd_arg.as_deref().unwrap_or(&target)) {
        return;
    }

    let data = sys::data_dir();
    let mut store = Store::load(data.clone());
    if store.b("clearOnExit") {
        let d = data.join("EBWebView").join("Default");
        for p in ["Network\\Cookies", "Network\\Cookies-journal", "Local Storage", "Session Storage", "IndexedDB", "Service Worker", "Cache", "Code Cache", "GPUCache", "WebStorage", "Shared Dictionary"] {
            let x = d.join(p);
            if x.is_dir() {
                let _ = std::fs::remove_dir_all(&x);
            } else {
                let _ = std::fs::remove_file(&x);
            }
        }
    }
    if store.b("historyOnExit") {
        store.clear_history();
    }
    let before = store.history.len();
    store.history.retain(|h| !h.url.contains("://rb.app") && !h.url.contains("://rb.localhost"));
    if store.history.len() != before {
        store.save_history();
    }
    let theme = ui::theme(&store.s("theme"));
    let frame = ui::hex_rgba(theme.tab);
    let bar_bg = ui::hex_rgba(theme.bg);

    let mut browser_args = BASE_ARGS.to_string();
    if !store.b("smartscreen") {
        browser_args.push_str(",msSmartScreenProtection");
    }
    if store.b("forceDark") {
        browser_args.push_str(" --enable-features=WebContentsForceDark");
    }
    let vpn_mode = store.s("vpn");
    browser_args.push_str(&vpn::proxy_args(&vpn_mode, &store.s("proxy"), store.b("blockTelemetry"), store.b("smartscreen")));
    browser_args.push_str(" --disable-domain-reliability --no-pings");
    if store.b("blockTelemetry") {
        browser_args.push_str(" --disable-breakpad --no-report-upload --metrics-recording-only --disable-sync");
    }
    if store.b("webrtc") && vpn_mode == "off" {
        browser_args.push_str(" --force-webrtc-ip-handling-policy=default_public_interface_only");
    }
    if store.b("block3p") {
        browser_args.push_str(" --test-third-party-cookie-phaseout");
    }

    let event_loop = EventLoopBuilder::<Ev>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("Brust")
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_theme(Some(WinTheme::Dark))
        .with_background_color(frame)
        .with_min_inner_size(LogicalSize::new(500.0, 320.0))
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_visible(false);
    if let Ok(icon) = Icon::from_resource(1, None) {
        wb = wb.with_window_icon(Some(icon));
    }
    if let Ok(icon) = Icon::from_resource(1, Some(PhysicalSize::new(256, 256))) {
        wb = wb.with_taskbar_icon(Some(icon));
    }
    let mut maximize = false;
    if let Some((x, y, w, h, max)) = saved_window(&data) {
        let on_screen = event_loop.available_monitors().any(|m| {
            let p = m.position();
            let s = m.size();
            x + 100 > p.x && x < p.x + s.width as i32 - 100 && y + 20 > p.y && y < p.y + s.height as i32 - 60
        });
        if on_screen {
            wb = wb.with_position(PhysicalPosition::new(x, y)).with_inner_size(PhysicalSize::new(w, h));
        }
        maximize = max;
    }
    let window = wb.build(&event_loop).expect("window");
    if maximize {
        window.set_maximized(true);
    }
    sys::style_window(window.hwnd());
    sys::dark_menus();
    sys::listen(window.hwnd(), proxy.clone());

    let pop_win = WindowBuilder::new()
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_visible(false)
        .with_resizable(false)
        .with_focused(false)
        .with_skip_taskbar(true)
        .with_owner_window(window.hwnd())
        .with_background_color(frame)
        .with_inner_size(LogicalSize::new(280.0, 100.0))
        .build(&event_loop)
        .expect("popup");
    sys::make_popup(pop_win.hwnd());
    sys::style_window(pop_win.hwnd());
    sys::watch_activation(window.hwnd(), 0);
    sys::watch_activation(pop_win.hwnd(), 1);

    let mut ctx = WebContext::new(Some(data.clone()));
    let pui = proxy.clone();
    let w = window.inner_size().to_logical::<f64>(window.scale_factor()).width;
    let top = BAR_H + if store.b("bookmarksBar") { BM_H } else { 0.0 };
    let bar = build_retry(|| {
        let p = pui.clone();
        WebViewBuilder::with_web_context(&mut ctx)
            .with_additional_browser_args(&browser_args)
            .with_browser_extensions_enabled(true)
            .with_background_color(bar_bg)
            .with_bounds(App::rect(0.0, 0.0, w, top))
            .with_url(&format!("{}toolbar", INTERNAL))
            .with_custom_protocol("rb".into(), |_, req: Request<Vec<u8>>| static_page(req.uri().path(), ui::TOOLBAR))
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(Ev::Ui(req.body().clone()));
            })
            .build_as_child(&window)
    });
    let ppop = proxy.clone();
    let pop = build_retry(|| {
        let p = ppop.clone();
        WebViewBuilder::with_web_context(&mut ctx)
            .with_additional_browser_args(&browser_args)
            .with_browser_extensions_enabled(true)
            .with_background_color(frame)
            .with_bounds(App::rect(0.0, 0.0, 280.0, 100.0))
            .with_url(&format!("{}popup", INTERNAL))
            .with_custom_protocol("rb".into(), |_, req: Request<Vec<u8>>| static_page(req.uri().path(), pages::POPUP))
            .with_ipc_handler(move |req: Request<String>| {
                let _ = p.send_event(Ev::Pop(req.body().clone()));
            })
            .build_as_child(&pop_win)
    });

    let blocker = Rc::new(RefCell::new(Blocker::new(store.b("adblock"), store.allow_list())));
    let logo = {
        let s = core_store_logo_color(&(store.s("logoColor"), theme.light));
        let svg = include_str!("../res/logo.svg").replace("{C}", &s);
        format!("data:image/svg+xml;base64,{}", base64(svg.as_bytes()))
    };
    let startup = store.s("startup");
    let session = store.session();
    let newtab_daily = store.cfg["newtab"]["bg"]["type"].as_str() == Some("daily");
    let closed: Vec<Closed> = std::fs::read_to_string(data.join("closed.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|e| Some(Closed { url: e[0].as_str()?.to_string(), title: e[1].as_str().unwrap_or("").to_string(), private: false }))
        .collect();
    let split_ratio = store.cfg["splitRatio"].as_f64().unwrap_or(0.5).clamp(0.15, 0.85);
    let forget_start: Vec<String> = store.cfg["forgetSites"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    let stats = stats::Stats::load(&data);
    let core = Rc::new(Core {
        store: RefCell::new(store),
        blocker,
        vpn: RefCell::new(("off".into(), 0, String::new())),
        logo,
        https_exempt: Rc::new(RefCell::new(HashSet::new())),
        upgraded: Rc::new(RefCell::new(HashSet::new())),
        stats: RefCell::new(stats),
        ads: Rc::new(Cell::new(0)),
        look_ok: RefCell::new(HashSet::new()),
    });

    let mut app = App {
        window,
        bar,
        pop_win,
        pop,
        pop_kind: String::new(),
        pop_pending: None,
        pop_geom: (0, 0, 280.0, false),
        pop_ctx: 0,
        perm_data: None,
        was_min: false,
        sugg: Vec::new(),
        sugg_sel: 0,
        tabs: Vec::new(),
        active: 0,
        next_id: 1,
        ctx,
        proxy: proxy.clone(),
        closed,
        split: None,
        split_ratio,
        split_drag: false,
        split_hover: false,
        dls: downloads::load(&data),
        dl_ops: Rc::new(RefCell::new(std::collections::HashMap::new())),
        dl_seq: 0,
        dl_ok: 0,
        dl_pct: -1,
        pw_seen: HashSet::new(),
        forget_dirty: forget_start.into_iter().collect(),
        presence: String::new(),
        started: store::now(),
        mru: Vec::new(),
        seen: std::collections::HashMap::new(),
        asleep: HashSet::new(),
        spare: None,
        core,
        args: browser_args,
        fullscreen: false,
        quit: false,
        restart: false,
        vpn_reloaded: false,
        find_q: String::new(),
        last_shot: String::new(),
        zoom: 1.0,
        last_hide: (String::new(), std::time::Instant::now()),
        done: false,
    };

    if vpn_mode == "tor" {
        *app.core.vpn.borrow_mut() = ("connecting".into(), 0, "Starting".into());
        let c = app.core.store.borrow().s("country");
        vpn::start(data.clone(), c, proxy.clone());
    }

    let (saved, saved_active) = session;
    if !target.is_empty() || startup != "restore" || saved.is_empty() {
        for (u, t, p) in &saved {
            if startup == "restore" || *p {
                let n = app.tabs.len();
                let i = app.new_tab_at(u, t, false, n, true);
                app.tabs[i].pinned = *p;
            }
        }
        let url = to_url(&app.core.store.borrow(), &target);
        let n = app.tabs.len();
        let i = app.new_tab_at(&url, "", false, n, false);
        app.select(i);
    } else {
        for (u, t, p) in &saved {
            let n = app.tabs.len();
            let i = app.new_tab_at(u, t, false, n, true);
            app.tabs[i].pinned = *p;
        }
        let a = saved_active.min(app.tabs.len() - 1);
        app.select(a);
    }
    app.layout();
    app.window.set_visible(true);
    app.apply_theme();

    if let Some(c) = &cmd_arg {
        let _ = proxy.send_event(Ev::Open(c.clone()));
    }
    adblock::ensure(data.clone(), proxy.clone(), false);
    if newtab_daily {
        fetch_daily(data.clone(), proxy.clone());
    }
    let _ = std::fs::remove_dir_all(data.join("thumbs"));
    updater::cleanup();
    {
        let store = app.core.store.borrow();
        if updater::allowed() && store.cfg["autoUpdate"].as_bool() != Some(false) && updater::due(&store.dir) {
            updater::check(net::Route::new(&store.s("vpn"), &store.s("proxy")), store.dir.clone(), app.proxy.clone(), false);
        }
    }
    app.check_forget();
    app.presence();
    app.schedule_warm();
    {
        let p = proxy.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(60));
            if p.send_event(Ev::Sweep).is_err() {
                break;
            }
        });
    }

    let main_id = app.window.id();
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { window_id, event, .. } if window_id == main_id => match event {
                WindowEvent::CloseRequested => app.quit = true,
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    app.pop_hide();
                    app.min_check();
                    app.layout();
                    app.sync();
                }
                WindowEvent::Moved(_) => app.pop_hide(),
                WindowEvent::CursorMoved { position, .. } => app.split_mouse_move(position.x, position.y),
                WindowEvent::CursorLeft { .. } => app.split_mouse_move(-1.0, -1.0),
                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => app.split_mouse_button(state == ElementState::Pressed),
                _ => {}
            },
            Event::UserEvent(ev) => {
                app.handle(ev);
                app.presence();
            }
            _ => {}
        }
        if app.quit && !app.done {
            app.done = true;
            app.flush_stats();
            let dirty: Vec<String> = app.forget_dirty.drain().collect();
            for d in dirty {
                app.clear_site(&d);
            }
            if !app.presence.is_empty() {
                discord::send(discord::Msg::Clear);
            }
            app.save_window();
            app.save_session();
            {
                let mut s = app.core.store.borrow_mut();
                s.save_history();
                s.save_sites();
                s.save_cfg();
            }
            vpn::stop();
            sys::hide(app.pop_win.hwnd());
            app.window.set_visible(false);
            app.tabs.clear();
            if app.restart {
                sys::release_instance();
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe).arg("--relaunch").spawn();
                }
            }
            *flow = ControlFlow::Exit;
        }
    });
}

#[cfg(test)]
mod ipc_tests {
    use super::ipc_trusted;

    #[test]
    fn trusted_sources() {
        assert!(ipc_trusted("http://rb.localhost/settings"));
        assert!(ipc_trusted("http://RB.localhost:80/newtab?x=1"));
        assert!(ipc_trusted("rb://app/x"));
        assert!(!ipc_trusted("https://rb.localhost/settings"));
        assert!(!ipc_trusted("http://rb.localhost.evil.com/"));
        assert!(!ipc_trusted("http://evil.com/rb.localhost"));
        assert!(!ipc_trusted("http://rb.localhost@evil.com/"));
        assert!(!ipc_trusted("file:///C:/x.html"));
        assert!(!ipc_trusted("about:blank"));
        assert!(!ipc_trusted(""));
    }
}

#[cfg(test)]
mod popup_tests {
    use super::auth_popup;

    #[test]
    fn sign_in_popups() {
        assert!(auth_popup("https://accounts.google.com/o/oauth2/v2/auth?client_id=x"));
        assert!(auth_popup("https://accounts.google.com/gsi/select?x=1"));
        assert!(auth_popup("https://appleid.apple.com/auth/authorize"));
        assert!(auth_popup("https://discord.com/oauth2/authorize?client_id=1"));
        assert!(auth_popup("https://github.com/login/oauth/authorize"));
        assert!(auth_popup("https://example.com/oauth/authorize"));
        assert!(auth_popup("about:blank"));
        assert!(!auth_popup("https://www.youtube.com/watch?v=x"));
        assert!(!auth_popup("https://example.com/article"));
        assert!(!auth_popup("https://discord.com/channels/@me"));
        assert!(!auth_popup("http://accounts.google.com/"));
        assert!(!auth_popup("https://accounts.google.com.evil.com/"));
    }
}
