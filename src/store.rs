use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Hist {
    pub url: String,
    pub title: String,
    pub t: u64,
}

pub struct Bookmark {
    pub url: String,
    pub title: String,
}

pub struct Site {
    pub url: String,
    pub count: i64,
}

pub struct Store {
    pub dir: PathBuf,
    pub cfg: Value,
    pub history: Vec<Hist>,
    pub bookmarks: Vec<Bookmark>,
    pub sites: HashMap<String, Site>,
    pub favs: HashMap<String, String>,
    hist_unsaved: u32,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn defaults() -> Value {
    json!({
        "theme": "midnight",
        "accent": "#d4d4d8",
        "search": "duckduckgo",
        "startup": "restore",
        "bookmarksBar": false,
        "forceDark": false,
        "adblock": true,
        "cosmetic": true,
        "youtube": true,
        "allow": [],
        "tracking": "strict",
        "vpn": "off",
        "country": "any",
        "proxy": "",
        "identity": "default",
        "httpsOnly": true,
        "stripTracking": true,
        "fingerprint": true,
        "webrtc": true,
        "gpc": true,
        "block3p": false,
        "clearOnExit": false,
        "historyOnExit": false,
        "seasonal": true,
        "logoColor": "#ffffff",
        "smartscreen": false,
        "blockTelemetry": true,
        "autoUpdate": true,
        "memorySaver": true,
        "cookieBanners": "reject",
        "clipGuard": true,
        "breachCheck": true,
        "lookalike": true,
        "forgetSites": [],
        "uiFont": "",
        "pageFont": false,
        "cursor": "default",
        "discordRpc": false,
        "discordId": "",
        "discordText": "Browsing with Brust",
        "discordState": "none",
        "achievements": true,
        "newtab": Value::Null
    })
}

pub fn write_atomic(path: &Path, data: &[u8]) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, data).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

impl Store {
    pub fn load(dir: PathBuf) -> Store {
        let _ = std::fs::create_dir_all(&dir);
        let mut cfg = defaults();
        if let (Some(Value::Object(saved)), Value::Object(base)) = (read_json(&dir.join("config.json")), &mut cfg) {
            for (k, v) in saved {
                base.insert(k, v);
            }
        }
        let mut history = Vec::new();
        if let Some(Value::Array(a)) = read_json(&dir.join("history.json")) {
            for h in a {
                if let (Some(u), Some(t)) = (h["u"].as_str(), h["ts"].as_u64()) {
                    history.push(Hist { url: u.to_string(), title: h["t"].as_str().unwrap_or("").to_string(), t });
                }
            }
        }
        let mut bookmarks = Vec::new();
        if let Some(Value::Array(a)) = read_json(&dir.join("bookmarks.json")) {
            for b in a {
                if let Some(u) = b["u"].as_str() {
                    bookmarks.push(Bookmark { url: u.to_string(), title: b["t"].as_str().unwrap_or("").to_string() });
                }
            }
        }
        let mut sites = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(dir.join("sites.tsv")) {
            for line in text.lines() {
                let mut p = line.split('\t');
                if let (Some(h), Some(c), Some(u)) = (p.next(), p.next(), p.next()) {
                    if let Ok(c) = c.parse() {
                        sites.insert(h.to_string(), Site { url: u.to_string(), count: c });
                    }
                }
            }
        }
        let mut favs = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(dir.join("favs.tsv")) {
            for line in text.lines() {
                if let Some((h, u)) = line.split_once('\t') {
                    favs.insert(h.to_string(), u.to_string());
                }
            }
        }
        Store { dir, cfg, history, bookmarks, sites, favs, hist_unsaved: 0 }
    }

    pub fn s(&self, k: &str) -> String {
        self.cfg[k].as_str().unwrap_or("").to_string()
    }

    pub fn b(&self, k: &str) -> bool {
        self.cfg[k].as_bool().unwrap_or(false)
    }

    pub fn set(&mut self, k: &str, v: Value) {
        if let Value::Object(m) = &mut self.cfg {
            m.insert(k.to_string(), v);
        }
        self.save_cfg();
    }

    pub fn allow_list(&self) -> Vec<String> {
        self.cfg["allow"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default()
    }

    pub fn set_allowed(&mut self, host: &str, allowed: bool) {
        let mut list = self.allow_list();
        list.retain(|h| h != host);
        if allowed {
            list.push(host.to_string());
        }
        self.set("allow", json!(list));
    }

    pub fn save_cfg(&self) {
        write_atomic(&self.dir.join("config.json"), serde_json::to_string_pretty(&self.cfg).unwrap_or_default().as_bytes());
    }

    pub fn add_history(&mut self, url: &str, title: &str) {
        if url.contains("://rb.app") || url.contains("://rb.localhost") {
            return;
        }
        if let Some(last) = self.history.last_mut() {
            if last.url == url {
                last.t = now();
                if !title.is_empty() {
                    last.title = title.to_string();
                }
                return;
            }
        }
        self.history.push(Hist { url: url.to_string(), title: title.to_string(), t: now() });
        if self.history.len() > 6000 {
            self.history.drain(0..1000);
        }
        self.hist_unsaved += 1;
        if self.hist_unsaved >= 15 {
            self.save_history();
        }
    }

    pub fn title_for(&mut self, url: &str, title: &str) {
        for h in self.history.iter_mut().rev().take(30) {
            if h.url == url {
                h.title = title.to_string();
                break;
            }
        }
        for b in self.bookmarks.iter_mut() {
            if b.url == url && b.title.is_empty() {
                b.title = title.to_string();
            }
        }
    }

    pub fn save_history(&mut self) {
        self.hist_unsaved = 0;
        let a: Vec<Value> = self.history.iter().map(|h| json!({"u": h.url, "t": h.title, "ts": h.t})).collect();
        write_atomic(&self.dir.join("history.json"), serde_json::to_string(&a).unwrap_or_default().as_bytes());
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.sites.retain(|_, s| s.count < 0);
        self.save_history();
        self.save_sites();
    }

    pub fn delete_history(&mut self, url: &str, t: u64) {
        self.history.retain(|h| !(h.url == url && h.t == t));
        self.save_history();
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, url: &str, title: &str) -> bool {
        if self.is_bookmarked(url) {
            self.bookmarks.retain(|b| b.url != url);
            self.save_bookmarks();
            false
        } else {
            self.bookmarks.push(Bookmark { url: url.to_string(), title: title.to_string() });
            self.save_bookmarks();
            true
        }
    }

    pub fn save_bookmarks(&self) {
        let a: Vec<Value> = self.bookmarks.iter().map(|b| json!({"u": b.url, "t": b.title})).collect();
        write_atomic(&self.dir.join("bookmarks.json"), serde_json::to_string_pretty(&a).unwrap_or_default().as_bytes());
    }

    pub fn visit_site(&mut self, host: String, origin: String) {
        let s = self.sites.entry(host).or_insert(Site { url: origin.clone(), count: 0 });
        s.count = s.count.max(0) + 1;
        if s.url.is_empty() {
            s.url = origin;
        }
    }

    pub fn set_fav(&mut self, host: &str, url: &str) {
        if host.is_empty() || !url.starts_with("https://") || url.len() > 400 || self.favs.get(host).map(|u| u == url).unwrap_or(false) {
            return;
        }
        if self.favs.len() >= 400 {
            let k = self.favs.keys().next().cloned();
            if let Some(k) = k {
                self.favs.remove(&k);
            }
        }
        self.favs.insert(host.to_string(), url.to_string());
        let text: String = self.favs.iter().map(|(h, u)| format!("{}\t{}\n", h, u)).collect();
        write_atomic(&self.dir.join("favs.tsv"), text.as_bytes());
    }

    pub fn save_sites(&self) {
        let mut v: Vec<(&String, &Site)> = self.sites.iter().collect();
        v.sort_by(|a, b| b.1.count.cmp(&a.1.count));
        let text: String = v.iter().take(200).map(|(h, s)| format!("{}\t{}\t{}\n", h, s.count, s.url)).collect();
        write_atomic(&self.dir.join("sites.tsv"), text.as_bytes());
    }

    pub fn merge_import(&mut self, history: &[(String, String, u64)], sites: &[(String, String, i64)], bookmarks: &[(String, String)]) -> usize {
        let have: std::collections::HashSet<(String, u64)> = self.history.iter().map(|h| (h.url.clone(), h.t)).collect();
        for (u, t, ts) in history {
            if !have.contains(&(u.clone(), *ts)) {
                self.history.push(Hist { url: u.clone(), title: t.clone(), t: *ts });
            }
        }
        self.history.sort_by_key(|h| h.t);
        if self.history.len() > 6000 {
            let extra = self.history.len() - 6000;
            self.history.drain(0..extra);
        }
        for (h, u, n) in sites {
            let s = self.sites.entry(h.clone()).or_insert(Site { url: u.clone(), count: 0 });
            if s.count >= 0 {
                s.count += n;
            }
        }
        let mut added = 0;
        for (u, t) in bookmarks {
            if !self.is_bookmarked(u) {
                self.bookmarks.push(Bookmark { url: u.clone(), title: t.clone() });
                added += 1;
            }
        }
        self.save_history();
        self.save_sites();
        self.save_bookmarks();
        added
    }

    pub fn save_session(&self, tabs: &[(String, String, bool)], active: usize) {
        let list: Vec<Value> = tabs.iter().map(|(u, t, p)| if *p { json!({"u": u, "t": t, "pin": 1}) } else { json!({"u": u, "t": t}) }).collect();
        write_atomic(&self.dir.join("session.json"), json!({"tabs": list, "active": active}).to_string().as_bytes());
    }

    pub fn session(&self) -> (Vec<(String, String, bool)>, usize) {
        let Some(v) = read_json(&self.dir.join("session.json")) else { return (Vec::new(), 0) };
        let tabs = v["tabs"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x["u"].as_str().map(|u| (u.to_string(), x["t"].as_str().unwrap_or("").to_string(), x["pin"].as_u64() == Some(1))))
                    .map(|(u, t, p)| {
                        if u.starts_with("https://rb.app") {
                            ("http://rb.localhost/newtab".to_string(), String::new(), p)
                        } else if let Some(rest) = u.strip_prefix("http://rb.app/") {
                            (format!("http://rb.localhost/{}", rest), t, p)
                        } else {
                            (u, t, p)
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        (tabs, v["active"].as_u64().unwrap_or(0) as usize)
    }

    pub fn search_tpl(&self) -> String {
        self.search_url("QQQRBQQQ").replace("QQQRBQQQ", "%s")
    }

    pub fn search_url(&self, q: &str) -> String {
        search_with(&self.s("search"), q)
    }

    pub fn search_name(&self) -> &'static str {
        engine_name(&self.s("search"))
    }
}

pub const ENGINES: &[(&str, &str, &str)] = &[
    ("duckduckgo", "DuckDuckGo", "duckduckgo.com"),
    ("google", "Google", "google.com"),
    ("bing", "Bing", "bing.com"),
    ("brave", "Brave Search", "search.brave.com"),
    ("startpage", "Startpage", "startpage.com"),
    ("ecosia", "Ecosia", "ecosia.org"),
    ("qwant", "Qwant", "qwant.com"),
    ("mojeek", "Mojeek", "mojeek.com"),
    ("kagi", "Kagi", "kagi.com"),
    ("perplexity", "Perplexity", "perplexity.ai"),
    ("yahoo", "Yahoo", "search.yahoo.com"),
    ("youtube", "YouTube", "youtube.com"),
    ("wikipedia", "Wikipedia", "wikipedia.org"),
];

pub fn search_with(engine: &str, q: &str) -> String {
    let enc = encode(q);
    match engine {
        "youtube" => format!("https://www.youtube.com/results?search_query={}", enc),
        "wikipedia" => format!("https://en.wikipedia.org/w/index.php?search={}", enc),
        "google" => format!("https://www.google.com/search?q={}", enc),
        "bing" => format!("https://www.bing.com/search?q={}", enc),
        "brave" => format!("https://search.brave.com/search?q={}", enc),
        "startpage" => format!("https://www.startpage.com/do/search?q={}", enc),
        "ecosia" => format!("https://www.ecosia.org/search?q={}", enc),
        "qwant" => format!("https://www.qwant.com/?q={}", enc),
        "mojeek" => format!("https://www.mojeek.com/search?q={}", enc),
        "kagi" => format!("https://kagi.com/search?q={}", enc),
        "perplexity" => format!("https://www.perplexity.ai/search?q={}", enc),
        "yahoo" => format!("https://search.yahoo.com/search?p={}", enc),
        _ => format!("https://duckduckgo.com/?q={}", enc),
    }
}

pub fn engine_name(engine: &str) -> &'static str {
    ENGINES.iter().find(|e| e.0 == engine).map(|e| e.1).unwrap_or("DuckDuckGo")
}

pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".to_string(),
            _ => format!("%{:02X}", b),
        })
        .collect()
}
