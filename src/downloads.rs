use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{take_pwstr, BytesReceivedChangedEventHandler, DownloadStartingEventHandler, StateChangedEventHandler};
use windows::core::{Interface, PWSTR};

use crate::Ev;

pub type Ops = Rc<RefCell<HashMap<u64, ICoreWebView2DownloadOperation>>>;

static NEXT: AtomicU64 = AtomicU64::new(0);

pub struct Dl {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub url: String,
    pub total: i64,
    pub got: i64,
    pub state: String,
    pub at: u64,
    pub private: bool,
}

impl Dl {
    pub fn json(&self) -> Value {
        json!({"i": self.id, "n": self.name, "s": self.state, "g": self.got, "t": self.total, "at": self.at, "h": crate::host_of(&self.url)})
    }
}

pub fn name_of(path: &str) -> String {
    Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".into())
}

pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Downloads")
}

pub fn load(dir: &Path) -> Vec<Dl> {
    let v: Value = std::fs::read_to_string(dir.join("downloads.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let mut out = Vec::new();
    for x in v.as_array().cloned().unwrap_or_default() {
        let Some(id) = x["i"].as_u64() else { continue };
        let state = x["s"].as_str().unwrap_or("failed");
        out.push(Dl {
            id,
            name: x["n"].as_str().unwrap_or("").to_string(),
            path: x["p"].as_str().unwrap_or("").to_string(),
            url: x["u"].as_str().unwrap_or("").to_string(),
            total: x["t"].as_i64().unwrap_or(0),
            got: x["g"].as_i64().unwrap_or(0),
            state: if state == "going" || state == "paused" { "failed".into() } else { state.into() },
            at: x["at"].as_u64().unwrap_or(0),
            private: false,
        });
    }
    out
}

pub fn save(dir: &Path, list: &[Dl]) {
    let v: Vec<Value> = list
        .iter()
        .filter(|d| !d.private)
        .take(300)
        .map(|d| json!({"i": d.id, "n": d.name, "p": d.path, "u": d.url, "t": d.total, "g": d.got, "s": d.state, "at": d.at}))
        .collect();
    crate::store::write_atomic(&dir.join("downloads.json"), Value::Array(v).to_string().as_bytes());
}

pub fn hook(c: &ICoreWebView2, proxy: EventLoopProxy<Ev>, ops: Ops, private: bool) {
    let Ok(c4) = c.cast::<ICoreWebView2_4>() else { return };
    let mut token = Default::default();
    unsafe {
        let _ = c4.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let op = args.DownloadOperation()?;
                let _ = args.SetHandled(true);
                if NEXT.load(Ordering::Relaxed) == 0 {
                    NEXT.store(crate::store::now() * 1000, Ordering::Relaxed);
                }
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let mut p = PWSTR::null();
                let path = if args.ResultFilePath(&mut p).is_ok() { take_pwstr(p) } else { String::new() };
                let mut u = PWSTR::null();
                let url = if op.Uri(&mut u).is_ok() { take_pwstr(u) } else { String::new() };
                let mut total = 0i64;
                let _ = op.TotalBytesToReceive(&mut total);
                let _ = proxy.send_event(Ev::DlStart(id, url, path, total, private));
                ops.borrow_mut().insert(id, op.clone());
                let px = proxy.clone();
                let last = Cell::new(Instant::now() - Duration::from_secs(2));
                let mut t1 = Default::default();
                let _ = op.add_BytesReceivedChanged(
                    &BytesReceivedChangedEventHandler::create(Box::new(move |o, _| {
                        if let Some(o) = o {
                            if last.get().elapsed() >= Duration::from_millis(300) {
                                last.set(Instant::now());
                                let (mut g, mut t) = (0i64, 0i64);
                                let _ = o.BytesReceived(&mut g);
                                let _ = o.TotalBytesToReceive(&mut t);
                                let _ = px.send_event(Ev::DlProg(id, g, t));
                            }
                        }
                        Ok(())
                    })),
                    &mut t1,
                );
                let px = proxy.clone();
                let ops2 = ops.clone();
                let mut t2 = Default::default();
                let _ = op.add_StateChanged(
                    &StateChangedEventHandler::create(Box::new(move |o, _| {
                        let Some(o) = o else { return Ok(()) };
                        let mut st = COREWEBVIEW2_DOWNLOAD_STATE::default();
                        let _ = o.State(&mut st);
                        let mut p = PWSTR::null();
                        let path = if o.ResultFilePath(&mut p).is_ok() { take_pwstr(p) } else { String::new() };
                        let mut g = 0i64;
                        let _ = o.BytesReceived(&mut g);
                        let state = if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                            "done"
                        } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                            let mut r = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
                            let _ = o.InterruptReason(&mut r);
                            let mut can = windows::Win32::Foundation::BOOL(0);
                            let _ = o.CanResume(&mut can);
                            if r == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED {
                                "cancelled"
                            } else if can.as_bool() {
                                "paused"
                            } else {
                                "failed"
                            }
                        } else {
                            "going"
                        };
                        if state == "done" || state == "cancelled" || state == "failed" {
                            ops2.borrow_mut().remove(&id);
                        }
                        let _ = px.send_event(Ev::DlState(id, state.to_string(), path, g));
                        Ok(())
                    })),
                    &mut t2,
                );
                Ok(())
            })),
            &mut token,
        );
    }
}
