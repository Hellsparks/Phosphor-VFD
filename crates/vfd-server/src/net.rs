//! Address discovery for pairing links.

use std::net::{IpAddr, UdpSocket};
use std::process::Command;

/// The LAN address the OS would use for outbound traffic. Sends no packets.
pub fn lan_ip() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?; // TEST-NET-1, never routed
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Tailscale {
    /// MagicDNS name without the trailing dot, e.g. `gaming-pc.tailnet.ts.net`.
    pub dns_name: Option<String>,
    pub ip: Option<String>,
}

/// Ask the local `tailscale` CLI who we are. `None` if it is not installed or not up.
pub fn tailscale() -> Option<Tailscale> {
    let out = Command::new("tailscale")
        .args(["status", "--json"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let me = v.get("Self")?;
    let dns_name = me
        .get("DNSName")
        .and_then(|d| d.as_str())
        .map(|d| d.trim_end_matches('.').to_string())
        .filter(|d| !d.is_empty());
    let ip = me
        .get("TailscaleIPs")
        .and_then(|a| a.as_array())
        .and_then(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .find(|x| !x.contains(':'))
        })
        .map(str::to_string);
    Some(Tailscale { dns_name, ip })
}

/// Links a phone can open. The HTTPS one only works after `tailscale serve`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Links {
    pub lan: Option<String>,
    pub tailscale_https: Option<String>,
    pub tailscale_http: Option<String>,
    pub serve_command: Option<String>,
}

pub fn links(port: u16, key: &str) -> Links {
    let ts = tailscale();
    Links {
        lan: lan_ip().map(|ip| format!("http://{ip}:{port}/?k={key}")),
        tailscale_https: ts
            .as_ref()
            .and_then(|t| t.dns_name.as_ref())
            .map(|d| format!("https://{d}/?k={key}")),
        tailscale_http: ts
            .as_ref()
            .and_then(|t| t.ip.as_ref())
            .map(|ip| format!("http://{ip}:{port}/?k={key}")),
        serve_command: ts.map(|_| format!("tailscale serve --bg {port}")),
    }
}
