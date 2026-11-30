//! Optional Unix file journal. The caller owns the storage directory and the
//! application policy; neither paths nor recovery choices come from a model.
//! Checksummed, chained frames retain the original events across branches.
use crate::{
    Result,
    chat::ToolCall,
    fail,
    harness::{ContextMessage, Event, Journal, Prompts, validate_definitions},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, Read, Write},
    ops::{Deref, DerefMut},
    os::unix::ffi::OsStrExt,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
mod state;
use state::State;

const MAGIC_V1: &[u8; 8] = b"LACJ\0\x01\r\n";
const MAGIC: &[u8; 8] = b"LACJ\0\x02\r\n";
const COMMIT: &[u8; 8] = b"COMMIT1\n";
const MAX_FRAME: u64 = 16 * 1024 * 1024;
const MAX_FILE: u64 = 128 * 1024 * 1024;
const MAX_RECORDS: u64 = 100_000;
const ZERO: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Public configuration, not credentials. `application` must namespace the
/// executor's actual authority as well as its application/policy version.
/// Opening requires the expected binding; disk data cannot select a policy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub application: String,
    pub identity: Value,
    pub system_prompt: String,
    pub summary_prompt: String,
    pub tools: Vec<Value>,
}
impl Binding {
    fn validate(&self) -> Result<()> {
        if self.application.trim().is_empty()
            || self.application.len() > 4096
            || self.system_prompt.trim().is_empty()
            || self.system_prompt.len() > 1024 * 1024
            || self.summary_prompt.trim().is_empty()
            || self.summary_prompt.len() > 1024 * 1024
            || serde_json::to_vec(&self.identity)?.len() > 65536
        {
            return fail("Invalid journal binding limits");
        }
        validate_definitions(&self.tools)?;
        if serde_json::to_vec(self)?.len() as u64 > MAX_FRAME / 2 {
            return fail("Journal binding is too large");
        }
        Ok(())
    }
    pub fn prompts(&self) -> Prompts<'_> {
        Prompts {
            system: &self.system_prompt,
            summary: &self.summary_prompt,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub parent: Option<String>,
    pub at_ns: u64,
    pub event: Event,
}

#[derive(Debug, Clone)]
pub struct Pending {
    pub intent: String,
    pub call: ToolCall,
    /// Started on the selected branch.
    pub started: bool,
    /// Also accounts for an execution start on another retained branch of the
    /// same original intent. Branch selection never erases execution history.
    pub may_have_completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    RejectIncompleteTail,
    /// Explicit application choice. Only an incomplete final frame following
    /// a verified header/prefix can be discarded. Checksum, framing, ordering
    /// and semantic mismatches are refused without repair.
    DiscardIncompleteTail,
}

#[derive(Debug, Clone, Default)]
pub struct RecoveryReport {
    pub discarded_bytes: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Record {
    Upgrade {
        version: u32,
    },
    Header {
        binding: Binding,
        nonce: [u8; 32],
    },
    Event {
        parent: Option<String>,
        at_ns: u64,
        event: Event,
    },
    Branch {
        leaf: String,
    },
    Name {
        name: Option<String>,
    },
}
impl Record {
    fn requires_v2(&self) -> bool {
        matches!(
            self,
            Self::Event {
                event: Event::ReplyFailed { .. },
                ..
            }
        )
    }
}
#[derive(Serialize)]
struct FrameView<'a> {
    sequence: u64,
    previous: &'a str,
    record: &'a Record,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    sequence: u64,
    previous: String,
    record: Record,
}
enum ReadFrame {
    End,
    Incomplete,
    Committed(Box<Frame>, String, u64),
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn encoded(frame: &impl Serialize) -> Result<(Vec<u8>, String)> {
    let payload = serde_json::to_vec(frame)?;
    if payload.is_empty() || payload.len() as u64 > MAX_FRAME {
        return fail("Journal frame exceeds its byte bound");
    }
    let checksum = Sha256::digest(&payload);
    let length = (payload.len() as u64).to_be_bytes();
    let mut output = Vec::with_capacity(payload.len() + 80);
    output.extend_from_slice(&length);
    output.extend_from_slice(&Sha256::digest(length));
    output.extend_from_slice(&payload);
    output.extend_from_slice(&checksum);
    output.extend_from_slice(COMMIT);
    Ok((output, hex(&checksum)))
}
fn exact(reader: &mut impl Read, bytes: &mut [u8]) -> Result<bool> {
    match reader.read_exact(bytes) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(false),
        Err(error) => Err(error.into()),
    }
}
fn read_frame(reader: &mut impl Read) -> Result<ReadFrame> {
    let mut length = [0; 8];
    if !exact(reader, &mut length[..1])? {
        return Ok(ReadFrame::End);
    }
    if !exact(reader, &mut length[1..])? {
        return Ok(ReadFrame::Incomplete);
    }
    let mut length_checksum = [0; 32];
    if !exact(reader, &mut length_checksum)? {
        return Ok(ReadFrame::Incomplete);
    }
    if Sha256::digest(length)[..] != length_checksum[..] {
        return fail("Journal frame-length checksum mismatch; original file retained");
    }
    let length = u64::from_be_bytes(length);
    if length == 0 || length > MAX_FRAME {
        return fail("Invalid journal frame length; original file retained");
    }
    let mut payload = vec![0; usize::try_from(length)?];
    if !exact(reader, &mut payload)? {
        return Ok(ReadFrame::Incomplete);
    }
    let mut checksum = [0; 32];
    if !exact(reader, &mut checksum)? {
        return Ok(ReadFrame::Incomplete);
    }
    if Sha256::digest(&payload)[..] != checksum[..] {
        return fail("Journal checksum mismatch; original file retained");
    }
    let mut commit = [0; 8];
    if !exact(reader, &mut commit)? {
        return Ok(ReadFrame::Incomplete);
    }
    if &commit != COMMIT {
        return fail("Invalid journal commit marker; original file retained");
    }
    let frame = serde_json::from_value(crate::strict_json::parse(&payload)?)?;
    Ok(ReadFrame::Committed(frame, hex(&checksum), length + 80))
}

struct LockedFile(File);
impl Deref for LockedFile {
    type Target = File;
    fn deref(&self) -> &File {
        &self.0
    }
}
impl DerefMut for LockedFile {
    fn deref_mut(&mut self) -> &mut File {
        &mut self.0
    }
}
impl Drop for LockedFile {
    fn drop(&mut self) {
        // Also runs when opening fails, before FileJournal exists. Closing only
        // our descriptor can leave an inherited open description holding flock.
        let _ = self.0.unlock();
    }
}
/// A single-writer journal for the core's native events. App-specific imports,
/// tool argument/reference policy and filesystem authority remain application
/// responsibilities. This implementation has no executor or provider client.
pub struct FileJournal {
    file: LockedFile,
    path: PathBuf,
    device: u64,
    inode: u64,
    state: State,
    bytes: u64,
    sequence: u64,
    tip: String,
    poisoned: bool,
    recovery: RecoveryReport,
}
impl FileJournal {
    fn path(path: &Path) -> Result<PathBuf> {
        let last = path
            .as_os_str()
            .as_bytes()
            .rsplit(|b| *b == b'/')
            .next()
            .unwrap_or_default();
        if last.is_empty() || last == b"." || last == b".." {
            return fail("Journal path must end in a normal file name");
        }
        let name = path.file_name().ok_or("Journal needs a file name")?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Ok(parent.canonicalize()?.join(name))
    }
    fn checked_file(path: &Path, file: &File) -> Result<(u64, u64)> {
        let named = fs::symlink_metadata(path)?;
        let opened = file.metadata()?;
        if !named.is_file()
            || !opened.is_file()
            || opened.nlink() != 1
            || opened.mode() & 0o077 != 0
            || named.dev() != opened.dev()
            || named.ino() != opened.ino()
        {
            return fail(
                "Journal must be a private, regular, single-link file at its original path",
            );
        }
        Ok((opened.dev(), opened.ino()))
    }
    fn claim(file: File) -> Result<LockedFile> {
        file.try_lock()
            .map_err(|_| "Journal is already open by another writer")?;
        Ok(LockedFile(file))
    }

    /// Atomically refuse an existing destination, including a symbolic link.
    /// The parent directory must already exist and be owned/trusted by the app.
    pub fn create(path: &Path, binding: &Binding) -> Result<Self> {
        binding.validate()?;
        let path = Self::path(path)?;
        let mut nonce = [0; 32];
        File::open("/dev/urandom")?.read_exact(&mut nonce)?;
        let frame = Frame {
            sequence: 0,
            previous: ZERO.into(),
            record: Record::Header {
                binding: binding.clone(),
                nonce,
            },
        };
        let (bytes, tip) = encoded(&frame)?;
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        let mut file = Self::claim(file)?;
        let (device, inode) = Self::checked_file(&path, &file)?;
        file.write_all(MAGIC)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        File::open(path.parent().ok_or("Missing journal parent")?)?.sync_all()?;
        Ok(Self {
            file,
            path,
            device,
            inode,
            state: State::new(binding.clone(), tip.clone(), 2),
            bytes: MAGIC.len() as u64 + bytes.len() as u64,
            sequence: 1,
            tip,
            poisoned: false,
            recovery: RecoveryReport::default(),
        })
    }
    pub fn open(path: &Path, binding: &Binding) -> Result<Self> {
        Self::open_with_recovery(path, binding, Recovery::RejectIncompleteTail)
    }
    pub fn open_with_recovery(path: &Path, binding: &Binding, recovery: Recovery) -> Result<Self> {
        binding.validate()?;
        let path = Self::path(path)?;
        if !fs::symlink_metadata(&path)?.is_file() {
            return fail("Journal must be a regular file, not a link or device");
        }
        // No create/truncate flag: opening an absent or damaged journal cannot
        // silently replace it. Path/descriptor checks precede any data write.
        let file = OpenOptions::new().read(true).append(true).open(&path)?;
        let file = Self::claim(file)?;
        let (device, inode) = Self::checked_file(&path, &file)?;
        let original_length = file.metadata()?.len();
        if original_length > MAX_FILE {
            return fail("Journal exceeds its file byte bound");
        }
        let mut reader = BufReader::new(&*file);
        let mut magic = [0; 8];
        if !exact(&mut reader, &mut magic)? || (&magic != MAGIC && &magic != MAGIC_V1) {
            return fail("Invalid journal header; original file retained");
        }
        let ReadFrame::Committed(header, session, header_bytes) = read_frame(&mut reader)? else {
            return fail("Incomplete journal header; original file retained");
        };
        if header.sequence != 0 || header.previous != ZERO {
            return fail("Invalid journal header sequence");
        }
        let Record::Header { binding: saved, .. } = header.record else {
            return fail("Journal does not start with a header");
        };
        if &saved != binding {
            return fail("Journal application/model/prompt/tool binding differs");
        }
        let mut state = State::new(
            saved,
            session.clone(),
            if &magic == MAGIC_V1 { 1 } else { 2 },
        );
        let mut bytes = 8 + header_bytes;
        let mut sequence = 1;
        let mut tip = session;
        let incomplete = loop {
            match read_frame(&mut reader)? {
                ReadFrame::End => break false,
                ReadFrame::Incomplete => break true,
                ReadFrame::Committed(frame, id, size) => {
                    if sequence >= MAX_RECORDS
                        || frame.sequence != sequence
                        || frame.previous != tip
                    {
                        return fail(
                            "Invalid or excessive journal sequence; original file retained",
                        );
                    }
                    if state.format == 1 && frame.record.requires_v2() {
                        return fail(
                            "Failed reply requires journal format 2; original file retained",
                        );
                    }
                    state.validate(&frame.record)?;
                    state.validate_id(&id)?;
                    state.apply(id.clone(), frame.record)?;
                    bytes = bytes.checked_add(size).ok_or("Journal length overflow")?;
                    sequence += 1;
                    tip = id;
                }
            }
        };
        drop(reader);
        if file.metadata()?.len() != original_length
            || Self::checked_file(&path, &file)? != (device, inode)
        {
            return fail("Journal changed while opening; original file retained");
        }
        let discarded_bytes = if incomplete {
            if recovery != Recovery::DiscardIncompleteTail {
                return fail("Incomplete journal tail; explicit recovery is required");
            }
            file.set_len(bytes)?;
            file.sync_all()?;
            original_length
                .checked_sub(bytes)
                .ok_or("Invalid journal tail offset")?
        } else {
            0
        };
        Ok(Self {
            file,
            path,
            device,
            inode,
            state,
            bytes,
            sequence,
            tip,
            poisoned: false,
            recovery: RecoveryReport { discarded_bytes },
        })
    }
    fn write(&mut self, record: Record) -> Result<()> {
        if self.poisoned {
            return fail("Journal commit is uncertain; reopen before further writes");
        }
        if self.state.format == 1 && record.requires_v2() {
            return fail("Failed reply requires journal format 2");
        }
        self.state.validate(&record)?;
        if self.sequence >= MAX_RECORDS {
            return fail("Journal record bound reached");
        }
        let frame = Frame {
            sequence: self.sequence,
            previous: self.tip.clone(),
            record,
        };
        let (bytes, id) = encoded(&frame)?;
        self.state.validate_id(&id)?;
        let next = self
            .bytes
            .checked_add(bytes.len() as u64)
            .ok_or("Journal length overflow")?;
        if next > MAX_FILE {
            return fail("Journal file byte bound reached");
        }
        self.poisoned = true;
        if Self::checked_file(&self.path, &self.file)? != (self.device, self.inode)
            || self.file.metadata()?.len() != self.bytes
        {
            return fail("Journal identity or length changed; reopen before further writes");
        }
        self.file.write_all(&bytes)?;
        self.file.sync_all()?;
        if self.file.metadata()?.len() != next
            || Self::checked_file(&self.path, &self.file)? != (self.device, self.inode)
        {
            return fail("Journal changed during commit; reopen before further writes");
        }
        self.state.apply(id.clone(), frame.record)?;
        self.bytes = next;
        self.sequence += 1;
        self.tip = id;
        self.poisoned = false;
        Ok(())
    }
    pub fn binding(&self) -> &Binding {
        &self.state.binding
    }
    pub fn format_version(&self) -> u32 {
        self.state.format
    }
    pub fn session_id(&self) -> &str {
        &self.state.session
    }
    pub fn leaf(&self) -> Option<&str> {
        self.state.leaf.as_deref()
    }
    pub fn name(&self) -> Option<&str> {
        self.state.name.as_deref()
    }
    pub fn recovery(&self) -> &RecoveryReport {
        &self.recovery
    }
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.state
            .order
            .iter()
            .filter_map(|id| self.state.entries.get(id))
    }
    pub fn pending(&self) -> Result<Vec<Pending>> {
        if self.poisoned {
            return fail("Journal commit is uncertain; reopen before using pending state");
        }
        self.state.pending()
    }
    pub fn branch(&mut self, leaf: &str) -> Result<()> {
        self.write(Record::Branch { leaf: leaf.into() })
    }
    /// Trusted UI metadata, outside model context. The UI owns normalization.
    pub fn set_name(&mut self, name: Option<&str>) -> Result<()> {
        self.write(Record::Name {
            name: name.map(str::to_owned),
        })
    }
}
impl Journal for FileJournal {
    fn identity(&self) -> &Value {
        &self.state.binding.identity
    }
    fn context(&self) -> Result<Vec<ContextMessage>> {
        if self.poisoned {
            return fail("Journal commit is uncertain; reopen before using model context");
        }
        self.state.context()
    }
    fn tool_definitions(&self) -> Result<Vec<Value>> {
        Ok(self.state.binding.tools.clone())
    }
    fn resolve_tool_call(&self, call: &ToolCall) -> Result<ToolCall> {
        crate::harness::validate_call(&self.state.binding.tools, call)?;
        Ok(call.clone())
    }
    fn append(&mut self, event: Event) -> Result<()> {
        let at_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_nanos()
            .try_into()?;
        let record = Record::Event {
            parent: self.state.leaf.clone(),
            at_ns,
            event,
        };
        if self.state.format == 1 && record.requires_v2() {
            // Check the real event before publishing an irreversible barrier.
            self.state.validate(&record)?;
            if self
                .sequence
                .checked_add(1)
                .is_none_or(|sequence| sequence >= MAX_RECORDS)
            {
                return fail("Journal record bound reached before format upgrade");
            }
            let upgrade = Record::Upgrade { version: 2 };
            let (barrier, tip) = encoded(&FrameView {
                sequence: self.sequence,
                previous: &self.tip,
                record: &upgrade,
            })?;
            let event_size = encoded(&FrameView {
                sequence: self.sequence + 1,
                previous: &tip,
                record: &record,
            })?
            .0
            .len() as u64;
            if self
                .bytes
                .checked_add(barrier.len() as u64)
                .and_then(|bytes| bytes.checked_add(event_size))
                .is_none_or(|bytes| bytes > MAX_FILE)
            {
                return fail("Journal file byte bound reached before format upgrade");
            }
            // This committed unknown tag makes old writers refuse the file;
            // every original byte, checksum, session and entry ID stays intact.
            self.write(Record::Upgrade { version: 2 })?;
        }
        self.write(record)
    }
    fn recover_pending(&mut self) -> Result<()> {
        for pending in self.pending()? {
            let reason = if pending.may_have_completed {
                "Interrupted tool may have completed; inspect its saved result before another action"
            } else {
                "Interrupted tool was not executed"
            };
            self.append(Event::ToolResult { call_id: pending.call.id, name: pending.call.name,
                result: serde_json::json!({"error":reason,"interrupted":true,"may_have_completed":pending.may_have_completed}), is_error: true })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_open_releases_writer_claim_even_with_an_inherited_open_description() {
        let path = std::env::temp_dir().join(format!("local-agent-lock-{}", std::process::id()));
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .unwrap();
        let mut inherited = None;
        let result = (|| -> Result<()> {
            let claimed = FileJournal::claim(file)?;
            // try_clone shares the open description, as an inherited descriptor
            // does. It deliberately outlives the failing open operation.
            inherited = Some(claimed.try_clone()?);
            fail("injected error after claiming writer lock")
        })();
        assert!(result.is_err());
        let another = OpenOptions::new()
            .read(true)
            .append(true)
            .open(&path)
            .unwrap();
        let writer = FileJournal::claim(another).unwrap();
        drop(writer);
        drop(inherited);
        fs::remove_file(path).unwrap();
    }
}
