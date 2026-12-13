use std::os::windows::process::CommandExt;

#[derive(Clone)]
pub struct Route {
    args: Vec<String>,
}

impl Route {
    pub fn new(mode: &str, custom: &str) -> Route {
        let mut args = Vec::new();
        if mode == "tor" {
            args.push("--socks5-hostname".into());
            args.push(format!("127.0.0.1:{}", crate::vpn::SOCKS_PORT));
        } else if mode == "proxy" && !custom.is_empty() {
            args.push("--proxy".into());
            args.push(custom.replace("socks5://", "socks5h://"));
        }
        Route { args }
    }

    pub fn get(&self, url: &str, secs: u32, headers: &[&str]) -> Option<Vec<u8>> {
        let mut c = std::process::Command::new("curl.exe");
        c.args(["-sSLf", "--max-time", &secs.to_string(), "-H", "User-Agent: Brust"]);
        for h in headers {
            c.args(["-H", h]);
        }
        c.args(&self.args).arg(url).creation_flags(0x0800_0000);
        c.output().ok().filter(|o| o.status.success()).map(|o| o.stdout)
    }
}
