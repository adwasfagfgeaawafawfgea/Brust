use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::Duration;

pub enum Msg {
    Set(String, Value),
    Clear,
}

static TX: OnceLock<Sender<Msg>> = OnceLock::new();

pub fn send(m: Msg) {
    let tx = TX.get_or_init(|| {
        let (tx, rx) = channel();
        std::thread::spawn(move || run(rx));
        tx
    });
    let _ = tx.send(m);
}

fn frame(op: u32, body: &Value) -> Vec<u8> {
    let b = body.to_string().into_bytes();
    let mut out = Vec::with_capacity(8 + b.len());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(&b);
    out
}

fn read_frame(f: &mut File) -> Option<Value> {
    let mut h = [0u8; 8];
    f.read_exact(&mut h).ok()?;
    let len = u32::from_le_bytes([h[4], h[5], h[6], h[7]]) as usize;
    if len > 1 << 20 {
        return None;
    }
    let mut b = vec![0u8; len];
    f.read_exact(&mut b).ok()?;
    serde_json::from_slice(&b).ok()
}

fn connect(client: &str) -> Option<File> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{}", i);
        if let Ok(mut f) = std::fs::OpenOptions::new().read(true).write(true).open(&path) {
            if f.write_all(&frame(0, &json!({"v": 1, "client_id": client}))).is_err() {
                continue;
            }
            match read_frame(&mut f) {
                Some(v) if v["evt"] == "READY" => {
                    let mut r = f.try_clone().ok()?;
                    std::thread::spawn(move || while read_frame(&mut r).is_some() {});
                    return Some(f);
                }
                _ => continue,
            }
        }
    }
    None
}

fn run(rx: Receiver<Msg>) {
    let mut pipe: Option<(String, File)> = None;
    let mut want: Option<(String, Value)> = None;
    let mut nonce = 0u64;
    loop {
        match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(Msg::Set(id, act)) => want = Some((id, act)),
            Ok(Msg::Clear) => {
                want = None;
                pipe = None;
            }
            Err(RecvTimeoutError::Timeout) => {
                if pipe.is_some() || want.is_none() {
                    continue;
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let Some((id, act)) = want.clone() else { continue };
        if pipe.as_ref().map(|(c, _)| *c != id).unwrap_or(true) {
            pipe = connect(&id).map(|f| (id.clone(), f));
        }
        let Some((_, f)) = pipe.as_mut() else { continue };
        nonce += 1;
        let body = json!({"cmd": "SET_ACTIVITY", "args": {"pid": std::process::id(), "activity": act}, "nonce": nonce.to_string()});
        if f.write_all(&frame(1, &body)).is_err() {
            pipe = None;
        }
    }
}
