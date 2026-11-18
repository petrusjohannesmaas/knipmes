//! Addresses, interfaces, the gateway, DNS, Tailscale and the public IP.
//!
//! It reaches the system only through the machine module, so a test can feed
//! it fixed command output, a `/etc/resolv.conf` and an HTTP reply.

use serde::{Deserialize, Serialize};

use crate::machine::{Machine, MachineError};

/// Cloudflare's trace, which names the address the request came from.
pub const TRACE_URL: &str = "https://1.1.1.1/cdn-cgi/trace";

/// The DNS stub resolver systemd-resolved listens on.
const STUB_RESOLVER: &str = "127.0.0.53";

/// One network interface as `ip` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Interface {
    pub name: String,
    /// The operating state, such as `UP`, `DOWN` or `UNKNOWN`.
    pub state: String,
    pub mac: Option<String>,
}

/// One address on an interface, with its prefix length.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Address {
    pub interface: String,
    pub address: String,
}

/// What Tailscale says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state")]
pub enum Tailscale {
    Connected { ip: String },
    Disconnected,
    NotInstalled,
}

/// Everything the Network Info page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NetworkInfo {
    pub interfaces: Vec<Interface>,
    pub addresses: Vec<Address>,
    pub gateway: Option<String>,
    pub dns: Vec<String>,
    pub tailscale: Tailscale,
}

/// Something `ip -j addr` reports for one interface.
#[derive(Debug, Deserialize)]
struct IpLink {
    ifname: String,
    #[serde(default)]
    operstate: String,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    addr_info: Vec<IpAddress>,
}

#[derive(Debug, Deserialize)]
struct IpAddress {
    #[serde(default)]
    family: String,
    local: String,
    prefixlen: u32,
}

/// One entry of `ip -j route show default`.
#[derive(Debug, Deserialize)]
struct IpRoute {
    gateway: Option<String>,
    dev: Option<String>,
}

/// What `tailscale status --json` reports.
#[derive(Debug, Deserialize)]
struct TailscaleStatus {
    #[serde(rename = "BackendState", default)]
    backend_state: String,
    #[serde(rename = "Self")]
    itself: Option<TailscaleSelf>,
}

#[derive(Debug, Deserialize)]
struct TailscaleSelf {
    #[serde(rename = "TailscaleIPs", default)]
    ips: Vec<String>,
}

/// The local network, the DNS servers and the Tailscale state.
pub fn info(machine: &impl Machine) -> NetworkInfo {
    let mut interfaces = Vec::new();
    let mut addresses = Vec::new();
    for link in links(machine) {
        for address in &link.addr_info {
            if address.family == "inet" || address.family == "inet6" {
                addresses.push(Address {
                    interface: link.ifname.clone(),
                    address: format!("{}/{}", address.local, address.prefixlen),
                });
            }
        }
        interfaces.push(Interface {
            name: link.ifname,
            state: link.operstate,
            mac: link.address,
        });
    }
    NetworkInfo {
        interfaces,
        addresses,
        gateway: gateway(machine),
        dns: dns(machine),
        tailscale: tailscale(machine),
    }
}

/// The public IP from Cloudflare's trace, or `None` when the machine is
/// offline.
pub fn public_ip(machine: &impl Machine) -> Option<String> {
    let body = machine.http_get(TRACE_URL).ok()?;
    trace_ip(&body)
}

/// The `ip=` line of the trace, which is the address the request came from.
fn trace_ip(body: &str) -> Option<String> {
    body.lines()
        .find_map(|line| line.strip_prefix("ip="))
        .map(|ip| ip.trim().to_string())
        .filter(|ip| !ip.is_empty())
}

/// Every interface `ip -j addr` reports, in its order.
fn links(machine: &impl Machine) -> Vec<IpLink> {
    let Ok(output) = machine.run("ip", &["-j", "addr"]) else {
        return Vec::new();
    };
    if output.code != 0 {
        return Vec::new();
    }
    serde_json::from_str(&output.stdout).unwrap_or_default()
}

/// The default route's gateway and the interface it is on.
fn gateway(machine: &impl Machine) -> Option<String> {
    let output = machine.run("ip", &["-j", "route", "show", "default"]).ok()?;
    if output.code != 0 {
        return None;
    }
    let routes: Vec<IpRoute> = serde_json::from_str(&output.stdout).ok()?;
    let route = routes.into_iter().find(|route| route.gateway.is_some())?;
    let gateway = route.gateway?;
    match route.dev {
        Some(dev) => Some(format!("{gateway} ({dev})")),
        None => Some(gateway),
    }
}

/// The `nameserver` lines of `/etc/resolv.conf`.
fn nameservers(machine: &impl Machine) -> Vec<String> {
    let Ok(text) = machine.read_file("/etc/resolv.conf") else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("nameserver") => words.next().map(str::to_string),
                _ => None,
            }
        })
        .collect()
}

/// The configured DNS servers, with systemd-resolved's upstream servers in
/// place of its stub listener.
fn dns(machine: &impl Machine) -> Vec<String> {
    let servers = nameservers(machine);
    if servers.len() == 1 && servers[0] == STUB_RESOLVER {
        let resolved = resolvectl_dns(machine);
        if !resolved.is_empty() {
            return resolved;
        }
    }
    servers
}

/// The addresses after the colon on each `resolvectl dns` line, without
/// duplicates. `Global:` holds none.
fn resolvectl_dns(machine: &impl Machine) -> Vec<String> {
    let Ok(output) = machine.run("resolvectl", &["dns"]) else {
        return Vec::new();
    };
    if output.code != 0 {
        return Vec::new();
    }
    let mut servers: Vec<String> = Vec::new();
    for line in output.stdout.lines() {
        let Some((_, rest)) = line.split_once(':') else {
            continue;
        };
        for address in rest.split_whitespace() {
            if !servers.iter().any(|seen| seen == address) {
                servers.push(address.to_string());
            }
        }
    }
    servers
}

/// Connected with its first IPv4 address, disconnected, or not installed.
fn tailscale(machine: &impl Machine) -> Tailscale {
    let output = match machine.run("tailscale", &["status", "--json"]) {
        Ok(output) => output,
        Err(MachineError::NotFound(_)) => return Tailscale::NotInstalled,
        Err(_) => return Tailscale::Disconnected,
    };
    if output.code != 0 {
        return Tailscale::Disconnected;
    }
    let Ok(status) = serde_json::from_str::<TailscaleStatus>(&output.stdout) else {
        return Tailscale::Disconnected;
    };
    if status.backend_state != "Running" {
        return Tailscale::Disconnected;
    }
    status
        .itself
        .into_iter()
        .flat_map(|itself| itself.ips)
        .find(|ip| ip.parse::<std::net::Ipv4Addr>().is_ok())
        .map(|ip| Tailscale::Connected { ip })
        .unwrap_or(Tailscale::Disconnected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Output;
    use crate::machine::fake::FakeMachine;

    fn ok(stdout: &str) -> Output {
        Output {
            code: 0,
            stdout: stdout.to_string(),
            stderr: String::new(),
        }
    }

    fn failed(stderr: &str) -> Output {
        Output {
            code: 1,
            stdout: String::new(),
            stderr: stderr.to_string(),
        }
    }

    #[test]
    fn reads_addresses_interfaces_gateway_and_dns() {
        let machine = FakeMachine::new()
            .command(
                "ip",
                &["-j", "addr"],
                ok(
                    "[{\"ifname\":\"lo\",\"operstate\":\"UNKNOWN\",\"address\":\"00:00:00:00:00:00\",\
                     \"addr_info\":[{\"family\":\"inet\",\"local\":\"127.0.0.1\",\"prefixlen\":8}]},\
                     {\"ifname\":\"eth0\",\"operstate\":\"UP\",\"address\":\"aa:bb:cc:dd:ee:ff\",\
                     \"addr_info\":[{\"family\":\"inet\",\"local\":\"192.0.2.116\",\"prefixlen\":24},\
                     {\"family\":\"inet6\",\"local\":\"fe80::1\",\"prefixlen\":64}]}]",
                ),
            )
            .command(
                "ip",
                &["-j", "route", "show", "default"],
                ok("[{\"dst\":\"default\",\"gateway\":\"192.0.2.1\",\"dev\":\"eth0\"}]"),
            )
            .file(
                "/etc/resolv.conf",
                "nameserver 100.100.100.100\nnameserver fd7a:115c:a1e0::53\n",
            );

        let read = info(&machine);

        assert_eq!(
            read.interfaces,
            vec![
                Interface {
                    name: "lo".to_string(),
                    state: "UNKNOWN".to_string(),
                    mac: Some("00:00:00:00:00:00".to_string()),
                },
                Interface {
                    name: "eth0".to_string(),
                    state: "UP".to_string(),
                    mac: Some("aa:bb:cc:dd:ee:ff".to_string()),
                },
            ]
        );
        assert_eq!(
            read.addresses,
            vec![
                Address {
                    interface: "lo".to_string(),
                    address: "127.0.0.1/8".to_string(),
                },
                Address {
                    interface: "eth0".to_string(),
                    address: "192.0.2.116/24".to_string(),
                },
                Address {
                    interface: "eth0".to_string(),
                    address: "fe80::1/64".to_string(),
                },
            ]
        );
        assert_eq!(read.gateway, Some("192.0.2.1 (eth0)".to_string()));
        assert_eq!(
            read.dns,
            vec![
                "100.100.100.100".to_string(),
                "fd7a:115c:a1e0::53".to_string(),
            ]
        );
    }

    #[test]
    fn stub_resolver_reads_resolvectl() {
        let machine = FakeMachine::new()
            .command("ip", &["-j", "addr"], ok("[]"))
            .command("ip", &["-j", "route", "show", "default"], ok("[]"))
            .file("/etc/resolv.conf", "nameserver 127.0.0.53\n")
            .command(
                "resolvectl",
                &["dns"],
                ok("Global:\nLink 2 (eth0): 192.0.2.1 fe80::1%eth0\n"),
            );

        let read = info(&machine);

        assert_eq!(
            read.dns,
            vec!["192.0.2.1".to_string(), "fe80::1%eth0".to_string()]
        );
    }

    #[test]
    fn public_ip_comes_from_cloudflare_trace() {
        let machine = FakeMachine::new().http(
            TRACE_URL,
            Ok("fl=123\nh=1.1.1.1\nip=203.0.113.7\nts=1795000000.1\n"),
        );

        assert_eq!(public_ip(&machine), Some("203.0.113.7".to_string()));
    }

    #[test]
    fn public_ip_is_unavailable_offline() {
        let machine = FakeMachine::new().http(TRACE_URL, Err("dns error: no such host"));

        assert_eq!(public_ip(&machine), None);
    }

    #[test]
    fn tailscale_states() {
        let connected = FakeMachine::new().command(
            "tailscale",
            &["status", "--json"],
            ok("{\"BackendState\":\"Running\",\"Self\":{\"TailscaleIPs\":\
                [\"100.64.0.7\",\"fd7a:115c:a1e0::1\"]}}"),
        );
        assert_eq!(
            info(&connected).tailscale,
            Tailscale::Connected {
                ip: "100.64.0.7".to_string(),
            }
        );

        let stopped = FakeMachine::new().command(
            "tailscale",
            &["status", "--json"],
            ok("{\"BackendState\":\"Stopped\"}"),
        );
        assert_eq!(info(&stopped).tailscale, Tailscale::Disconnected);

        let refused = FakeMachine::new().command(
            "tailscale",
            &["status", "--json"],
            failed("failed to connect to local tailscaled\n"),
        );
        assert_eq!(info(&refused).tailscale, Tailscale::Disconnected);

        let missing = FakeMachine::new().missing("tailscale");
        assert_eq!(info(&missing).tailscale, Tailscale::NotInstalled);
    }
}
