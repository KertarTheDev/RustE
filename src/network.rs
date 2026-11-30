//! Optional rootless, per-invocation IPv4 relay. Every forwarded transport
//! frame passes through the observer; the child has no host-network route.
use crate::{
    Result,
    authority::ToolSpec,
    fail,
    mcp::{Process, ready},
};
use rustix::{
    event::{PollFd, PollFlags, poll},
    fs::{OFlags, fcntl_getfl, fcntl_setfl},
    net::{
        RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer,
        SendAncillaryMessage, SendFlags, recvmsg, sendmsg,
    },
    time::Timespec,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, IoSlice, IoSliceMut, Read},
    mem::MaybeUninit,
    net::Ipv4Addr,
    os::fd::{AsFd, BorrowedFd, OwnedFd},
    os::unix::net::UnixDatagram,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const SLIRP: &str = "/usr/bin/slirp4netns";
const DEVICE: &str = "/dev/net/tun";
const GATEWAY: Ipv4Addr = Ipv4Addr::new(10, 0, 2, 2);
const DNS: Ipv4Addr = Ipv4Addr::new(10, 0, 2, 3);
const ADDRESS: Ipv4Addr = Ipv4Addr::new(10, 0, 2, 100);
const MAX_FLOWS: usize = 256;
const MAX_DNS: usize = 256;
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
struct Flow {
    protocol: &'static str,
    destination: Ipv4Addr,
    port: u16,
    first_ms: u64,
    last_ms: u64,
    outbound_bytes: u64,
    incoming_bytes: u64,
    replied: bool,
    expected: bool,
    #[serde(skip)]
    closing: bool,
}
#[derive(Clone, Debug, Serialize)]
struct Dns {
    time_ms: u64,
    name: String,
    expected: bool,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Record {
    pub tool: String,
    pub purpose: String,
    pub expected_destinations: Vec<String>,
    pub incomplete: bool,
    pub flags: Vec<&'static str>,
    connections: Vec<Flow>,
    dns: Vec<Dns>,
}

impl Record {
    pub(crate) fn had_activity(&self) -> bool {
        self.incomplete
            || !self.connections.is_empty()
            || !self.dns.is_empty()
            || !self.flags.is_empty()
    }
}

pub(crate) struct Lease {
    owner: Process,
    slirp: Process,
    user: OwnedFd,
    net: OwnedFd,
    _channel: UnixDatagram,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<Record>>,
}

pub(crate) fn available() -> Result<()> {
    if !Path::new(SLIRP).is_file() {
        return fail("Install optional slirp4netns for approved direct network tools");
    }
    if !Path::new(DEVICE).exists() {
        return fail(
            "This host does not expose /dev/net/tun; direct network tools are unavailable",
        );
    }
    Ok(())
}

fn receive_fds(socket: &UnixDatagram) -> Result<[OwnedFd; 3]> {
    let mut byte = [0u8; 1];
    let mut space = [MaybeUninit::uninit(); 128];
    let mut control = RecvAncillaryBuffer::new(&mut space);
    let info = recvmsg(
        socket,
        &mut [IoSliceMut::new(&mut byte)],
        &mut control,
        RecvFlags::CMSG_CLOEXEC,
    )?;
    if info.bytes != 1 || byte != *b"1" {
        return fail("Network namespace setup is unavailable on this host");
    }
    let mut descriptors = Vec::new();
    for ancillary in control.drain() {
        if let RecvAncillaryMessage::ScmRights(fds) = ancillary {
            descriptors.extend(fds);
        }
    }
    descriptors
        .try_into()
        .map_err(|_| "Private network setup did not return three descriptors".into())
}

impl Lease {
    pub(crate) fn start(spec: &ToolSpec, deadline: Instant, cancel: &AtomicBool) -> Result<Self> {
        available()?;
        let (channel, helper) = UnixDatagram::pair()?;
        let mut owner = Process::new(
            Command::new(std::env::current_exe()?)
                .arg("__network_namespace")
                .env_clear()
                .stdin(Stdio::from(OwnedFd::from(helper)))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        // Poll with a short timeout and check for an early helper exit: a
        // datagram peer disappearing otherwise produces no EOF notification.
        let setup_deadline = deadline.min(Instant::now() + Duration::from_secs(5));
        loop {
            if owner.child().try_wait()?.is_some() {
                return fail("Rootless network namespace is unavailable; run ruste doctor");
            }
            let short = Instant::now() + Duration::from_millis(100);
            match ready(&channel, PollFlags::IN, short.min(setup_deadline), cancel) {
                Ok(()) => break,
                Err(error)
                    if cancel.load(Ordering::Acquire) || Instant::now() >= setup_deadline =>
                {
                    return Err(error);
                }
                Err(_) => {}
            }
        }
        let [tap, user, net] = receive_fds(&channel)?;
        let (to_uplink, from_relay) = UnixDatagram::pair()?;
        let mut command = Command::new(SLIRP);
        command
            .env_clear()
            .args([
                "--netns-type=tapfd",
                "--disable-host-loopback",
                "--ready-fd=1",
                "100",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        crate::mcp::pass_fds(&mut command, &[from_relay.as_fd()])?;
        let mut slirp = Process::new(command.spawn()?);
        drop(from_relay);
        let mut startup = slirp
            .child()
            .stdout
            .take()
            .ok_or("No rootless network readiness pipe")?;
        ready(&startup, PollFlags::IN, setup_deadline, cancel)?;
        let mut marker = [0; 1];
        startup.read_exact(&mut marker)?;
        if marker != *b"1" {
            return fail("Rootless network helper did not start");
        }
        let tap = File::from(tap);
        fcntl_setfl(&tap, fcntl_getfl(&tap)? | OFlags::NONBLOCK)?;
        to_uplink.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let running = stop.clone();
        let observer = Tracker::new(spec);
        let worker = thread::Builder::new()
            .name("ruste-network".into())
            .spawn(move || relay(tap, to_uplink, observer, &running))?;
        Ok(Self {
            owner,
            slirp,
            user,
            net,
            _channel: channel,
            stop,
            worker: Some(worker),
        })
    }

    pub(crate) fn attach(&self, command: &mut Command) {
        namespace::attach(command, self.user.as_fd(), self.net.as_fd());
    }

    pub(crate) fn finish(mut self) -> Result<Record> {
        self.stop.store(true, Ordering::Release);
        let result = self
            .worker
            .take()
            .ok_or("Network observer is missing")?
            .join()
            .map_err(|_| "Network observer stopped unexpectedly")?;
        self.slirp.stop();
        self.owner.stop();
        Ok(result)
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

type Key = (Ipv4Addr, u16, u16, u8);
struct Tracker {
    report: Record,
    active: BTreeMap<Key, usize>,
    questions: BTreeMap<(u16, u16), String>,
    approved_addresses: BTreeSet<Ipv4Addr>,
    start: Instant,
    bytes: u64,
}

impl Tracker {
    fn new(spec: &ToolSpec) -> Self {
        Self {
            report: Record {
                tool: spec.name.clone(),
                purpose: spec.permission.purpose.clone(),
                expected_destinations: spec.permission.expected_destinations.clone(),
                incomplete: false,
                flags: vec![],
                connections: vec![],
                dns: vec![],
            },
            active: BTreeMap::new(),
            questions: BTreeMap::new(),
            approved_addresses: spec
                .permission
                .expected_destinations
                .iter()
                .filter_map(|name| name.parse().ok())
                .collect(),
            start: Instant::now(),
            bytes: 0,
        }
    }
    fn flag(&mut self, flag: &'static str) {
        if !self.report.flags.contains(&flag) {
            self.report.flags.push(flag);
        }
    }
    fn millis(&self) -> u64 {
        self.start
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn frame(&mut self, frame: &[u8], outgoing: bool) -> Result<bool> {
        if frame.len() < 14 {
            return Ok(false);
        }
        match read_u16(frame, 12) {
            Some(0x0806) if frame.len() == 42 || (42..=64).contains(&frame.len()) => {
                return Ok(true);
            }
            Some(0x0800) => {}
            // The kernel emits IPv6 link discovery even though extension
            // processes have no permission to open IPv6 sockets.
            Some(0x86dd) => return Ok(false),
            _ => {
                if outgoing {
                    self.flag("unsupported_network_frame_blocked");
                }
                return Ok(false);
            }
        }
        let packet = &frame[14..];
        if packet.len() < 20 || packet[0] >> 4 != 4 {
            return Ok(false);
        }
        let offset = usize::from(packet[0] & 15) * 4;
        let total = usize::from(read_u16(packet, 2).ok_or("Invalid IPv4 frame")?);
        if offset < 20
            || total > packet.len()
            || total < offset + 8
            || read_u16(packet, 6).unwrap_or_default() & 0x3fff != 0
        {
            if outgoing {
                self.flag("unsupported_or_fragmented_ipv4_blocked");
            }
            return Ok(false);
        }
        let protocol = packet[9];
        if !matches!(protocol, 6 | 17) || protocol == 6 && total < offset + 20 {
            if outgoing {
                self.flag("unsupported_transport_blocked");
            }
            return Ok(false);
        }
        let source = ipv4(&packet[12..16]);
        let target = ipv4(&packet[16..20]);
        let (from, to) = (
            read_u16(packet, offset).unwrap(),
            read_u16(packet, offset + 2).unwrap(),
        );
        if outgoing
            && (source != ADDRESS
                || target.is_broadcast()
                || target.is_multicast()
                || target.is_unspecified()
                || target.is_loopback()
                || target == GATEWAY)
        {
            self.flag("unsupported_destination_blocked");
            return Ok(false);
        }
        if !outgoing && target != ADDRESS {
            return Ok(false);
        }
        self.bytes = self.bytes.saturating_add(total as u64);
        if self.bytes > MAX_BYTES {
            self.flag("network_byte_budget_exhausted");
            return fail("Tool network byte budget exhausted");
        }
        let now = self.millis();
        if protocol == 17 && outgoing && target == DNS && to == 53 {
            self.query(from, &packet[offset + 8..total], now)?;
        } else if protocol == 17 && !outgoing && source == DNS && from == 53 {
            self.answer(to, &packet[offset + 8..total]);
        }
        let key = if outgoing {
            (target, to, from, protocol)
        } else {
            (source, from, to, protocol)
        };
        let flags = if protocol == 6 {
            packet[offset + 13]
        } else {
            0
        };
        let opens = flags & 0x12 == 0x02;
        let active = self.active.get(&key).copied();
        if outgoing
            && (active.is_none()
                || opens && active.is_some_and(|i| self.report.connections[i].closing))
        {
            if protocol == 6 && !opens {
                return Ok(false);
            }
            if self.report.connections.len() >= MAX_FLOWS {
                self.flag("connection_budget_exhausted");
                return fail("Tool connection budget exhausted");
            }
            let expected = target == DNS && to == 53 || self.approved_addresses.contains(&target);
            if !expected {
                self.flag("unexpected_connection_destination");
            }
            self.active.insert(key, self.report.connections.len());
            self.report.connections.push(Flow {
                protocol: if protocol == 6 { "tcp" } else { "udp" },
                destination: target,
                port: to,
                first_ms: now,
                last_ms: now,
                outbound_bytes: 0,
                incoming_bytes: 0,
                replied: false,
                expected,
                closing: false,
            });
        }
        if let Some(index) = self.active.get(&key).copied() {
            let flow = &mut self.report.connections[index];
            flow.last_ms = now;
            if outgoing {
                flow.outbound_bytes += total as u64;
            } else {
                flow.incoming_bytes += total as u64;
                flow.replied = true;
            }
            flow.closing |= flags & 0x05 != 0;
        }
        Ok(true)
    }
    fn query(&mut self, port: u16, data: &[u8], time_ms: u64) -> Result<()> {
        if self.report.dns.len() >= MAX_DNS {
            self.flag("dns_budget_exhausted");
            return fail("DNS budget exhausted");
        }
        if data.len() < 12
            || read_u16(data, 4) != Some(1)
            || read_u16(data, 2).unwrap_or_default() & 0x8000 != 0
        {
            self.flag("unrecognized_dns_request");
            return Ok(());
        }
        if let Some((name, end)) = dns_name(data, 12)
            && data.get(end..end + 4).is_some()
        {
            let expected = self.report.expected_destinations.contains(&name);
            if !expected {
                self.flag("unexpected_dns_name");
            }
            if expected {
                self.questions
                    .insert((port, read_u16(data, 0).unwrap()), name.clone());
            }
            // Unknown labels may carry private data. Keep a stable hash for
            // comparison, and show cleartext only for configured names.
            let name = if expected {
                name
            } else {
                format!("unexpected:{}", crate::sha(name.as_bytes()))
            };
            self.report.dns.push(Dns {
                time_ms,
                name,
                expected,
            });
        } else {
            self.flag("unrecognized_dns_request");
        }
        Ok(())
    }
    fn answer(&mut self, port: u16, data: &[u8]) {
        let Some(id) = read_u16(data, 0) else {
            return;
        };
        let Some(expected) = self.questions.remove(&(port, id)) else {
            return;
        };
        let Some((name, end)) = dns_name(data, 12) else {
            return;
        };
        if name != expected
            || read_u16(data, 4) != Some(1)
            || read_u16(data, 2).is_none_or(|flags| flags & 0x800f != 0x8000)
        {
            return;
        }
        let mut cursor = end + 4;
        for _ in 0..read_u16(data, 6).unwrap_or(0).min(64) {
            let Some((_, end)) = dns_name(data, cursor) else {
                break;
            };
            let Some(length) = read_u16(data, end + 8).map(usize::from) else {
                break;
            };
            let Some(bytes) = data.get(end + 10..end + 10 + length) else {
                break;
            };
            if length == 4 && read_u16(data, end) == Some(1) && read_u16(data, end + 2) == Some(1) {
                self.approved_addresses.insert(ipv4(bytes));
            }
            cursor = end + 10 + length;
        }
    }
}

fn relay(mut tap: File, uplink: UnixDatagram, mut tracker: Tracker, stop: &AtomicBool) -> Record {
    let result = (|| -> Result<()> {
        let mut frame = [0u8; 65_536];
        while !stop.load(Ordering::Acquire) {
            let mut events = [
                PollFd::new(&tap, PollFlags::IN),
                PollFd::new(&uplink, PollFlags::IN),
            ];
            if poll(
                &mut events,
                Some(&Timespec {
                    tv_sec: 0,
                    tv_nsec: 20_000_000,
                }),
            )? == 0
            {
                continue;
            }
            let [to, from] = events.map(|event| event.revents());
            if (to | from).intersects(PollFlags::ERR | PollFlags::HUP | PollFlags::NVAL) {
                return fail("Tool network relay lost a descriptor");
            }
            if to.contains(PollFlags::IN) {
                let n = tap.read(&mut frame)?;
                if n == 0 {
                    return fail("Tool network relay lost its TAP");
                }
                if tracker.frame(&frame[..n], true)? && uplink.send(&frame[..n])? != n {
                    return fail("Incomplete network relay frame");
                }
            }
            if from.contains(PollFlags::IN) {
                use std::io::Write;
                let n = uplink.recv(&mut frame)?;
                if n == 0 {
                    return fail("Rootless gateway closed its relay");
                }
                if tracker.frame(&frame[..n], false)? && tap.write(&frame[..n])? != n {
                    return fail("Incomplete network relay frame");
                }
            }
        }
        Ok(())
    })();
    if result.is_err() {
        tracker.report.incomplete = true;
        tracker.flag("network_observation_stopped");
    }
    tracker.report
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        bytes.get(offset..offset + 2)?.try_into().ok()?,
    ))
}
fn ipv4(bytes: &[u8]) -> Ipv4Addr {
    Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3])
}

fn dns_name(data: &[u8], mut offset: usize) -> Option<(String, usize)> {
    let mut name = String::new();
    let mut original_end = None;
    for _ in 0..64 {
        let size = *data.get(offset)?;
        if size == 0 {
            return Some((name, original_end.unwrap_or(offset + 1)));
        }
        if size & 0xc0 == 0xc0 {
            let target = usize::from(read_u16(data, offset)? & 0x3fff);
            if target >= offset {
                return None;
            }
            original_end.get_or_insert(offset + 2);
            offset = target;
            continue;
        }
        if size > 63 {
            return None;
        }
        let end = offset + 1 + usize::from(size);
        let label = data.get(offset + 1..end)?;
        if !label
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return None;
        }
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&std::str::from_utf8(label).ok()?.to_ascii_lowercase());
        if name.len() > 253 {
            return None;
        }
        offset = end;
    }
    None
}

/// Executed only in the stand-alone namespace setup subprocess.
pub(crate) fn namespace_worker() -> Result<()> {
    let (tap, user, net) = namespace::setup()?;
    let fds = [tap.as_fd(), user.as_fd(), net.as_fd()];
    let mut mem = [MaybeUninit::uninit(); 128];
    let mut control = SendAncillaryBuffer::new(&mut mem);
    if !control.push(SendAncillaryMessage::ScmRights(&fds)) {
        return fail("Could not stage private namespace descriptors");
    }
    if sendmsg(
        io::stdin(),
        &[IoSlice::new(b"1")],
        &mut control,
        SendFlags::empty(),
    )? != 1
    {
        return fail("Could not return private namespace descriptors");
    }
    // Keep the registered peer alive until the parent tears down the lease.
    let mut stop = [0; 1];
    io::stdin().read_exact(&mut stop)?;
    Ok(())
}

#[allow(unsafe_code)]
mod namespace {
    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::process::CommandExt;

    pub(super) fn attach(command: &mut Command, user: BorrowedFd<'_>, net: BorrowedFd<'_>) {
        let (user, net) = (user.as_raw_fd(), net.as_raw_fd());
        // SAFETY: the fresh command is spawned with the lease descriptors
        // alive. Only kernel calls run between fork and exec. The final
        // sandbox creates a subordinate user namespace and drops privileges.
        unsafe {
            command.pre_exec(move || {
                check(libc::setns(user, libc::CLONE_NEWUSER))?;
                check(libc::setns(net, libc::CLONE_NEWNET))?;
                if libc::geteuid() == 0 {
                    // Prevent uid zero from regaining capabilities on exec.
                    const NOROOT_LOCKED: libc::c_ulong = 3;
                    check(libc::prctl(libc::PR_SET_SECUREBITS, NOROOT_LOCKED, 0, 0, 0))?;
                }
                Ok(())
            });
        }
    }
    // SAFETY: all calls are local setup inside an exec'd helper. The socket
    // and TUN ioctls receive pointers to initialized kernel ABI structs for
    // the duration of each call. No pointer escapes this module.
    fn check(value: i32) -> io::Result<()> {
        if value < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
    fn request(name: &[u8]) -> libc::ifreq {
        let mut request: libc::ifreq = unsafe { std::mem::zeroed() };
        for (target, source) in request.ifr_name.iter_mut().zip(name) {
            *target = *source as libc::c_char;
        }
        request
    }
    fn address(ip: Ipv4Addr) -> libc::sockaddr {
        let mut value = libc::sockaddr {
            sa_family: libc::AF_INET as _,
            sa_data: [0; 14],
        };
        for (target, source) in value.sa_data[2..6].iter_mut().zip(ip.octets()) {
            *target = source as libc::c_char;
        }
        value
    }
    pub(super) fn setup() -> Result<(File, File, File)> {
        let uid = rustix::process::getuid().as_raw();
        let gid = rustix::process::getgid().as_raw();
        let parent = unsafe { libc::getppid() };
        check(unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) })?;
        if unsafe { libc::getppid() } != parent {
            return fail("Namespace launcher exited");
        }
        check(unsafe { libc::unshare(libc::CLONE_NEWUSER) })?;
        fs::write("/proc/self/setgroups", "deny")?;
        fs::write("/proc/self/uid_map", format!("{uid} {uid} 1\n"))?;
        fs::write("/proc/self/gid_map", format!("{gid} {gid} 1\n"))?;
        check(unsafe { libc::unshare(libc::CLONE_NEWNET) })?;
        let tap = OpenOptions::new().read(true).write(true).open(DEVICE)?;
        let mut req = request(b"tap0");
        req.ifr_ifru.ifru_flags = (libc::IFF_TAP | libc::IFF_NO_PI) as i16;
        check(unsafe { libc::ioctl(tap.as_raw_fd(), libc::TUNSETIFF, &mut req) })?;
        let socket =
            unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
        check(socket)?;
        let socket = unsafe { OwnedFd::from_raw_fd(socket) };
        let fd = socket.as_raw_fd();
        req.ifr_ifru.ifru_addr = address(ADDRESS);
        check(unsafe { libc::ioctl(fd, libc::SIOCSIFADDR, &mut req) })?;
        req.ifr_ifru.ifru_netmask = address(Ipv4Addr::new(255, 255, 255, 0));
        check(unsafe { libc::ioctl(fd, libc::SIOCSIFNETMASK, &mut req) })?;
        for mut link in [request(b"lo"), request(b"tap0")] {
            check(unsafe { libc::ioctl(fd, libc::SIOCGIFFLAGS, &mut link) })?;
            link.ifr_ifru.ifru_flags = unsafe { link.ifr_ifru.ifru_flags } | libc::IFF_UP as i16;
            check(unsafe { libc::ioctl(fd, libc::SIOCSIFFLAGS, &mut link) })?;
        }
        let mut route: libc::rtentry = unsafe { std::mem::zeroed() };
        route.rt_dst = address(Ipv4Addr::UNSPECIFIED);
        route.rt_genmask = address(Ipv4Addr::UNSPECIFIED);
        route.rt_gateway = address(GATEWAY);
        route.rt_flags = (libc::RTF_UP | libc::RTF_GATEWAY) as _;
        check(unsafe { libc::ioctl(fd, libc::SIOCADDRT, &route) })?;
        Ok((
            tap,
            File::open("/proc/self/ns/user")?,
            File::open("/proc/self/ns/net")?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authority::{Permission, Scope};
    use serde_json::json;

    fn tracker(expected: &[&str]) -> Tracker {
        Tracker::new(&ToolSpec {
            name: "fixture".into(),
            description: "Private test".into(),
            schema: json!({}),
            permission: Permission {
                scope: Scope::Global,
                writes: false,
                direct_network: true,
                purpose: "Private test".into(),
                resources: vec![],
                expected_destinations: expected.iter().map(|host| (*host).into()).collect(),
            },
        })
    }

    fn tcp(source: Ipv4Addr, target: Ipv4Addr, from: u16, to: u16, flags: u8) -> [u8; 54] {
        let mut frame = [0; 54];
        frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
        let packet = &mut frame[14..];
        packet[0] = 0x45;
        packet[2..4].copy_from_slice(&40u16.to_be_bytes());
        packet[9] = 6;
        packet[12..16].copy_from_slice(&source.octets());
        packet[16..20].copy_from_slice(&target.octets());
        packet[20..22].copy_from_slice(&from.to_be_bytes());
        packet[22..24].copy_from_slice(&to.to_be_bytes());
        packet[32] = 0x50;
        packet[33] = flags;
        frame
    }

    #[test]
    fn tcp_observations_group_handshake_and_close_without_payload() -> Result<()> {
        let target = Ipv4Addr::new(198, 18, 0, 2);
        let mut trace = tracker(&["198.18.0.2"]);
        assert!(!trace.report.had_activity());
        assert!(trace.frame(&tcp(ADDRESS, target, 1000, 443, 0x02), true)?);
        assert!(trace.frame(&tcp(target, ADDRESS, 443, 1000, 0x12), false)?);
        assert!(trace.frame(&tcp(ADDRESS, target, 1000, 443, 0x11), true)?);
        assert!(trace.frame(&tcp(target, ADDRESS, 443, 1000, 0x11), false)?);
        assert!(trace.frame(&tcp(ADDRESS, target, 1000, 443, 0x10), true)?);
        assert_eq!(trace.report.connections.len(), 1);
        let first = &trace.report.connections[0];
        assert!(first.expected && first.replied);
        assert_eq!(first.outbound_bytes, 120);
        assert_eq!(first.incoming_bytes, 80);
        assert!(trace.report.flags.is_empty());
        assert!(trace.frame(&tcp(ADDRESS, target, 1000, 443, 0x02), true)?);
        assert_eq!(trace.report.connections.len(), 2);
        Ok(())
    }

    #[test]
    fn unsupported_routes_are_blocked_and_unexpected_dns_names_are_redacted() -> Result<()> {
        let mut trace = tracker(&["expected.example"]);
        assert!(!trace.frame(&tcp(ADDRESS, GATEWAY, 1000, 443, 0x02), true)?);
        assert!(
            trace
                .report
                .flags
                .contains(&"unsupported_destination_blocked")
        );
        assert!(trace.report.connections.is_empty());
        let mut query = vec![0; 12];
        query[5] = 1;
        query.extend_from_slice(b"\x07private\x07example\0\0\x01\0\x01");
        trace.query(1000, &query, 0)?;
        assert!(trace.report.flags.contains(&"unexpected_dns_name"));
        assert!(!serde_json::to_string(&trace.report)?.contains("private.example"));
        assert!(!trace.report.dns[0].expected);
        Ok(())
    }
}
