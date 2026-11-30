//! Operator-pinned MCP stdio. Tool processes have a bounded lifetime and can only
//! see the mounts and network namespace selected by the trusted launcher.
use crate::{
    Result,
    authority::ToolSpec,
    config::{Extension, ExtensionTool},
    fail, network, platform as fsx,
    workspace::Workspace,
};
use rustix::{
    event::{PollFd, PollFlags, poll},
    fs::{self as at, OFlags},
    time::Timespec,
};
use seccompiler::{
    BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
    SeccompRule, TargetArch, sock_filter,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, Read, Write},
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const PROTOCOL: &str = "2025-11-25";
const FRAME: usize = 1024 * 1024;
const BWRAP: &str = "/usr/bin/bwrap";

pub(crate) struct Process(Child);
impl Process {
    pub(crate) fn new(child: Child) -> Self {
        Self(child)
    }
    pub(crate) fn child(&mut self) -> &mut Child {
        &mut self.0
    }
    pub(crate) fn stop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) struct Pipes {
    input: ChildStdin,
    output: ChildStdout,
    queued: Vec<u8>,
    deadline: Instant,
    messages: u32,
}

fn nonblocking(fd: impl AsFd) -> Result<()> {
    at::fcntl_setfl(&fd, at::fcntl_getfl(&fd)? | OFlags::NONBLOCK)?;
    Ok(())
}

pub(crate) fn ready(
    fd: impl AsFd,
    events: PollFlags,
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<()> {
    loop {
        if cancelled.load(Ordering::Acquire) {
            return fail("Tool interrupted");
        }
        if Instant::now() >= deadline {
            return fail("Tool timed out");
        }
        let mut flags = [PollFd::new(&fd, events)];
        match poll(
            &mut flags,
            Some(&Timespec {
                tv_sec: 0,
                tv_nsec: 50_000_000,
            }),
        ) {
            Ok(0) | Err(rustix::io::Errno::INTR) => {}
            Ok(_) => return Ok(()),
            Err(err) => return Err(err.into()),
        }
    }
}

impl Pipes {
    fn new(child: &mut Child, deadline: Instant) -> Result<Self> {
        let input = child.stdin.take().ok_or("Missing child stdin")?;
        let output = child.stdout.take().ok_or("Missing child stdout")?;
        nonblocking(&input)?;
        nonblocking(&output)?;
        Ok(Self {
            input,
            output,
            queued: vec![],
            deadline,
            messages: 0,
        })
    }

    fn send(&mut self, value: Value, cancelled: &AtomicBool) -> Result<()> {
        let mut bytes = serde_json::to_vec(&value)?;
        if bytes.len() >= FRAME {
            return fail("MCP request exceeds its byte bound");
        }
        bytes.push(b'\n');
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            ready(&self.input, PollFlags::OUT, self.deadline, cancelled)?;
            match self.input.write(rest) {
                Ok(0) => return fail("MCP process closed its input"),
                Ok(n) => rest = &rest[n..],
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    fn receive(&mut self, cancelled: &AtomicBool) -> Result<Value> {
        let mut data = [0u8; 8192];
        loop {
            if let Some(index) = self.queued.iter().position(|b| *b == b'\n') {
                if index >= FRAME || self.messages >= 128 {
                    return fail("MCP response exceeds its message bounds");
                }
                self.messages += 1;
                let line = local_agent_core::strict_json::parse(&self.queued[..index])?;
                self.queued.drain(..=index);
                return Ok(line);
            }
            if self.queued.len() >= FRAME {
                return fail("MCP frame is too large");
            }
            ready(&self.output, PollFlags::IN, self.deadline, cancelled)?;
            match self.output.read(&mut data) {
                Ok(0) => return fail("MCP process closed its output"),
                Ok(n) => self.queued.extend_from_slice(&data[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn request(
        &mut self,
        id: u32,
        method: &str,
        parameters: Value,
        cancelled: &AtomicBool,
    ) -> Result<Value> {
        self.send(
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":parameters}),
            cancelled,
        )?;
        loop {
            let reply = self.receive(cancelled)?;
            if reply["jsonrpc"] != "2.0" {
                return fail("Invalid MCP JSON-RPC version");
            }
            if reply["id"] == id && reply.get("method").is_none() {
                if reply.get("error").is_some() {
                    return fail("MCP tool server rejected the request");
                }
                return reply
                    .get("result")
                    .cloned()
                    .ok_or_else(|| "MCP response omitted its result".into());
            }
            if reply.get("id").is_none()
                && matches!(
                    reply["method"].as_str(),
                    Some("notifications/progress" | "notifications/message")
                )
            {
                continue;
            }
            return fail("MCP server sent an unapproved request or notification");
        }
    }
}

fn tool_call(
    process: &mut Process,
    tool: &ExtensionTool,
    spec: &ToolSpec,
    args: &Value,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<Value> {
    let mut pipes = Pipes::new(process.child(), deadline)?;
    let initialized = pipes.request(1,"initialize",json!({
        "protocolVersion":PROTOCOL,"capabilities":{},"clientInfo":{"name":"ruste","version":env!("CARGO_PKG_VERSION")}
    }), cancel)?;
    if initialized["protocolVersion"] != PROTOCOL
        || !initialized["capabilities"]["tools"].is_object()
    {
        return fail("MCP server does not support the selected tool protocol");
    }
    pipes.send(
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        cancel,
    )?;
    let mut seen = false;
    let mut cursor = None::<String>;
    let mut cursors = std::collections::BTreeSet::new();
    let mut id = 2u32;
    loop {
        let listing = pipes.request(
            id,
            "tools/list",
            cursor
                .as_ref()
                .map_or(json!({}), |value| json!({"cursor":value})),
            cancel,
        )?;
        let tools = listing["tools"]
            .as_array()
            .ok_or("Invalid MCP tool listing")?;
        if tools.len() > 128 {
            return fail("MCP tool listing is too large");
        }
        for item in tools.iter().filter(|item| item["name"] == tool.name) {
            if seen || item["inputSchema"] != spec.schema {
                return fail("Live MCP tool schema differs from its approved pin");
            }
            seen = true;
        }
        id += 1;
        let Some(next) = listing.get("nextCursor") else {
            break;
        };
        let next = next
            .as_str()
            .filter(|next| !next.is_empty() && next.len() <= 1024)
            .ok_or("Invalid MCP cursor")?;
        if id > 18 || !cursors.insert(next.to_owned()) {
            return fail("MCP listing exceeded its pagination bound");
        }
        cursor = Some(next.to_owned());
    }
    if !seen {
        return fail("Approved MCP tool is missing from its live server");
    }
    let outcome = pipes.request(
        id,
        "tools/call",
        json!({"name":tool.name,"arguments":args}),
        cancel,
    )?;
    if outcome["isError"].as_bool().unwrap_or(false) {
        return fail("MCP tool reported failure; staged workspace discarded");
    }
    let mut text = Vec::new();
    if let Some(content) = outcome.get("content") {
        let content = content
            .as_array()
            .filter(|rows| rows.len() <= 64)
            .ok_or("Invalid MCP content list")?;
        for entry in content {
            let value = entry["text"]
                .as_str()
                .filter(|_| entry["type"] == "text")
                .ok_or("RustE accepts text and structured JSON MCP output")?;
            text.push(value);
        }
    }
    let result = json!({"text":text,"structured":outcome.get("structuredContent")});
    if serde_json::to_vec(&result)?.len() > 256 * 1024 {
        return fail("MCP tool result exceeds its output limit");
    }
    Ok(result)
}

/// Pass only these explicitly whitelisted descriptors through the exec of a
/// trusted supervisor. The child gets stable descriptor numbers. Parent flags
/// and descriptors stay untouched.
pub(crate) fn pass_fds(command: &mut Command, fds: &[BorrowedFd<'_>]) -> Result<()> {
    #[allow(unsafe_code)]
    fn install(command: &mut Command, fds: Vec<i32>) {
        // SAFETY: only async-signal-safe dup2 is called in the child. The
        // duplicates are unique and outside the target range.
        unsafe {
            command.pre_exec(move || {
                for (index, source) in fds.iter().enumerate() {
                    if libc::dup2(*source, 100 + index as i32) < 0 {
                        return Err(io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
    }
    // This closure runs only while spawn sees the caller's live descriptors.
    // Callers use a fresh command and spawn before dropping any source.
    if fds
        .iter()
        .any(|fd| (100..100 + fds.len() as i32).contains(&fd.as_raw_fd()))
    {
        return fail("Process descriptor range is occupied");
    }
    install(command, fds.iter().map(|fd| fd.as_raw_fd()).collect());
    Ok(())
}

struct Package(PathBuf);
impl Package {
    fn build(
        view: &Path,
        extension: &Extension,
        filter: BpfProgram,
        connected: bool,
    ) -> Result<Self> {
        let dir = view
            .parent()
            .ok_or("Missing private workspace parent")?
            .join(format!("tool-{}", fsx::unique()?));
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new().mode(0o700).create(&dir)?;
        let package = Self(dir);
        let root = File::open(&package.0)?;
        fsx::mkdir(&root, std::ffi::OsStr::new("assets"), 0o700)?;
        fs::write(package.0.join("program"), &extension.program.bytes)?;
        fs::set_permissions(package.0.join("program"), fs::Permissions::from_mode(0o500))?;
        for (name, pin) in &extension.assets {
            fs::write(package.0.join("assets").join(name), &pin.bytes)?;
        }
        let mut bytes = Vec::new();
        for instruction in filter {
            bytes.extend(instruction.code.to_ne_bytes());
            bytes.extend([instruction.jt, instruction.jf]);
            bytes.extend(instruction.k.to_ne_bytes());
        }
        fs::write(package.0.join("filter"), bytes)?;
        if connected {
            fs::write(
                package.0.join("resolv.conf"),
                "nameserver 10.0.2.3\noptions timeout:2 attempts:1\n",
            )?;
        }
        Ok(package)
    }
}
impl Drop for Package {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn filter(network: bool) -> Result<BpfProgram> {
    let mut rules = BTreeMap::new();
    for syscall in [
        libc::SYS_io_uring_setup,
        libc::SYS_io_uring_enter,
        libc::SYS_io_uring_register,
        libc::SYS_unshare,
        libc::SYS_setns,
        libc::SYS_clone3,
        libc::SYS_ptrace,
        libc::SYS_process_vm_readv,
        libc::SYS_process_vm_writev,
        libc::SYS_bpf,
        libc::SYS_pidfd_getfd,
        libc::SYS_open_by_handle_at,
    ] {
        rules.insert(syscall, vec![]);
    }
    let mut namespaces = Vec::new();
    for flag in [
        libc::CLONE_NEWUSER,
        libc::CLONE_NEWNS,
        libc::CLONE_NEWNET,
        libc::CLONE_NEWPID,
        libc::CLONE_NEWIPC,
        libc::CLONE_NEWUTS,
        libc::CLONE_NEWCGROUP,
    ] {
        namespaces.push(SeccompRule::new(vec![SeccompCondition::new(
            0,
            SeccompCmpArgLen::Dword,
            SeccompCmpOp::MaskedEq(flag as u64),
            flag as u64,
        )?])?);
    }
    rules.insert(libc::SYS_clone, namespaces);
    if network {
        rules.insert(
            libc::SYS_socket,
            vec![
                SeccompRule::new(vec![SeccompCondition::new(
                    0,
                    SeccompCmpArgLen::Dword,
                    SeccompCmpOp::Ne,
                    libc::AF_INET as u64,
                )?])?,
                SeccompRule::new(vec![SeccompCondition::new(
                    1,
                    SeccompCmpArgLen::Dword,
                    SeccompCmpOp::MaskedEq(15),
                    libc::SOCK_RAW as u64,
                )?])?,
            ],
        );
    } else {
        rules.insert(libc::SYS_socket, vec![]);
    }
    let mut program: BpfProgram = SeccompFilter::new(
        rules,
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        TargetArch::x86_64,
    )?
    .try_into()?;
    // The x32 syscall ABI shares the x86_64 audit architecture value.
    program.splice(
        0..0,
        [
            sock_filter {
                code: 0x20,
                jt: 0,
                jf: 0,
                k: 0,
            },
            sock_filter {
                code: 0x35,
                jt: 0,
                jf: 1,
                k: 0x4000_0000,
            },
            sock_filter {
                code: 0x06,
                jt: 0,
                jf: 0,
                k: 0x8000_0000,
            },
        ],
    );
    Ok(program)
}

fn system_mounts(command: &mut Command) {
    for path in ["/usr", "/bin", "/lib", "/lib64"] {
        if let Ok(link) = fs::read_link(path) {
            // The normal merged-/usr aliases only. General external aliases
            // would grant a hidden filesystem capability.
            if Path::new("/").join(&link).starts_with("/usr") {
                command.arg("--symlink").arg(link).arg(path);
            }
        } else if Path::new(path).is_dir() {
            command.args(["--ro-bind", path, path]);
        }
    }
}

pub(crate) fn probe(cancel: &AtomicBool) -> Result<()> {
    if !Path::new(BWRAP).is_file() {
        return fail("Install the optional bubblewrap package to use local extensions");
    }
    let mut command = Command::new(BWRAP);
    command.env_clear().args([
        "--unshare-all",
        "--unshare-user",
        "--disable-userns",
        "--new-session",
        "--die-with-parent",
        "--cap-drop",
        "ALL",
    ]);
    system_mounts(&mut command);
    let source = fsx::open_absolute(Path::new("/usr"), fsx::DIR)?;
    pass_fds(&mut command, &[source.as_fd()])?;
    command
        .args(["--ro-bind-fd", "100", "/probe", "--", "/usr/bin/true"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut process = Process::new(command.spawn()?);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(status) = process.child().try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                fail(
                    "Bubblewrap isolation is unavailable; check --ro-bind-fd support, user namespaces, and container policy",
                )
            };
        }
        if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
            return fail("Timed out checking Bubblewrap isolation");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub(crate) fn invoke(
    workspace: &Workspace,
    extension: &Extension,
    tool: &ExtensionTool,
    spec: &ToolSpec,
    args: &Value,
    cancel: &AtomicBool,
    traffic: &mut Vec<network::Record>,
) -> Result<Value> {
    let (outcome, applied) = workspace.run_staged(tool.writes, |view| {
        let filter = filter(tool.direct_network)?;
        let package = Package::build(view, extension, filter, tool.direct_network)?;
        let filter_file = File::open(package.0.join("filter"))?;
        let deadline =
            Instant::now() + Duration::from_secs(u64::from(extension.config.timeout_seconds));
        let mut uplink = if tool.direct_network {
            Some(network::Lease::start(spec, deadline, cancel)?)
        } else {
            None
        };
        let result = (|| -> Result<Value> {
            let mut command = Command::new(BWRAP);
            command.env_clear().args([
                "--unshare-user",
                "--disable-userns",
                "--unshare-pid",
                "--unshare-ipc",
                "--unshare-uts",
                "--new-session",
                "--die-with-parent",
                "--cap-drop",
                "ALL",
            ]);
            if let Some(lease) = &uplink {
                lease.attach(&mut command);
            } else {
                command.arg("--unshare-net");
            }
            command.args([
                "--seccomp",
                "100",
                "--dev",
                "/dev",
                "--proc",
                "/proc",
                "--tmpfs",
                "/tmp",
            ]);
            system_mounts(&mut command);
            let view_fd = fsx::open_absolute(view, fsx::DIR)?;
            let mut fds = vec![filter_file.as_fd()];
            let project_fd = (100 + fds.len()).to_string();
            fds.push(view_fd.as_fd());
            command
                .arg(if tool.writes {
                    "--bind-fd"
                } else {
                    "--ro-bind-fd"
                })
                .arg(project_fd)
                .arg("/project");
            command.arg("--ro-bind").arg(&package.0).arg("/tool");
            if uplink.is_some() {
                command
                    .arg("--ro-bind")
                    .arg(package.0.join("resolv.conf"))
                    .arg("/etc/resolv.conf");
            }
            let mut grant_fds = Vec::new();
            for grant in &extension.config.global_paths {
                let actual = fsx::open_absolute(&grant.path, fsx::READ)?;
                if fsx::ident(&actual.metadata()?) != extension.global[&grant.name] {
                    return fail("Global filesystem grant changed after approval");
                }
                command
                    .arg(if tool.writes && grant.writable {
                        "--bind-fd"
                    } else {
                        "--ro-bind-fd"
                    })
                    .arg((100 + fds.len() + grant_fds.len()).to_string())
                    .arg(format!("/grants/{}", grant.name));
                grant_fds.push(actual);
            }
            command.args([
                "--setenv",
                "PATH",
                "/usr/bin:/bin",
                "--setenv",
                "HOME",
                "/tmp",
                "--setenv",
                "TMPDIR",
                "/tmp",
                "--chdir",
                "/project",
            ]);
            for key in &extension.config.environment {
                if let Some(value) = std::env::var_os(key) {
                    command.env(key, value);
                }
            }
            command
                .args(["--", "/tool/program"])
                .args(&extension.config.args)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            fds.extend(grant_fds.iter().map(AsFd::as_fd));
            pass_fds(&mut command, &fds)?;
            let mut process = Process::new(command.spawn().map_err(
                |_| "Could not start the configured isolated extension; run ruste doctor",
            )?);
            let result = tool_call(&mut process, tool, spec, args, deadline, cancel);
            process.stop();
            result
        })();
        if let Some(link) = uplink.take() {
            let evidence = link.finish()?;
            let failed = evidence.incomplete;
            traffic.push(evidence);
            if failed {
                return fail("Tool networking stopped because observation became incomplete");
            }
        }
        result
    })?;
    Ok(json!({"mcp":outcome,"change_id":applied}))
}
