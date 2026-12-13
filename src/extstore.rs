use serde_json::{json, Value};
use std::path::{Path, PathBuf};

use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use webview2_com::{BrowserExtensionRemoveCompletedHandler, ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler};
use windows::core::PCWSTR;
use windows::Win32::Foundation::BOOL;

use crate::adblock::{ext_name, find_manifest, profile, set_enabled};
use crate::Ev;

pub fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

fn root(data: &Path) -> PathBuf {
    data.join("extensions").join("store")
}

fn index_path(data: &Path) -> PathBuf {
    data.join("extensions").join("index.json")
}

pub fn index(data: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(index_path(data)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

pub fn remember(data: &Path, runtime_id: &str, dir: &Path, name: &str) {
    let mut m = index(data);
    m.insert(runtime_id.to_string(), json!({"dir": dir.to_string_lossy(), "name": name}));
    crate::store::write_atomic(&index_path(data), Value::Object(m).to_string().as_bytes());
}

pub fn forget(data: &Path, runtime_id: &str) {
    let mut m = index(data);
    if let Some(v) = m.remove(runtime_id) {
        if let Some(d) = v["dir"].as_str() {
            let d = PathBuf::from(d);
            if d.starts_with(root(data)) {
                let _ = std::fs::remove_dir_all(d);
            }
        }
    }
    crate::store::write_atomic(&index_path(data), Value::Object(m).to_string().as_bytes());
}

fn manifest(dir: &Path) -> Value {
    std::fs::read_to_string(dir.join("manifest.json")).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null)
}

fn message(dir: &Path, m: &Value, key: &str) -> String {
    let raw = m[key].as_str().unwrap_or("").to_string();
    let Some(name) = raw.strip_prefix("__MSG_").and_then(|r| r.strip_suffix("__")) else { return raw };
    let locales: Vec<String> = [m["default_locale"].as_str().unwrap_or("en").to_string(), "en".into(), "en_US".into(), "en_GB".into()].into();
    for loc in locales {
        let p = dir.join("_locales").join(&loc).join("messages.json");
        if let Some(v) = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok()) {
            if let Some(o) = v.as_object() {
                if let Some((_, e)) = o.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)) {
                    if let Some(s) = e["message"].as_str() {
                        return s.to_string();
                    }
                }
            }
        }
    }
    raw
}

pub fn pages(dir: &Path) -> (String, String) {
    let m = manifest(dir);
    let options = m["options_ui"]["page"].as_str().or(m["options_page"].as_str()).unwrap_or("").to_string();
    let popup = m["action"]["default_popup"].as_str().or(m["browser_action"]["default_popup"].as_str()).unwrap_or("").to_string();
    (options, popup)
}

pub fn unpack(data: &Path, key: &str, bytes: &[u8]) -> Result<(PathBuf, String), String> {
    use std::os::windows::process::CommandExt;
    let u32at = |o: usize| bytes.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let zip: &[u8] = if bytes.starts_with(b"Cr24") {
        match u32at(4) {
            Some(3) => bytes.get(12 + u32at(8).ok_or("Broken package")?..).ok_or("Broken package")?,
            Some(2) => bytes.get(16 + u32at(8).ok_or("Broken package")? + u32at(12).ok_or("Broken package")?..).ok_or("Broken package")?,
            _ => return Err("Unknown package format".into()),
        }
    } else if bytes.starts_with(b"PK") {
        bytes
    } else {
        return Err("That is not an extension package".into());
    };
    let root = root(data);
    let _ = std::fs::create_dir_all(&root);
    let safe: String = key.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(60).collect();
    let safe = if safe.is_empty() { format!("ext{}", crate::store::now()) } else { safe };
    let tmp_zip = root.join(format!("{}.zip", safe));
    let staging = root.join(format!("{}.new", safe));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::write(&tmp_zip, zip).map_err(|e| e.to_string())?;
    let _ = std::fs::create_dir_all(&staging);
    let ok = std::process::Command::new("tar.exe").arg("-xf").arg(&tmp_zip).arg("-C").arg(&staging).creation_flags(0x0800_0000).status().map(|s| s.success()).unwrap_or(false);
    let _ = std::fs::remove_file(&tmp_zip);
    let Some(src) = find_manifest(&staging).filter(|_| ok) else {
        let _ = std::fs::remove_dir_all(&staging);
        return Err("Could not unpack the extension".into());
    };
    let dest = root.join(&safe);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::rename(&src, &dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&staging);
    let m = manifest(&dest);
    if m["manifest_version"].as_u64().unwrap_or(0) < 2 {
        let _ = std::fs::remove_dir_all(&dest);
        return Err("The package has no valid manifest".into());
    }
    let name = message(&dest, &m, "name");
    Ok((dest, if name.is_empty() { safe } else { name }))
}

pub fn fetch(data: PathBuf, id: String, route: crate::net::Route, proxy: EventLoopProxy<Ev>) {
    std::thread::spawn(move || {
        let url = format!("https://clients2.google.com/service/update2/crx?response=redirect&prodversion=131.0.0.0&acceptformat=crx2,crx3&x=id%3D{}%26uc", id);
        let res = match route.get(&url, 120, &[]) {
            Some(b) if b.len() > 100 => unpack(&data, &id, &b),
            _ => Err("Could not download it from the Chrome Web Store".into()),
        };
        let _ = proxy.send_event(Ev::ExtFetched(res));
    });
}

pub fn add(core: &ICoreWebView2, data: PathBuf, dir: PathBuf, name: String, proxy: EventLoopProxy<Ev>) {
    let Some(p7) = profile(core) else { return };
    let w = crate::sys::wide(&dir.to_string_lossy());
    unsafe {
        let _ = p7.AddBrowserExtension(
            PCWSTR(w.as_ptr()),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |hr, ext| {
                match ext {
                    Some(e) => {
                        set_enabled(&e, true);
                        let (_, id) = ext_name(&e);
                        remember(&data, &id, &dir, &name);
                        let _ = proxy.send_event(Ev::ExtDone(Ok(name.clone())));
                    }
                    None => {
                        let _ = std::fs::remove_dir_all(&dir);
                        let _ = proxy.send_event(Ev::ExtDone(Err(format!("The engine refused {} ({:?})", name, hr))));
                    }
                }
                Ok(())
            })),
        );
    }
}

pub fn list(core: &ICoreWebView2, data: PathBuf, proxy: EventLoopProxy<Ev>) {
    let Some(p7) = profile(core) else { return };
    unsafe {
        let _ = p7.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |_, list| {
            let idx = index(&data);
            let mut out = Vec::new();
            if let Some(list) = list {
                let mut n = 0u32;
                let _ = list.Count(&mut n);
                for i in 0..n {
                    if let Ok(e) = list.GetValueAtIndex(i) {
                        let (name, id) = ext_name(&e);
                        if name.to_lowercase().contains("ublock") || (name.starts_with("Microsoft ") && idx.get(&id).is_none()) {
                            continue;
                        }
                        let mut on = BOOL(0);
                        let _ = e.IsEnabled(&mut on);
                        let dir = idx.get(&id).and_then(|v| v["dir"].as_str()).map(PathBuf::from);
                        let (options, popup) = dir.as_deref().map(pages).unwrap_or_default();
                        out.push(json!({"id": id, "name": name, "on": on.as_bool(), "options": options, "popup": popup}));
                    }
                }
            }
            let _ = proxy.send_event(Ev::ExtList(Value::Array(out)));
            Ok(())
        })));
    }
}

pub fn act(core: &ICoreWebView2, data: PathBuf, id: String, action: &'static str, proxy: EventLoopProxy<Ev>) {
    let Some(p7) = profile(core) else { return };
    let core2 = core.clone();
    unsafe {
        let _ = p7.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move |_, list| {
            let Some(list) = list else { return Ok(()) };
            let mut n = 0u32;
            let _ = list.Count(&mut n);
            for i in 0..n {
                let Ok(e) = list.GetValueAtIndex(i) else { continue };
                if ext_name(&e).1 != id {
                    continue;
                }
                match action {
                    "on" => set_enabled(&e, true),
                    "off" => set_enabled(&e, false),
                    _ => {
                        let (data, id, proxy, core2) = (data.clone(), id.clone(), proxy.clone(), core2.clone());
                        let _ = e.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(move |_| {
                            forget(&data, &id);
                            crate::extstore::list(&core2, data.clone(), proxy.clone());
                            Ok(())
                        })));
                        return Ok(());
                    }
                }
            }
            crate::extstore::list(&core2, data.clone(), proxy.clone());
            Ok(())
        })));
    }
}




#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn unpack_real_crx() {
        let crx = std::env::var("BRUST_TEST_CRX").unwrap();
        let out = std::env::var("BRUST_TEST_OUT").unwrap();
        let bytes = std::fs::read(crx).unwrap();
        let r = super::unpack(std::path::Path::new(&out), "eimadpbcbfnmbkopoojfekhnkhdbieeh", &bytes).unwrap();
        println!("dir={} name={}", r.0.display(), r.1);
        assert!(r.0.join("manifest.json").exists());
    }
}