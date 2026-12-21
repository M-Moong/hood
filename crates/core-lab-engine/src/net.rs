//! 가짜 내부망과 `ip`·`ping`·`getent`·`nc`·`ss`·`nmap`.
//! 응답은 미션 정의(`net:`)의 표에서 고를 뿐이고, 소켓·DNS·프로세스를 쓰지 않으며 기다리지도 않는다 (ADR 0002).
use crate::cmds::CmdOut;
use crate::def::LabError;
use crate::opts::{getopt, unsupported_opt};
use crate::session::Session;
use serde::Deserialize;
use std::collections::HashSet;
use std::net::Ipv4Addr;

fn yes() -> bool {
    true
}

fn tcp() -> String {
    "tcp".into()
}

fn any_addr() -> String {
    "0.0.0.0".into()
}

/// 흉내 낸 내부망. 있으면 터미널에서 `ip`, `ping`, `getent`, `nc`, `ss`, `nmap`을 쓸 수 있다.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetDef {
    /// 내 컴퓨터의 인터페이스.
    pub iface: IfaceDef,
    /// 같은 망의 다른 컴퓨터들.
    #[serde(default)]
    pub hosts: Vec<HostDef>,
    /// 내 컴퓨터에서 듣고 있는 포트(`ss`, 그리고 `nc`·`nmap`으로 나를 볼 때).
    #[serde(default)]
    pub listen: Vec<ListenDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IfaceDef {
    /// `eth0`처럼.
    pub name: String,
    /// `10.20.0.5/24`: 내 주소와 대역.
    pub addr: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostDef {
    pub name: String,
    pub addr: String,
    /// 거짓이면 응답이 없다(`ping`은 100% loss, `nmap`은 Host seems down).
    #[serde(default = "yes")]
    pub up: bool,
    /// 거짓이면 /etc/hosts에 적지 않는다. 이름으로는 부를 수 없고 주소로만 찾는다.
    #[serde(default = "yes")]
    pub in_hosts: bool,
    #[serde(default)]
    pub ports: Vec<PortDef>,
}

/// 호스트의 포트 하나. 적지 않은 포트는 닫혀 있다(Connection refused).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortDef {
    pub port: u16,
    /// `nmap -sV`가 알아내는 서비스 이름.
    #[serde(default)]
    pub service: String,
    /// `nmap -sV`의 VERSION 칸.
    #[serde(default)]
    pub version: String,
    /// 접속하면 서버가 먼저 보내는 글.
    #[serde(default)]
    pub banner: String,
    /// 받은 한 줄(`on`)에 대한 답(`reply`).
    #[serde(default)]
    pub talk: Vec<Talk>,
    /// 참이면 방화벽이 막은 포트다(`nmap`은 filtered, `nc`는 시간 초과).
    #[serde(default)]
    pub filtered: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Talk {
    pub on: String,
    pub reply: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListenDef {
    pub port: u16,
    /// `tcp` 또는 `udp`.
    #[serde(default = "tcp")]
    pub proto: String,
    /// 듣는 주소. `0.0.0.0`(기본), `127.0.0.1`, `::` 등.
    #[serde(default = "any_addr")]
    pub addr: String,
    pub process: String,
    pub pid: u32,
}

const MAX_HOSTS: usize = 64;
const MAX_PORTS: usize = 64;
const MAX_PING: u64 = 100;
const LAB_HOSTNAME: &str = "hoodlab";

/// 이름으로 가늠하는 포트 번호(nmap-services·/etc/services의 일부).
const SERVICES: &[(u16, &str)] = &[
    (20, "ftp-data"),
    (21, "ftp"),
    (22, "ssh"),
    (23, "telnet"),
    (25, "smtp"),
    (53, "domain"),
    (67, "dhcps"),
    (68, "dhcpc"),
    (69, "tftp"),
    (80, "http"),
    (110, "pop3"),
    (111, "rpcbind"),
    (123, "ntp"),
    (135, "msrpc"),
    (139, "netbios-ssn"),
    (143, "imap"),
    (161, "snmp"),
    (389, "ldap"),
    (443, "https"),
    (445, "microsoft-ds"),
    (465, "smtps"),
    (514, "shell"),
    (587, "submission"),
    (631, "ipp"),
    (993, "imaps"),
    (995, "pop3s"),
    (1433, "ms-sql-s"),
    (1521, "oracle"),
    (1337, "waste"),
    (2049, "nfs"),
    (3000, "ppp"),
    (3306, "mysql"),
    (3389, "ms-wbt-server"),
    (4444, "krb524"),
    (5000, "upnp"),
    (5432, "postgresql"),
    (5555, "freeciv"),
    (5900, "vnc"),
    (6379, "redis"),
    (8000, "http-alt"),
    (8080, "http-proxy"),
    (8443, "https-alt"),
    (8888, "sun-answerbook"),
    (9000, "cslistener"),
    (9200, "wap-wsp"),
    (27017, "mongod"),
];

fn service_name(port: u16) -> Option<&'static str> {
    SERVICES.iter().find(|s| s.0 == port).map(|s| s.1)
}

fn service_port(name: &str) -> Option<u16> {
    SERVICES.iter().find(|s| s.1 == name).map(|s| s.0)
}

fn cidr(s: &str) -> Option<(Ipv4Addr, u8)> {
    let (a, p) = s.split_once('/')?;
    Some((a.parse().ok()?, p.parse().ok().filter(|p| *p <= 32)?))
}

fn mask(prefix: u8) -> u32 {
    u32::MAX.checked_shl(32 - u32::from(prefix)).unwrap_or(0)
}

/// 도커처럼 주소에서 만든 MAC.
fn mac(ip: Ipv4Addr) -> [u8; 6] {
    let o = ip.octets();
    [0x02, 0x42, o[0], o[1], o[2], o[3]]
}

fn mac_text(ip: Ipv4Addr, upper: bool) -> String {
    let t = mac(ip).map(|b| format!("{b:02x}")).join(":");
    if upper { t.to_uppercase() } else { t }
}

/// 링크 로컬 IPv6 주소(EUI-64).
fn link_local(ip: Ipv4Addr) -> String {
    let m = mac(ip);
    format!(
        "fe80::{:x}:{:x}:{:x}:{:x}",
        u16::from(m[0] ^ 2) << 8 | u16::from(m[1]),
        u16::from(m[2]) << 8 | 0xff,
        0xfe00 | u16::from(m[3]),
        u16::from(m[4]) << 8 | u16::from(m[5]),
    )
}

/// 응답 시간(마이크로초). 주소마다 늘 같다.
fn latency_us(ip: Ipv4Addr, me: bool) -> u32 {
    if me {
        40
    } else {
        300 + u32::from(ip.octets()[3] % 9) * 70
    }
}

fn plural(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn host_name_ok(n: &str) -> bool {
    (1..=63).contains(&n.len())
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
}

impl NetDef {
    fn me(&self) -> (Ipv4Addr, u8) {
        cidr(&self.iface.addr).unwrap_or((Ipv4Addr::LOCALHOST, 24))
    }

    fn on_subnet(&self, ip: Ipv4Addr) -> bool {
        let (me, prefix) = self.me();
        u32::from(me) & mask(prefix) == u32::from(ip) & mask(prefix)
    }

    /// 새 세션의 /etc/hosts.
    pub(crate) fn hosts_file(&self) -> String {
        let mut text = format!("127.0.0.1\tlocalhost\n{}\t{LAB_HOSTNAME}\n", self.me().0);
        for h in self.hosts.iter().filter(|h| h.in_hosts) {
            text.push_str(&format!("{}\t{}\n", h.addr, h.name));
        }
        text
    }

    pub(crate) fn validate(&self) -> Result<(), LabError> {
        let bad = |m: String| Err(LabError(format!("net: {m}")));
        let me = match cidr(&self.iface.addr) {
            Some((ip, p)) if (8..=30).contains(&p) => ip,
            _ => {
                return bad(format!(
                    "iface.addr는 10.20.0.5/24 꼴(접두 8~30)이어야 합니다: {:?}",
                    self.iface.addr
                ));
            }
        };
        let n = &self.iface.name;
        if n.is_empty() || n.len() > 15 || !n.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return bad(format!("iface.name이 올바르지 않습니다: {n:?}"));
        }
        if self.hosts.len() > MAX_HOSTS || self.listen.len() > MAX_PORTS {
            return bad("hosts나 listen이 너무 많습니다".into());
        }
        let (mut names, mut addrs) = (HashSet::new(), HashSet::from([me]));
        for h in &self.hosts {
            let ip: Ipv4Addr = h.addr.parse().map_err(|_| {
                LabError(format!(
                    "net: 호스트 {}의 addr가 IPv4가 아닙니다: {:?}",
                    h.name, h.addr
                ))
            })?;
            if !host_name_ok(&h.name)
                || matches!(h.name.as_str(), "localhost" | LAB_HOSTNAME)
                || !names.insert(&h.name)
            {
                return bad(format!(
                    "호스트 이름이 올바르지 않거나 중복입니다: {:?}",
                    h.name
                ));
            }
            if ip.is_loopback() || ip.is_unspecified() || !addrs.insert(ip) {
                return bad(format!(
                    "호스트 주소가 올바르지 않거나 중복입니다: {}",
                    h.addr
                ));
            }
            if h.ports.len() > MAX_PORTS {
                return bad(format!("{}의 포트가 너무 많습니다", h.name));
            }
            let mut seen = HashSet::new();
            for p in &h.ports {
                if p.port == 0 || !seen.insert(p.port) {
                    return bad(format!(
                        "{}의 포트 번호가 올바르지 않거나 중복입니다: {}",
                        h.name, p.port
                    ));
                }
                if !p.filtered && p.service.trim().is_empty() {
                    return bad(format!(
                        "{}의 {}번 포트에 service가 없습니다",
                        h.name, p.port
                    ));
                }
                if p.talk.iter().any(|t| t.on.trim().is_empty())
                    || p.banner.len() > 1024
                    || p.talk.iter().any(|t| t.reply.len() > 1024)
                {
                    return bad(format!(
                        "{}의 {}번 포트 talk·banner가 올바르지 않습니다",
                        h.name, p.port
                    ));
                }
            }
        }
        for l in &self.listen {
            let addr_ok = l.addr == "::" || l.addr.parse::<Ipv4Addr>().is_ok();
            if l.port == 0
                || !matches!(l.proto.as_str(), "tcp" | "udp")
                || !addr_ok
                || l.process.trim().is_empty()
            {
                return bad(format!("listen 항목이 올바르지 않습니다: {}", l.port));
            }
        }
        Ok(())
    }

    /// 주소 뒤에 있는 컴퓨터. 망에 없으면 `None`.
    fn peer(&self, ip: Ipv4Addr) -> Option<Peer> {
        if ip == self.me().0 || ip.is_loopback() {
            let ports = self
                .listen
                .iter()
                .filter(|l| {
                    l.proto == "tcp"
                        && (matches!(l.addr.as_str(), "0.0.0.0" | "::") || l.addr == ip.to_string())
                })
                .map(|l| PortDef {
                    port: l.port,
                    service: l.process.clone(),
                    ..PortDef::default()
                })
                .collect();
            return Some(Peer {
                up: true,
                me: true,
                ports,
            });
        }
        let h = self.hosts.iter().find(|h| h.addr.parse() == Ok(ip))?;
        Some(Peer {
            up: h.up,
            me: false,
            ports: h.ports.clone(),
        })
    }

    /// 살아 있는 모든 주소(나 포함). 범위 검색용.
    fn live(&self) -> Vec<Ipv4Addr> {
        let mut all = vec![self.me().0];
        all.extend(
            self.hosts
                .iter()
                .filter(|h| h.up)
                .filter_map(|h| h.addr.parse::<Ipv4Addr>().ok()),
        );
        all
    }
}

struct Peer {
    up: bool,
    me: bool,
    ports: Vec<PortDef>,
}

pub(crate) const HELP: &str = "
이 미션의 가짜 내부망 살펴보기
  ip addr             내 주소와 대역 보기 (ip a)
  ping -c 3 호스트    살아 있는지, 얼마나 빠른지 보기
  getent hosts 이름   이름이 어떤 주소인지 (/etc/hosts)
  nc -zv 호스트 포트  포트가 열려 있는지만 보기 (-z 없이 쓰면 접속해서 배너 읽기)
  ss -tlnp            내 컴퓨터가 듣고 있는 포트와 프로그램
  nmap -sn 10.10.0.0/24     그 대역에서 살아 있는 호스트 찾기
  nmap -p 1-1000 -sV 호스트  열린 포트와 서비스 버전 찾기
";

pub(crate) const COMMANDS: &[&str] = &["ip", "ping", "getent", "nc", "ss", "nmap"];

impl Session {
    pub(crate) fn cmd_net(&self, name: &str, args: &[String], stdin: Option<&str>) -> CmdOut {
        let Some(net) = &self.net else {
            return CmdOut::default();
        };
        match name {
            "ip" => self.cmd_ip(net, args),
            "ping" => self.cmd_ping(net, args),
            "getent" => self.cmd_getent(args),
            "nc" => self.cmd_nc(net, args, stdin),
            _ => cmd_ss(net, args),
        }
    }

    /// `nmap`. `-oN`·`-oG` 파일은 검사가 끝난 뒤에 쓴다.
    pub(crate) fn cmd_nmap_writing(&mut self, args: &[String]) -> CmdOut {
        let Some(net) = self.net.clone() else {
            return CmdOut::default();
        };
        let (mut out, files) = self.cmd_nmap(&net, args);
        let (cred, gid) = (self.cred(), self.gid());
        for (kind, name, text) in files {
            let written = self
                .path(&name)
                .and_then(|p| self.fs.write(&p, &text, false, &cred, gid));
            if written.is_err() {
                return CmdOut::fail(
                    format!("Failed to open {kind} output file {name} for writing\nQUITTING!\n"),
                    1,
                );
            }
        }
        out.clear = false;
        out
    }

    /// /etc/hosts의 (주소, 이름들). 읽을 수 없으면 비어 있다.
    fn hosts_table(&self) -> Vec<(Ipv4Addr, Vec<String>)> {
        let text = self
            .path("/etc/hosts")
            .and_then(|p| self.fs.read(&p, &self.cred()).map(str::to_string))
            .unwrap_or_default();
        text.lines()
            .filter_map(|line| {
                let mut words = line.split('#').next()?.split_whitespace();
                let ip = words.next()?.parse().ok()?;
                let names: Vec<String> = words.map(str::to_lowercase).collect();
                (!names.is_empty()).then_some((ip, names))
            })
            .collect()
    }

    /// 이름(또는 숫자 주소)이 가리키는 주소.
    fn resolve(&self, name: &str) -> Option<Ipv4Addr> {
        if let Ok(ip) = name.parse() {
            return Some(ip);
        }
        let name = name.to_lowercase();
        self.hosts_table()
            .into_iter()
            .find(|(_, names)| names.contains(&name))
            .map(|h| h.0)
    }

    fn name_of(&self, ip: Ipv4Addr) -> Option<String> {
        self.hosts_table()
            .into_iter()
            .find(|h| h.0 == ip)
            .map(|h| h.1[0].clone())
    }

    fn cmd_ip(&self, net: &NetDef, args: &[String]) -> CmdOut {
        let (mut brief, mut v4) = (false, false);
        let mut words = Vec::new();
        for a in args {
            match a.as_str() {
                "-br" | "-brief" | "-b" => brief = true,
                "-4" => v4 = true,
                a if a.starts_with('-') && words.is_empty() => {
                    return CmdOut::fail(unsupported_opt("ip", a, ""), 1);
                }
                _ => words.push(a.as_str()),
            }
        }
        let Some((&object, rest)) = words.split_first() else {
            return CmdOut::fail(
                "Usage: ip [ OPTIONS ] OBJECT { COMMAND | help }\n  → 내 주소를 보려면 ip addr (줄여서 ip a).\n".into(),
                255,
            );
        };
        if !matches!(object, "a" | "addr" | "address") {
            let known = matches!(
                object,
                "l" | "link" | "r" | "route" | "n" | "neigh" | "neighbor" | "rule" | "maddr"
            );
            return if known {
                CmdOut::fail(
                    format!(
                        "ip: 이 실습에서는 아직 지원하지 않는 명령이에요: ip {object}\n  → 네 실수가 아니라 실습 터미널이 아직 못 하는 거예요. 지금 되는 것: ip addr\n"
                    ),
                    1,
                )
            } else {
                CmdOut::fail(
                    format!("Object \"{object}\" is unknown, try \"ip help\".\n"),
                    1,
                )
            };
        }
        let mut rest = rest;
        if matches!(rest.first(), Some(&("show" | "list" | "ls" | "s" | "l"))) {
            rest = &rest[1..];
        } else if let Some(&sub) = rest.first()
            && matches!(
                sub,
                "add" | "del" | "delete" | "flush" | "change" | "replace"
            )
        {
            return CmdOut::fail(
                format!(
                    "ip: 이 실습에서는 주소를 바꾸지 않아요: ip addr {sub}\n  → 보기만 할 수 있어요: ip addr\n"
                ),
                1,
            );
        }
        if rest.first() == Some(&"dev") {
            rest = &rest[1..];
        }
        let dev = rest.first().copied();
        let (me, prefix) = net.me();
        if let Some(d) = dev
            && d != "lo"
            && d != net.iface.name
        {
            return CmdOut::fail(format!("Device \"{d}\" does not exist.\n"), 1);
        }
        let brd = Ipv4Addr::from(u32::from(me) | !mask(prefix));
        let mut out = String::new();
        let eth = &net.iface.name;
        if dev.is_none_or(|d| d == "lo") {
            if brief {
                out.push_str(&format!(
                    "{:<16} {:<14} 127.0.0.1/8{}\n",
                    "lo",
                    "UNKNOWN",
                    if v4 { "" } else { " ::1/128" }
                ));
            } else {
                out.push_str("1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN group default qlen 1000\n    link/loopback 00:00:00:00:00:00 brd 00:00:00:00:00:00\n    inet 127.0.0.1/8 scope host lo\n       valid_lft forever preferred_lft forever\n");
                if !v4 {
                    out.push_str("    inet6 ::1/128 scope host \n       valid_lft forever preferred_lft forever\n");
                }
            }
        }
        if dev.is_none_or(|d| d == eth) {
            let ll = link_local(me);
            if brief {
                out.push_str(&format!(
                    "{eth:<16} {:<14} {me}/{prefix}{}\n",
                    "UP",
                    if v4 {
                        String::new()
                    } else {
                        format!(" {ll}/64")
                    }
                ));
            } else {
                out.push_str(&format!(
                    "2: {eth}: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc mq state UP group default qlen 1000\n    link/ether {} brd ff:ff:ff:ff:ff:ff\n    inet {me}/{prefix} brd {brd} scope global {eth}\n       valid_lft forever preferred_lft forever\n",
                    mac_text(me, false)
                ));
                if !v4 {
                    out.push_str(&format!(
                        "    inet6 {ll}/64 scope link \n       valid_lft forever preferred_lft forever\n"
                    ));
                }
            }
        }
        CmdOut::ok(out)
    }

    fn cmd_ping(&self, net: &NetDef, args: &[String]) -> CmdOut {
        let o = match getopt("ping", args, "qn4", "ciW", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 2),
        };
        let invalid = |v: &str| CmdOut::fail(format!("ping: invalid argument: '{v}'\n"), 2);
        let count = match o.value('c').map(|v| (v, v.parse::<u64>())) {
            None => 4,
            Some((v, Err(_))) => return invalid(v),
            Some((_, Ok(0))) => {
                return CmdOut::fail(
                    "ping: invalid argument: '0': out of range: 1 <= value <= 9223372036854775807\n".into(),
                    2,
                );
            }
            Some((_, Ok(n))) if n > MAX_PING => {
                return CmdOut::fail(
                    format!(
                        "ping: 이 실습에서는 -c를 {MAX_PING} 이하로 써 주세요.\n  → -c 3 처럼 몇 번만 보내 보세요.\n"
                    ),
                    2,
                );
            }
            Some((_, Ok(n))) => n,
        };
        let interval = match o.value('i').map(|v| (v, v.parse::<f64>())) {
            None => 1.0,
            Some((v, Err(_))) => return invalid(v),
            Some((_, Ok(i))) if i < 0.2 && self.uid != 0 => {
                return CmdOut::fail(
                    "ping: cannot flood; minimal interval allowed for user is 200ms\n".into(),
                    2,
                );
            }
            Some((_, Ok(i))) => i,
        };
        if let Some(w) = o.value('W')
            && w.parse::<f64>().is_err()
        {
            return invalid(w);
        }
        let Some(host) = o.rest.first() else {
            return CmdOut::fail(
                "ping: usage error: Destination address required\n".into(),
                2,
            );
        };
        let Some(ip) = self.resolve(host) else {
            return CmdOut::fail(
                format!(
                    "ping: {host}: Name or service not known\n  → 이름을 못 찾았어요. /etc/hosts에 있는지(getent hosts), 주소로는 되는지 확인해 보세요.\n"
                ),
                2,
            );
        };
        let shown = match self.name_of(ip) {
            Some(n) => format!("{n} ({ip})"),
            None => ip.to_string(),
        };
        let mut out = format!("PING {host} ({ip}) 56(84) bytes of data.\n");
        let total_ms = (count - 1) as f64 * interval * 1000.0 + 3.0;
        let alive = net.peer(ip).filter(|p| p.up);
        let mut received = 0;
        let mut errors = 0;
        if let Some(p) = &alive {
            let base = f64::from(latency_us(ip, p.me)) / 1000.0;
            let times: Vec<f64> = (0..count)
                .map(|i| base + [0.0, 0.031, 0.012][(i % 3) as usize])
                .collect();
            received = count;
            if !o.has('q') {
                for (i, t) in times.iter().enumerate() {
                    out.push_str(&format!(
                        "64 bytes from {shown}: icmp_seq={} ttl=64 time={t:.3} ms\n",
                        i + 1
                    ));
                }
            }
            out.push_str(&format!("\n--- {host} ping statistics ---\n"));
            out.push_str(&format!(
                "{count} packets transmitted, {count} received, 0% packet loss, time {total_ms:.0}ms\n"
            ));
            let n = times.len() as f64;
            let avg = times.iter().sum::<f64>() / n;
            let var = times.iter().map(|t| t * t).sum::<f64>() / n - avg * avg;
            let min = times.iter().copied().fold(f64::MAX, f64::min);
            let max = times.iter().copied().fold(0.0, f64::max);
            out.push_str(&format!(
                "rtt min/avg/max/mdev = {min:.3}/{avg:.3}/{max:.3}/{:.3} ms\n",
                var.max(0.0).sqrt()
            ));
        } else {
            // 같은 대역이면 ARP가 실패해 오류가 돌아오고, 건너편이면 조용히 사라진다.
            if net.on_subnet(ip) {
                errors = count;
                if !o.has('q') {
                    let me = net.me().0;
                    let from = match self.name_of(me) {
                        Some(n) => format!("{n} ({me})"),
                        None => me.to_string(),
                    };
                    for i in 1..=count {
                        out.push_str(&format!(
                            "From {from} icmp_seq={i} Destination Host Unreachable\n"
                        ));
                    }
                }
            }
            out.push_str(&format!("\n--- {host} ping statistics ---\n"));
            let errs = if errors > 0 {
                format!("+{errors} errors, ")
            } else {
                String::new()
            };
            out.push_str(&format!(
                "{count} packets transmitted, 0 received, {errs}100% packet loss, time {total_ms:.0}ms\n"
            ));
            if errors > 0 {
                out.push_str(&format!("pipe {}\n", count.min(4)));
            }
        }
        CmdOut {
            out,
            code: i32::from(received == 0),
            ..CmdOut::default()
        }
    }

    fn cmd_getent(&self, args: &[String]) -> CmdOut {
        let Some((db, keys)) = args.split_first() else {
            return CmdOut::fail(
                "Usage: getent [OPTION...] database [key ...]\n  → 예: getent hosts files\n".into(),
                1,
            );
        };
        if db != "hosts" {
            return CmdOut::fail(
                format!(
                    "getent: 이 실습에서는 hosts만 지원해요: {db}\n  → 예: getent hosts files\n"
                ),
                1,
            );
        }
        let table = self.hosts_table();
        let line = |ip: Ipv4Addr, names: &[String]| {
            format!("{:<15} {}\n", ip.to_string(), names.join(" "))
        };
        if keys.is_empty() {
            return CmdOut::ok(table.iter().map(|(ip, n)| line(*ip, n)).collect());
        }
        let (mut out, mut missing) = (String::new(), false);
        for key in keys {
            let low = key.to_lowercase();
            match table
                .iter()
                .find(|(ip, names)| ip.to_string() == *key || names.contains(&low))
            {
                Some((ip, names)) => out.push_str(&line(*ip, names)),
                None => missing = true,
            }
        }
        CmdOut {
            out,
            code: if missing { 2 } else { 0 },
            ..CmdOut::default()
        }
    }

    fn cmd_nc(&self, net: &NetDef, args: &[String], stdin: Option<&str>) -> CmdOut {
        const USAGE: &str = "usage: nc [-46CDdFhklNnrStUuvZz] [-I length] [-i interval] [-M ttl]\n\t  [-m minttl] [-O length] [-P proxy_username] [-p source_port]\n\t  [-q seconds] [-s sourceaddr] [-T keyword] [-V rtable] [-W recvlimit]\n\t  [-w timeout] [-X proxy_protocol] [-x proxy_address[:port]]\n\t  [destination] [port]\n  → 예: nc -zv 호스트 22   또는   echo HELLO | nc 호스트 4444\n";
        let o = match getopt("nc", args, "vzn", "w", &[]) {
            Ok(o) => o,
            Err(e) => return CmdOut::fail(e, 1),
        };
        if let Some(w) = o.value('w')
            && w.parse::<u32>().is_err()
        {
            return CmdOut::fail(
                format!("nc: timeout cannot be negative or invalid: {w}\n"),
                1,
            );
        }
        let [host, ports @ ..] = o.rest.as_slice() else {
            return CmdOut::fail(USAGE.into(), 1);
        };
        if ports.is_empty() {
            return CmdOut::fail(USAGE.into(), 1);
        }
        let mut list = Vec::new();
        for p in ports {
            let (lo, hi) = p.split_once('-').unwrap_or((p, p));
            let num = |s: &str| {
                s.parse::<u32>()
                    .ok()
                    .or_else(|| service_port(s).map(u32::from))
            };
            let (Some(lo), Some(hi)) = (num(lo), num(hi)) else {
                return CmdOut::fail(format!("nc: port number invalid: {p}\n"), 1);
            };
            if lo == 0 || lo > hi || hi > 65535 {
                return CmdOut::fail(format!("nc: port number invalid: {p}\n"), 1);
            }
            list.extend(lo..=hi);
        }
        if list.len() > 1024 {
            return CmdOut::fail(
                "nc: 이 실습에서는 한 번에 1024개 포트까지만 볼 수 있어요.\n".into(),
                1,
            );
        }
        let resolved = if o.has('n') {
            host.parse().ok()
        } else {
            self.resolve(host)
        };
        let Some(ip) = resolved else {
            return CmdOut::fail(
                format!(
                    "nc: getaddrinfo for host \"{host}\" port {}: Name or service not known\n  → 이름을 못 찾았어요. 주소(숫자)로 쳐 보거나 getent hosts 로 확인해 보세요.\n",
                    list[0]
                ),
                1,
            );
        };
        let verbose = o.has('v');
        let named = host.parse::<Ipv4Addr>().is_err();
        let peer = net.peer(ip).filter(|p| p.up);
        let (mut out, mut err, mut opened) = (String::new(), String::new(), false);
        for port in list {
            let port = port as u16;
            let def = peer
                .as_ref()
                .map(|p| p.ports.iter().find(|d| d.port == port))
                .and_then(|d| d);
            let at = if verbose && named {
                format!("{host} ({ip})")
            } else {
                host.clone()
            };
            let fail = match (&peer, def) {
                (Some(_), Some(d)) if !d.filtered => None,
                (Some(_), Some(_)) => Some("timed out: Operation now in progress"),
                (Some(_), None) => Some("failed: Connection refused"),
                (None, _) if net.on_subnet(ip) => Some("failed: No route to host"),
                (None, _) => Some("timed out: Operation now in progress"),
            };
            if let Some(why) = fail {
                err.push_str(&format!("nc: connect to {at} port {port} (tcp) {why}\n"));
                continue;
            }
            opened = true;
            let svc = if o.has('n') { None } else { service_name(port) };
            if verbose {
                let at = if named {
                    format!("{host} ({ip})")
                } else {
                    host.clone()
                };
                err.push_str(&format!(
                    "Connection to {at} {port} port [tcp/{}] succeeded!\n",
                    svc.unwrap_or("*")
                ));
            }
            let Some(d) = def.filter(|_| !o.has('z')) else {
                continue;
            };
            let mut say = |text: &str| {
                out.push_str(text.replace('\r', "").as_str());
                if !text.is_empty() && !text.ends_with('\n') {
                    out.push('\n');
                }
            };
            say(&d.banner);
            for sent in stdin.unwrap_or("").lines() {
                let sent = sent.trim_end_matches('\r');
                if let Some(t) = d.talk.iter().find(|t| t.on == sent) {
                    say(&t.reply);
                }
            }
        }
        CmdOut {
            out,
            err,
            code: i32::from(!opened),
            clear: false,
        }
    }

    fn cmd_nmap(
        &self,
        net: &NetDef,
        args: &[String],
    ) -> (CmdOut, Vec<(&'static str, String, String)>) {
        let fail = |e: String| (CmdOut::fail(e, 1), Vec::new());
        let mut scan = Scan {
            ranges: Vec::new(),
            default: true,
            fast: false,
        };
        let (mut sn, mut sv, mut pn, mut no_dns, mut open_only) =
            (false, false, false, false, false);
        // `-oN`, `-oG`: (파일 이름 또는 `-`)
        let (mut normal_to, mut grep_to) = (None::<String>, None::<String>);
        let mut targets = Vec::new();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "-sn" => sn = true,
                "-sV" => sv = true,
                "-Pn" => pn = true,
                "-n" => no_dns = true,
                "--open" => open_only = true,
                "-F" => scan.fast = true,
                "-oN" | "-oG" => {
                    let Some(file) = it.next() else {
                        return fail(format!(
                            "nmap: option requires an argument -- '{}'\n  → 예: nmap {a} 결과.txt 호스트\n",
                            &a[1..]
                        ));
                    };
                    if a == "-oN" {
                        normal_to = Some(file.clone())
                    } else {
                        grep_to = Some(file.clone())
                    }
                }
                o if let Some(file) = o.strip_prefix("-oN") => normal_to = Some(file.to_string()),
                o if let Some(file) = o.strip_prefix("-oG") => grep_to = Some(file.to_string()),
                "-sT" | "-sS" | "-v" | "-vv" => {}
                t if t.len() == 3 && t.starts_with("-T") && t.as_bytes()[2] <= b'5' => {}
                "-p" | "--ports" => {
                    let Some(v) = it.next() else {
                        return fail("nmap: option requires an argument -- 'p'\n  → 예: nmap -p 22,80 호스트\n".into());
                    };
                    match parse_ports(v) {
                        Ok(r) => (scan.ranges, scan.default) = (r, false),
                        Err(e) => return fail(e),
                    }
                }
                p if p.starts_with("-p") => match parse_ports(&p[2..]) {
                    Ok(r) => (scan.ranges, scan.default) = (r, false),
                    Err(e) => return fail(e),
                },
                o if o.starts_with('-') => {
                    return fail(unsupported_opt("nmap", o, ""));
                }
                t => targets.push(t),
            }
        }
        if targets.is_empty() {
            return fail(
                "Nmap 7.94 ( https://nmap.org )\nUsage: nmap [Scan Type(s)] [Options] {target specification}\nTARGET SPECIFICATION:\n  Can pass hostnames, IP addresses, networks, etc.\n  Ex: nmap 10.10.0.12, 10.10.0.0/24, 10.10.0.1-20\n  → 예: nmap -sn 10.10.0.0/24   또는   nmap -p- -sV 호스트\n".into(),
            );
        }
        // -p가 -F보다 앞선다.
        scan.fast &= scan.default;
        let root = self.uid == 0;
        // `body`는 화면과 일반 파일(-oN)이 같이 쓰는 본문, `grep`은 -oG 본문이다.
        let (mut body, mut grep) = (String::new(), String::new());
        let (mut err, mut addresses, mut up, mut versions) = (String::new(), 0u64, 0u64, false);
        let mut single_down = false;
        let live = net.live();
        for t in &targets {
            let Some((lo, hi)) = self.target_range(t) else {
                err.push_str(&format!("Failed to resolve \"{t}\".\n"));
                continue;
            };
            addresses += u64::from(hi - lo) + 1;
            let mut ips: Vec<u32> = live
                .iter()
                .map(|ip| u32::from(*ip))
                .chain((lo == hi).then_some(lo))
                .filter(|ip| (lo..=hi).contains(ip))
                .collect();
            ips.sort_unstable();
            ips.dedup();
            for raw in ips {
                let ip = Ipv4Addr::from(raw);
                let peer = net.peer(ip);
                let alive = peer.as_ref().is_some_and(|p| p.up);
                if !alive && !pn {
                    single_down = lo == hi && targets.len() == 1;
                    continue;
                }
                up += 1;
                let ports = if alive {
                    peer.as_ref().map(|p| p.ports.clone()).unwrap_or_default()
                } else {
                    Vec::new()
                };
                // --open은 열린 포트가 없는 호스트를 보고서에서 뺀다.
                if open_only && !sn && !ports.iter().any(|p| !p.filtered && scan.has(p.port)) {
                    continue;
                }
                let name = (!no_dns).then(|| self.name_of(ip)).flatten();
                let who = name
                    .as_ref()
                    .map_or(ip.to_string(), |n| format!("{n} ({ip})"));
                let grep_who = format!("Host: {ip} ({})", name.as_deref().unwrap_or(""));
                body.push_str(&format!("Nmap scan report for {who}\n"));
                grep.push_str(&format!("{grep_who}\tStatus: Up\n"));
                if alive {
                    let lat = format!(
                        "{:.5}",
                        f64::from(latency_us(ip, peer.as_ref().is_some_and(|p| p.me))) / 1e6
                    );
                    body.push_str(&format!(
                        "Host is up ({}s latency).\n",
                        lat.trim_end_matches('0')
                    ));
                } else {
                    body.push_str("Host is up.\n");
                }
                let lan_mac =
                    root && alive && net.on_subnet(ip) && peer.as_ref().is_some_and(|p| !p.me);
                if sn {
                    if lan_mac {
                        body.push_str(&format!("MAC Address: {} (Unknown)\n", mac_text(ip, true)));
                    }
                    continue;
                }
                versions |= sv && ports.iter().any(|p| !p.filtered);
                let table = port_table(&scan, &ports, sv, open_only, !alive, root, &who);
                body.push_str(&table.text);
                grep.push_str(&format!("{grep_who}\t{}\n", table.grep));
                if lan_mac {
                    body.push_str(&format!("MAC Address: {} (Unknown)\n", mac_text(ip, true)));
                }
                body.push('\n');
            }
        }
        if addresses == 0 {
            body.push_str("WARNING: No targets were specified, so 0 hosts scanned.\n");
        } else if single_down && up == 0 {
            body.push_str("Note: Host seems down. If it is really up, but blocking our ping probes, try -Pn\n");
        }
        if versions {
            body.push_str("Service detection performed. Please report any incorrect results at https://nmap.org/submit/ .\n");
        }
        let secs = 0.02
            + addresses as f64 * 0.01
            + if sn {
                0.0
            } else {
                up as f64 * scan.count() as f64 * 0.00005
            }
            + if versions { 5.0 } else { 0.0 }
            + if single_down { 3.0 } else { 0.0 };
        let summary = format!(
            "{} ({} up) scanned in {secs:.2} seconds",
            plural(addresses, "IP address", "IP addresses"),
            plural(up, "host", "hosts"),
        );
        let (start, end) = (clock(0), clock(secs.round() as u32));
        let line = format!("nmap {}", args.join(" "));
        let head = format!("# Nmap 7.94 scan initiated {start} as: {line}\n");
        let tail = format!("# Nmap done at {end} -- {summary}\n");
        let normal_file = format!("{head}{body}{tail}");
        let grep_file = format!("{head}{grep}{tail}");
        let mut files = Vec::new();
        let mut screen = format!(
            "Starting Nmap 7.94 ( https://nmap.org ) at 2026-12-09 09:00 KST\n{body}Nmap done: {summary}\n"
        );
        // `-`는 화면이다. 화면에 다른 형식이 가면 평소 출력은 나오지 않는다.
        for (kind, to, text) in [
            ("normal", normal_to, normal_file),
            ("grepable", grep_to, grep_file),
        ] {
            match to.as_deref() {
                Some("-") => screen = text,
                Some(name) => files.push((kind, name.to_string(), text)),
                None => {}
            }
        }
        (
            CmdOut {
                out: screen,
                code: 0,
                err,
                clear: false,
            },
            files,
        )
    }

    /// 대상(이름, 주소, `10.20.0.0/24`, `10.20.0.1-20`)의 주소 범위.
    fn target_range(&self, t: &str) -> Option<(u32, u32)> {
        if let Some((ip, prefix)) = cidr(t) {
            let (lo, m) = (u32::from(ip) & mask(prefix), mask(prefix));
            return Some((lo, lo | !m));
        }
        if let Some((head, tail)) = t.rsplit_once('-')
            && let Some((net, last)) = head.rsplit_once('.')
            && let (Ok(a), Ok(b)) = (last.parse::<u8>(), tail.parse::<u8>())
            && a <= b
            && let Ok(base) = format!("{net}.0").parse::<Ipv4Addr>()
        {
            let base = u32::from(base);
            return Some((base + u32::from(a), base + u32::from(b)));
        }
        let ip = u32::from(self.resolve(t)?);
        Some((ip, ip))
    }
}

/// nmap `-F`가 검사하는 가장 흔한 TCP 포트 100개.
const TOP_100: [u16; 100] = [
    7, 9, 13, 21, 22, 23, 25, 26, 37, 53, 79, 80, 81, 88, 106, 110, 111, 113, 119, 135, 139, 143,
    144, 179, 199, 389, 427, 443, 444, 445, 465, 513, 514, 515, 543, 544, 548, 554, 587, 631, 646,
    873, 990, 993, 995, 1025, 1026, 1027, 1028, 1029, 1110, 1433, 1720, 1723, 1755, 1900, 2000,
    2001, 2049, 2121, 2717, 3000, 3128, 3306, 3389, 3986, 4899, 5000, 5009, 5051, 5060, 5101, 5190,
    5357, 5432, 5631, 5666, 5800, 5900, 6000, 6001, 6646, 7070, 8000, 8008, 8009, 8080, 8081, 8443,
    8888, 9100, 9999, 10000, 32768, 49152, 49153, 49154, 49155, 49156, 49157,
];

/// 가짜 시계: 검사는 늘 2026-12-09 09:00:00에 시작한다. `secs`초 뒤의 시각.
fn clock(secs: u32) -> String {
    let t = 9 * 3600 + secs;
    format!(
        "Wed Dec  9 {:02}:{:02}:{:02} 2026",
        t / 3600,
        t / 60 % 60,
        t % 60
    )
}

/// 검사할 포트들.
struct Scan {
    ranges: Vec<(u32, u32)>,
    /// 참이면 기본(상위 1000개): 1~1023번과 흔한 서비스 포트.
    default: bool,
    /// `-F`: 가장 흔한 100개만.
    fast: bool,
}

impl Scan {
    fn count(&self) -> u64 {
        if self.fast {
            TOP_100.len() as u64
        } else if self.default {
            1000
        } else {
            self.ranges.iter().map(|r| u64::from(r.1 - r.0) + 1).sum()
        }
    }

    fn has(&self, port: u16) -> bool {
        if self.fast {
            TOP_100.contains(&port)
        } else if self.default {
            port <= 1023 || service_name(port).is_some()
        } else {
            self.ranges
                .iter()
                .any(|r| (r.0..=r.1).contains(&u32::from(port)))
        }
    }

    fn ports(&self) -> Vec<u16> {
        let mut all: Vec<u16> = (1..=65535u16).filter(|p| self.has(*p)).collect();
        all.sort_unstable();
        all
    }
}

fn parse_ports(spec: &str) -> Result<Vec<(u32, u32)>, String> {
    let illegal = || {
        "Your port specifications are illegal.  Example of proper form: \"-100,200-1024,T:3000-4000,U:60000-\"\nQUITTING!\n".to_string()
    };
    let mut ranges = Vec::new();
    for part in spec.split(',') {
        let (lo, hi) = match part.split_once('-') {
            None => (part, part),
            Some((lo, hi)) => (
                if lo.is_empty() { "1" } else { lo },
                if hi.is_empty() { "65535" } else { hi },
            ),
        };
        let (Ok(lo), Ok(hi)) = (lo.parse::<u32>(), hi.parse::<u32>()) else {
            return Err(illegal());
        };
        if lo > 65535 || hi > 65535 {
            return Err(
                "Ports specified must be between 0 and 65535 inclusive\nQUITTING!\n".into(),
            );
        }
        if lo > hi || lo == 0 {
            return Err(illegal());
        }
        ranges.push((lo, hi));
    }
    Ok(ranges)
}

/// 호스트 하나의 포트 표. `text`는 화면용(Not shown 줄 포함), `grep`은 -oG의 `Ports:` 칸.
struct PortTable {
    text: String,
    grep: String,
}

/// `silent`면 응답이 없는 호스트(-Pn). `open_only`는 `--open`.
fn port_table(
    scan: &Scan,
    ports: &[PortDef],
    sv: bool,
    open_only: bool,
    silent: bool,
    root: bool,
    who: &str,
) -> PortTable {
    let total = scan.count();
    let mut shown: Vec<&PortDef> = ports.iter().filter(|p| scan.has(p.port)).collect();
    shown.sort_by_key(|p| p.port);
    let filtered = if silent {
        total
    } else {
        shown.iter().filter(|p| p.filtered).count() as u64
    };
    let open = if silent {
        0
    } else {
        shown.len() as u64 - filtered
    };
    let closed = total - open - filtered;
    let reset = if root { "reset" } else { "conn-refused" };
    // 25개를 넘는 상태는 줄이 아니라 "Not shown"으로 묶는다.
    // --open이면 열리지 않은 포트는 하나여도 줄로 보이지 않고 "Not shown"에만 센다.
    let collapse = |n: u64| n > 25 || (open_only && n > 0);
    let mut hidden = Vec::new();
    let mut ignored = Vec::new();
    for (n, state, why) in [
        (closed, "closed", reset),
        (filtered, "filtered", "no-response"),
    ] {
        if collapse(n) {
            ignored.push(format!("{state} ({n})"));
            hidden.push(format!(
                "{} {state} tcp {} ({why})",
                n,
                if n == 1 { "port" } else { "ports" }
            ));
        }
    }
    let mut rows: Vec<(u16, &str, String, String)> = Vec::new();
    if !silent {
        for p in &shown {
            let guess = service_name(p.port).unwrap_or("unknown");
            let (state, service) = if p.filtered {
                ("filtered", guess)
            } else if sv {
                ("open", p.service.as_str())
            } else {
                ("open", guess)
            };
            if p.filtered && collapse(filtered) {
                continue;
            }
            let version = if sv && !p.filtered {
                p.version.clone()
            } else {
                String::new()
            };
            rows.push((p.port, state, service.to_string(), version));
        }
    }
    if silent && !collapse(filtered) {
        rows.extend(scan.ports().into_iter().map(|p| {
            (
                p,
                "filtered",
                service_name(p).unwrap_or("unknown").to_string(),
                String::new(),
            )
        }));
    }
    if closed > 0 && !collapse(closed) {
        let known: HashSet<u16> = shown.iter().map(|p| p.port).collect();
        rows.extend(
            scan.ports()
                .into_iter()
                .filter(|p| !known.contains(p))
                .map(|p| {
                    (
                        p,
                        "closed",
                        service_name(p).unwrap_or("unknown").to_string(),
                        String::new(),
                    )
                }),
        );
        rows.sort_by_key(|r| r.0);
    }
    // -oG 한 줄: `포트/상태/프로토콜//서비스//버전/`을 쉼표로 잇고 뒤에 무시한 상태를 적는다.
    let mut grep: Vec<String> = Vec::new();
    if !rows.is_empty() {
        let cells: Vec<String> = rows
            .iter()
            .map(|r| format!("{}/{}/tcp//{}//{}/", r.0, r.1, r.2, r.3))
            .collect();
        grep.push(format!("Ports: {}", cells.join(", ")));
    }
    if !ignored.is_empty() {
        grep.push(format!("Ignored State: {}", ignored.join(", ")));
    }
    let grep = grep.join("\t");
    let mut out = String::new();
    if rows.is_empty() {
        out.push_str(&format!(
            "All {total} scanned ports on {who} are in ignored states.\n"
        ));
    }
    if !hidden.is_empty() {
        out.push_str(&format!("Not shown: {}\n", hidden.join(", ")));
    }
    if rows.is_empty() {
        return PortTable { text: out, grep };
    }
    let lines: Vec<(String, &str, &str, &str)> = rows
        .iter()
        .map(|r| (format!("{}/tcp", r.0), r.1, r.2.as_str(), r.3.as_str()))
        .collect();
    let w_port = lines.iter().map(|l| l.0.len()).max().unwrap_or(0).max(4) + 1;
    let w_state = lines.iter().map(|l| l.1.len()).max().unwrap_or(0).max(5) + 1;
    let w_svc = lines.iter().map(|l| l.2.len()).max().unwrap_or(0).max(7) + 1;
    let mut head = format!("{:<w_port$}{:<w_state$}SERVICE", "PORT", "STATE");
    if sv {
        head = format!(
            "{:<w_port$}{:<w_state$}{:<w_svc$}VERSION",
            "PORT", "STATE", "SERVICE"
        );
    }
    out.push_str(&head);
    out.push('\n');
    for (port, state, svc, version) in lines {
        let line = if sv {
            format!("{port:<w_port$}{state:<w_state$}{svc:<w_svc$}{version}")
        } else {
            format!("{port:<w_port$}{state:<w_state$}{svc}")
        };
        out.push_str(line.trim_end());
        out.push('\n');
    }
    PortTable { text: out, grep }
}

fn cmd_ss(net: &NetDef, args: &[String]) -> CmdOut {
    let o = match getopt("ss", args, "tulnpa46H", "", &[]) {
        Ok(o) => o,
        Err(e) => return CmdOut::fail(e, 1),
    };
    if let Some(extra) = o.rest.first() {
        return CmdOut::fail(
            format!("ss: 이 실습에서는 필터를 지원하지 않아요: {extra}\n  → 예: ss -tlnp\n"),
            1,
        );
    }
    let (t, u) = (o.has('t'), o.has('u'));
    let both = t == u;
    let numeric = o.has('n');
    let listening = o.has('l') || o.has('a');
    let mut rows: Vec<[String; 7]> = Vec::new();
    for proto in ["tcp", "udp"] {
        if (proto == "tcp" && !(t || both)) || (proto == "udp" && !(u || both)) || !listening {
            continue;
        }
        for l in net.listen.iter().filter(|l| l.proto == proto) {
            let v6 = l.addr.contains(':');
            if (o.has('4') && v6) || (o.has('6') && !v6) {
                continue;
            }
            let port = if numeric {
                l.port.to_string()
            } else {
                service_name(l.port).map_or(l.port.to_string(), String::from)
            };
            let (local, peer) = if v6 {
                (format!("[{}]:{port}", l.addr), "[::]:*".to_string())
            } else {
                (format!("{}:{port}", l.addr), "0.0.0.0:*".to_string())
            };
            let tcp = proto == "tcp";
            let process = if o.has('p') {
                format!("users:((\"{}\",pid={},fd=3))", l.process, l.pid)
            } else {
                String::new()
            };
            rows.push([
                proto.into(),
                if tcp { "LISTEN" } else { "UNCONN" }.into(),
                "0".into(),
                if tcp { "128" } else { "0" }.into(),
                local,
                peer,
                process,
            ]);
        }
    }
    let mut out = String::new();
    let w_local = rows.iter().map(|r| r[4].len()).max().unwrap_or(0).max(18);
    let w_peer = rows.iter().map(|r| r[5].len()).max().unwrap_or(0).max(22);
    let mut line = |r: [&str; 7]| {
        let netid = if both {
            format!("{:<7}", r[0])
        } else {
            String::new()
        };
        out.push_str(
            format!(
                "{netid}{:<9}{:<9}{:<9}{:>w_local$} {:>w_peer$}  {}",
                r[1], r[2], r[3], r[4], r[5], r[6]
            )
            .trim_end(),
        );
        out.push('\n');
    };
    if !o.has('H') {
        line([
            "Netid",
            "State",
            "Recv-Q",
            "Send-Q",
            "Local Address:Port",
            "Peer Address:Port",
            "Process",
        ]);
    }
    for r in &rows {
        line([&r[0], &r[1], &r[2], &r[3], &r[4], &r[5], &r[6]]);
    }
    CmdOut::ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LabDef, Limits};

    fn net() -> NetDef {
        let port =
            |port, service: &str, version: &str, banner: &str, talk: &[(&str, &str)]| PortDef {
                port,
                service: service.into(),
                version: version.into(),
                banner: banner.into(),
                talk: talk
                    .iter()
                    .map(|t| Talk {
                        on: t.0.into(),
                        reply: t.1.into(),
                    })
                    .collect(),
                filtered: false,
            };
        let host = |name: &str, addr: &str, up, in_hosts, ports| HostDef {
            name: name.into(),
            addr: addr.into(),
            up,
            in_hosts,
            ports,
        };
        NetDef {
            iface: IfaceDef {
                name: "eth0".into(),
                addr: "10.20.0.5/24".into(),
            },
            hosts: vec![
                host(
                    "gateway",
                    "10.20.0.1",
                    true,
                    true,
                    vec![
                        port(80, "http", "nginx 1.18.0", "", &[]),
                        port(31337, "backdoor", "", "", &[]),
                    ],
                ),
                host(
                    "files",
                    "10.20.0.12",
                    true,
                    true,
                    vec![
                        port(
                            22,
                            "ssh",
                            "OpenSSH 8.9p1 Ubuntu 3ubuntu0.10 (Ubuntu Linux; protocol 2.0)",
                            "SSH-2.0-OpenSSH_8.9p1 Ubuntu-3ubuntu0.10\r\n",
                            &[],
                        ),
                        port(
                            4444,
                            "files-agent",
                            "HoodFiles 1.2",
                            "HoodFiles ready\n",
                            &[("HELLO", "HI rookie\n"), ("LIST", "notes.txt\nkey.txt\n")],
                        ),
                        PortDef {
                            port: 23,
                            filtered: true,
                            ..PortDef::default()
                        },
                    ],
                ),
                host(
                    "secret",
                    "10.20.0.30",
                    true,
                    false,
                    vec![port(8080, "http", "Hood Admin 0.9", "", &[])],
                ),
                host("old", "10.20.0.40", false, true, vec![]),
            ],
            listen: vec![
                ListenDef {
                    port: 22,
                    proto: "tcp".into(),
                    addr: "0.0.0.0".into(),
                    process: "sshd".into(),
                    pid: 744,
                },
                ListenDef {
                    port: 631,
                    proto: "tcp".into(),
                    addr: "127.0.0.1".into(),
                    process: "cupsd".into(),
                    pid: 801,
                },
                ListenDef {
                    port: 68,
                    proto: "udp".into(),
                    addr: "0.0.0.0".into(),
                    process: "dhclient".into(),
                    pid: 530,
                },
            ],
        }
    }

    fn session_as(user: &str) -> Session {
        let mut def: LabDef = crate::tests::lab();
        def.net = Some(net());
        def.user = user.into();
        Session::new(&def, Limits::default()).unwrap()
    }

    fn session() -> Session {
        session_as("rookie")
    }

    fn out(s: &mut Session, line: &str) -> String {
        let r = s.run(line);
        r.text
    }

    /// 줄마다 성공 여부가 맞고 출력에 `want`가 모두 들어 있다.
    fn expect(s: &mut Session, table: &[(&str, bool, &[&str])]) {
        for (line, ok, want) in table {
            let r = s.run(line);
            assert_eq!(!r.failed, *ok, "{line}\n{}", r.text);
            for w in *want {
                assert!(r.text.contains(w), "{line}: {w:?} 없음\n{}", r.text);
            }
        }
    }

    #[test]
    fn hosts_file_follows_net_and_mission_file_wins() {
        let mut s = session();
        assert_eq!(
            out(&mut s, "cat /etc/hosts"),
            "127.0.0.1\tlocalhost\n10.20.0.5\thoodlab\n10.20.0.1\tgateway\n10.20.0.12\tfiles\n10.20.0.40\told\n"
        );
        let mut def: LabDef = crate::tests::lab();
        def.net = Some(net());
        def.files.push(crate::FileDef {
            path: "/etc/hosts".into(),
            dir: false,
            content: "10.20.0.12 mine\n".into(),
            mode: None,
            owner: Some("root".into()),
            group: Some("root".into()),
        });
        let mut s = Session::new(&def, Limits::default()).unwrap();
        assert_eq!(out(&mut s, "cat /etc/hosts"), "10.20.0.12 mine\n");
        assert!(out(&mut s, "ping -c 1 files").contains("not known"));
        assert!(out(&mut s, "ping -c 1 mine").contains("1 received"));
    }

    #[test]
    fn ip_addr() {
        let mut s = session();
        expect(
            &mut s,
            &[
                (
                    "ip addr",
                    true,
                    &[
                        "2: eth0: <BROADCAST,MULTICAST,UP,LOWER_UP>",
                        "link/ether 02:42:0a:14:00:05",
                        "inet 10.20.0.5/24 brd 10.20.0.255 scope global eth0",
                        "inet 127.0.0.1/8 scope host lo",
                    ],
                ),
                ("ip a show eth0", true, &["inet 10.20.0.5/24"]),
                (
                    "ip -br a",
                    true,
                    &["eth0             UP             10.20.0.5/24"],
                ),
                ("ip -4 a", true, &["inet 10.20.0.5/24"]),
                ("ip route", false, &["아직 지원하지 않는"]),
                (
                    "ip addr show dev eth9",
                    false,
                    &["Device \"eth9\" does not exist."],
                ),
                (
                    "ip addr add 1.2.3.4/24 dev eth0",
                    false,
                    &["주소를 바꾸지 않아요"],
                ),
                ("ip foo", false, &["Object \"foo\" is unknown"]),
                ("ip", false, &["Usage: ip"]),
            ],
        );
        assert!(!out(&mut s, "ip a show eth0").contains("lo:"));
        assert!(!out(&mut s, "ip -4 a").contains("inet6"));
    }

    #[test]
    fn ping_replies_and_errors() {
        let mut s = session();
        expect(
            &mut s,
            &[
                (
                    "ping -c 3 files",
                    true,
                    &[
                        "PING files (10.20.0.12) 56(84) bytes of data.",
                        "64 bytes from files (10.20.0.12): icmp_seq=3 ttl=64 time=",
                        "3 packets transmitted, 3 received, 0% packet loss, time 2003ms",
                        "rtt min/avg/max/mdev =",
                    ],
                ),
                (
                    "ping -c 1 10.20.0.30",
                    true,
                    &[
                        "PING 10.20.0.30 (10.20.0.30)",
                        "64 bytes from 10.20.0.30: icmp_seq=1",
                    ],
                ),
                (
                    "ping -c 1 localhost",
                    true,
                    &["64 bytes from localhost (127.0.0.1)"],
                ),
                ("ping -q -c 2 files", true, &["2 received"]),
                (
                    "ping -c 2 10.20.0.99",
                    false,
                    &[
                        "Destination Host Unreachable",
                        "+2 errors, 100% packet loss",
                    ],
                ),
                ("ping -c 2 old", false, &["100% packet loss"]),
                (
                    "ping -c 2 8.8.8.8",
                    false,
                    &["2 packets transmitted, 0 received, 100% packet loss"],
                ),
                (
                    "ping -c 1 secret",
                    false,
                    &["ping: secret: Name or service not known"],
                ),
                ("ping", false, &["Destination address required"]),
                ("ping -c x files", false, &["invalid argument: 'x'"]),
                ("ping -c 0 files", false, &["out of range"]),
                ("ping -c 1000 files", false, &["100 이하"]),
                (
                    "ping -i 0.1 files",
                    false,
                    &["minimal interval allowed for user is 200ms"],
                ),
                ("ping -s 10 files", false, &["지원하지 않는 옵션이에요: -s"]),
            ],
        );
        assert!(!out(&mut s, "ping -q -c 2 files").contains("bytes from"));
        assert!(!out(&mut s, "ping -c 2 8.8.8.8").contains("Unreachable"));
        assert_eq!(
            out(&mut s, "ping -c 4 files"),
            out(&mut s, "ping -c 4 files")
        );
        // 이름은 /etc/hosts를 따른다: 적으면 풀리고, 없으면 못 푼다.
        let mut r = session_as("root");
        assert!(out(&mut r, "ping -c 1 secret").contains("not known"));
        out(&mut r, "echo '10.20.0.30 secret' >> /etc/hosts");
        assert!(out(&mut r, "ping -c 1 secret").contains("PING secret (10.20.0.30)"));
        assert!(out(&mut r, "getent hosts secret").contains("10.20.0.30"));
    }

    #[test]
    fn getent_hosts() {
        let mut s = session();
        assert_eq!(out(&mut s, "getent hosts files"), "10.20.0.12      files\n");
        assert_eq!(
            out(&mut s, "getent hosts 10.20.0.12"),
            "10.20.0.12      files\n"
        );
        assert_eq!(
            out(&mut s, "getent hosts FILES gateway"),
            "10.20.0.12      files\n10.20.0.1       gateway\n"
        );
        assert_eq!(out(&mut s, "getent hosts secret"), "");
        assert!(s.run("getent hosts secret").failed);
        assert!(out(&mut s, "getent hosts").contains("127.0.0.1       localhost\n"));
        assert!(out(&mut s, "getent passwd root").contains("hosts만 지원"));
        assert!(out(&mut s, "getent").contains("Usage: getent"));
    }

    #[test]
    fn nc_connects_reads_banner_and_answers() {
        let mut s = session();
        expect(
            &mut s,
            &[
                ("nc files 4444", true, &["HoodFiles ready"]),
                (
                    "echo HELLO | nc files 4444",
                    true,
                    &["HoodFiles ready\nHI rookie\n"],
                ),
                (
                    "printf 'LIST\\nHELLO\\n' | nc files 4444",
                    true,
                    &["notes.txt\nkey.txt\nHI rookie"],
                ),
                (
                    "nc -zv files 4444",
                    true,
                    &["Connection to files (10.20.0.12) 4444 port [tcp/krb524] succeeded!"],
                ),
                (
                    "nc -vz 10.20.0.12 22",
                    true,
                    &["Connection to 10.20.0.12 22 port [tcp/ssh] succeeded!"],
                ),
                ("nc -nzv 10.20.0.12 22", true, &["[tcp/*] succeeded!"]),
                (
                    "nc -zv files 20-25",
                    true,
                    &[
                        "port 20 (tcp) failed: Connection refused",
                        "22 port [tcp/ssh] succeeded!",
                        "port 23 (tcp) timed out",
                    ],
                ),
                ("nc files 22", true, &["SSH-2.0-OpenSSH_8.9p1"]),
                ("nc files ssh", true, &["SSH-2.0"]),
                (
                    "nc files 4445",
                    false,
                    &["nc: connect to files port 4445 (tcp) failed: Connection refused"],
                ),
                (
                    "nc -v files 4445",
                    false,
                    &[
                        "nc: connect to files (10.20.0.12) port 4445 (tcp) failed: Connection refused",
                    ],
                ),
                (
                    "nc -w 3 files 23",
                    false,
                    &["timed out: Operation now in progress"],
                ),
                ("nc 10.20.0.99 80", false, &["No route to host"]),
                ("nc 8.8.8.8 53", false, &["timed out"]),
                (
                    "nc secret 8080",
                    false,
                    &["getaddrinfo for host \"secret\" port 8080: Name or service not known"],
                ),
                ("nc -n files 22", false, &["Name or service not known"]),
                ("nc files", false, &["usage: nc"]),
                ("nc files abc", false, &["port number invalid: abc"]),
                ("nc -w x files 22", false, &["timeout"]),
                ("nc -l 4444", false, &["지원하지 않는 옵션이에요: -l"]),
            ],
        );
        // 답표에 없는 줄에는 서버가 아무 말도 하지 않는다. -z는 글을 보내지도 읽지도 않는다.
        assert_eq!(
            out(&mut s, "echo NOPE | nc files 4444"),
            "HoodFiles ready\n"
        );
        assert_eq!(out(&mut s, "echo HELLO | nc -z files 4444"), "");
        // 내 컴퓨터가 듣는 포트에도 접속된다.
        assert!(out(&mut s, "nc -zv localhost 22").contains("succeeded"));
        assert!(out(&mut s, "nc -zv localhost 631").contains("succeeded"));
        assert!(out(&mut s, "nc -zv hoodlab 631").contains("refused"));
        out(&mut s, "echo HELLO | nc files 4444");
        assert!(s.ran().any(|c| c == "nc"));
    }

    #[test]
    fn ss_lists_listeners() {
        let mut s = session();
        let r = out(&mut s, "ss -tlnp");
        assert!(r.starts_with("State    Recv-Q   Send-Q"), "{r}");
        assert!(
            r.contains("0.0.0.0:22") && r.contains("users:((\"sshd\",pid=744,fd=3))"),
            "{r}"
        );
        assert!(
            r.contains("127.0.0.1:631") && !r.contains("dhclient") && !r.contains("Netid"),
            "{r}"
        );
        let all = out(&mut s, "ss -tulnp");
        assert!(
            all.starts_with("Netid") && all.contains("udp    UNCONN"),
            "{all}"
        );
        assert!(!out(&mut s, "ss -tln").contains("users:"));
        assert!(out(&mut s, "ss -uln").contains("0.0.0.0:68"));
        assert!(out(&mut s, "ss -tl").contains("0.0.0.0:ssh"));
        assert!(!out(&mut s, "ss -tlnH").contains("State"));
        assert!(!out(&mut s, "ss -tlnp6").contains("sshd"));
        // 듣는 것(-l)이나 모두(-a)를 안 고르면 연결된 것만 나오는데, 이 망에는 없다.
        assert_eq!(out(&mut s, "ss -t").lines().count(), 1);
        assert!(out(&mut s, "ss -ta").contains("sshd") || out(&mut s, "ss -tap").contains("sshd"));
        assert!(out(&mut s, "ss -x").contains("지원하지 않는 옵션이에요: -x"));
        assert!(out(&mut s, "ss dst 1.2.3.4").contains("필터를 지원하지"));
    }

    #[test]
    fn nmap_finds_hosts_and_ports() {
        let mut s = session();
        expect(
            &mut s,
            &[
                (
                    "nmap -sn 10.20.0.0/24",
                    true,
                    &[
                        "Starting Nmap 7.94 ( https://nmap.org ) at 2026-12-09 09:00 KST",
                        "Nmap scan report for gateway (10.20.0.1)",
                        "Nmap scan report for 10.20.0.30\nHost is up",
                        "Nmap done: 256 IP addresses (4 hosts up) scanned in",
                    ],
                ),
                (
                    "nmap -sn 10.20.0.1-20",
                    true,
                    &["Nmap done: 20 IP addresses (3 hosts up)"],
                ),
                (
                    "nmap -sn files",
                    true,
                    &["Nmap done: 1 IP address (1 host up)"],
                ),
                (
                    "nmap -sn -n 10.20.0.1",
                    true,
                    &["Nmap scan report for 10.20.0.1\n"],
                ),
                (
                    "nmap files",
                    true,
                    &[
                        "Not shown: 997 closed tcp ports (conn-refused)",
                        "PORT     STATE    SERVICE\n22/tcp   open     ssh\n23/tcp   filtered telnet\n4444/tcp open     krb524\n\nNmap done: 1 IP address (1 host up)",
                    ],
                ),
                (
                    "nmap -p 22,80 files",
                    true,
                    &["PORT   STATE  SERVICE\n22/tcp open   ssh\n80/tcp closed http\n"],
                ),
                (
                    "nmap -p- -sV files",
                    true,
                    &[
                        "Not shown: 65532 closed tcp ports (conn-refused)",
                        "PORT     STATE    SERVICE     VERSION",
                        "22/tcp   open     ssh         OpenSSH 8.9p1 Ubuntu 3ubuntu0.10 (Ubuntu Linux; protocol 2.0)",
                        "4444/tcp open     files-agent HoodFiles 1.2",
                        "Service detection performed. Please report any incorrect results at https://nmap.org/submit/ .",
                    ],
                ),
                (
                    "nmap -p8080 10.20.0.30",
                    true,
                    &["8080/tcp open  http-proxy"],
                ),
                (
                    "nmap -sV -p 8000-8100 10.20.0.30",
                    true,
                    &["8080/tcp open  http    Hood Admin 0.9"],
                ),
                (
                    "nmap -sV localhost",
                    true,
                    &[
                        "Nmap scan report for localhost (127.0.0.1)",
                        "22/tcp  open  sshd",
                    ],
                ),
                (
                    "nmap 10.20.0.99",
                    true,
                    &[
                        "Note: Host seems down. If it is really up, but blocking our ping probes, try -Pn",
                        "(0 hosts up)",
                    ],
                ),
                ("nmap old", true, &["Note: Host seems down"]),
                (
                    "nmap -Pn 10.20.0.99",
                    true,
                    &[
                        "Host is up.",
                        "All 1000 scanned ports on 10.20.0.99 are in ignored states.",
                        "Not shown: 1000 filtered tcp ports (no-response)",
                    ],
                ),
                ("nmap -Pn -p 22 10.20.0.99", true, &["22/tcp filtered ssh"]),
                (
                    "nmap files gateway",
                    true,
                    &[
                        "Nmap scan report for files",
                        "Nmap scan report for gateway",
                        "Nmap done: 2 IP addresses (2 hosts up)",
                    ],
                ),
                (
                    "nmap nope",
                    true,
                    &[
                        "Failed to resolve \"nope\".",
                        "WARNING: No targets were specified, so 0 hosts scanned.",
                        "Nmap done: 0 IP addresses (0 hosts up)",
                    ],
                ),
                (
                    "nmap -p 70000 files",
                    false,
                    &["Ports specified must be between 0 and 65535 inclusive"],
                ),
                (
                    "nmap -p x files",
                    false,
                    &["Your port specifications are illegal."],
                ),
                ("nmap -A files", false, &["지원하지 않는 옵션이에요: -A"]),
                ("nmap", false, &["Usage: nmap"]),
            ],
        );
        // 기본 검사는 흔한 포트만 본다: 31337은 -p-로 전부 봐야 나온다.
        assert!(!out(&mut s, "nmap gateway").contains("31337"));
        assert!(out(&mut s, "nmap -p- gateway").contains("31337/tcp open  unknown"));
        assert!(out(&mut s, "nmap -p- -sV gateway").contains("31337/tcp open  backdoor"));
        assert!(out(&mut s, "nmap -p 31337 gateway").contains("31337/tcp open  unknown"));
        assert!(!out(&mut s, "nmap -sn -n 10.20.0.1").contains("MAC Address"));
        let mut r = session_as("root");
        expect(
            &mut r,
            &[
                (
                    "nmap -sn 10.20.0.1-20",
                    true,
                    &["MAC Address: 02:42:0A:14:00:0C (Unknown)"],
                ),
                (
                    "nmap files",
                    true,
                    &["Not shown: 997 closed tcp ports (reset)"],
                ),
            ],
        );
    }

    #[test]
    fn nmap_open_fast_and_output_files() {
        let mut s = session();
        assert_eq!(
            TOP_100
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            100
        );
        // --open: 열린 포트만 줄로 보이고, 나머지는 Not shown에 센다. 열린 포트가 없는 호스트는 빠진다.
        let o = out(&mut s, "nmap --open files");
        assert!(
            o.contains(
                "Not shown: 997 closed tcp ports (conn-refused), 1 filtered tcp port (no-response)"
            ),
            "{o}"
        );
        assert!(
            o.contains("22/tcp   open  ssh") && !o.contains("filtered telnet"),
            "{o}"
        );
        assert!(!out(&mut s, "nmap --open old").contains("scan report"));
        assert!(!out(&mut s, "nmap --open -Pn old").contains("scan report"));
        // -F: 흔한 100개만. 4444는 100개에 없어 안 보인다. -p가 -F보다 앞선다.
        let o = out(&mut s, "nmap -F files");
        assert!(
            o.contains("Not shown: 98 closed tcp ports (conn-refused)"),
            "{o}"
        );
        assert!(
            o.contains("23/tcp filtered telnet") && !o.contains("4444"),
            "{o}"
        );
        assert!(out(&mut s, "nmap -F -p 4444 files").contains("4444/tcp open"));
        // -oG -: 화면에 grep용 한 줄 형식이 나온다.
        let o = out(&mut s, "nmap -sn -oG - 10.20.0.1-12");
        assert_eq!(
            o,
            "# Nmap 7.94 scan initiated Wed Dec  9 09:00:00 2026 as: nmap -sn -oG - 10.20.0.1-12\n\
Host: 10.20.0.1 (gateway)\tStatus: Up\n\
Host: 10.20.0.5 (hoodlab)\tStatus: Up\n\
Host: 10.20.0.12 (files)\tStatus: Up\n\
# Nmap done at Wed Dec  9 09:00:00 2026 -- 12 IP addresses (3 hosts up) scanned in 0.14 seconds\n"
        );
        let o = out(&mut s, "nmap -sV -p 22,23 -oG - files");
        assert!(
            o.contains("Host: 10.20.0.12 (files)\tPorts: 22/open/tcp//ssh//OpenSSH 8.9p1 Ubuntu 3ubuntu0.10 (Ubuntu Linux; protocol 2.0)/, 23/filtered/tcp//telnet///\n"),
            "{o}"
        );
        assert!(out(&mut s, "nmap files -oG -").contains("\tIgnored State: closed (997)"));
        // -oN 파일: 화면은 그대로이고 파일에는 # 머리말·꼬리말이 붙은 일반 형식이 든다.
        let screen = out(&mut s, "nmap -oN scan.txt -p 22 files");
        assert!(screen.starts_with("Starting Nmap 7.94"), "{screen}");
        assert_eq!(
            out(&mut s, "cat scan.txt"),
            "# Nmap 7.94 scan initiated Wed Dec  9 09:00:00 2026 as: nmap -oN scan.txt -p 22 files\n\
Nmap scan report for files (10.20.0.12)\n\
Host is up (0.00051s latency).\n\
PORT   STATE SERVICE\n\
22/tcp open  ssh\n\
\n\
# Nmap done at Wed Dec  9 09:00:00 2026 -- 1 IP address (1 host up) scanned in 0.03 seconds\n"
        );
        out(&mut s, "nmap -sn -oGgrep.txt gateway");
        assert!(out(&mut s, "cat grep.txt").contains("Host: 10.20.0.1 (gateway)\tStatus: Up"));
        assert!(
            out(&mut s, "nmap -oN /nope/x files")
                .contains("Failed to open normal output file /nope/x for writing")
        );
        assert!(out(&mut s, "nmap -oG").contains("option requires an argument"));
    }

    #[test]
    fn network_commands_need_net_and_keep_the_notice() {
        let mut s = Session::new(&crate::tests::lab(), Limits::default()).unwrap();
        for name in [
            "nc files 22",
            "ping files",
            "nmap files",
            "ip a",
            "ss -tlnp",
            "getent hosts files",
            "wget x",
            "ssh x",
        ] {
            let r = s.run(name);
            assert!(r.failed, "{name}");
            assert!(
                r.text.contains("외부 네트워크에 연결하지 않아요"),
                "{name}\n{}",
                r.text
            );
        }
        assert!(!out(&mut s, "help").contains("nmap"));
        assert!(out(&mut s, "man nmap").contains("No manual entry"));
        assert!(!out(&mut s, "ls /etc").contains("hosts"));
        // net이 있어도 wget과 ssh는 그대로다.
        let mut s = session();
        for name in ["wget x", "ssh x"] {
            assert!(
                out(&mut s, name).contains("외부 네트워크에 연결하지 않아요"),
                "{name}"
            );
        }
    }

    #[test]
    fn help_man_and_completion_with_net() {
        let mut s = session();
        let help = out(&mut s, "help");
        for name in COMMANDS {
            assert!(help.contains(name), "{name}");
            assert!(crate::opts::help_of(name).is_some(), "help_of {name}");
            assert!(
                out(&mut s, &format!("{name} --help")).starts_with("Usage:"),
                "{name}"
            );
        }
        assert!(out(&mut s, "man nmap").contains("NMAP(1)"));
        assert!(out(&mut s, "help ping").contains("Usage: ping"));
        assert_eq!(s.complete("nm").insert, "ap ");
        assert!(s.complete("g").options.is_empty() || s.complete("get").insert == "ent ");
    }

    #[test]
    fn rejects_bad_definitions() {
        let bad = |edit: &dyn Fn(&mut NetDef)| {
            let mut n = net();
            edit(&mut n);
            let mut def: LabDef = crate::tests::lab();
            def.net = Some(n);
            Session::new(&def, Limits::default()).err().unwrap().0
        };
        assert!(bad(&|n| n.iface.addr = "10.20.0.5".into()).contains("iface.addr"));
        assert!(bad(&|n| n.iface.addr = "10.20.0.5/31".into()).contains("iface.addr"));
        assert!(bad(&|n| n.iface.name = "et h".into()).contains("iface.name"));
        assert!(bad(&|n| n.hosts[0].addr = "nope".into()).contains("IPv4"));
        assert!(bad(&|n| n.hosts[0].addr = "10.20.0.5".into()).contains("주소"));
        assert!(bad(&|n| n.hosts[1].addr = "10.20.0.1".into()).contains("주소"));
        assert!(bad(&|n| n.hosts[1].name = "gateway".into()).contains("이름"));
        assert!(bad(&|n| n.hosts[1].name = "Files".into()).contains("이름"));
        assert!(bad(&|n| n.hosts[1].name = "localhost".into()).contains("이름"));
        assert!(bad(&|n| n.hosts[1].ports[0].port = 0).contains("포트"));
        assert!(bad(&|n| n.hosts[1].ports[1].port = 22).contains("포트"));
        assert!(bad(&|n| n.hosts[1].ports[0].service.clear()).contains("service"));
        assert!(bad(&|n| n.hosts[1].ports[1].talk[0].on = " ".into()).contains("talk"));
        assert!(bad(&|n| n.listen[0].proto = "icmp".into()).contains("listen"));
        assert!(bad(&|n| n.listen[0].addr = "nope".into()).contains("listen"));
        assert!(bad(&|n| n.listen[0].process.clear()).contains("listen"));
        assert!(bad(&|n| n.listen[0].port = 0).contains("listen"));
        assert!(
            bad(&|n| n.hosts = (0..65)
                .map(|i| HostDef {
                    name: format!("h{i}"),
                    addr: format!("10.20.1.{i}"),
                    up: true,
                    in_hosts: true,
                    ports: vec![]
                })
                .collect())
            .contains("너무 많")
        );
    }
}
