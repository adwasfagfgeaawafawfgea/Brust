use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use tao::event_loop::EventLoopProxy;

use crate::Ev;

pub const SOCKS_PORT: u16 = 9155;
const CONTROL_PORT: u16 = 9156;
const NO_WINDOW: u32 = 0x0800_0000;

pub const COUNTRIES: &[(&str, &str)] = &[
    ("any", "Fastest"),
    ("us", "United States"),
    ("ca", "Canada"),
    ("gb", "United Kingdom"),
    ("de", "Germany"),
    ("nl", "Netherlands"),
    ("fr", "France"),
    ("ch", "Switzerland"),
    ("se", "Sweden"),
    ("no", "Norway"),
    ("fi", "Finland"),
    ("dk", "Denmark"),
    ("at", "Austria"),
    ("be", "Belgium"),
    ("ie", "Ireland"),
    ("is", "Iceland"),
    ("lu", "Luxembourg"),
    ("es", "Spain"),
    ("pt", "Portugal"),
    ("it", "Italy"),
    ("pl", "Poland"),
    ("cz", "Czechia"),
    ("ro", "Romania"),
    ("bg", "Bulgaria"),
    ("hu", "Hungary"),
    ("md", "Moldova"),
    ("ua", "Ukraine"),
    ("lv", "Latvia"),
    ("lt", "Lithuania"),
    ("ee", "Estonia"),
    ("gr", "Greece"),
    ("rs", "Serbia"),
    ("jp", "Japan"),
    ("sg", "Singapore"),
    ("hk", "Hong Kong"),
    ("kr", "South Korea"),
    ("tw", "Taiwan"),
    ("in", "India"),
    ("au", "Australia"),
    ("nz", "New Zealand"),
    ("br", "Brazil"),
    ("ar", "Argentina"),
    ("cl", "Chile"),
    ("mx", "Mexico"),
    ("za", "South Africa"),
    ("il", "Israel"),
    ("tr", "Turkey"),
];

static CHILD: Mutex<Option<Child>> = Mutex::new(None);

const TELEMETRY: &[&str] = &[
    "config.edge.skype.com",
    "ecs.office.com",
    "edge.microsoft.com",
    "edge.activity.windows.com",
    "events.data.microsoft.com",
    "pipe.aria.microsoft.com",
    "browser.events.data.msn.com",
    "data.msn.com",
    "ntp.msn.com",
    "arc.msn.com",
    "c.msn.com",
    "c.bing.com",
    "fp.msedge.net",
    "telemetry.microsoft.com",
    "vortex.data.microsoft.com",
    "watson.microsoft.com",
    "smartscreen.microsoft.com",
    "smartscreen-prod.microsoft.com",
];

fn upstream(mode: &str, custom: &str) -> Option<String> {
    match mode {
        "tor" => Some(format!("SOCKS5 127.0.0.1:{}", SOCKS_PORT)),
        "proxy" if !custom.trim().is_empty() => {
            let p = custom.trim().replace(' ', "");
            let (scheme, hp) = p.split_once("://").unwrap_or(("http", p.as_str()));
            let hp = hp.trim_end_matches('/');
            Some(match scheme.to_ascii_lowercase().as_str() {
                "socks5" | "socks5h" => format!("SOCKS5 {}", hp),
                "socks4" | "socks" => format!("SOCKS {}", hp),
                "https" => format!("HTTPS {}", hp),
                _ => format!("PROXY {}", hp),
            })
        }
        _ => None,
    }
}

pub fn proxy_args(mode: &str, custom: &str, block_telemetry: bool, smartscreen: bool) -> String {
    let up = upstream(mode, custom);
    let mut out = String::new();
    if block_telemetry && up.is_none() {
        let rules: Vec<String> = TELEMETRY
            .iter()
            .filter(|h| !(smartscreen && h.contains("smartscreen")))
            .map(|h| format!("MAP {0} ~NOTFOUND, MAP *.{0} ~NOTFOUND", h))
            .collect();
        out.push_str(&format!(" \"--host-resolver-rules={}\"", rules.join(", ")));
    } else if block_telemetry {
        let hosts: Vec<String> = TELEMETRY
            .iter()
            .filter(|h| !(smartscreen && h.contains("smartscreen")))
            .map(|h| format!("\"{}\"", h))
            .collect();
        let pac = format!(
            "function FindProxyForURL(url, host) {{ var b = [{}]; host = host.toLowerCase(); for (var i = 0; i < b.length; i++) {{ if (host === b[i] || dnsDomainIs(host, '.' + b[i])) return 'PROXY 127.0.0.1:9'; }} return '{}'; }}",
            hosts.join(","),
            up.clone().unwrap_or_else(|| "DIRECT".into())
        );
        out.push_str(&format!(" --proxy-pac-url=data:application/x-ns-proxy-autoconfig;base64,{}", crate::base64(pac.as_bytes())));
    } else if let Some(u) = &up {
        let (kind, hp) = u.split_once(' ').unwrap_or(("PROXY", ""));
        let scheme = match kind {
            "SOCKS5" => "socks5",
            "SOCKS" => "socks4",
            "HTTPS" => "https",
            _ => "http",
        };
        out.push_str(&format!(" --proxy-server={}://{}", scheme, hp));
    }
    if up.is_some() {
        out.push_str(" --force-webrtc-ip-handling-policy=disable_non_proxied_udp");
    }
    out
}
fn root(data: &Path) -> PathBuf {
    data.join("tor")
}

fn exe(data: &Path) -> PathBuf {
    root(data).join("tor").join("tor.exe")
}

fn status(proxy: &EventLoopProxy<Ev>, state: &str, progress: u8, msg: &str) {
    let _ = proxy.send_event(Ev::Vpn(state.to_string(), progress, msg.to_string()));
}

fn curl(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("curl.exe").args(["-sSLf", "--max-time", "180"]).args(args).creation_flags(NO_WINDOW).output().ok()?;
    if out.status.success() {
        Some(out.stdout)
    } else {
        None
    }
}

fn versions() -> Vec<String> {
    let Some(body) = curl(&["https://dist.torproject.org/torbrowser/"]) else { return Vec::new() };
    let text = String::from_utf8_lossy(&body);
    let mut v: Vec<String> = text
        .split("href=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.') && s.contains('.'))
        .collect();
    v.sort_by(|a, b| {
        let pa: Vec<u32> = a.split('.').filter_map(|x| x.parse().ok()).collect();
        let pb: Vec<u32> = b.split('.').filter_map(|x| x.parse().ok()).collect();
        pb.cmp(&pa)
    });
    v
}

fn install(data: &Path, proxy: &EventLoopProxy<Ev>) -> Result<(), String> {
    if exe(data).exists() {
        return Ok(());
    }
    status(proxy, "installing", 0, "Downloading Tor");
    let dir = root(data);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("bundle.tar.gz");
    let mut done = false;
    for v in versions().iter().take(4) {
        let url = format!("https://dist.torproject.org/torbrowser/{v}/tor-expert-bundle-windows-x86_64-{v}.tar.gz");
        let f = file.to_string_lossy().to_string();
        if curl(&["-o", &f, &url]).is_some() && std::fs::metadata(&file).map(|m| m.len() > 1_000_000).unwrap_or(false) {
            done = true;
            break;
        }
    }
    if !done {
        return Err("Could not download Tor. Check your connection.".into());
    }
    status(proxy, "installing", 0, "Unpacking Tor");
    let ok = Command::new("tar.exe")
        .arg("-xzf")
        .arg(&file)
        .arg("-C")
        .arg(&dir)
        .creation_flags(NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let _ = std::fs::remove_file(&file);
    if !ok || !exe(data).exists() {
        return Err("Could not unpack Tor.".into());
    }
    Ok(())
}

fn fwd(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn exit_lines(country: &str) -> String {
    if country == "any" || country.len() != 2 {
        String::new()
    } else {
        format!("ExitNodes {{{}}}\nStrictNodes 1\n", country)
    }
}

pub fn start(data: PathBuf, country: String, proxy: EventLoopProxy<Ev>) {
    std::thread::spawn(move || {
        if let Err(e) = install(&data, &proxy) {
            status(&proxy, "error", 0, &e);
            return;
        }
        stop();
        let dir = root(&data);
        let state = dir.join("state");
        let _ = std::fs::create_dir_all(&state);
        let rc = format!(
            "SocksPort 127.0.0.1:{}\nControlPort 127.0.0.1:{}\nCookieAuthentication 1\nDataDirectory {}\nGeoIPFile {}\nGeoIPv6File {}\nAvoidDiskWrites 1\nLog notice stdout\n{}",
            SOCKS_PORT,
            CONTROL_PORT,
            fwd(&state),
            fwd(&dir.join("data").join("geoip")),
            fwd(&dir.join("data").join("geoip6")),
            exit_lines(&country)
        );
        let torrc = dir.join("torrc");
        if std::fs::write(&torrc, rc).is_err() {
            status(&proxy, "error", 0, "Could not write Tor settings");
            return;
        }
        if let Ok(old) = std::fs::read_to_string(dir.join("tor.pid")) {
            if let Ok(pid) = old.trim().parse::<u32>() {
                let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string(), "/FI", "IMAGENAME eq tor.exe"]).creation_flags(NO_WINDOW).status();
            }
        }
        status(&proxy, "connecting", 0, "Starting Tor");
        let child = Command::new(exe(&data))
            .arg("-f")
            .arg(&torrc)
            .current_dir(dir.join("tor"))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => {
                status(&proxy, "error", 0, &format!("Tor failed to start: {}", e));
                return;
            }
        };
        let _ = std::fs::write(dir.join("tor.pid"), child.id().to_string());
        let out = child.stdout.take();
        if let Ok(mut g) = CHILD.lock() {
            *g = Some(child);
        }
        if let Some(out) = out {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(i) = line.find("Bootstrapped ") {
                    let rest = &line[i + 13..];
                    let pct: u8 = rest.split('%').next().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
                    let msg = rest.split_once(": ").map(|(_, m)| m.to_string()).unwrap_or_default();
                    status(&proxy, if pct >= 100 { "on" } else { "connecting" }, pct, &msg);
                }
            }
        }
        status(&proxy, "off", 0, "Tor stopped");
    });
}

pub fn stop() {
    if let Ok(mut g) = CHILD.lock() {
        if let Some(mut c) = g.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

fn control(data: &Path, cmds: &[String]) -> Result<(), String> {
    let cookie = std::fs::read(root(data).join("state").join("control_auth_cookie")).map_err(|e| e.to_string())?;
    let hex: String = cookie.iter().map(|b| format!("{:02X}", b)).collect();
    let mut s = TcpStream::connect(("127.0.0.1", CONTROL_PORT)).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let mut all = format!("AUTHENTICATE {}\r\n", hex);
    for c in cmds {
        all.push_str(c);
        all.push_str("\r\n");
    }
    all.push_str("QUIT\r\n");
    s.write_all(all.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    let _ = s.read_to_string(&mut resp);
    if resp.lines().any(|l| l.starts_with('5')) {
        return Err(resp);
    }
    Ok(())
}

pub fn set_country(data: PathBuf, country: String, proxy: EventLoopProxy<Ev>) {
    std::thread::spawn(move || {
        let cmds = if country == "any" {
            vec!["RESETCONF ExitNodes StrictNodes".to_string(), "SIGNAL NEWNYM".to_string()]
        } else {
            vec![format!("SETCONF ExitNodes={{{}}} StrictNodes=1", country), "SIGNAL NEWNYM".to_string()]
        };
        let torrc = root(&data).join("torrc");
        if let Ok(t) = std::fs::read_to_string(&torrc) {
            let kept: String = t.lines().filter(|l| !l.starts_with("ExitNodes") && !l.starts_with("StrictNodes")).map(|l| format!("{}\n", l)).collect();
            let _ = std::fs::write(&torrc, kept + &exit_lines(&country));
        }
        match control(&data, &cmds) {
            Ok(()) => {
                std::thread::sleep(Duration::from_millis(600));
                let _ = proxy.send_event(Ev::VpnSwitched);
            }
            Err(e) => status(&proxy, "error", 100, &format!("Could not switch country: {}", e.lines().next().unwrap_or(""))),
        }
    });
}

pub fn new_identity(data: PathBuf, proxy: EventLoopProxy<Ev>) {
    std::thread::spawn(move || {
        if control(&data, &["SIGNAL NEWNYM".to_string()]).is_ok() {
            std::thread::sleep(Duration::from_millis(600));
            let _ = proxy.send_event(Ev::VpnSwitched);
        }
    });
}
