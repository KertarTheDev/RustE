//! Terminal approval and an owner-only receipt for each application's project.
use crate::{Result, authority::Manifest, fail, platform};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{self, BufRead, IsTerminal, Read, Write},
    path::Path,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    version: u32,
    digest: String,
}

/// In-memory evidence derived only from the trusted approval store.
pub struct Approved(String);
impl Approved {
    pub(crate) fn matches(&self, digest: &str) -> bool {
        self.0 == digest
    }
}

pub struct ApprovalStore {
    folder: File,
}
impl ApprovalStore {
    /// Open the per-user state location. The project must not contain that state.
    pub fn open(project: &Path, create: bool) -> Result<Option<Self>> {
        let location = platform::state_location()?;
        if location.starts_with(project) || project.starts_with(&location) {
            return fail("Private RustE state must be outside the project");
        }
        Ok(platform::private_state(create)?.map(|(_, folder)| Self { folder }))
    }

    fn filename(manifest: &Manifest) -> Result<String> {
        Ok(format!("approval-{}.json", manifest.project_key()?))
    }

    pub fn find(&self, manifest: &Manifest) -> Result<Option<Approved>> {
        let Some(bytes) = platform::read_private(&self.folder, &Self::filename(manifest)?, 4096)?
        else {
            return Ok(None);
        };
        let Ok(receipt) = serde_json::from_slice::<Receipt>(&bytes) else {
            return Ok(None);
        };
        let digest = manifest.digest()?;
        Ok((receipt.version == 1 && digest == receipt.digest).then_some(Approved(digest)))
    }

    /// Always performs an actual terminal exchange before writing an approval.
    pub fn confirm(&self, manifest: &Manifest) -> Result<Approved> {
        let digest = manifest.digest()?;
        let challenge = format!("approve {}", &digest[..12]);
        if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
            return fail("Launch needs terminal approval. Run ruste approve in a terminal.");
        }
        rustix::termios::tcflush(io::stdin(), rustix::termios::QueueSelector::IFlush)?;
        let mut output = io::stderr().lock();
        writeln!(
            output,
            "{}",
            platform::terminal_text(&serde_json::to_string_pretty(manifest)?)
        )?;
        write!(output, "\nType {challenge}: ")?;
        output.flush()?;
        let mut line = String::new();
        io::stdin().lock().take(128).read_line(&mut line)?;
        if !line.ends_with('\n') || line.trim_end_matches(['\r', '\n']) != challenge {
            return fail("Launch approval declined");
        }
        platform::write_private(
            &self.folder,
            &Self::filename(manifest)?,
            &serde_json::to_vec(&Receipt {
                version: 1,
                digest: digest.clone(),
            })?,
        )?;
        Ok(Approved(digest))
    }

    pub fn revoke(&self, manifest: &Manifest) -> Result<()> {
        match rustix::fs::unlinkat(
            &self.folder,
            Self::filename(manifest)?.as_str(),
            rustix::fs::AtFlags::empty(),
        ) {
            Ok(()) => self.folder.sync_all()?,
            Err(rustix::io::Errno::NOENT) => {}
            Err(err) => return Err(err.into()),
        }
        Ok(())
    }

    pub(crate) fn folder(&self) -> &File {
        &self.folder
    }
}
