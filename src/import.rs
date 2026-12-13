use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

pub struct Cookie {
    pub name: String,
    pub value: String,
    pub host: String,
    pub path: String,
    pub expires: f64,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: i32,
}

pub struct Imported {
    pub source: String,
    pub cookies: Vec<Cookie>,
    pub history: Vec<(String, String, u64)>,
    pub sites: Vec<(String, String, i64)>,
    pub bookmarks: Vec<(String, String)>,
    pub passwords: usize,
    pub error: String,
    pub notes: Vec<String>,
}

fn ini_profile(root: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join("profiles.ini")).ok()?;
    let mut install_default = None;
    let mut flagged = None;
    let mut section = String::new();
    let mut path: Option<String> = None;
    let mut relative = true;
    let mut is_default = false;
    let finish = |section: &str, path: &Option<String>, relative: bool, is_default: bool, flagged: &mut Option<PathBuf>| {
        if section.starts_with("Profile") && is_default {
            if let Some(p) = path {
                *flagged = Some(if relative { root.join(p.replace('/', "\\")) } else { PathBuf::from(p) });
            }
        }
    };
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            finish(&section, &path, relative, is_default, &mut flagged);
            section = line.trim_matches(['[', ']']).to_string();
            path = None;
            relative = true;
            is_default = false;
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "Default" if section.starts_with("Install") => install_default = Some(root.join(v.replace('/', "\\"))),
            "Default" => is_default = v == "1",
            "Path" => path = Some(v.to_string()),
            "IsRelative" => relative = v == "1",
            _ => {}
        }
    }
    finish(&section, &path, relative, is_default, &mut flagged);
    install_default.filter(|p| p.join("cookies.sqlite").exists() || p.join("places.sqlite").exists()).or(flagged)
}

const GECKO: &[(&str, &str)] = &[
    ("LibreWolf", "librewolf"),
    ("Firefox", "Mozilla\\Firefox"),
    ("Waterfox", "Waterfox"),
    ("Floorp", "Floorp"),
    ("Zen", "zen"),
    ("Mullvad Browser", "Mullvad\\MullvadBrowser"),
];

const CHROMIUM: &[(&str, &str, bool)] = &[
    ("Chrome", "Google\\Chrome\\User Data", false),
    ("Edge", "Microsoft\\Edge\\User Data", false),
    ("Brave", "BraveSoftware\\Brave-Browser\\User Data", false),
    ("Vivaldi", "Vivaldi\\User Data", false),
    ("Chromium", "Chromium\\User Data", false),
    ("Opera", "Opera Software\\Opera Stable", true),
    ("Opera GX", "Opera Software\\Opera GX Stable", true),
];

pub fn is_chromium(name: &str) -> bool {
    CHROMIUM.iter().any(|c| c.0 == name)
}

pub fn sources() -> Vec<(String, PathBuf)> {
    let appdata = PathBuf::from(std::env::var("APPDATA").unwrap_or_default());
    let local = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default());
    let mut out = Vec::new();
    for (name, rel) in GECKO {
        let found = [appdata.join(rel), local.join(rel)].into_iter().find_map(|root| ini_profile(&root).filter(|p| p.exists()));
        if let Some(p) = found {
            out.push((name.to_string(), p));
        }
    }
    for (name, rel, roaming) in CHROMIUM {
        let root = if *roaming { appdata.join(rel) } else { local.join(rel) };
        if !root.join("Local State").exists() {
            continue;
        }
        let profile = if *roaming {
            root.clone()
        } else {
            let last = std::fs::read_to_string(root.join("Local State"))
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .and_then(|v| v["profile"]["last_used"].as_str().map(String::from))
                .unwrap_or_else(|| "Default".into());
            let p = root.join(&last);
            if p.exists() { p } else { root.join("Default") }
        };
        if profile.join("History").exists() || profile.join("Bookmarks").exists() {
            out.push((name.to_string(), profile));
        }
    }
    out
}

fn chromium_root(profile: &Path) -> PathBuf {
    if profile.join("Local State").exists() {
        profile.to_path_buf()
    } else {
        profile.parent().map(Path::to_path_buf).unwrap_or_default()
    }
}

fn dpapi(data: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut output = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(&input, None, None, None, None, 0, &mut output).ok()?;
        let v = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(output.pbData as *mut core::ffi::c_void));
        Some(v)
    }
}

fn chromium_key(root: &Path) -> Option<Vec<u8>> {
    let text = std::fs::read_to_string(root.join("Local State")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let b64 = v["os_crypt"]["encrypted_key"].as_str()?;
    let raw = crate::unbase64(b64);
    let blob = raw.strip_prefix(b"DPAPI")?;
    dpapi(blob)
}

fn chromium_cookies(profile: &Path, tmp: &Path, imp: &mut Imported) {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    let dir = if profile.join("Network").join("Cookies").exists() { profile.join("Network") } else { profile.to_path_buf() };
    let Some(db) = open_copy(&dir, "Cookies", tmp) else {
        imp.notes.push("sign-ins could not be read (close the browser and try again)".into());
        return;
    };
    let key = chromium_key(&chromium_root(profile));
    let version: i64 = db.query_row("SELECT value FROM meta WHERE key='version'", [], |r| r.get::<_, String>(0)).ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let Ok(mut st) = db.prepare("SELECT host_key, name, value, encrypted_value, path, expires_utc, is_secure, is_httponly, samesite FROM cookies") else { return };
    let rows = st.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Vec<u8>>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
            r.get::<_, i64>(7)?,
            r.get::<_, i64>(8)?,
        ))
    });
    let Ok(rows) = rows else { return };
    let cipher = key.as_ref().and_then(|k| Aes256Gcm::new_from_slice(k).ok());
    let now = crate::store::now() as f64;
    let mut locked = 0usize;
    let mut app_bound = 0usize;
    for (host, name, plain, enc, path, expires, secure, http_only, same_site) in rows.flatten() {
        if expires == 0 {
            continue;
        }
        let exp = expires as f64 / 1_000_000.0 - 11_644_473_600.0;
        if exp < now {
            continue;
        }
        let value = if !plain.is_empty() {
            plain
        } else if enc.starts_with(b"v10") || enc.starts_with(b"v11") {
            let Some(c) = cipher.as_ref() else { continue };
            if enc.len() < 3 + 12 + 16 {
                continue;
            }
            let Ok(mut out) = c.decrypt(Nonce::from_slice(&enc[3..15]), &enc[15..]) else {
                locked += 1;
                continue;
            };
            if version >= 24 && out.len() >= 32 {
                out.drain(0..32);
            }
            String::from_utf8_lossy(&out).to_string()
        } else if enc.starts_with(b"v20") {
            app_bound += 1;
            continue;
        } else {
            locked += 1;
            continue;
        };
        imp.cookies.push(Cookie {
            name,
            value,
            host,
            path,
            expires: exp,
            secure: secure != 0,
            http_only: http_only != 0,
            same_site: match same_site {
                2 => 2,
                1 => 1,
                0 => 0,
                _ => 1,
            },
        });
    }
    if app_bound > 0 {
        imp.notes.push(format!(
            "{} sign-in cookie{} could not be imported because {} locks them so only {} itself can read them (App-Bound Encryption, added in Chrome 127). No other browser can import these, Firefox and LibreWolf included. Sign in to those sites again in Brust",
            app_bound,
            if app_bound == 1 { "" } else { "s" },
            imp.source,
            imp.source
        ));
    }
    if locked > 0 {
        imp.notes.push(format!(
            "{} sign-in cookie{} could not be decrypted. They may belong to another Windows user or {} may need to be opened once first",
            locked,
            if locked == 1 { "" } else { "s" },
            imp.source
        ));
    }
    if key.is_none() && app_bound + locked == 0 && imp.cookies.is_empty() {
        imp.notes.push(format!("{}'s cookie key could not be read", imp.source));
    }
}

fn chromium_history(profile: &Path, tmp: &Path, imp: &mut Imported) {
    let Some(db) = open_copy(profile, "History", tmp) else { return };
    let to_unix = |t: i64| ((t / 1_000_000) - 11_644_473_600).max(0) as u64;
    if let Ok(mut st) = db.prepare(
        "SELECT u.url, COALESCE(u.title,''), v.visit_time FROM visits v JOIN urls u ON u.id = v.url WHERE u.url LIKE 'http%' ORDER BY v.visit_time DESC LIMIT 6000",
    ) {
        if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))) {
            imp.history = rows.flatten().map(|(u, t, d)| (u, t, to_unix(d))).collect();
            imp.history.reverse();
        }
    }
    if let Ok(mut st) = db.prepare("SELECT url, visit_count FROM urls WHERE visit_count > 0 AND url LIKE 'http%' ORDER BY visit_count DESC LIMIT 3000") {
        if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
            imp.sites = group_sites(rows.flatten());
        }
    };
}

fn chromium_bookmarks(profile: &Path, imp: &mut Imported) {
    let Ok(text) = std::fs::read_to_string(profile.join("Bookmarks")) else { return };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return };
    fn walk(n: &serde_json::Value, out: &mut Vec<(String, String)>) {
        if n["type"] == "url" {
            if let Some(u) = n["url"].as_str() {
                if u.starts_with("http") {
                    out.push((u.to_string(), n["name"].as_str().unwrap_or("").to_string()));
                }
            }
        }
        if let Some(c) = n["children"].as_array() {
            for x in c {
                walk(x, out);
            }
        }
    }
    if let Some(roots) = v["roots"].as_object() {
        for r in roots.values() {
            walk(r, &mut imp.bookmarks);
        }
    }
}

fn group_sites(rows: impl Iterator<Item = (String, i64)>) -> Vec<(String, String, i64)> {
    let mut by_host: HashMap<String, (String, i64)> = HashMap::new();
    for (url, n) in rows {
        let host = crate::adblock::host_of(&url);
        if host.is_empty() {
            continue;
        }
        let origin = url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/") + "/";
        let e = by_host.entry(host).or_insert((origin, 0));
        e.1 += n;
    }
    by_host.into_iter().map(|(h, (u, n))| (h, u, n)).collect()
}
fn open_copy(profile: &Path, name: &str, tmp: &Path) -> Option<Connection> {
    let src = profile.join(name);
    if !src.exists() {
        return None;
    }
    let dst = tmp.join(name);
    std::fs::copy(&src, &dst).ok()?;
    let wal = profile.join(format!("{}-wal", name));
    if wal.exists() {
        let _ = std::fs::copy(&wal, tmp.join(format!("{}-wal", name)));
    }
    Connection::open_with_flags(&dst, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX).ok()
}

fn cookies(db: &Connection) -> rusqlite::Result<Vec<Cookie>> {
    let now_ms = crate::store::now() as f64 * 1000.0;
    let mut st = db.prepare("SELECT name, value, host, path, expiry, isSecure, isHttpOnly, sameSite, originAttributes FROM moz_cookies")?;
    let rows = st.query_map([], |r| {
        let expiry: i64 = r.get(4)?;
        let attrs: String = r.get::<_, Option<String>>(8)?.unwrap_or_default();
        Ok((
            Cookie {
                name: r.get(0)?,
                value: r.get(1)?,
                host: r.get(2)?,
                path: r.get(3)?,
                expires: expiry as f64,
                secure: r.get::<_, i64>(5)? != 0,
                http_only: r.get::<_, i64>(6)? != 0,
                same_site: r.get::<_, i64>(7)? as i32,
            },
            attrs,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows.flatten() {
        let (mut c, attrs) = row;
        if !attrs.is_empty() || c.host.is_empty() {
            continue;
        }
        let ms = if c.expires > 1e11 { c.expires } else { c.expires * 1000.0 };
        if ms < now_ms {
            continue;
        }
        c.expires = ms / 1000.0;
        out.push(c);
    }
    Ok(out)
}

fn places(db: &Connection, imp: &mut Imported) -> rusqlite::Result<()> {
    let mut st = db.prepare(
        "SELECT p.url, COALESCE(p.title, ''), v.visit_date FROM moz_historyvisits v JOIN moz_places p ON p.id = v.place_id \
         WHERE p.url LIKE 'http%' ORDER BY v.visit_date DESC LIMIT 6000",
    )?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))?;
    imp.history = rows.flatten().map(|(u, t, d)| (u, t, (d / 1_000_000).max(0) as u64)).collect();
    imp.history.reverse();

    let mut st = db.prepare("SELECT url, visit_count FROM moz_places WHERE visit_count > 0 AND url LIKE 'http%' ORDER BY frecency DESC LIMIT 3000")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
    imp.sites = group_sites(rows.flatten());

    let mut st = db.prepare(
        "SELECT p.url, COALESCE(b.title, '') FROM moz_bookmarks b JOIN moz_places p ON p.id = b.fk \
         WHERE b.type = 1 AND b.title IS NOT NULL AND p.url LIKE 'http%' ORDER BY b.parent, b.position",
    )?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    imp.bookmarks = rows.flatten().collect();
    Ok(())
}

fn password_count(profile: &Path, tmp: &Path) -> usize {
    if let Some(db) = open_copy(profile, "logins.db", tmp) {
        return db.query_row("SELECT COUNT(*) FROM loginsL WHERE is_deleted = 0", [], |r| r.get::<_, i64>(0)).unwrap_or(0) as usize;
    }
    std::fs::read_to_string(profile.join("logins.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["logins"].as_array().map(|a| a.len()))
        .unwrap_or(0)
}

pub fn run(source: &str, profile: &Path, data: &Path) -> Imported {
    let mut imp = Imported { source: source.to_string(), cookies: Vec::new(), history: Vec::new(), sites: Vec::new(), bookmarks: Vec::new(), passwords: 0, error: String::new(), notes: Vec::new() };
    let tmp = data.join("import-tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    if std::fs::create_dir_all(&tmp).is_err() {
        imp.error = "could not create a temporary folder".into();
        return imp;
    }
    if is_chromium(source) {
        chromium_cookies(profile, &tmp, &mut imp);
        chromium_history(profile, &tmp, &mut imp);
        chromium_bookmarks(profile, &mut imp);
        if let Some(db) = open_copy(profile, "Login Data", &tmp) {
            imp.passwords = db.query_row("SELECT COUNT(*) FROM logins WHERE blacklisted_by_user = 0", [], |r| r.get::<_, i64>(0)).unwrap_or(0) as usize;
        }
        let _ = std::fs::remove_dir_all(&tmp);
        return imp;
    }
    match open_copy(profile, "cookies.sqlite", &tmp) {
        Some(db) => match cookies(&db) {
            Ok(c) => imp.cookies = c,
            Err(e) => imp.error = format!("cookies: {}", e),
        },
        None => imp.error = "cookies.sqlite not found".into(),
    }
    if let Some(db) = open_copy(profile, "places.sqlite", &tmp) {
        if let Err(e) = places(&db, &mut imp) {
            imp.error = format!("history: {}", e);
        }
    }
    imp.passwords = password_count(profile, &tmp);
    if source == "Mullvad Browser" && imp.cookies.is_empty() && imp.history.is_empty() {
        imp.notes.push("Mullvad Browser is always in private mode unless you change it, so it keeps no history or sign-ins to import".into());
    }
    let _ = std::fs::remove_dir_all(&tmp);
    imp
}
