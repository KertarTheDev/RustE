use crate::{Result, fail};
use rustix::fs::{self as at, Mode, OFlags, ResolveFlags};
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{Read, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt},
    },
    path::{Component, Path, PathBuf},
};

pub(crate) const READ: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);
pub(crate) const DIR: OFlags = READ.union(OFlags::DIRECTORY);

fn reopen(pin: File, flags: OFlags) -> rustix::io::Result<File> {
    let stat = at::fstat(&pin)?;
    let kind = at::FileType::from_raw_mode(stat.st_mode);
    if kind != at::FileType::Directory
        && (kind != at::FileType::RegularFile
            || stat.st_nlink != 1
            || flags.contains(OFlags::DIRECTORY))
    {
        return Err(rustix::io::Errno::INVAL);
    }
    let pinned_path = fd_path(&pin);
    Ok(File::from(at::open(
        pinned_path,
        flags - OFlags::NOFOLLOW,
        Mode::empty(),
    )?))
}

pub(crate) fn open_absolute(path: &Path, flags: OFlags) -> Result<File> {
    if !path.is_absolute() || path.components().any(|part| part == Component::ParentDir) {
        return fail("Expected an absolute, normalized path");
    }
    let pin = at::openat2(
        at::CWD,
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
    )?;
    Ok(reopen(File::from(pin), flags)?)
}
pub(crate) fn beneath(root: &File, path: &Path, flags: OFlags) -> rustix::io::Result<File> {
    let normalized = if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    };
    let pin = at::openat2(
        root,
        normalized,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV,
    )?;
    reopen(File::from(pin), flags)
}

pub(crate) fn uid() -> u32 {
    rustix::process::geteuid().as_raw()
}

pub(crate) fn regular(file: &File) -> Result<fs::Metadata> {
    let m = file.metadata()?;
    if !m.is_file() || m.nlink() != 1 {
        return fail("Expected a regular single-link file");
    }
    Ok(m)
}

pub(crate) fn ident(before: &fs::Metadata) -> (u64, u64) {
    (before.dev(), before.ino())
}

pub(crate) fn snapshot(m: &fs::Metadata) -> (u64, u64, u64, i64, i64, i64, i64, u32, u64) {
    (
        m.dev(),
        m.ino(),
        m.size(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
        m.mode(),
        m.nlink(),
    )
}

pub(crate) fn read_bounded(file: &File, limit: u64) -> Result<Vec<u8>> {
    let metadata = regular(file)?;
    if metadata.len() > limit {
        return fail("File exceeds the read limit");
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != metadata.len() || snapshot(&file.metadata()?) != snapshot(&metadata) {
        return fail("File changed while it was read");
    }
    Ok(bytes)
}

pub(crate) fn digest_file(file: &File, limit: u64) -> Result<String> {
    let metadata = regular(file)?;
    if metadata.len() > limit {
        return fail("File exceeds the workspace byte limit");
    }
    let mut hasher = Sha256::new();
    let mut source = file.take(limit + 1);
    let mut buffer = [0; 16_384];
    let mut n = 0;
    loop {
        let read = source.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        n += read as u64;
    }
    if n != metadata.len() || snapshot(&file.metadata()?) != snapshot(&metadata) {
        return fail("File changed while it was hashed");
    }
    Ok(crate::hex(&hasher.finalize()))
}

pub(crate) fn folder_names(folder: &File) -> Result<Vec<OsString>> {
    let mut names = Vec::new();
    for entry in at::Dir::read_from(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_bytes();
        if name != b"." && name != b".." {
            names.push(OsStr::from_bytes(name).to_os_string());
            if names.len() > 32_768 {
                return fail("Directory exceeds its item limit");
            }
        }
    }
    names.sort();
    Ok(names)
}

pub(crate) fn unique() -> Result<String> {
    let mut bytes = [0; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(crate::hex(&bytes))
}

pub(crate) fn mode(bits: u32) -> Mode {
    Mode::from_raw_mode(bits)
}
pub(crate) fn mkdir(parent: &File, name: &OsStr, bits: u32) -> Result<()> {
    at::mkdirat(parent, name, mode(bits))?;
    parent.sync_all()?;
    Ok(())
}

pub(crate) fn private_dir_at(parent: &File, name: &OsStr, create: bool) -> Result<File> {
    if create {
        match at::mkdirat(parent, name, mode(0o700)) {
            Ok(()) => parent.sync_all()?,
            Err(rustix::io::Errno::EXIST) => {}
            Err(err) => return Err(err.into()),
        }
    }
    let directory = beneath(parent, Path::new(name), DIR)?;
    let metadata = directory.metadata()?;
    if metadata.uid() != uid() || metadata.mode() & 0o077 != 0 {
        return fail("RustE state requires an owned, private directory");
    }
    Ok(directory)
}

pub(crate) fn state_location() -> Result<PathBuf> {
    let base = match std::env::var_os("XDG_STATE_HOME") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(std::env::var_os("HOME").ok_or("Set XDG_STATE_HOME or HOME")?)
            .join(".local/state"),
    };
    if !base.is_absolute() || base.components().any(|p| p == Component::ParentDir) {
        return fail("State directory must be absolute and normalized");
    }
    let base: PathBuf = base.components().collect();
    Ok(base.join("ruste"))
}

pub(crate) fn private_state(create: bool) -> Result<Option<(PathBuf, File)>> {
    let location = state_location()?;
    let base = location.parent().ok_or("Missing state parent directory")?;
    if create && !base.is_dir() {
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(base)?;
    }
    if !base.exists() {
        return Ok(None);
    }
    let parent = open_absolute(base, DIR)?;
    if parent.metadata()?.uid() != uid() || parent.metadata()?.mode() & 0o022 != 0 {
        return fail("State parent must be owned and protected from other writers");
    }
    match private_dir_at(&parent, OsStr::new("ruste"), create) {
        Ok(dir) => Ok(Some((location, dir))),
        Err(err)
            if !create
                && err.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) =>
        {
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

pub(crate) fn read_private(folder: &File, name: &str, limit: u64) -> Result<Option<Vec<u8>>> {
    let file = match beneath(folder, Path::new(name), READ) {
        Ok(file) => file,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let m = regular(&file)?;
    if m.uid() != uid() || m.mode() & 0o077 != 0 {
        return fail("RustE state file is not private");
    }
    Ok(Some(read_bounded(&file, limit)?))
}

pub(crate) fn new_file(folder: &File, name: &OsStr, bits: u32) -> Result<File> {
    Ok(File::from(at::openat(
        folder,
        name,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        mode(bits),
    )?))
}

pub(crate) fn write_private(folder: &File, name: &str, bytes: &[u8]) -> Result<()> {
    let staged = format!("stage-{}", unique()?);
    let result = (|| -> Result<()> {
        let mut file = new_file(folder, OsStr::new(&staged), 0o600)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        at::renameat(folder, staged.as_str(), folder, name)?;
        folder.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = at::unlinkat(folder, staged.as_str(), at::AtFlags::empty());
    }
    result
}

/// Temporary children in a trusted private directory. On Linux this path is
/// anchored to the already opened parent. Child processes receive separate FDs.
pub(crate) fn fd_path(file: &File) -> PathBuf {
    use std::os::fd::AsRawFd;
    PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

/// Release CLI text always stays inert on a terminal.
pub(crate) fn terminal_text(value: &str) -> String {
    value
        .chars()
        .flat_map(|ch| {
            let escape = (ch.is_control() && !matches!(ch, '\n' | '\t'))
                || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            if escape {
                ch.escape_default().collect::<Vec<_>>()
            } else {
                vec![ch]
            }
        })
        .collect()
}
