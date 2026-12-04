//! Linux workspace operations. Held directory descriptors anchor all publication.
//! The journal moves previous objects into a private directory before making a
//! replacement, so recovery can preserve both versions without overwriting.
use crate::{
    Result,
    authority::{Permission, Scope, ToolSpec},
    fail, platform as fsx, sha,
};
use rustix::fs::{self as at, RenameFlags};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Write},
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

const WORK: &str = ".ruste-work";
const TEXT: u64 = 64 * 1024;
const TREE_BYTES: u64 = 512 * 1024 * 1024;
const TREE_ENTRIES: usize = 16_384;
const MAX_CHANGES: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Node {
    id: String,
    content: String,
    directory: bool,
    mode: u32,
}
#[derive(Serialize, Deserialize)]
struct Change {
    path: PathBuf,
    parent: (u64, u64),
    prior: Option<Node>,
    next: Option<Node>,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Applying,
    Complete,
    Undoing,
    Reverted,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u32,
    status: Status,
    project: (u64, u64),
    changes: Vec<Change>,
}

pub(crate) struct Workspace {
    root: File,
    root_path: PathBuf,
    protected: Vec<PathBuf>,
}

fn always_protected(path: &Path) -> bool {
    path.iter().any(|part| {
        matches!(
            part.to_str(),
            Some(WORK | ".git" | ".env" | ".ssh" | ".aws")
        )
    })
}

fn relative(value: &str, allow_root: bool) -> Result<&Path> {
    if allow_root && (value.is_empty() || value == ".") {
        return Ok(Path::new(""));
    }
    if value.is_empty()
        || value.len() > 4096
        || value.chars().any(char::is_control)
        || value
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        || value.contains('\\')
    {
        return fail("Use a normalized relative workspace path");
    }
    let path = Path::new(value);
    if !path
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return fail("Use a relative workspace path");
    }
    Ok(path)
}

impl Workspace {
    pub(crate) fn new(root_path: PathBuf, root: File, protected: Vec<PathBuf>) -> Self {
        Self {
            root,
            root_path,
            protected,
        }
    }
    pub(crate) fn path(&self) -> &Path {
        &self.root_path
    }
    pub(crate) fn identity(&self) -> Result<(u64, u64)> {
        Ok(fsx::ident(&self.root.metadata()?))
    }

    fn protected(&self, path: &Path) -> bool {
        always_protected(path) || self.protected.iter().any(|entry| path.starts_with(entry))
    }

    fn validate_path(&self, path: &Path, mutating: bool) -> Result<()> {
        if self.protected(path)
            || mutating && self.protected.iter().any(|entry| entry.starts_with(path))
        {
            return fail("Path intersects protected workspace data");
        }
        Ok(())
    }

    pub(crate) fn checked_path<'a>(
        &self,
        value: &'a str,
        allow_root: bool,
        mutating: bool,
    ) -> Result<&'a Path> {
        let path = relative(value, allow_root)?;
        self.validate_path(path, mutating)?;
        Ok(path)
    }

    fn ensure_root(&self) -> Result<()> {
        let live = fsx::open_absolute(&self.root_path, fsx::DIR)?;
        if fsx::ident(&live.metadata()?) != self.identity()? {
            return fail("Approved workspace directory has changed");
        }
        Ok(())
    }

    fn lock(&self) -> Result<(File, File)> {
        self.ensure_root()?;
        let metadata = self.root.metadata()?;
        if metadata.uid() != fsx::uid() || metadata.mode() & 0o022 != 0 {
            return fail(
                "Staged operations require a user-owned project protected from other writers",
            );
        }
        let folder = fsx::private_dir_at(&self.root, OsStr::new(WORK), true)?;
        let file = match fsx::new_file(&folder, OsStr::new("lock"), 0o600) {
            Ok(file) => file,
            Err(error)
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::EXIST) =>
            {
                fsx::beneath(&folder, Path::new("lock"), fsx::READ)?
            }
            Err(error) => return Err(error),
        };
        fsx::regular(&file)?;
        file.try_lock()
            .map_err(|_| "Another RustE operation already holds the workspace lock")?;
        Ok((folder, file))
    }

    fn parent(&self, path: &Path) -> Result<(File, OsString)> {
        let name = path
            .file_name()
            .ok_or("A file name is required")?
            .to_owned();
        let parent = fsx::beneath(&self.root, path.parent().ok_or("Missing parent")?, fsx::DIR)?;
        Ok((parent, name))
    }

    pub(crate) fn read_file(&self, path: &str) -> Result<Value> {
        self.ensure_root()?;
        let path = self.checked_path(path, false, false)?;
        let file = fsx::beneath(&self.root, path, fsx::READ)?;
        let bytes = fsx::read_bounded(&file, TEXT)?;
        Ok(json!({"path":path,"sha256":sha(&bytes),"text":std::str::from_utf8(&bytes)?}))
    }

    pub(crate) fn list(&self, path: &str) -> Result<Value> {
        self.ensure_root()?;
        let path = self.checked_path(path, true, false)?;
        let folder = fsx::beneath(&self.root, path, fsx::DIR)?;
        let mut entries = Vec::new();
        let mut more = false;
        for name in fsx::folder_names(&folder)? {
            let Some(name) = name.to_str().filter(|name| relative(name, false).is_ok()) else {
                continue;
            };
            if self.protected(&path.join(name)) {
                continue;
            }
            let Ok(file) = fsx::beneath(&folder, Path::new(name), fsx::READ) else {
                continue;
            };
            let metadata = file.metadata()?;
            if !metadata.is_dir() && (!metadata.is_file() || metadata.nlink() != 1) {
                continue;
            }
            if entries.len() == 256 {
                more = true;
                break;
            }
            entries
                .push(json!({"name":name,"kind":if metadata.is_dir() {"directory"} else {"file"}}));
        }
        Ok(json!({"path":path,"entries":entries,"truncated":more}))
    }

    pub(crate) fn search(&self, path: &str, query: &str) -> Result<Value> {
        self.ensure_root()?;
        let path = self.checked_path(path, true, false)?;
        if query.is_empty() || query.len() > 256 || query.contains('\n') {
            return fail("Use a nonempty literal search of at most 256 bytes");
        }
        let mut pending = vec![path.to_owned()];
        let mut entries = Vec::new();
        let mut inspected = 0usize;
        while let Some(path) = pending.pop() {
            let folder = fsx::beneath(&self.root, &path, fsx::DIR)?;
            for name in fsx::folder_names(&folder)?.into_iter().rev() {
                inspected += 1;
                if inspected > 2048 || entries.len() >= 64 {
                    return Ok(json!({"matches":entries,"truncated":true}));
                }
                let Some(name) = name.to_str().filter(|name| relative(name, false).is_ok()) else {
                    continue;
                };
                let child = path.join(name);
                if self.protected(&child) {
                    continue;
                }
                let Ok(file) = fsx::beneath(&folder, Path::new(name), fsx::READ) else {
                    continue;
                };
                let metadata = file.metadata()?;
                if metadata.is_dir() {
                    pending.push(child);
                } else if metadata.is_file() && metadata.nlink() == 1 && metadata.len() <= TEXT {
                    let bytes = fsx::read_bounded(&file, TEXT)?;
                    if let Ok(text) = std::str::from_utf8(&bytes) {
                        for (index, line) in text
                            .lines()
                            .enumerate()
                            .filter(|(_, line)| line.contains(query))
                        {
                            if entries.len() >= 64 {
                                return Ok(json!({"matches":entries,"truncated":true}));
                            }
                            entries.push(json!({"path":child,"line":index+1,"text":line.chars().take(240).collect::<String>()}));
                        }
                    }
                }
            }
        }
        Ok(json!({"matches":entries,"truncated":false}))
    }

    pub(crate) fn write_text(
        &self,
        value: &str,
        text: &str,
        expected: Option<&str>,
    ) -> Result<Value> {
        let path = self.checked_path(value, false, true)?;
        if text.len() > TEXT as usize {
            return fail("Text exceeds the write limit");
        }
        let (work, _lock) = self.lock()?;
        self.require_clean(&work)?;
        let (parent, name) = self.parent(path)?;
        let previous = node_at(&parent, Path::new(&name))?;
        let permissions = match expected {
            Some(expected) => {
                let file = fsx::beneath(&parent, Path::new(&name), fsx::READ)?;
                let current = fsx::read_bounded(&file, TEXT)?;
                std::str::from_utf8(&current)?;
                if sha(&current) != expected {
                    return fail("Edit conflicts with newer file contents");
                }
                file.metadata()?.mode() & 0o777
            }
            None if previous.is_none() => 0o644,
            None => return fail("Create refuses an occupied path"),
        };
        if previous != node_at(&parent, Path::new(&name))? {
            return fail("Original changed during preflight");
        }
        let transaction = Txn::create(&work)?;
        let staged = transaction.next_file("0", text.as_bytes(), permissions)?;
        let record = Record {
            version: 1,
            status: Status::Applying,
            project: self.identity()?,
            changes: vec![Change {
                path: path.into(),
                parent: fsx::ident(&parent.metadata()?),
                prior: previous,
                next: Some(staged),
            }],
        };
        let change = self.commit(transaction, record)?;
        Ok(json!({"path":path,"sha256":sha(text.as_bytes()),"change_id":change}))
    }

    pub(crate) fn run_staged<T>(
        &self,
        writes: bool,
        run: impl FnOnce(&Path) -> Result<T>,
    ) -> Result<(T, Option<String>)> {
        let (work, _lock) = self.lock()?;
        self.require_clean(&work)?;
        let temporary = View::new(&work, &self.root_path.join(WORK))?;
        let initial = scan(
            &self.root,
            Some(&temporary.dir),
            |path| self.protected(path),
            false,
        )?;
        let output = run(&temporary.path)?;
        let final_view = scan(&temporary.dir, None, |_| false, true)?;
        if final_view.keys().any(|path| self.protected(path)) {
            return fail("Tool wrote into a protected workspace path");
        }
        let mut changes = Vec::new();
        self.diff(Path::new(""), &initial, &final_view, &mut changes)?;
        if changes.is_empty() {
            return Ok((output, None));
        }
        if !writes {
            return fail("Read-only tool changed its workspace view");
        }
        let transaction = Txn::create(&work)?;
        for (index, change) in changes.iter().enumerate() {
            if change.next.is_some() {
                let name = change
                    .path
                    .file_name()
                    .ok_or("Missing staged object name")?;
                let folder = fsx::beneath(
                    &temporary.dir,
                    change.path.parent().ok_or("Missing staged parent")?,
                    fsx::DIR,
                )?;
                rename(
                    &folder,
                    name,
                    &transaction.after,
                    OsStr::new(&index.to_string()),
                )?;
            }
        }
        let record = Record {
            version: 1,
            status: Status::Applying,
            project: self.identity()?,
            changes,
        };
        let id = self.commit(transaction, record)?;
        Ok((output, Some(id)))
    }

    fn diff(
        &self,
        parent: &Path,
        before: &Tree,
        after: &Tree,
        changes: &mut Vec<Change>,
    ) -> Result<()> {
        let mut children = std::collections::BTreeSet::new();
        for path in before.keys().chain(after.keys()) {
            if path.parent() == Some(parent) {
                children.insert(path);
            }
        }
        for path in children {
            let (prior, next) = (before.get(path), after.get(path));
            if prior.map(|node| &node.content) == next.map(|node| &node.content) {
                continue;
            }
            if prior.is_some_and(|node| node.directory) && next.is_some_and(|node| node.directory) {
                if prior.unwrap().mode != next.unwrap().mode {
                    return fail("Changing modes of existing directories is unsupported");
                }
                self.diff(path, before, after, changes)?;
                continue;
            }
            self.validate_path(path, true)?;
            let (folder, name) = self.parent(path)?;
            // Include objects omitted from the clone when validating a complete
            // directory removal. A protected or unsupported descendant blocks it.
            if node_at(&folder, Path::new(&name))?.as_ref() != prior {
                return fail("Workspace changed during tool execution or contains protected data");
            }
            if changes.len() >= MAX_CHANGES {
                return fail("Tool changed too many workspace paths in one call");
            }
            changes.push(Change {
                path: path.clone(),
                parent: fsx::ident(&folder.metadata()?),
                prior: prior.cloned(),
                next: next.cloned(),
            });
        }
        Ok(())
    }

    fn transaction_parent(&self, change: &Change) -> Result<(File, OsString)> {
        self.ensure_root()?;
        let text = change.path.to_str().ok_or("Invalid recorded path")?;
        self.validate_path(relative(text, false)?, true)?;
        let (folder, name) = self.parent(&change.path)?;
        if fsx::ident(&folder.metadata()?) != change.parent {
            return fail("Workspace parent changed; original held files retained");
        }
        Ok((folder, name))
    }

    fn commit(&self, transaction: Txn, mut record: Record) -> Result<String> {
        for (index, change) in record.changes.iter().enumerate() {
            let (parent, name) = self.transaction_parent(change)?;
            if node_at(&parent, Path::new(&name))? != change.prior
                || node_at(&transaction.after, Path::new(&index.to_string()))? != change.next
            {
                return fail("Workspace or staging changed before publication");
            }
        }
        transaction.save(&record)?;
        for (index, change) in record.changes.iter().enumerate() {
            let slot = index.to_string();
            let (parent, name) = self.transaction_parent(change)?;
            if scan_node(&parent, Path::new(&name), true)? != change.prior {
                return fail("Workspace changed during publication; run ruste recover");
            }
            if change.prior.is_some() {
                parent.sync_all()?;
                rename(&parent, &name, &transaction.before, OsStr::new(&slot))?;
                if node_at(&transaction.before, Path::new(&slot))? != change.prior {
                    // A concurrent editor replaced the object between check and
                    // rename. Try to put it back without replacing an occupant.
                    let _ = rename(&transaction.before, OsStr::new(&slot), &parent, &name);
                    return fail("Workspace changed during publication; run ruste recover");
                }
            }
            if change.next.is_some() {
                rename(&transaction.after, OsStr::new(&slot), &parent, &name)?;
            }
        }
        record.status = Status::Complete;
        transaction.save(&record)?;
        Ok(transaction.id)
    }

    fn records(&self, work: &File) -> Result<Vec<(String, Record)>> {
        let mut records = Vec::new();
        for name in fsx::folder_names(work)? {
            let Some(name) = name.to_str().filter(|name| valid_id(name)) else {
                continue;
            };
            let transaction = Txn::open(work, name)?;
            if let Some(record) = transaction.record()? {
                if record.project != self.identity()?
                    || record.version != 1
                    || record.changes.len() > MAX_CHANGES
                {
                    return fail("Workspace recovery journal does not match this project");
                }
                records.push((transaction.id, record));
            }
        }
        Ok(records)
    }

    pub(crate) fn check_clean(&self) -> Result<()> {
        if let Some(work) = self.work_existing()? {
            self.require_clean(&work)?;
        }
        Ok(())
    }

    fn work_existing(&self) -> Result<Option<File>> {
        self.ensure_root()?;
        match fsx::private_dir_at(&self.root, OsStr::new(WORK), false) {
            Ok(folder) => Ok(Some(folder)),
            Err(error)
                if error.downcast_ref::<rustix::io::Errno>() == Some(&rustix::io::Errno::NOENT) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    fn require_clean(&self, work: &File) -> Result<()> {
        if self
            .records(work)?
            .iter()
            .any(|(_, record)| matches!(record.status, Status::Applying | Status::Undoing))
        {
            return fail("Interrupted workspace transaction; run ruste recover before continuing");
        }
        Ok(())
    }

    pub(crate) fn undo(&self, id: &str) -> Result<()> {
        let (work, _lock) = self.lock()?;
        self.require_clean(&work)?;
        let transaction = Txn::open(&work, id)?;
        let mut record = transaction.record()?.ok_or("Unknown workspace change")?;
        if record.status != Status::Complete {
            return fail("Only completed workspace changes can be undone");
        }
        for (index, change) in record.changes.iter().enumerate() {
            let (parent, name) = self.transaction_parent(change)?;
            let slot = index.to_string();
            if node_at(&parent, Path::new(&name))? != change.next
                || node_at(&transaction.before, Path::new(&slot))? != change.prior
            {
                return fail("Undo conflicts with a newer edit; nothing changed");
            }
        }
        record.status = Status::Undoing;
        transaction.save(&record)?;
        self.rollback(&transaction, &mut record)
    }

    pub(crate) fn recover(&self) -> Result<usize> {
        if self.work_existing()?.is_none() {
            return Ok(0);
        }
        let (work, _lock) = self.lock()?;
        let mut count = 0;
        for (id, mut record) in self.records(&work)? {
            if matches!(record.status, Status::Applying | Status::Undoing) {
                self.rollback(&Txn::open(&work, &id)?, &mut record)?;
                count += 1;
            }
        }
        Ok(count)
    }

    fn rollback(&self, transaction: &Txn, record: &mut Record) -> Result<()> {
        for (index, change) in record.changes.iter().enumerate().rev() {
            let (parent, name) = self.transaction_parent(change)?;
            let slot = index.to_string();
            let live = node_at(&parent, Path::new(&name))?;
            let before = node_at(&transaction.before, Path::new(&slot))?;
            let after = node_at(&transaction.after, Path::new(&slot))?;
            if live == change.prior && before.is_none() && after == change.next {
                continue;
            }
            if before != change.prior {
                return fail("Recovery conflict; workspace and held originals preserved");
            }
            if change.next.is_some() && live == change.next && after.is_none() {
                rename(&parent, &name, &transaction.after, OsStr::new(&slot))?;
                if node_at(&transaction.after, Path::new(&slot))? != change.next {
                    let _ = rename(&transaction.after, OsStr::new(&slot), &parent, &name);
                    return fail("Recovery encountered a new edit; both versions preserved");
                }
            } else if live.is_some() || after != change.next {
                return fail("Recovery conflict; workspace and held originals preserved");
            }
            if change.prior.is_some() {
                rename(&transaction.before, OsStr::new(&slot), &parent, &name)?;
            }
        }
        record.status = Status::Reverted;
        transaction.save(record)
    }
}

type Tree = BTreeMap<PathBuf, Node>;
struct Scanner<'a, F> {
    result: Tree,
    bytes: u64,
    skip: F,
    sync: bool,
    root: &'a File,
}

fn scan(
    root: &File,
    copy: Option<&File>,
    skip: impl Fn(&Path) -> bool,
    sync: bool,
) -> Result<Tree> {
    let mut scan = Scanner {
        result: BTreeMap::new(),
        bytes: 0,
        skip,
        sync,
        root,
    };
    scan.directory(root, Path::new(""), copy, 0)?;
    Ok(scan.result)
}
impl<F: Fn(&Path) -> bool> Scanner<'_, F> {
    fn directory(
        &mut self,
        file: &File,
        path: &Path,
        copy: Option<&File>,
        depth: usize,
    ) -> Result<Vec<(String, Node)>> {
        if depth > 32 {
            return fail("Workspace exceeds directory depth limit");
        }
        let initial = file.metadata()?;
        let mut children = Vec::new();
        for name in fsx::folder_names(file)? {
            let child = path.join(&name);
            if (self.skip)(&child) {
                continue;
            }
            let text = name
                .to_str()
                .ok_or("Staged workspaces require UTF-8 paths")?;
            relative(text, false)?;
            if self.result.len() + children.len() >= TREE_ENTRIES {
                return fail("Workspace exceeds its item limit");
            }
            // Resolve each complete path from the root, even while enumerating.
            let opened = fsx::beneath(self.root, &child, fsx::READ)?;
            let node = self.item(&opened, &child, copy, depth + 1)?;
            children.push((text.into(), node.clone()));
            self.result.insert(child, node);
        }
        if fsx::snapshot(&initial) != fsx::snapshot(&file.metadata()?) {
            return fail("Directory changed during validation");
        }
        if self.sync {
            file.sync_all()?;
        }
        if let Some(copy) = copy {
            copy.sync_all()?;
        }
        Ok(children)
    }

    fn item(
        &mut self,
        file: &File,
        path: &Path,
        copy: Option<&File>,
        depth: usize,
    ) -> Result<Node> {
        if depth > 32 {
            return fail("Workspace exceeds directory depth limit");
        }
        let metadata = file.metadata()?;
        let mode = metadata.mode() & 0o777;
        if metadata.uid() != fsx::uid()
            || metadata.mode() & 0o7000 != 0
            || at::flistxattr_query(file).unwrap_or(1) != 0
        {
            return fail(
                "Workspace changes require owned objects with ordinary permissions and no extended attributes",
            );
        }
        let name = path.file_name().ok_or("Missing workspace item name")?;
        let (content, ids) = if metadata.is_dir() {
            let target = if let Some(parent) = copy {
                fsx::mkdir(parent, name, 0o700)?;
                Some(fsx::beneath(parent, Path::new(name), fsx::DIR)?)
            } else {
                None
            };
            let children = self.directory(file, path, target.as_ref(), depth)?;
            if let Some(target) = target {
                at::fchmod(&target, fsx::mode(mode))?;
                target.sync_all()?;
            }
            let content = sha(&serde_json::to_vec(
                &children
                    .iter()
                    .map(|(name, node)| (name, &node.content))
                    .collect::<Vec<_>>(),
            )?);
            let ids = sha(&serde_json::to_vec(
                &children
                    .iter()
                    .map(|(name, node)| (name, &node.id))
                    .collect::<Vec<_>>(),
            )?);
            (content, ids)
        } else {
            fsx::regular(file)?;
            self.bytes = self
                .bytes
                .checked_add(metadata.len())
                .ok_or("Workspace byte limit")?;
            if self.bytes > TREE_BYTES {
                return fail("Workspace exceeds the staged byte limit");
            }
            // Copy before hashing: hashing consumes the source descriptor offset.
            if let Some(parent) = copy {
                let mut target = fsx::new_file(parent, name, 0o600)?;
                if at::ioctl_ficlone(&target, file).is_err() {
                    let free = at::fstatvfs(parent)?;
                    if free.f_bavail.saturating_mul(free.f_frsize) < metadata.len() {
                        return fail("Insufficient space to stage this workspace file");
                    }
                    let copied =
                        io::copy(&mut io::Read::take(file, metadata.len() + 1), &mut target)?;
                    if copied != metadata.len() {
                        return fail("Workspace source changed while copying");
                    }
                }
                at::fchmod(&target, fsx::mode(mode))?;
                target.sync_all()?;
            }
            let reader = fsx::beneath(self.root, path, fsx::READ)?;
            if fsx::snapshot(&reader.metadata()?) != fsx::snapshot(&metadata) {
                return fail("Workspace source changed while copying");
            }
            let content = fsx::digest_file(&reader, TREE_BYTES)?;
            if self.sync {
                reader.sync_all()?;
            }
            (content, String::new())
        };
        if fsx::snapshot(&file.metadata()?) != fsx::snapshot(&metadata) {
            return fail("Workspace item changed during validation");
        }
        let identity = (
            fsx::ident(&metadata),
            metadata.mode(),
            metadata.uid(),
            metadata.gid(),
            metadata.mtime(),
            metadata.mtime_nsec(),
        );
        Ok(Node {
            id: sha(&serde_json::to_vec(&(identity, &content, ids))?),
            content: sha(&serde_json::to_vec(&(metadata.is_dir(), mode, content))?),
            directory: metadata.is_dir(),
            mode,
        })
    }
}
fn node_at(folder: &File, path: &Path) -> Result<Option<Node>> {
    scan_node(folder, path, false)
}

fn scan_node(folder: &File, path: &Path, sync: bool) -> Result<Option<Node>> {
    let Some(file) = (match fsx::beneath(folder, path, fsx::READ) {
        Ok(file) => Some(file),
        Err(rustix::io::Errno::NOENT) => None,
        Err(error) => return Err(error.into()),
    }) else {
        return Ok(None);
    };
    if path.components().count() != 1 {
        return fail("Invalid held object name");
    }
    let mut scanner = Scanner {
        result: BTreeMap::new(),
        bytes: 0,
        skip: |_: &Path| false,
        sync,
        root: folder,
    };
    Ok(Some(scanner.item(&file, path, None, 0)?))
}

fn rename(from: &File, name: &OsStr, to: &File, next: &OsStr) -> Result<()> {
    at::renameat_with(from, name, to, next, RenameFlags::NOREPLACE)?;
    from.sync_all()?;
    to.sync_all()?;
    Ok(())
}

struct View {
    dir: File,
    path: PathBuf,
}
impl View {
    fn new(parent: &File, published_parent: &Path) -> Result<Self> {
        let name = format!("view-{}", fsx::unique()?);
        fsx::mkdir(parent, OsStr::new(&name), 0o700)?;
        let dir = fsx::private_dir_at(parent, OsStr::new(&name), false)?;
        let path = published_parent.join(name);
        Ok(Self { dir, path })
    }
}
impl Drop for View {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

struct Txn {
    id: String,
    dir: File,
    before: File,
    after: File,
}
impl Txn {
    fn create(work: &File) -> Result<Self> {
        let id = fsx::unique()?;
        let preparation = format!("prepare-{id}");
        fsx::mkdir(work, OsStr::new(&preparation), 0o700)?;
        let dir = fsx::private_dir_at(work, OsStr::new(&preparation), false)?;
        fsx::mkdir(&dir, OsStr::new("before"), 0o700)?;
        fsx::mkdir(&dir, OsStr::new("after"), 0o700)?;
        rename(work, OsStr::new(&preparation), work, OsStr::new(&id))?;
        Self::open(work, &id)
    }
    fn open(work: &File, id: &str) -> Result<Self> {
        if !valid_id(id) {
            return fail("Invalid workspace change ID");
        }
        let dir = fsx::private_dir_at(work, OsStr::new(id), false)?;
        let before = fsx::private_dir_at(&dir, OsStr::new("before"), false)?;
        let after = fsx::private_dir_at(&dir, OsStr::new("after"), false)?;
        Ok(Self {
            id: id.into(),
            dir,
            before,
            after,
        })
    }
    fn next_file(&self, name: &str, bytes: &[u8], mode: u32) -> Result<Node> {
        let mut file = fsx::new_file(&self.after, OsStr::new(name), 0o600)?;
        file.write_all(bytes)?;
        at::fchmod(&file, fsx::mode(mode))?;
        file.sync_all()?;
        self.after.sync_all()?;
        node_at(&self.after, Path::new(name))?.ok_or_else(|| "Staged file disappeared".into())
    }
    fn record(&self) -> Result<Option<Record>> {
        fsx::read_private(&self.dir, "record.json", 2 * 1024 * 1024)?
            .map(|bytes| serde_json::from_slice(&bytes).map_err(Into::into))
            .transpose()
    }
    fn save(&self, record: &Record) -> Result<()> {
        fsx::write_private(&self.dir, "record.json", &serde_json::to_vec(record)?)
    }
}

pub(crate) fn builtin(name: &str, project: &Path, grants: Vec<String>) -> Result<ToolSpec> {
    let path = json!({"type":"string","maxLength":4096});
    let (description, writes, fields, required) = match name {
        "list_files" => (
            "List project entries under a relative directory",
            false,
            json!({"path":path}),
            vec![],
        ),
        "read_file" => (
            "Read one UTF-8 project file and its SHA-256, or an explicitly granted file by grant name",
            false,
            json!({"path":path}),
            vec!["path"],
        ),
        "search_files" => (
            "Find a literal string in bounded UTF-8 project files",
            false,
            json!({"path":path,"query":{"type":"string","maxLength":256}}),
            vec!["query"],
        ),
        "create_file" => (
            "Create a UTF-8 file at an unoccupied project path with an existing parent",
            true,
            json!({"path":path,"text":{"type":"string","maxLength":65536}}),
            vec!["path", "text"],
        ),
        "edit_file" => (
            "Replace UTF-8 project file contents when they match the given SHA-256 digest",
            true,
            json!({"path":path,"text":{"type":"string","maxLength":65536},"expected_sha256":{"type":"string","maxLength":64}}),
            vec!["path", "text", "expected_sha256"],
        ),
        _ => return fail("Unknown built-in tool"),
    };
    let scope = if grants.is_empty() {
        Scope::Project
    } else {
        Scope::Global
    };
    let mut resources = vec![project.display().to_string()];
    resources.extend(grants);
    Ok(ToolSpec {
        name: name.into(),
        description: description.into(),
        schema: json!({"type":"object","properties":fields,"required":required,"additionalProperties":false}),
        permission: Permission {
            scope,
            writes,
            direct_network: false,
            purpose: description.into(),
            resources,
            expected_destinations: vec![],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

    struct Project(PathBuf);

    impl Project {
        fn new() -> Result<Self> {
            let path = std::env::temp_dir().join(format!("ruste-workspace-{}", fsx::unique()?));
            fs::DirBuilder::new().mode(0o700).create(&path)?;
            Ok(Self(path))
        }

        fn workspace(&self) -> Result<Workspace> {
            Ok(Workspace::new(
                self.0.clone(),
                fsx::open_absolute(&self.0, fsx::DIR)?,
                vec!["config.toml".into()],
            ))
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn edit_undo_restores_original_inode_and_refuses_conflicts() -> Result<()> {
        let project = Project::new()?;
        let ws = project.workspace()?;
        let target = project.0.join("note");
        fs::write(&target, "original")?;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640))?;
        let original = fs::metadata(&target)?;
        assert!(
            ws.write_text("note", "create on occupied path", None)
                .is_err()
        );
        assert!(
            ws.write_text("note", "stale", Some(&sha(b"unrelated")))
                .is_err()
        );
        let change = ws.write_text("note", "edited", Some(&sha(b"original")))?;
        assert_ne!(fs::metadata(&target)?.ino(), original.ino());
        ws.undo(change["change_id"].as_str().unwrap())?;
        let restored = fs::metadata(&target)?;
        assert_eq!(fs::read_to_string(&target)?, "original");
        assert_eq!(restored.ino(), original.ino());
        assert_eq!(restored.mode(), original.mode());
        assert_eq!(restored.modified()?, original.modified()?);

        let change = ws.write_text("note", "edited", Some(&sha(b"original")))?;
        fs::write(&target, "newer")?;
        assert!(ws.undo(change["change_id"].as_str().unwrap()).is_err());
        assert_eq!(fs::read_to_string(&target)?, "newer");
        Ok(())
    }

    #[test]
    fn staged_changes_hide_controls_and_hold_removed_objects() -> Result<()> {
        let project = Project::new()?;
        let ws = project.workspace()?;
        fs::write(project.0.join("config.toml"), "private controls")?;
        fs::create_dir(project.0.join("old"))?;
        fs::write(project.0.join("old/note"), "original")?;
        let original = fs::metadata(project.0.join("old/note"))?.ino();
        let (_, id) = ws.run_staged(true, |view| {
            assert!(!view.join("config.toml").exists());
            fs::rename(view.join("old"), view.join("new"))?;
            Ok(())
        })?;
        assert_eq!(fs::read_to_string(project.0.join("new/note"))?, "original");
        assert!(!project.0.join("old").exists());
        ws.undo(id.as_deref().ok_or("No staged change was recorded")?)?;
        assert_eq!(fs::metadata(project.0.join("old/note"))?.ino(), original);
        assert!(!project.0.join("new").exists());

        assert!(
            ws.run_staged(true, |view| {
                fs::write(view.join("config.toml"), "unsafe replacement")?;
                Ok(())
            })
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(project.0.join("config.toml"))?,
            "private controls"
        );
        Ok(())
    }

    #[test]
    fn symlinks_and_hard_links_are_outside_write_authority() -> Result<()> {
        let project = Project::new()?;
        let ws = project.workspace()?;
        fs::write(project.0.join("original"), "bytes")?;
        fs::hard_link(project.0.join("original"), project.0.join("hard"))?;
        std::os::unix::fs::symlink(project.0.join("original"), project.0.join("link"))?;
        for path in ["hard", "link"] {
            assert!(ws.read_file(path).is_err());
            assert!(
                ws.write_text(path, "unsafe replacement", Some(&sha(b"bytes")))
                    .is_err()
            );
        }
        assert!(ws.run_staged(true, |_| Ok(())).is_err());
        assert_eq!(fs::read_to_string(project.0.join("original"))?, "bytes");
        Ok(())
    }

    #[test]
    fn recovery_restores_an_original_held_before_interruption() -> Result<()> {
        let project = Project::new()?;
        let ws = project.workspace()?;
        let path = Path::new("note");
        fs::write(project.0.join(path), "original")?;
        let original = fs::metadata(project.0.join(path))?.ino();
        {
            let (work, _lock) = ws.lock()?;
            let (parent, name) = ws.parent(path)?;
            let transaction = Txn::create(&work)?;
            let record = Record {
                version: 1,
                project: ws.identity()?,
                status: Status::Applying,
                changes: vec![Change {
                    path: path.into(),
                    parent: fsx::ident(&parent.metadata()?),
                    prior: node_at(&parent, path)?,
                    next: Some(transaction.next_file("0", b"staged", 0o644)?),
                }],
            };
            transaction.save(&record)?;
            rename(&parent, &name, &transaction.before, OsStr::new("0"))?;
        }
        assert!(ws.check_clean().is_err());
        assert!(!project.0.join("note").exists());
        assert_eq!(ws.recover()?, 1);
        assert_eq!(fs::read_to_string(project.0.join(path))?, "original");
        assert_eq!(fs::metadata(project.0.join(path))?.ino(), original);
        assert_eq!(ws.recover()?, 0);
        ws.check_clean()
    }
}
