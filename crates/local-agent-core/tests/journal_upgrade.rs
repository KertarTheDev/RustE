#![cfg(all(unix, feature = "file-journal"))]
//! Interrupted append-only upgrades retain the last committed format and prefix.
use local_agent_core::{
    chat::{ReplyFailure, ReplyFailureKind},
    file_journal::{Binding, FileJournal, Recovery},
    harness::{Event, Journal, ReplyPurpose},
};
use serde_json::Value;
use std::{
    fs,
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "journal-upgrade-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        Self(root)
    }
    fn path(&self) -> PathBuf {
        self.0.join("session.journal")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn binding() -> Binding {
    let metadata: Value =
        serde_json::from_str(include_str!("fixtures/failure-baseline-v1.json")).unwrap();
    serde_json::from_value(metadata["binding"].clone()).unwrap()
}

fn failure() -> Event {
    Event::ReplyFailed {
        purpose: ReplyPurpose::Assistant,
        attempt: 1,
        reason: "interrupted current response".into(),
        failure: ReplyFailure {
            kind: ReplyFailureKind::Transient,
            partial: None,
        },
    }
}

// Locate complete frames in valid library-produced bytes; the real reader
// independently validates each truncated copy and its checksums below.
fn frames(bytes: &[u8]) -> Vec<(usize, usize, Value)> {
    let mut at = 8;
    let mut result = Vec::new();
    while at < bytes.len() {
        let length = u64::from_be_bytes(bytes[at..at + 8].try_into().unwrap()) as usize;
        let end = at + 40 + length + 40;
        assert_eq!(&bytes[end - 8..end], b"COMMIT1\n");
        let frame = serde_json::from_slice(&bytes[at + 40..at + 40 + length]).unwrap();
        result.push((at, end, frame));
        at = end;
    }
    assert_eq!(at, bytes.len());
    result
}

struct Fixture {
    temporary: Temp,
    prefix: Vec<u8>,
    upgraded: Vec<u8>,
    barrier_end: usize,
    session: String,
    ids: Vec<String>,
    context: Vec<Value>,
}
impl Fixture {
    fn new() -> Self {
        let temporary = Temp::new();
        let path = temporary.path();
        let original = include_bytes!("fixtures/failure-baseline-v1.journal");
        fs::write(&path, original).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let mut journal = FileJournal::open(&path, &binding()).unwrap();
        assert_eq!(journal.format_version(), 1);
        journal
            .append(Event::User {
                text: "request before the format upgrade".into(),
            })
            .unwrap();
        let prefix = fs::read(&path).unwrap();
        assert!(prefix.starts_with(original));
        let session = journal.session_id().to_owned();
        let ids = journal.entries().map(|entry| entry.id.clone()).collect();
        let context = journal
            .context()
            .unwrap()
            .into_iter()
            .map(|m| m.wire)
            .collect();
        journal.append(failure()).unwrap();
        assert_eq!(journal.format_version(), 2);
        drop(journal);
        let upgraded = fs::read(&path).unwrap();
        assert!(upgraded.starts_with(&prefix));
        let records = frames(&upgraded);
        let barriers: Vec<_> = records
            .iter()
            .filter(|(_, _, frame)| frame["record"]["kind"] == "upgrade")
            .collect();
        assert_eq!(barriers.len(), 1);
        let (start, barrier_end, frame) = barriers[0];
        assert_eq!(*start, prefix.len());
        assert_eq!(frame["record"]["version"], 2);
        let barrier_end = *barrier_end;
        let journal = FileJournal::open(&path, &binding()).unwrap();
        assert_eq!(journal.format_version(), 2);
        drop(journal);
        Self {
            temporary,
            prefix,
            upgraded,
            barrier_end,
            session,
            ids,
            context,
        }
    }

    fn check_cut(&self, end: usize, kept: usize, version: u32) {
        let path = self.temporary.path();
        let cut = &self.upgraded[..end];
        fs::write(&path, cut).unwrap();
        let metadata = fs::metadata(&path).unwrap();
        let strict = FileJournal::open(&path, &binding());
        if end == kept {
            let journal = strict.unwrap();
            assert_eq!(journal.format_version(), version);
            drop(journal);
        } else {
            assert!(strict.is_err(), "cut {end}");
        }
        assert_eq!(fs::read(&path).unwrap(), cut);
        let mut journal =
            FileJournal::open_with_recovery(&path, &binding(), Recovery::DiscardIncompleteTail)
                .unwrap();
        assert_eq!(journal.recovery().discarded_bytes, (end - kept) as u64);
        assert_eq!(journal.format_version(), version);
        assert_eq!(journal.session_id(), self.session);
        assert_eq!(
            journal.entries().map(|e| e.id.clone()).collect::<Vec<_>>(),
            self.ids
        );
        assert_eq!(
            journal
                .context()
                .unwrap()
                .into_iter()
                .map(|m| m.wire)
                .collect::<Vec<_>>(),
            self.context
        );
        assert_eq!(fs::read(&path).unwrap(), self.upgraded[..kept]);
        let after = fs::metadata(&path).unwrap();
        assert_eq!(
            (after.dev(), after.ino(), after.mode(), after.nlink()),
            (
                metadata.dev(),
                metadata.ino(),
                metadata.mode(),
                metadata.nlink()
            )
        );
        journal.append(failure()).unwrap();
        assert_eq!(journal.format_version(), 2);
        drop(journal);
        let saved = fs::read(&path).unwrap();
        assert!(saved.starts_with(&self.upgraded[..kept]));
        assert!(saved.starts_with(&self.prefix));
        assert_eq!(
            frames(&saved)
                .iter()
                .filter(|(_, _, frame)| frame["record"]["kind"] == "upgrade")
                .count(),
            1
        );
    }
}

#[test]
fn incomplete_upgrade_barriers_recover_as_format_one_at_every_byte_boundary() {
    let fixture = Fixture::new();
    for end in fixture.prefix.len()..fixture.barrier_end {
        fixture.check_cut(end, fixture.prefix.len(), 1);
    }
    println!(
        "UPGRADE_BARRIER_CUTS={}",
        fixture.barrier_end - fixture.prefix.len()
    );
}

#[test]
fn committed_barriers_keep_format_two_through_every_incomplete_failure_suffix() {
    let fixture = Fixture::new();
    for end in fixture.barrier_end..fixture.upgraded.len() {
        fixture.check_cut(end, fixture.barrier_end, 2);
    }
    println!(
        "UPGRADE_EVENT_CUTS={}",
        fixture.upgraded.len() - fixture.barrier_end
    );
}
