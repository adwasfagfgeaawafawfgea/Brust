use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2BrowserExtension, ICoreWebView2Profile7, ICoreWebView2_13};
use webview2_com::{
    take_pwstr, BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler, ProfileAddBrowserExtensionCompletedHandler,
    ProfileGetBrowserExtensionsCompletedHandler,
};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::BOOL;

use crate::Ev;

const RELEASES: &str = "https://api.github.com/repos/uBlockOrigin/uBOL-home/releases/latest";

pub struct Blocker {
    pub enabled: bool,
    pub allow: HashSet<String>,
    pub ext_id: String,
    pub version: String,
}

pub struct TabShield {
    pub blocked: Cell<u32>,
    pub main_host: RefCell<String>,
}

pub type Shared = Rc<RefCell<Blocker>>;

pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let h = rest.split(['/', '?', '#']).next().unwrap_or("");
    let h = h.rsplit('@').next().unwrap_or(h);
    let h = if h.starts_with('[') { h } else { h.split(':').next().unwrap_or(h) };
    h.trim_start_matches("www.").to_ascii_lowercase()
}

impl Blocker {
    pub fn new(enabled: bool, allow: Vec<String>) -> Blocker {
        Blocker { enabled, allow: allow.into_iter().collect(), ext_id: String::new(), version: String::new() }
    }

    pub fn allowed_site(&self, page_host: &str) -> bool {
        !self.enabled || self.allow.contains(page_host)
    }
}

pub fn ext_dir(data: &Path) -> PathBuf {
    data.join("extensions").join("ubol")
}

pub fn installed_version(data: &Path) -> String {
    std::fs::read_to_string(ext_dir(data).join("manifest.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["version"].as_str().map(String::from))
        .unwrap_or_default()
}

pub fn ensure(data: PathBuf, proxy: EventLoopProxy<Ev>, force: bool) {
    let dir = ext_dir(&data);
    let manifest = dir.join("manifest.json");
    let age = std::fs::metadata(&manifest).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|e| e.as_secs());
    if let Some(a) = age {
        let patched = presets(&dir);
        let _ = proxy.send_event(Ev::ExtReady(dir.clone(), patched));
        if a < 7 * 86400 && !force {
            return;
        }
    }
    std::thread::spawn(move || {
        use std::os::windows::process::CommandExt;
        let curl = |args: &[&str]| {
            std::process::Command::new("curl.exe")
                .args(["-sSLf", "--max-time", "120", "-H", "User-Agent: Brust"])
                .args(args)
                .creation_flags(0x0800_0000)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| o.stdout)
        };
        let fail = |p: &EventLoopProxy<Ev>| {
            let _ = p.send_event(Ev::ListFailed);
        };
        let from_api = curl(&[RELEASES]).and_then(|m| serde_json::from_slice::<serde_json::Value>(&m).ok()).and_then(|v| {
            let tag = v["tag_name"].as_str()?.to_string();
            let url = v["assets"]
                .as_array()?
                .iter()
                .find(|x| x["name"].as_str().map(|n| n.ends_with(".chromium.zip")).unwrap_or(false))?["browser_download_url"]
                .as_str()?
                .to_string();
            Some((tag, url))
        });
        let found = from_api.or_else(|| {
            let head = std::process::Command::new("curl.exe")
                .args(["-sSI", "--max-time", "30", "-H", "User-Agent: Brust", "https://github.com/uBlockOrigin/uBOL-home/releases/latest"])
                .creation_flags(0x0800_0000)
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&head.stdout).to_string();
            let loc = text.lines().find(|l| l.to_ascii_lowercase().starts_with("location:"))?;
            let tag = loc.trim().rsplit('/').next()?.trim().to_string();
            if tag.is_empty() || !tag.chars().all(|c| c.is_ascii_digit() || c == '.') {
                return None;
            }
            let url = format!("https://github.com/uBlockOrigin/uBOL-home/releases/download/{0}/uBOLite_{0}.chromium.zip", tag);
            Some((tag, url))
        });
        let Some((tag, url)) = found else { return fail(&proxy) };
        if installed_version(&data) == tag && !force {
            let _ = filetime_touch(&manifest);
            return;
        }
        let url = Some(url);        let Some(url) = url else { return fail(&proxy) };
        let root = data.join("extensions");
        let _ = std::fs::create_dir_all(&root);
        let zip = root.join("ubol.zip");
        let staging = root.join("ubol.new");
        let _ = std::fs::remove_dir_all(&staging);
        let z = zip.to_string_lossy().to_string();
        if curl(&["-o", &z, &url]).is_none() {
            return fail(&proxy);
        }
        let _ = std::fs::create_dir_all(&staging);
        let ok = std::process::Command::new("tar.exe")
            .arg("-xf")
            .arg(&zip)
            .arg("-C")
            .arg(&staging)
            .creation_flags(0x0800_0000)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        let _ = std::fs::remove_file(&zip);
        let found = find_manifest(&staging);
        let Some(src) = found.filter(|_| ok) else {
            let _ = std::fs::remove_dir_all(&staging);
            return fail(&proxy);
        };
        let _ = std::fs::remove_dir_all(&dir);
        if std::fs::rename(&src, &dir).is_err() {
            return fail(&proxy);
        }
        let _ = std::fs::remove_dir_all(&staging);
        presets(&dir);
        let _ = proxy.send_event(Ev::ExtReady(dir, true));
    });
}

fn filetime_touch(p: &Path) -> std::io::Result<()> {
    let text = std::fs::read(p)?;
    std::fs::write(p, text)
}

const PRESETS: &str = r#"const BRUST_PRESETS_V1 = {"defaultFiltering":"complete","rulesets":["+default","+adguard-mobile","+adguard-spyware-url","+block-lan","+annoyances-notifications","+annoyances-overlays","+annoyances-social"],"disableFirstRunPage":true,"popupBlockMode":true,"strictBlockMode":true};
"#;

pub fn presets(dir: &Path) -> bool {
    let f = dir.join("js").join("ext.js");
    let Ok(t) = std::fs::read_to_string(&f) else { return false };
    if t.contains("BRUST_PRESETS_V1") {
        return false;
    }
    let head = "export async function adminRead(key) {";
    let Some(i) = t.find(head) else { return false };
    let mut out = String::with_capacity(t.len() + 600);
    out.push_str(&t[..i]);
    out.push_str(PRESETS);
    out.push_str(head);
    out.push_str("\n    if ( Object.prototype.hasOwnProperty.call(BRUST_PRESETS_V1, key) ) { return BRUST_PRESETS_V1[key]; }");
    out.push_str(&t[i + head.len()..]);
    std::fs::write(&f, out).is_ok()
}

pub fn find_manifest(dir: &Path) -> Option<PathBuf> {
    if dir.join("manifest.json").exists() {
        return Some(dir.to_path_buf());
    }
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        if e.path().is_dir() && e.path().join("manifest.json").exists() {
            return Some(e.path());
        }
    }
    None
}

pub fn profile(core: &ICoreWebView2) -> Option<ICoreWebView2Profile7> {
    unsafe { core.cast::<ICoreWebView2_13>().ok()?.Profile().ok()?.cast::<ICoreWebView2Profile7>().ok() }
}

pub fn ext_name(e: &ICoreWebView2BrowserExtension) -> (String, String) {
    unsafe {
        let mut n = PWSTR::null();
        let mut i = PWSTR::null();
        let _ = e.Name(&mut n);
        let _ = e.Id(&mut i);
        (take_pwstr(n), take_pwstr(i))
    }
}

pub fn install(core: &ICoreWebView2, path: PathBuf, updated: bool, enabled: bool, proxy: EventLoopProxy<Ev>) {
    let Some(p7) = profile(core) else { return };
    let p7b = p7.clone();
    unsafe {
        let _ = p7.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |_, list| {
            let mut existing = None;
            if let Some(list) = list {
                let mut n = 0u32;
                let _ = list.Count(&mut n);
                for i in 0..n {
                    if let Ok(e) = list.GetValueAtIndex(i) {
                        let (name, _) = ext_name(&e);
                        if name.to_lowercase().contains("ublock") {
                            existing = Some(e);
                        }
                    }
                }
            }
            let add = {
                let p7b = p7b.clone();
                let path = path.clone();
                let proxy = proxy.clone();
                move || {
                    let w = crate::sys::wide(&path.to_string_lossy());
                    let _ = p7b.AddBrowserExtension(
                        PCWSTR(w.as_ptr()),
                        &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |_, ext| {
                            if let Some(e) = ext {
                                set_enabled(&e, enabled);
                                let (_, id) = ext_name(&e);
                                let _ = proxy.send_event(Ev::ExtInstalled(id));
                            }
                            Ok(())
                        })),
                    );
                }
            };
            match existing {
                Some(e) if !updated => {
                    set_enabled(&e, enabled);
                    let (_, id) = ext_name(&e);
                    let _ = proxy.send_event(Ev::ExtInstalled(id));
                }
                Some(e) => {
                    let _ = e.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(move |_| {
                        add();
                        Ok(())
                    })));
                }
                None => add(),
            }
            Ok(())
        })));
    }
}

pub fn set_enabled(e: &ICoreWebView2BrowserExtension, on: bool) {
    unsafe {
        let mut cur = BOOL(0);
        let _ = e.IsEnabled(&mut cur);
        if cur.as_bool() != on {
            let _ = e.Enable(BOOL(on as i32), &BrowserExtensionEnableCompletedHandler::create(Box::new(|_| Ok(()))));
        }
    }
}

pub fn enable(core: &ICoreWebView2, on: bool) {
    let Some(p7) = profile(core) else { return };
    unsafe {
        let _ = p7.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |_, list| {
            if let Some(list) = list {
                let mut n = 0u32;
                let _ = list.Count(&mut n);
                for i in 0..n {
                    if let Ok(e) = list.GetValueAtIndex(i) {
                        if ext_name(&e).0.to_lowercase().contains("ublock") {
                            set_enabled(&e, on);
                        }
                    }
                }
            }
            Ok(())
        })));
    }
}

pub fn page_flags(cosmetic: bool, youtube: bool, allow: &HashSet<String>) -> String {
    let list: Vec<String> = allow.iter().map(|h| format!("\"{}\"", h.replace('"', ""))).collect();
    format!("window.__rb={{cos:{},yt:{},allow:[{}]}};", cosmetic, youtube, list.join(","))
}
