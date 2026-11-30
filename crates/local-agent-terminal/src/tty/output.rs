//! Restored-shell output must not block shutdown on a full terminal queue.
use super::Terminal;
use crate::Result;
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{OFlags, fcntl_getfl, fcntl_setfl},
};
use std::{
    io::{self, StdoutLock},
    time::{Duration, Instant},
};

struct RestoreFlags<'a, 'b> {
    stdout: &'a StdoutLock<'b>,
    original: OFlags,
    restored: bool,
}
impl RestoreFlags<'_, '_> {
    fn restore(&mut self) -> io::Result<()> {
        fcntl_setfl(self.stdout, self.original)?;
        self.restored = true;
        Ok(())
    }
}
impl Drop for RestoreFlags<'_, '_> {
    fn drop(&mut self) {
        if !self.restored {
            let _ = self.restore();
        }
    }
}

impl Terminal {
    /// Write caller-sanitized bytes after `suspend`, with at most five seconds
    /// of writing and 50 ms cancellation polling. A pending terminal signal
    /// cancels the remaining bytes; a stalled/slow sink times out. Output can
    /// therefore be partial. Stdout status flags are restored on every path.
    /// Callers must stop other stdout writers first, as for `suspend`/`resume`.
    pub fn write_restored(&self, mut bytes: &[u8]) -> Result<()> {
        if self.active {
            return crate::fail("Exit output requires a restored terminal");
        }
        let stdout = io::stdout().lock();
        let mut flags = RestoreFlags {
            stdout: &stdout,
            original: fcntl_getfl(&stdout)?,
            restored: false,
        };
        fcntl_setfl(&stdout, flags.original | OFlags::NONBLOCK)?;
        let result = (|| -> io::Result<()> {
            let deadline = Instant::now() + Duration::from_secs(5);
            while !bytes.is_empty() {
                if self.signal_pending() {
                    return Err(io::Error::new(
                        io::ErrorKind::Interrupted,
                        "Exit output cancelled by terminal signal",
                    ));
                }
                if Instant::now() >= deadline {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Exit output exceeded five seconds",
                    ));
                }
                match rustix::io::write(&stdout, bytes) {
                    Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                    Ok(count) => bytes = &bytes[count..],
                    Err(rustix::io::Errno::INTR) => continue,
                    Err(rustix::io::Errno::AGAIN) => {
                        let mut fds = [PollFd::new(&stdout, PollFlags::OUT)];
                        match poll(
                            &mut fds,
                            Some(&Timespec {
                                tv_sec: 0,
                                tv_nsec: 50_000_000,
                            }),
                        ) {
                            Ok(_) | Err(rustix::io::Errno::INTR) => {}
                            Err(error) => return Err(error.into()),
                        }
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            Ok(())
        })();
        flags.restore()?;
        result?;
        Ok(())
    }
}
