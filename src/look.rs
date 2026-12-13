use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use windows::core::{w, PWSTR};
use windows::Win32::System::Registry::{RegCloseKey, RegEnumValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};

use crate::store::Store;

pub const DEFAULT_STACK: &str = "\"Segoe UI Variable Text\",\"Segoe UI\",sans-serif";
pub const DISPLAY_STACK: &str = "\"Segoe UI Variable Display\",\"Segoe UI\",sans-serif";

pub fn fonts_dir(data: &Path) -> PathBuf {
    data.join("fonts")
}

pub fn safe_name(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_')).take(60).collect::<String>().trim().to_string()
}

pub fn imported(data: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(fonts_dir(data)) {
        for e in rd.flatten() {
            let file = e.file_name().to_string_lossy().to_string();
            let Some((stem, ext)) = file.rsplit_once('.') else { continue };
            if matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "woff" | "woff2") {
                out.push((stem.to_string(), file));
            }
        }
    }
    out.sort();
    out
}

fn family_of(value_name: &str) -> String {
    let base = value_name.split(" (").next().unwrap_or(value_name);
    let base = base.split(" & ").next().unwrap_or(base);
    const STYLES: &[&str] = &["Bold", "Italic", "Oblique", "Light", "Semilight", "SemiLight", "Semibold", "SemiBold", "Black", "Thin", "ExtraLight", "Extralight", "ExtraBold", "Medium", "Regular", "Condensed", "Demibold", "Heavy", "Book", "Narrow"];
    let mut words: Vec<&str> = base.split_whitespace().collect();
    while words.len() > 1 && STYLES.contains(words.last().unwrap()) {
        words.pop();
    }
    words.join(" ")
}

fn enum_key(root: HKEY, out: &mut BTreeSet<String>) {
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(root, w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts"), 0, KEY_READ, &mut key).is_err() {
            return;
        }
        let mut i = 0u32;
        loop {
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            if RegEnumValueW(key, i, PWSTR(buf.as_mut_ptr()), &mut len, None, None, None, None).is_err() {
                break;
            }
            let name = String::from_utf16_lossy(&buf[..len as usize]);
            let fam = family_of(&name);
            if !fam.is_empty() && !fam.starts_with('@') && fam.len() < 60 {
                out.insert(fam);
            }
            i += 1;
        }
        let _ = RegCloseKey(key);
    }
}

pub fn system_fonts() -> Vec<String> {
    let mut set = BTreeSet::new();
    enum_key(HKEY_LOCAL_MACHINE, &mut set);
    enum_key(HKEY_CURRENT_USER, &mut set);
    set.into_iter().collect()
}

fn quote(f: &str) -> String {
    format!("\"{}\"", f.replace(['"', '\\', '<', '>', ';', '{', '}'], ""))
}

pub fn font_vars(store: &Store) -> String {
    let f = store.s("uiFont");
    if f.is_empty() {
        format!(";--uif:{};--uid:{}", DEFAULT_STACK, DISPLAY_STACK)
    } else {
        format!(";--uif:{0},{1};--uid:{0},{2}", quote(&f), DEFAULT_STACK, DISPLAY_STACK)
    }
}

fn face(data: &Path, family: &str) -> String {
    imported(data)
        .into_iter()
        .find(|(n, _)| n == family)
        .map(|(n, file)| format!("@font-face{{font-family:{};src:url(\"http://rb.localhost/font/{}\");font-display:swap}}", quote(&n), file.replace('"', "")))
        .unwrap_or_default()
}

fn svg_uri(svg: &str) -> String {
    format!("data:image/svg+xml,{}", svg.replace('"', "'").replace('#', "%23").replace('<', "%3C").replace('>', "%3E"))
}

pub fn cursor_value(store: &Store) -> Option<String> {
    let acc = store.s("accent");
    let acc = if acc.len() == 7 && acc.starts_with('#') { acc } else { "#00acff".into() };
    let (svg, x, y) = match store.s("cursor").as_str() {
        "dot" => (format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\"><circle cx=\"12\" cy=\"12\" r=\"6\" fill=\"{}\" stroke=\"#fff\" stroke-width=\"2\"/></svg>", acc), 12, 12),
        "ring" => (format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\"><circle cx=\"16\" cy=\"16\" r=\"11\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\"/><circle cx=\"16\" cy=\"16\" r=\"2.5\" fill=\"{}\"/></svg>", acc, acc), 16, 16),
        "arrow" => (format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"28\" height=\"28\"><path d=\"M3 2 L3 22 L8.5 16.8 L12.4 25.5 L16 24 L12.1 15.4 L19.5 15.4 Z\" fill=\"{}\" stroke=\"#fff\" stroke-width=\"1.6\" stroke-linejoin=\"round\"/></svg>", acc), 3, 2),
        "mac" => ("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"28\" height=\"28\"><path d=\"M3 2 L3 22 L8.5 16.8 L12.4 25.5 L16 24 L12.1 15.4 L19.5 15.4 Z\" fill=\"#111\" stroke=\"#fff\" stroke-width=\"1.6\" stroke-linejoin=\"round\"/></svg>".to_string(), 3, 2),
        "cross" => (format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"32\" height=\"32\"><path d=\"M16 4v9M16 19v9M4 16h9M19 16h9\" stroke=\"#000\" stroke-width=\"4\" stroke-linecap=\"round\"/><path d=\"M16 4v9M16 19v9M4 16h9M19 16h9\" stroke=\"{}\" stroke-width=\"2\" stroke-linecap=\"round\"/></svg>", acc), 16, 16),
        "custom" => {
            let bytes = std::fs::read(store.dir.join("cursor.png")).ok().filter(|b| b.len() < 96_000)?;
            return Some(format!("url(\"data:image/png;base64,{}\") 0 0,auto", crate::base64(&bytes)));
        }
        _ => return None,
    };
    Some(format!("url(\"{}\") {} {},auto", svg_uri(&svg), x, y))
}

pub fn internal_css(store: &Store) -> String {
    let mut css = String::new();
    let f = store.s("uiFont");
    if !f.is_empty() {
        css.push_str(&face(&store.dir, &f));
    }
    if let Some(c) = cursor_value(store) {
        css.push_str(&format!("html,body{{cursor:{}}}", c));
    }
    css
}

pub fn web_css(store: &Store) -> String {
    let mut css = String::new();
    let f = store.s("uiFont");
    if !f.is_empty() && store.b("pageFont") {
        css.push_str(&face(&store.dir, &f));
        css.push_str(&format!(
            "body,body *:not(i):not(code):not(pre):not(kbd):not(samp):not(tt):not(svg):not(svg *):not([class*=icon]):not([class*=Icon]):not([class*=symbol]):not([class*=material]):not([class*=fa-]):not([class^=fa]):not([class*=glyph]){{font-family:{},sans-serif!important}}",
            quote(&f)
        ));
    }
    if let Some(c) = cursor_value(store) {
        css.push_str(&format!("html,body{{cursor:{}}}", c));
    }
    css
}

pub fn web_script(store: &Store) -> String {
    let css = web_css(store);
    if css.is_empty() {
        return String::new();
    }
    format!(
        "(()=>{{const css={};const add=()=>{{let s=document.getElementById('__rblook');if(!s){{s=document.createElement('style');s.id='__rblook';(document.head||document.documentElement).appendChild(s)}}s.textContent=css}};if(document.documentElement)add();document.addEventListener('DOMContentLoaded',add)}})();",
        serde_json::Value::String(css)
    )
}

pub fn update_script(store: &Store) -> String {
    format!(
        "(()=>{{const css={};let s=document.getElementById('__rblook');if(!css){{if(s)s.remove();return}}if(!s){{s=document.createElement('style');s.id='__rblook';(document.head||document.documentElement).appendChild(s)}}s.textContent=css}})();",
        serde_json::Value::String(web_css(store))
    )
}
