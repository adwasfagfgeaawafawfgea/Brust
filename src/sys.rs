use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use tao::event_loop::EventLoopProxy;
use windows::core::{w, Interface, PCSTR, PCWSTR};
use windows::Win32::Foundation::{BOOL, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegDeleteKeyW, RegDeleteTreeW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::{DefSubclassProc, IShellLinkW, SetWindowSubclass, SHChangeNotify, ShellLink, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, EnumWindows, GetPropW, MessageBoxW, SendMessageW, SetPropW, ASFW_ANY, IDYES, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO,
    WM_COPYDATA,
};

use crate::Ev;

static MAIN_PROP_W: OnceLock<Vec<u16>> = OnceLock::new();

fn main_prop() -> PCWSTR {
    PCWSTR(MAIN_PROP_W.get_or_init(|| wide(&format!("Brust.Main{}", suffix()))).as_ptr())
}

pub fn suffix() -> String {
    std::env::var("BRUST_PROFILE").ok().filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric())).map(|p| format!("-{}", p)).unwrap_or_default()
}

struct Saved {
    style: isize,
    placement: windows::Win32::UI::WindowsAndMessaging::WINDOWPLACEMENT,
}

unsafe impl Send for Saved {}

static FULL: Mutex<Option<Saved>> = Mutex::new(None);

pub fn fullscreen(h: isize, on: bool) {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowPlacement, SetWindowLongPtrW, SetWindowPlacement, SetWindowPos, GWL_STYLE, HWND_TOP, SWP_FRAMECHANGED, SWP_NOMOVE,
        SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, WINDOWPLACEMENT, WS_MAXIMIZE,
    };
    let w = hwnd(h);
    let Ok(mut full) = FULL.lock() else { return };
    unsafe {
        if on {
            if full.is_some() {
                return;
            }
            let mut placement = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let _ = GetWindowPlacement(w, &mut placement);
            let style = GetWindowLongPtrW(w, GWL_STYLE);
            let mon = MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(mon, &mut mi).as_bool() {
                return;
            }
            *full = Some(Saved { style, placement });
            SetWindowLongPtrW(w, GWL_STYLE, style & !(WS_MAXIMIZE.0 as isize));
            let r = mi.rcMonitor;
            let _ = SetWindowPos(w, HWND_TOP, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOOWNERZORDER);
        } else if let Some(s) = full.take() {
            SetWindowLongPtrW(w, GWL_STYLE, s.style);
            let _ = SetWindowPos(w, HWND::default(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER);
            let _ = SetWindowPlacement(w, &s.placement);
        }
    }
}
const COPY_TAG: usize = 0x5242_0001;
pub const APP: &str = "Brust";
const LEGACY: &[&str] = &["Oxide", "RustBrowser"];

static PROXY: OnceLock<Mutex<EventLoopProxy<Ev>>> = OnceLock::new();

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn hwnd(h: isize) -> HWND {
    HWND(h as *mut c_void)
}

pub fn com_init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

static MUTEX: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

pub fn first_instance() -> bool {
    unsafe {
        let name = wide(&format!("Brust.SingleInstance{}", suffix()));
        let m = CreateMutexW(None, true, PCWSTR(name.as_ptr()));
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        if let Ok(h) = m {
            MUTEX.store(h.0 as isize, std::sync::atomic::Ordering::SeqCst);
        }
        !exists
    }
}

pub fn release_instance() {
    let h = MUTEX.swap(0, std::sync::atomic::Ordering::SeqCst);
    if h != 0 {
        unsafe {
            let _ = windows::Win32::System::Threading::ReleaseMutex(HANDLE(h as *mut c_void));
            let _ = windows::Win32::Foundation::CloseHandle(HANDLE(h as *mut c_void));
        }
    }
}

pub fn set_noactivate(h: isize, on: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW};
    unsafe {
        let ex = GetWindowLongPtrW(hwnd(h), GWL_EXSTYLE);
        let base = ex | WS_EX_TOOLWINDOW.0 as isize;
        let v = if on { base | WS_EX_NOACTIVATE.0 as isize } else { base & !(WS_EX_NOACTIVATE.0 as isize) };
        SetWindowLongPtrW(hwnd(h), GWL_EXSTYLE, v);
    }
}

pub fn make_popup(h: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME};
    unsafe {
        let st = GetWindowLongPtrW(hwnd(h), GWL_STYLE);
        let strip = (WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0) as isize;
        SetWindowLongPtrW(hwnd(h), GWL_STYLE, (st & !strip) | WS_POPUP.0 as isize);
        let _ = SetWindowPos(hwnd(h), HWND::default(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn place(h: isize, x: i32, y: i32, w: i32, ht: i32) {
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};
    unsafe {
        let _ = SetWindowPos(hwnd(h), HWND::default(), x, y, w, ht, SWP_NOACTIVATE | SWP_NOZORDER);
    }
}

pub fn show_activate(h: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{SetForegroundWindow, SetWindowPos, ShowWindow, HWND_TOP, SWP_NOMOVE, SWP_NOSIZE, SW_SHOW};
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_SHOW);
        let _ = SetWindowPos(hwnd(h), HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetForegroundWindow(hwnd(h));
    }
}

pub fn hide(h: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_HIDE);
    }
}

pub fn show_noactivate(h: isize) {
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, ShowWindow, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_SHOWNOACTIVATE};
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(hwnd(h), HWND_TOP, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
    }
}

pub fn open_path(p: &Path) {
    let _ = std::process::Command::new("explorer.exe").arg(p).spawn();
}

pub fn screenshot(core: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2, path: PathBuf, proxy: EventLoopProxy<Ev>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    use webview2_com::CapturePreviewCompletedHandler;
    use windows::Win32::System::Com::{STGM_CREATE, STGM_WRITE};
    use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let p = wide(&path.to_string_lossy());
    unsafe {
        let Ok(stream) = SHCreateStreamOnFileEx(PCWSTR(p.as_ptr()), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) else { return };
        let keep = stream.clone();
        let done = path.clone();
        let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
            drop(keep);
            let ok = res.is_ok();
            let _ = proxy.send_event(Ev::Shot(if ok { done.to_string_lossy().to_string() } else { String::new() }));
            Ok(())
        }));
        let _ = core.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &handler);
    }
}

pub fn thumb(core: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2, path: PathBuf, id: u32, proxy: EventLoopProxy<Ev>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG;
    use webview2_com::CapturePreviewCompletedHandler;
    use windows::Win32::System::Com::{STGM_CREATE, STGM_WRITE};
    use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let p = wide(&path.to_string_lossy());
    unsafe {
        let Ok(stream) = SHCreateStreamOnFileEx(PCWSTR(p.as_ptr()), (STGM_CREATE | STGM_WRITE).0, 0x80, true, None) else { return };
        let keep = std::cell::RefCell::new(Some(stream.clone()));
        let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
            keep.borrow_mut().take();
            let _ = proxy.send_event(Ev::Thumb(id, res.is_ok()));
            Ok(())
        }));
        let _ = core.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, &stream, &handler);
    }
}

pub fn is_foreground(h: isize) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe { GetForegroundWindow() == hwnd(h) }
}

pub fn show_in_folder(p: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", p.display())).spawn();
}

unsafe extern "system" fn find_main(h: HWND, lp: LPARAM) -> BOOL {
    if !GetPropW(h, main_prop()).is_invalid() {
        *(lp.0 as *mut HWND) = h;
        return BOOL(0);
    }
    BOOL(1)
}

pub fn forward(arg: &str) -> bool {
    unsafe {
        let mut target = HWND::default();
        let _ = EnumWindows(Some(find_main), LPARAM(&mut target as *mut HWND as isize));
        if target.is_invalid() {
            return false;
        }
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        let data = wide(arg);
        let cds = COPYDATASTRUCT { dwData: COPY_TAG, cbData: (data.len() * 2) as u32, lpData: data.as_ptr() as *mut c_void };
        SendMessageW(target, WM_COPYDATA, WPARAM(0), LPARAM(&cds as *const COPYDATASTRUCT as isize));
        true
    }
}

unsafe extern "system" fn subclass(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if msg == WM_COPYDATA && lp.0 != 0 {
        let cds = &*(lp.0 as *const COPYDATASTRUCT);
        if cds.dwData == COPY_TAG && !cds.lpData.is_null() {
            let n = cds.cbData as usize / 2;
            let s = std::slice::from_raw_parts(cds.lpData as *const u16, n);
            let s = String::from_utf16_lossy(s).trim_end_matches('\0').to_string();
            if let Some(p) = PROXY.get() {
                if let Ok(p) = p.lock() {
                    let _ = p.send_event(Ev::Open(s));
                }
            }
            return LRESULT(1);
        }
    }
    DefSubclassProc(h, msg, wp, lp)
}

pub fn listen(h: isize, proxy: EventLoopProxy<Ev>) {
    let _ = PROXY.set(Mutex::new(proxy));
    unsafe {
        let _ = SetPropW(hwnd(h), main_prop(), HANDLE(1 as *mut c_void));
        let _ = SetWindowSubclass(hwnd(h), Some(subclass), 0x5242, 0);
    }
}

unsafe extern "system" fn activation(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, data: usize) -> LRESULT {
    if msg == 0x0006 && (wp.0 & 0xFFFF) == 0 {
        if let Some(p) = PROXY.get() {
            if let Ok(p) = p.lock() {
                let _ = p.send_event(Ev::Deactivated(data as u8));
            }
        }
    }
    DefSubclassProc(h, msg, wp, lp)
}

pub fn watch_activation(h: isize, which: u8) {
    unsafe {
        let _ = SetWindowSubclass(hwnd(h), Some(activation), 0x5243, which as usize);
    }
}

pub fn style_window(h: isize) {
    unsafe {
        let dark: u32 = 1;
        let _ = DwmSetWindowAttribute(hwnd(h), DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const u32 as *const c_void, 4);
        let round: u32 = 2;
        let _ = DwmSetWindowAttribute(hwnd(h), DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const u32 as *const c_void, 4);
        let border: u32 = 0x0033_2A2A;
        let _ = DwmSetWindowAttribute(hwnd(h), DWMWA_BORDER_COLOR, &border as *const u32 as *const c_void, 4);
    }
}

pub fn dark_menus() {
    unsafe {
        let Ok(ux) = LoadLibraryW(w!("uxtheme.dll")) else { return };
        if let Some(f) = GetProcAddress(ux, PCSTR(135usize as *const u8)) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            set_mode(2);
        }
        if let Some(f) = GetProcAddress(ux, PCSTR(136usize as *const u8)) {
            let flush: unsafe extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
}

pub fn ask(owner: isize, text: &str) -> bool {
    let t = wide(text);
    let c = wide(APP);
    unsafe { MessageBoxW(hwnd(owner), PCWSTR(t.as_ptr()), PCWSTR(c.as_ptr()), MB_YESNO | MB_ICONQUESTION) == IDYES }
}

pub fn tell(text: &str) {
    let t = wide(text);
    let c = wide(APP);
    unsafe {
        MessageBoxW(HWND::default(), PCWSTR(t.as_ptr()), PCWSTR(c.as_ptr()), MB_OK | MB_ICONINFORMATION);
    }
}

fn reg_sz(sub: &str, name: Option<&str>, value: &str) {
    let s = wide(sub);
    let n = name.map(wide);
    let v = wide(value);
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(s.as_ptr()),
            n.as_ref().map(|n| PCWSTR(n.as_ptr())).unwrap_or(PCWSTR::null()),
            REG_SZ.0,
            Some(v.as_ptr() as *const c_void),
            (v.len() * 2) as u32,
        );
    }
}

fn reg_dword(sub: &str, name: &str, value: u32) {
    let s = wide(sub);
    let n = wide(name);
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PCWSTR(s.as_ptr()),
            PCWSTR(n.as_ptr()),
            REG_DWORD.0,
            Some(&value as *const u32 as *const c_void),
            4,
        );
    }
}

fn reg_tree_delete(sub: &str) {
    let s = wide(sub);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(s.as_ptr()));
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, PCWSTR(s.as_ptr()));
    }
}

pub fn install_dir() -> PathBuf {
    programs(APP)
}

fn programs(app: &str) -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("Programs").join(app)
}

fn start_menu_link(app: &str) -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
        .join("Microsoft\\Windows\\Start Menu\\Programs")
        .join(format!("{}.lnk", app))
}

struct Keys {
    client: String,
    uninstall: String,
    app_path: String,
    url_class: String,
    html_class: String,
}

fn keys(app: &str) -> Keys {
    Keys {
        client: format!("Software\\Clients\\StartMenuInternet\\{}", app),
        uninstall: format!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{}", app),
        app_path: format!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{}.exe", app),
        url_class: format!("Software\\Classes\\{}URL", app),
        html_class: format!("Software\\Classes\\{}HTML", app),
    }
}

fn register(exe: &Path, dir: &Path) {
    let k = keys(APP);
    let e = exe.to_string_lossy().to_string();
    let icon = format!("\"{}\",0", e);
    let open = format!("\"{}\" \"%1\"", e);

    reg_sz(&k.client, None, APP);
    reg_sz(&format!("{}\\DefaultIcon", k.client), None, &icon);
    reg_sz(&format!("{}\\shell\\open\\command", k.client), None, &format!("\"{}\"", e));
    let caps = format!("{}\\Capabilities", k.client);
    reg_sz(&caps, Some("ApplicationName"), APP);
    reg_sz(&caps, Some("ApplicationDescription"), "A fast, private web browser.");
    reg_sz(&caps, Some("ApplicationIcon"), &icon);
    reg_sz(&format!("{}\\StartMenu", caps), Some("StartMenuInternet"), APP);
    let url_prog = format!("{}URL", APP);
    let html_prog = format!("{}HTML", APP);
    for p in ["http", "https"] {
        reg_sz(&format!("{}\\URLAssociations", caps), Some(p), &url_prog);
    }
    for ext in [".htm", ".html", ".xhtml", ".svg", ".pdf"] {
        reg_sz(&format!("{}\\FileAssociations", caps), Some(ext), &html_prog);
    }
    reg_sz("Software\\RegisteredApplications", Some(APP), &caps);

    for (class, name) in [(&k.url_class, format!("{} URL", APP)), (&k.html_class, format!("{} Document", APP))] {
        reg_sz(class, None, &name);
        reg_sz(&format!("{}\\DefaultIcon", class), None, &icon);
        reg_sz(&format!("{}\\shell\\open\\command", class), None, &open);
        reg_sz(&format!("{}\\Application", class), Some("ApplicationName"), APP);
        reg_sz(&format!("{}\\Application", class), Some("ApplicationIcon"), &icon);
    }
    reg_sz(&k.url_class, Some("URL Protocol"), "");

    reg_sz(&k.app_path, None, &e);
    reg_sz(&k.app_path, Some("Path"), &dir.to_string_lossy());

    reg_sz(&k.uninstall, Some("DisplayName"), APP);
    reg_sz(&k.uninstall, Some("DisplayIcon"), &icon);
    reg_sz(&k.uninstall, Some("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    reg_sz(&k.uninstall, Some("Publisher"), APP);
    reg_sz(&k.uninstall, Some("InstallLocation"), &dir.to_string_lossy());
    reg_sz(&k.uninstall, Some("UninstallString"), &format!("\"{}\" --uninstall", e));
    reg_dword(&k.uninstall, "NoModify", 1);
    reg_dword(&k.uninstall, "NoRepair", 1);
    let kb = std::fs::read_dir(dir)
        .map(|it| it.flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum::<u64>() / 1024)
        .unwrap_or(0);
    reg_dword(&k.uninstall, "EstimatedSize", kb as u32);
}

fn unregister(app: &str) {
    let k = keys(app);
    for key in [&k.client, &k.uninstall, &k.app_path, &k.url_class, &k.html_class] {
        reg_tree_delete(key);
    }
    let r = wide("Software\\RegisteredApplications");
    let n = wide(app);
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PCWSTR(r.as_ptr()), PCWSTR(n.as_ptr()));
    }
    let _ = std::fs::remove_file(start_menu_link(app));
}

fn shortcut(exe: &Path, dir: &Path, at: &Path) -> windows::core::Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let e = wide(&exe.to_string_lossy());
        let d = wide(&dir.to_string_lossy());
        let desc = wide("Browse the web");
        link.SetPath(PCWSTR(e.as_ptr()))?;
        link.SetWorkingDirectory(PCWSTR(d.as_ptr()))?;
        link.SetIconLocation(PCWSTR(e.as_ptr()), 0)?;
        link.SetDescription(PCWSTR(desc.as_ptr()))?;
        let file: IPersistFile = link.cast()?;
        let p = wide(&at.to_string_lossy());
        file.Save(PCWSTR(p.as_ptr()), true)?;
    }
    Ok(())
}

fn notify_shell() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) }
}

pub fn data_dir() -> PathBuf {
    let base = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default());
    let sfx = suffix();
    let dir = base.join(format!("{}{}", APP, sfx));
    if sfx.is_empty() && !dir.exists() {
        for l in LEGACY {
            let old = base.join(l);
            if old.exists() && std::fs::rename(&old, &dir).is_ok() {
                let torrc = dir.join("tor").join("torrc");
                if let Ok(t) = std::fs::read_to_string(&torrc) {
                    let _ = std::fs::write(&torrc, t.replace(&format!("/Local/{}/", l), &format!("/Local/{}/", APP)));
                }
                break;
            }
        }
    }
    dir
}

pub fn install() -> Result<PathBuf, String> {
    com_init();
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let src = me.parent().ok_or("no folder")?.to_path_buf();
    let dir = install_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join(format!("{}.exe", APP));
    let same = me.canonicalize().ok() == exe.canonicalize().ok();
    if !same {
        if std::fs::copy(&me, &exe).is_err() {
            let old = dir.join(format!("{}.old.exe", APP));
            let _ = std::fs::remove_file(&old);
            std::fs::rename(&exe, &old).map_err(|e| format!("replace exe: {}", e))?;
            if let Err(e) = std::fs::copy(&me, &exe) {
                let _ = std::fs::rename(&old, &exe);
                return Err(format!("copy exe: {}", e));
            }
        }
        let dll = src.join("WebView2Loader.dll");
        if dll.exists() {
            std::fs::copy(&dll, dir.join("WebView2Loader.dll")).map_err(|e| format!("copy dll: {}", e))?;
        }
    }
    for l in LEGACY {
        unregister(l);
        let _ = std::fs::remove_dir_all(programs(l));
        let _ = std::fs::remove_file(start_menu_link(l));
    }
    register(&exe, &dir);
    shortcut(&exe, &dir, &start_menu_link(APP)).map_err(|e| format!("shortcut: {}", e))?;
    notify_shell();
    Ok(exe)
}

pub fn file_version(path: &std::path::Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
    let w = wide(&path.to_string_lossy());
    unsafe {
        let n = GetFileVersionInfoSizeW(PCWSTR(w.as_ptr()), None);
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        GetFileVersionInfoW(PCWSTR(w.as_ptr()), 0, n, buf.as_mut_ptr() as *mut c_void).ok()?;
        let mut p: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        if !VerQueryValueW(buf.as_ptr() as *const c_void, w!("\\"), &mut p, &mut len).as_bool() || p.is_null() {
            return None;
        }
        let fi = &*(p as *const VS_FIXEDFILEINFO);
        Some(format!("{}.{}.{}", fi.dwProductVersionMS >> 16, fi.dwProductVersionMS & 0xffff, fi.dwProductVersionLS >> 16))
    }
}

pub fn uninstall() {
    com_init();
    unregister(APP);
    notify_shell();
    let dir = install_dir();
    if dir.exists() {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/c", "ping -n 3 127.0.0.1 >nul & rmdir /s /q"])
            .arg(&dir)
            .creation_flags(0x0800_0000)
            .spawn();
    }
    tell(&format!("{} has been removed. Your browsing data is still in %LOCALAPPDATA%\\{}.", APP, APP));
}

pub fn prepare_loader() {
    static DLL: &[u8] = include_bytes!("../res/WebView2Loader.dll");
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()));
    if let Some(d) = &exe_dir {
        if std::fs::metadata(d.join("WebView2Loader.dll")).map(|m| m.len() == DLL.len() as u64).unwrap_or(false) {
            return;
        }
    }
    let dir = data_dir().join("runtime");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("WebView2Loader.dll");
    if std::fs::metadata(&path).map(|m| m.len() != DLL.len() as u64).unwrap_or(true) {
        let tmp = dir.join("WebView2Loader.dll.tmp");
        if std::fs::write(&tmp, DLL).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
    unsafe {
        let _ = windows::Win32::System::LibraryLoader::SetDllDirectoryW(windows::core::PCWSTR(wide(&dir.to_string_lossy()).as_ptr()));
    }
}
pub fn utc_offset_hours() -> i64 {
    use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    let mut tz = TIME_ZONE_INFORMATION::default();
    let r = unsafe { GetTimeZoneInformation(&mut tz) };
    let bias = tz.Bias + if r == 2 { tz.DaylightBias } else { 0 };
    -(bias as i64) / 60
}

#[cfg(test)]
mod version_tests {
    #[test]
    fn reads_own_version() {
        let me = std::env::current_exe().unwrap();
        let v = super::file_version(&me);
        assert_eq!(v.as_deref(), Some(env!("CARGO_PKG_VERSION")), "{:?}", v);
        assert!(crate::updater::newer("2.2.0", v.as_deref().unwrap_or("2.1.0")) == false);
        assert!(crate::updater::newer("2.2.0", "2.1.1"));
    }
}
