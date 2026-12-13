use std::path::PathBuf;

use serde_json::Value;
use tao::event_loop::EventLoopProxy;

use crate::net::Route;
use crate::Ev;

pub const REPO: &str = "adwasfagfgeaawafawfgea/Brust";
const EVERY: u64 = 6 * 3600;

fn parts(v: &str) -> [u64; 3] {
    let mut out = [0u64; 3];
    for (i, p) in v.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or("").split('.').take(3).enumerate() {
        out[i] = p.parse().unwrap_or(0);
    }
    out
}

pub fn newer(remote: &str, local: &str) -> bool {
    parts(remote) > parts(local)
}

fn sha256(data: &[u8]) -> Option<String> {
    use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
    let mut out = [0u8; 32];
    let st = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) };
    st.is_ok().then(|| out.iter().map(|b| format!("{:02x}", b)).collect())
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

pub fn cleanup() {
    if let Some(e) = exe() {
        let _ = std::fs::remove_file(e.with_file_name("Brust.old.exe"));
        let _ = std::fs::remove_file(e.with_file_name("Brust.new.exe"));
    }
}

pub fn allowed() -> bool {
    if std::env::var("BRUST_UPDATE_TEST").is_ok() {
        return true;
    }
    let dev = exe().map(|e| e.to_string_lossy().to_ascii_lowercase().contains("\\target\\")).unwrap_or(true);
    !dev && crate::sys::suffix().is_empty()
}

pub fn due(dir: &std::path::Path) -> bool {
    let last = std::fs::read_to_string(dir.join("update.txt")).ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
    crate::store::now().saturating_sub(last) >= EVERY
}

pub fn check(route: Route, dir: PathBuf, proxy: EventLoopProxy<Ev>, manual: bool) {
    std::thread::spawn(move || {
        if !manual {
            std::thread::sleep(std::time::Duration::from_secs(15));
        }
        let _ = std::fs::write(dir.join("update.txt"), crate::store::now().to_string());
        let local = env!("CARGO_PKG_VERSION");
        let api = std::env::var("BRUST_UPDATE_API").unwrap_or_else(|_| format!("https://api.github.com/repos/{}/releases/latest", REPO));
        let Some(body) = route.get(&api, 20, &["Accept: application/vnd.github+json"]) else {
            if manual {
                let _ = proxy.send_event(Ev::Update(String::new(), 3));
            }
            return;
        };
        let Ok(v) = serde_json::from_slice::<Value>(&body) else { return };
        let tag = v["tag_name"].as_str().unwrap_or("").to_string();
        if tag.is_empty() || !newer(&tag, local) {
            if manual {
                let _ = proxy.send_event(Ev::Update(local.to_string(), 4));
            }
            return;
        }
        let Some(asset) = v["assets"].as_array().and_then(|a| a.iter().find(|x| x["name"].as_str().map(|n| n.eq_ignore_ascii_case("Brust.exe")).unwrap_or(false))) else { return };
        let url = asset["browser_download_url"].as_str().unwrap_or("").to_string();
        let size = asset["size"].as_u64().unwrap_or(0);
        let digest = asset["digest"].as_str().unwrap_or("").to_ascii_lowercase();
        let test_file = std::env::var("BRUST_UPDATE_TEST").is_ok() && url.starts_with("file:///");
        if !(url.starts_with("https://") || test_file) || size < 100_000 {
            return;
        }
        let _ = proxy.send_event(Ev::Update(tag.clone(), 0));
        let fail = |p: &EventLoopProxy<Ev>| {
            let _ = p.send_event(Ev::Update(tag.clone(), 2));
        };
        let Some(data) = route.get(&url, 600, &[]) else { return fail(&proxy) };
        if data.len() as u64 != size || !data.starts_with(b"MZ") {
            return fail(&proxy);
        }
        if let Some(want) = digest.strip_prefix("sha256:") {
            if sha256(&data).as_deref() != Some(want) {
                return fail(&proxy);
            }
        }
        let Some(cur) = exe() else { return fail(&proxy) };
        let new = cur.with_file_name("Brust.new.exe");
        let old = cur.with_file_name("Brust.old.exe");
        if std::fs::write(&new, &data).is_err() {
            return fail(&proxy);
        }
        let _ = std::fs::remove_file(&old);
        if std::fs::rename(&cur, &old).is_err() {
            let _ = std::fs::remove_file(&new);
            return fail(&proxy);
        }
        if std::fs::rename(&new, &cur).is_err() {
            let _ = std::fs::rename(&old, &cur);
            return fail(&proxy);
        }
        let _ = proxy.send_event(Ev::Update(tag, 1));
    });
}

#[cfg(test)]
mod tests {
    use super::{newer, sha256};

    #[test]
    fn versions() {
        assert!(newer("v2.1.0", "2.0.0"));
        assert!(newer("v2.0.10", "2.0.9"));
        assert!(newer("3.0", "2.9.9"));
        assert!(!newer("v2.0.0", "2.0.0"));
        assert!(!newer("v1.9.9", "2.0.0"));
        assert!(!newer("garbage", "2.0.0"));
    }

    #[test]
    fn hash() {
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
