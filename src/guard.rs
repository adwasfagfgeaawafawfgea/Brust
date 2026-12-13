const BRANDS: &[&str] = &[
    "google.com", "youtube.com", "gmail.com", "paypal.com", "apple.com", "icloud.com", "microsoft.com", "outlook.com", "office.com", "amazon.com",
    "facebook.com", "instagram.com", "whatsapp.com", "discord.com", "roblox.com", "github.com", "steampowered.com", "steamcommunity.com",
    "netflix.com", "twitter.com", "twitch.tv", "spotify.com", "binance.com", "coinbase.com", "metamask.io", "epicgames.com", "linkedin.com",
    "dropbox.com", "reddit.com", "tiktok.com", "snapchat.com", "ebay.com", "chase.com", "wellsfargo.com", "barclays.co.uk", "santander.co.uk",
    "natwest.com", "lloydsbank.com", "halifax.co.uk", "monzo.com", "revolut.com", "blockchain.com", "kraken.com", "telegram.org", "yahoo.com",
    "adobe.com", "battle.net", "playstation.com", "xbox.com", "minecraft.net", "openai.com", "booking.com", "airbnb.com", "shopify.com",
];

const SUFFIX2: &[&str] = &["co.uk", "org.uk", "ac.uk", "gov.uk", "com.au", "net.au", "co.nz", "co.jp", "com.br", "co.in", "com.mx", "com.tr", "co.za", "com.cn", "com.sg"];

const BAIT: &[&str] = &["login", "signin", "sign-in", "secure", "verify", "verification", "account", "support", "update", "wallet", "gift", "nitro", "free", "promo", "bonus", "auth", "recovery", "unlock", "claim", "official", "billing", "reward", "airdrop", "giveaway", "security"];

pub fn registrable(host: &str) -> String {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    let parts: Vec<&str> = h.split('.').collect();
    if parts.len() < 2 {
        return h;
    }
    let two = format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
    if SUFFIX2.contains(&two.as_str()) && parts.len() >= 3 {
        return format!("{}.{}", parts[parts.len() - 3], two);
    }
    two
}

fn label(reg: &str) -> &str {
    reg.split('.').next().unwrap_or(reg)
}

fn skeleton(s: &str) -> String {
    let mut out: String = s
        .chars()
        .filter(|c| *c != '-')
        .map(|c| match c {
            '0' => 'o',
            '1' | 'i' | '!' | '|' => 'l',
            '3' => 'e',
            '4' | '@' => 'a',
            '5' | '$' => 's',
            '7' => 't',
            'а' => 'a',
            'е' | 'ё' => 'e',
            'о' | 'ο' => 'o',
            'р' | 'ρ' => 'p',
            'с' | 'ϲ' => 'c',
            'х' | 'χ' => 'x',
            'у' | 'γ' => 'y',
            'і' | 'ι' | 'ı' | 'ӏ' => 'l',
            'ј' => 'j',
            'ԁ' => 'd',
            'ѕ' => 's',
            'ԛ' => 'q',
            'ν' => 'v',
            'ω' | 'ш' => 'w',
            'к' | 'κ' => 'k',
            'м' => 'm',
            'т' | 'τ' => 't',
            'в' | 'β' => 'b',
            'н' | 'η' => 'h',
            'α' => 'a',
            'ε' => 'e',
            c => c,
        })
        .collect();
    for (a, b) in [("rn", "m"), ("vv", "w"), ("cl", "d")] {
        out = out.replace(a, b);
    }
    out
}

fn osa(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..=n {
        d[i][0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[n][m]
}

pub fn punycode_decode(input: &str) -> Option<String> {
    let (base, rest) = match input.rfind('-') {
        Some(p) => (&input[..p], &input[p + 1..]),
        None => ("", input),
    };
    let mut out: Vec<char> = base.chars().collect();
    let (mut n, mut i, mut bias) = (128u32, 0u32, 72u32);
    let digits: Vec<char> = rest.chars().collect();
    let mut pos = 0;
    while pos < digits.len() {
        let old_i = i;
        let mut w = 1u32;
        let mut k = 36u32;
        loop {
            let c = *digits.get(pos)?;
            pos += 1;
            let d = match c {
                'a'..='z' => c as u32 - 'a' as u32,
                'A'..='Z' => c as u32 - 'A' as u32,
                '0'..='9' => c as u32 - '0' as u32 + 26,
                _ => return None,
            };
            i = i.checked_add(d.checked_mul(w)?)?;
            let t = if k <= bias { 1 } else if k >= bias + 26 { 26 } else { k - bias };
            if d < t {
                break;
            }
            w = w.checked_mul(36 - t)?;
            k += 36;
        }
        let len = out.len() as u32 + 1;
        let mut delta = if old_i == 0 { (i - old_i) / 700 } else { (i - old_i) / 2 };
        delta += delta / len;
        let mut kk = 0;
        while delta > 455 {
            delta /= 35;
            kk += 36;
        }
        bias = kk + (36 * delta) / (delta + 38);
        n = n.checked_add(i / len)?;
        i %= len;
        out.insert(i as usize, char::from_u32(n)?);
        i += 1;
    }
    Some(out.into_iter().collect())
}

fn unicode_host(host: &str) -> String {
    host.split('.')
        .map(|l| match l.strip_prefix("xn--") {
            Some(p) => punycode_decode(p).unwrap_or_else(|| l.to_string()),
            None => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn mixed_scripts(s: &str) -> bool {
    let latin = s.chars().any(|c| c.is_ascii_alphabetic());
    let other = s.chars().any(|c| matches!(c as u32, 0x0370..=0x03FF | 0x0400..=0x052F));
    latin && other
}

pub fn lookalike(host: &str, known: &[String]) -> Option<String> {
    let host = host.trim_start_matches("www.").to_ascii_lowercase();
    if host.is_empty() || host.parse::<std::net::IpAddr>().is_ok() || !host.contains('.') {
        return None;
    }
    let reg = registrable(&host);
    let all: Vec<String> = BRANDS.iter().map(|s| s.to_string()).chain(known.iter().cloned()).collect();
    if all.iter().any(|b| *b == reg) {
        return None;
    }
    let uni = unicode_host(&host);
    let ureg = registrable(&uni);
    let ul = label(&ureg).to_string();
    let al = label(&reg).to_string();
    for b in &all {
        let bl = label(b);
        if bl.len() < 5 {
            continue;
        }
        if host.starts_with(&format!("{}.", b)) {
            return Some(b.clone());
        }
        if ul != bl && skeleton(&ul) == skeleton(bl) {
            return Some(b.clone());
        }
        if bl.len() >= 6 && al != bl && al.chars().next() == bl.chars().next() && osa(&al, bl) == 1 {
            return Some(b.clone());
        }
        if al != bl && al.contains(bl) && BAIT.iter().any(|w| al.contains(w)) {
            return Some(b.clone());
        }
    }
    if uni != host && mixed_scripts(&ul) {
        return Some(String::new());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_fakes() {
        let k: Vec<String> = vec!["shoppex.io".into()];
        assert_eq!(lookalike("paypa1.com", &k).as_deref(), Some("paypal.com"));
        assert_eq!(lookalike("g00gle.com", &k).as_deref(), Some("google.com"));
        assert_eq!(lookalike("discrod.com", &k).as_deref(), Some("discord.com"));
        assert_eq!(lookalike("discord-nitro-gift.com", &k).as_deref(), Some("discord.com"));
        assert_eq!(lookalike("paypal.com.secure-login.xyz", &k).as_deref(), Some("paypal.com"));
        assert_eq!(lookalike("xn--pypal-4ve.com", &k).as_deref(), Some("paypal.com"));
        assert_eq!(lookalike("rob1ox.com", &k).as_deref(), Some("roblox.com"));
        assert_eq!(lookalike("xn--ggle-55da.com", &k).as_deref(), Some("google.com"));
        assert_eq!(lookalike("shopppex.io", &k).as_deref(), Some("shoppex.io"));
        assert_eq!(punycode_decode("pypal-4ve").as_deref(), Some("pаypal"));
    }

    #[test]
    fn leaves_real_sites() {
        let k: Vec<String> = Vec::new();
        for h in ["google.com", "mail.google.com", "google.de", "paypal.com", "www.discord.com", "github.io", "twitch.tv", "switch.com", "bbc.co.uk", "en.wikipedia.org", "youtube.com", "news.ycombinator.com", "rust-lang.org", "applebees.com", "amazonaws.com", "steampowered.com", "store.steampowered.com", "googleusercontent.com", "microsoftonline.com", "duckduckgo.com"] {
            assert_eq!(lookalike(h, &k), None, "{}", h);
        }
    }
}
