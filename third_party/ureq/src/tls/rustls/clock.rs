//! A wall clock that reports unrepresentable TLS times without panicking.
use rustls::pki_types::UnixTime;
use rustls::time_provider::TimeProvider;
use std::time::SystemTime;

#[derive(Debug)]
pub(super) struct SystemTimeProvider;

impl TimeProvider for SystemTimeProvider {
    fn current_time(&self) -> Option<UnixTime> {
        from_system_time(SystemTime::now())
    }
}

pub(super) fn from_system_time(now: SystemTime) -> Option<UnixTime> {
    now.duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(UnixTime::since_unix_epoch)
}
