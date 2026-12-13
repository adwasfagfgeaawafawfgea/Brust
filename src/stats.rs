use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Ach {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
    pub stat: &'static str,
    pub goal: u64,
}

pub const ACHIEVEMENTS: &[Ach] = &[
    Ach { id: "hello", name: "Hello, Brust", desc: "Open your first web page", icon: "\u{E774}", stat: "pages", goal: 1 },
    Ach { id: "surfer", name: "Web Surfer", desc: "Load 1,000 pages", icon: "\u{E909}", stat: "pages", goal: 1000 },
    Ach { id: "marathon", name: "Marathon", desc: "Load 25,000 pages", icon: "\u{E945}", stat: "pages", goal: 25000 },
    Ach { id: "explorer", name: "Explorer", desc: "Visit 100 different websites", icon: "\u{E707}", stat: "sites", goal: 100 },
    Ach { id: "firstblock", name: "First Block", desc: "Block 100 ads and trackers", icon: "\u{EA18}", stat: "ads", goal: 100 },
    Ach { id: "slayer", name: "Ad Slayer", desc: "Block 10,000 ads and trackers", icon: "\u{E8C9}", stat: "ads", goal: 10000 },
    Ach { id: "apocalypse", name: "Ad Apocalypse", desc: "Block 100,000 ads and trackers", icon: "\u{E945}", stat: "ads", goal: 100000 },
    Ach { id: "nothanks", name: "No Thanks", desc: "Let Brust handle 25 cookie banners", icon: "\u{E8FB}", stat: "banners", goal: 25 },
    Ach { id: "ghost", name: "Ghost", desc: "Connect the built-in VPN", icon: "\u{E72E}", stat: "vpn", goal: 1 },
    Ach { id: "globetrotter", name: "Globetrotter", desc: "Use the VPN in 5 countries", icon: "\u{E909}", stat: "countries", goal: 5 },
    Ach { id: "hoarder", name: "Tab Hoarder", desc: "Have 50 tabs open at once", icon: "\u{E8A1}", stat: "maxtabs", goal: 50 },
    Ach { id: "splitbrain", name: "Split Brain", desc: "Use split view 10 times", icon: "\u{E89A}", stat: "splits", goal: 10 },
    Ach { id: "multitasker", name: "Multitasker", desc: "Watch something in the mini player", icon: "\u{E8B2}", stat: "mini", goal: 1 },
    Ach { id: "nightowl", name: "Night Owl", desc: "Browse between 2 and 5 in the morning", icon: "\u{E708}", stat: "night", goal: 1 },
    Ach { id: "bodyguard", name: "Bodyguard", desc: "Brust stopped a fake site or a clipboard hijack", icon: "\u{E83D}", stat: "guard", goal: 1 },
    Ach { id: "safety", name: "Safety First", desc: "Check a password for leaks", icon: "\u{E8D7}", stat: "breach", goal: 1 },
    Ach { id: "forgetful", name: "Forgetful", desc: "Add a site that is forgotten when you close it", icon: "\u{E74D}", stat: "forget", goal: 1 },
    Ach { id: "collector", name: "Collector", desc: "Install 5 extensions", icon: "\u{EA86}", stat: "extensions", goal: 5 },
    Ach { id: "stylist", name: "Stylist", desc: "Change the theme 5 times", icon: "\u{E790}", stat: "themes", goal: 5 },
    Ach { id: "streamer", name: "Rich Presence", desc: "Show Brust on your Discord profile", icon: "\u{E8BD}", stat: "discord", goal: 1 },
    Ach { id: "pinned", name: "Pinned It", desc: "Pin a tab", icon: "\u{E718}", stat: "pins", goal: 1 },
    Ach { id: "scanner", name: "Scan Me", desc: "Make a QR code for a page", icon: "\u{ED14}", stat: "qr", goal: 1 },
    Ach { id: "hoard", name: "Download Hoarder", desc: "Download 100 files", icon: "\u{E896}", stat: "downloads", goal: 100 },
];

pub struct Stats {
    path: PathBuf,
    pub counters: HashMap<String, u64>,
    pub unlocked: HashMap<String, u64>,
    pub countries: Vec<String>,
    pub years: Value,
    dirty: bool,
}

pub fn civil(secs: i64) -> (i64, u32, u32, u32) {
    let s = secs + crate::sys::utc_offset_hours() * 3600;
    let days = s.div_euclid(86400);
    let hour = (s.rem_euclid(86400) / 3600) as u32;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d, hour)
}

pub fn today() -> (i64, u32, u32, u32) {
    civil(crate::store::now() as i64)
}

fn add(v: &mut Value, key: &str, n: u64) {
    if !v.is_object() {
        *v = json!({});
    }
    if let Some(o) = v.as_object_mut() {
        let cur = o.get(key).and_then(|x| x.as_u64()).unwrap_or(0);
        o.insert(key.to_string(), json!(cur + n));
    }
}

impl Stats {
    pub fn load(dir: &std::path::Path) -> Stats {
        let path = dir.join("stats.json");
        let v: Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        let map = |k: &str| -> HashMap<String, u64> { v[k].as_object().map(|o| o.iter().filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n))).collect()).unwrap_or_default() };
        let countries = v["countries"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        let years = if v["y"].is_object() { v["y"].clone() } else { json!({}) };
        Stats { path, counters: map("c"), unlocked: map("u"), countries, years, dirty: false }
    }

    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let v = json!({"c": self.counters, "u": self.unlocked, "countries": self.countries, "y": self.years});
        crate::store::write_atomic(&self.path, v.to_string().as_bytes());
    }

    pub fn get(&self, k: &str) -> u64 {
        self.counters.get(k).copied().unwrap_or(0)
    }

    pub fn bump(&mut self, k: &str, n: u64) -> Vec<&'static Ach> {
        if n == 0 {
            return Vec::new();
        }
        *self.counters.entry(k.to_string()).or_insert(0) += n;
        add(&mut self.year()["c"], k, n);
        self.dirty = true;
        self.check(k)
    }

    fn year(&mut self) -> &mut Value {
        let (y, _, _, _) = today();
        if !self.years.is_object() {
            self.years = json!({});
        }
        let fresh = || json!({"c": {}, "s": {}, "h": vec![0u64; 24], "d": {}});
        let o = self.years.as_object_mut().expect("years");
        let e = o.entry(y.to_string()).or_insert_with(fresh);
        if !e.is_object() {
            *e = fresh();
        }
        e
    }

    pub fn visit(&mut self, host: &str) {
        let host = host.trim_start_matches("www.").to_string();
        if host.is_empty() {
            return;
        }
        let (_, m, d, h) = today();
        let y = self.year();
        let room = y["s"].as_object().map(|o| o.contains_key(&host) || o.len() < 5000).unwrap_or(true);
        if room {
            add(&mut y["s"], &host, 1);
        }
        add(&mut y["d"], &format!("{:02}-{:02}", m, d), 1);
        if !y["h"].is_array() {
            y["h"] = json!(vec![0u64; 24]);
        }
        if let Some(slot) = y["h"].as_array_mut().and_then(|a| a.get_mut(h as usize)) {
            *slot = json!(slot.as_u64().unwrap_or(0) + 1);
        }
        self.dirty = true;
    }

    pub fn year_json(&self, year: i64) -> Value {
        let data = self.years.get(year.to_string()).cloned().unwrap_or_else(|| json!({"c": {}, "s": {}, "h": vec![0u64; 24], "d": {}}));
        let got: Vec<Value> = ACHIEVEMENTS
            .iter()
            .filter_map(|a| {
                let at = *self.unlocked.get(a.id)?;
                (civil(at as i64).0 == year).then(|| json!({"name": a.name, "icon": a.icon, "desc": a.desc}))
            })
            .collect();
        json!({"year": year, "data": data, "ach": got, "achTotal": ACHIEVEMENTS.len(), "countries": self.countries.len()})
    }

    pub fn at_least(&mut self, k: &str, v: u64) -> Vec<&'static Ach> {
        if self.get(k) >= v {
            return Vec::new();
        }
        self.counters.insert(k.to_string(), v);
        self.dirty = true;
        self.check(k)
    }

    pub fn country(&mut self, cc: &str) -> Vec<&'static Ach> {
        if cc.is_empty() || cc == "any" || self.countries.iter().any(|c| c == cc) {
            return Vec::new();
        }
        self.countries.push(cc.to_string());
        let n = self.countries.len() as u64;
        self.at_least("countries", n)
    }

    fn check(&mut self, stat: &str) -> Vec<&'static Ach> {
        let mut out = Vec::new();
        let now = crate::store::now();
        let have = self.get(stat);
        for a in ACHIEVEMENTS.iter().filter(|a| a.stat == stat) {
            if have >= a.goal && !self.unlocked.contains_key(a.id) {
                self.unlocked.insert(a.id.to_string(), now);
                self.dirty = true;
                out.push(a);
            }
        }
        out
    }

    pub fn json(&self) -> Value {
        let list: Vec<Value> = ACHIEVEMENTS
            .iter()
            .map(|a| json!({"id": a.id, "name": a.name, "desc": a.desc, "icon": a.icon, "goal": a.goal, "have": self.get(a.stat).min(a.goal), "at": self.unlocked.get(a.id)}))
            .collect();
        json!({"list": list, "stats": self.counters})
    }
}
