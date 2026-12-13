use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.ico");
    println!("cargo:rerun-if-changed=res/app.manifest");
    let windres = std::env::var("ED_WINDRES").unwrap_or_else(|_| "windres".into());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app_res.o");
    let status = Command::new(windres)
        .args(["res/app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("windres failed to start");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg={}", out.display());
}
