use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;
use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::PermissionRequestedEventHandler;
use windows::core::{Interface, PWSTR};
use windows::Win32::System::WinRT::EventRegistrationToken;

pub const KINDS: &[(&str, &str, &str)] = &[
    ("geolocation", "Know your location", "\u{E81D}"),
    ("notifications", "Show notifications", "\u{EA8F}"),
    ("camera", "Use your camera", "\u{E714}"),
    ("microphone", "Use your microphone", "\u{E720}"),
    ("clipboard", "See text and images you copy", "\u{E77F}"),
    ("sensors", "Use motion sensors", "\u{E957}"),
    ("midi", "Control MIDI devices", "\u{EC4F}"),
    ("windows", "Manage windows on your screens", "\u{E737}"),
    ("fonts", "Use fonts installed on your PC", "\u{E8D2}"),
    ("files", "Edit files on your PC", "\u{E8A5}"),
    ("downloads", "Download several files", "\u{E896}"),
    ("autoplay", "Play sound automatically", "\u{E767}"),
];

pub fn kind_name(k: COREWEBVIEW2_PERMISSION_KIND) -> &'static str {
    match k {
        COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => "geolocation",
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => "notifications",
        COREWEBVIEW2_PERMISSION_KIND_CAMERA => "camera",
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => "microphone",
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => "clipboard",
        COREWEBVIEW2_PERMISSION_KIND_OTHER_SENSORS => "sensors",
        COREWEBVIEW2_PERMISSION_KIND_MIDI_SYSTEM_EXCLUSIVE_MESSAGES => "midi",
        COREWEBVIEW2_PERMISSION_KIND_WINDOW_MANAGEMENT => "windows",
        COREWEBVIEW2_PERMISSION_KIND_LOCAL_FONTS => "fonts",
        COREWEBVIEW2_PERMISSION_KIND_FILE_READ_WRITE => "files",
        COREWEBVIEW2_PERMISSION_KIND_MULTIPLE_AUTOMATIC_DOWNLOADS => "downloads",
        COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY => "autoplay",
        _ => "",
    }
}

pub fn label(kind: &str) -> &'static str {
    KINDS.iter().find(|k| k.0 == kind).map(|k| k.1).unwrap_or("Use a browser feature")
}

pub fn icon(kind: &str) -> &'static str {
    KINDS.iter().find(|k| k.0 == kind).map(|k| k.2).unwrap_or("\u{E72E}")
}

pub fn default_for(kind: &str) -> &'static str {
    match kind {
        "autoplay" | "fonts" => "allow",
        _ => "ask",
    }
}

pub fn origin_of(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return String::new() };
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return String::new();
    }
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = auth.rsplit('@').next().unwrap_or("").to_ascii_lowercase();
    if host.is_empty() {
        return String::new();
    }
    let default_port = if scheme == "https" { ":443" } else { ":80" };
    format!("{}://{}", scheme, host.strip_suffix(default_port).unwrap_or(&host))
}

pub fn decision(cfg: &Value, origin: &str, kind: &str) -> &'static str {
    match cfg["perms"][origin][kind].as_str() {
        Some("allow") => return "allow",
        Some("block") => return "block",
        _ => {}
    }
    match cfg["permDefaults"][kind].as_str() {
        Some("allow") => "allow",
        Some("block") => "block",
        Some("ask") => "ask",
        _ => default_for(kind),
    }
}

pub fn site_list(cfg: &Value, origin: &str) -> Vec<Value> {
    let Some(m) = cfg["perms"][origin].as_object() else { return Vec::new() };
    KINDS
        .iter()
        .filter_map(|(k, l, i)| m.get(*k).and_then(|v| v.as_str()).map(|v| json!({"k": k, "l": l, "i": i, "v": v})))
        .collect()
}

pub struct Pending {
    pub tab: u32,
    pub origin: String,
    pub kind: String,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

thread_local! {
    static PENDING: RefCell<Vec<(u64, Pending)>> = const { RefCell::new(Vec::new()) };
    static NEXT: RefCell<u64> = const { RefCell::new(1) };
}

pub fn pending_for(tab: u32) -> Option<(u64, String, String)> {
    PENDING.with(|p| p.borrow().iter().find(|(_, x)| x.tab == tab).map(|(id, x)| (*id, x.origin.clone(), x.kind.clone())))
}

pub fn answer(id: u64, allow: bool) -> Option<Pending> {
    let item = PENDING.with(|p| {
        let mut p = p.borrow_mut();
        let i = p.iter().position(|(x, _)| *x == id)?;
        Some(p.remove(i).1)
    })?;
    unsafe {
        let _ = item.args.SetState(if allow { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY });
        let _ = item.deferral.Complete();
    }
    Some(item)
}

pub fn drop_tab(tab: u32) {
    let ids: Vec<u64> = PENDING.with(|p| p.borrow().iter().filter(|(_, x)| x.tab == tab).map(|(id, _)| *id).collect());
    for id in ids {
        answer(id, false);
    }
}

pub fn hook<E: From<(u32, u64)> + 'static>(core: &ICoreWebView2, tab: u32, decide: Rc<dyn Fn(&str, &str) -> &'static str>, proxy: EventLoopProxy<E>, private: bool) {
    let mut token = EventRegistrationToken::default();
    unsafe {
        let _ = core.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut k = COREWEBVIEW2_PERMISSION_KIND::default();
                let _ = args.PermissionKind(&mut k);
                let kind = kind_name(k);
                let mut u = PWSTR::null();
                let url = if args.Uri(&mut u).is_ok() { crate::take_pwstr(u) } else { String::new() };
                let origin = origin_of(&url);
                if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                    let _ = a3.SetSavesInProfile(false);
                }
                if kind.is_empty() || origin.is_empty() {
                    return Ok(());
                }
                let d = decide(&origin, kind);
                match d {
                    "allow" => {
                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                        return Ok(());
                    }
                    "block" => {
                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                        return Ok(());
                    }
                    _ => {}
                }
                if private && kind == "notifications" {
                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                    return Ok(());
                }
                let Ok(deferral) = args.GetDeferral() else { return Ok(()) };
                let dup = PENDING.with(|p| p.borrow().iter().any(|(_, x)| x.tab == tab && x.origin == origin && x.kind == kind));
                let id = NEXT.with(|n| {
                    let mut n = n.borrow_mut();
                    *n += 1;
                    *n
                });
                PENDING.with(|p| {
                    p.borrow_mut().push((id, Pending { tab, origin: origin.clone(), kind: kind.to_string(), args: args.clone(), deferral }))
                });
                if !dup {
                    let _ = proxy.send_event(E::from((tab, id)));
                }
                Ok(())
            })),
            &mut token,
        );
    }
}

pub fn same_request(id: u64) -> Vec<u64> {
    PENDING.with(|p| {
        let p = p.borrow();
        let Some((_, me)) = p.iter().find(|(x, _)| *x == id) else { return Vec::new() };
        p.iter().filter(|(_, x)| x.tab == me.tab && x.origin == me.origin && x.kind == me.kind).map(|(i, _)| *i).collect()
    })
}

thread_local! {
    static RESET: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn reset_profile(core: &ICoreWebView2, private: bool) {
    let bit = if private { 2 } else { 1 };
    if RESET.with(|r| r.get() & bit != 0) {
        return;
    }
    RESET.with(|r| r.set(r.get() | bit));
    unsafe {
        let Some(p4) = core.cast::<ICoreWebView2_13>().ok().and_then(|c| c.Profile().ok()).and_then(|p| p.cast::<ICoreWebView2Profile4>().ok()) else { return };
        let p4b = p4.clone();
        let _ = p4.GetNonDefaultPermissionSettings(&webview2_com::GetNonDefaultPermissionSettingsCompletedHandler::create(Box::new(move |_, list| {
            let Some(list) = list else { return Ok(()) };
            let mut n = 0u32;
            let _ = list.Count(&mut n);
            for i in 0..n {
                let Ok(s) = list.GetValueAtIndex(i) else { continue };
                let mut k = COREWEBVIEW2_PERMISSION_KIND::default();
                let _ = s.PermissionKind(&mut k);
                let mut o = PWSTR::null();
                if s.PermissionOrigin(&mut o).is_err() {
                    continue;
                }
                let origin = crate::take_pwstr(o);
                let w = crate::sys::wide(&origin);
                let _ = p4b.SetPermissionState(k, windows::core::PCWSTR(w.as_ptr()), COREWEBVIEW2_PERMISSION_STATE_DEFAULT, None::<&ICoreWebView2SetPermissionStateCompletedHandler>);
            }
            Ok(())
        })));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins() {
        assert_eq!(origin_of("https://Mullvad.net/en/account?x=1"), "https://mullvad.net");
        assert_eq!(origin_of("https://a.b:443/"), "https://a.b");
        assert_eq!(origin_of("http://localhost:8765/"), "http://localhost:8765");
        assert_eq!(origin_of("https://user:pw@evil.com/"), "https://evil.com");
        assert_eq!(origin_of("file:///C:/x.html"), "");
        assert_eq!(origin_of("http://rb.localhost/settings"), "http://rb.localhost");
    }

    #[test]
    fn decisions() {
        let cfg = json!({"perms": {"https://a.com": {"geolocation": "allow", "camera": "block"}}, "permDefaults": {"notifications": "block"}});
        assert_eq!(decision(&cfg, "https://a.com", "geolocation"), "allow");
        assert_eq!(decision(&cfg, "https://a.com", "camera"), "block");
        assert_eq!(decision(&cfg, "https://a.com", "microphone"), "ask");
        assert_eq!(decision(&cfg, "https://b.com", "notifications"), "block");
        assert_eq!(decision(&cfg, "https://b.com", "autoplay"), "allow");
    }
}
