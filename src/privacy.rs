use std::collections::HashSet;

const TRACKING: &[&str] = &[
    "utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content", "utm_id", "utm_name", "utm_cid", "utm_reader", "utm_referrer", "utm_social",
    "utm_brand", "utm_place", "utm_pubreferrer", "utm_swu", "utm_viz_id", "fbclid", "gclid", "gclsrc", "dclid", "gbraid", "wbraid", "msclkid", "mc_cid",
    "mc_eid", "igshid", "igsh", "yclid", "twclid", "ttclid", "_hsenc", "_hsmi", "__hssc", "__hstc", "__hsfp", "hsctatracking", "mkt_tok", "oly_anon_id",
    "oly_enc_id", "vero_id", "vero_conv", "wickedid", "rb_clickid", "s_cid", "_openstat", "ml_subscriber", "ml_subscriber_hash", "srsltid", "epik",
    "pk_campaign", "pk_kwd", "pk_source", "pk_medium", "mtm_campaign", "mtm_source", "mtm_medium", "ref_src", "ref_url",
];

const SHARE_SI: &[&str] = &["youtube.com", "youtu.be", "open.spotify.com", "music.youtube.com"];

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map(|x| x.1).unwrap_or("");
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let h = &rest[..end];
    let h = h.rsplit_once('@').map(|x| x.1).unwrap_or(h);
    if h.starts_with('[') {
        return h;
    }
    h.split(':').next().unwrap_or(h)
}

pub fn local_host(h: &str) -> bool {
    let h = h.to_ascii_lowercase();
    if h.is_empty() || h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local") || h.ends_with(".lan") || h.ends_with(".internal") || h.ends_with(".onion") || h.ends_with(".home.arpa") {
        return true;
    }
    if h.starts_with('[') || h.parse::<std::net::IpAddr>().is_ok() {
        return true;
    }
    !h.contains('.')
}

fn strip_query(url: &str) -> String {
    let (base, frag) = match url.find('#') {
        Some(i) => (&url[..i], &url[i..]),
        None => (url, ""),
    };
    let Some((path, query)) = base.split_once('?') else { return url.to_string() };
    let h = host(url).to_ascii_lowercase();
    let si = SHARE_SI.iter().any(|d| h == *d || h.ends_with(&format!(".{}", d)));
    let keep: Vec<&str> = query
        .split('&')
        .filter(|kv| {
            if kv.is_empty() {
                return false;
            }
            let k = kv.split('=').next().unwrap_or("").to_ascii_lowercase();
            !(TRACKING.contains(&k.as_str()) || (si && k == "si") || k.starts_with("utm_"))
        })
        .collect();
    if keep.len() == query.split('&').filter(|x| !x.is_empty()).count() {
        return url.to_string();
    }
    if keep.is_empty() {
        format!("{}{}", path, frag)
    } else {
        format!("{}?{}{}", path, keep.join("&"), frag)
    }
}

pub fn clean(url: &str, strip: bool, https: bool, exempt: &HashSet<String>) -> String {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    let is_http = lower.starts_with("http://");
    if !is_http && !lower.starts_with("https://") {
        return url.to_string();
    }
    if host(url).eq_ignore_ascii_case("rb.localhost") || host(url).eq_ignore_ascii_case("rb.app") {
        return url.to_string();
    }
    let mut out = if strip { strip_query(url) } else { url.to_string() };
    if https && is_http {
        let h = host(&out).to_ascii_lowercase();
        if !local_host(&h) && !exempt.contains(&h) {
            out = format!("https://{}", &out[7..]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleans() {
        let e = HashSet::new();
        assert_eq!(clean("https://a.com/x?utm_source=t&id=5#h", true, true, &e), "https://a.com/x?id=5#h");
        assert_eq!(clean("https://a.com/x?fbclid=1", true, true, &e), "https://a.com/x");
        assert_eq!(clean("http://a.com/x", true, true, &e), "https://a.com/x");
        assert_eq!(clean("http://192.168.1.1/", true, true, &e), "http://192.168.1.1/");
        assert_eq!(clean("http://router/", true, true, &e), "http://router/");
        assert_eq!(clean("https://youtu.be/abc?si=xyz&t=4", true, true, &e), "https://youtu.be/abc?t=4");
        assert_eq!(clean("https://a.com/?si=1", true, true, &e), "https://a.com/?si=1");
        assert_eq!(clean("rb://app/newtab", true, true, &e), "rb://app/newtab");
        assert_eq!(clean("http://rb.app/newtab", true, true, &e), "http://rb.app/newtab");
        assert_eq!(clean("http://rb.app/settings?utm_source=x", true, true, &e), "http://rb.app/settings?utm_source=x");
        let mut e2 = HashSet::new();
        e2.insert("old.com".to_string());
        assert_eq!(clean("http://old.com/", true, true, &e2), "http://old.com/");
        assert_eq!(clean("https://a.com/?q=a&b", true, true, &e), "https://a.com/?q=a&b");
    }
}

pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}