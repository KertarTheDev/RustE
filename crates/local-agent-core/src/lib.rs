//! Application-neutral orchestration and bounded streaming protocol primitives.
//! No HTTP client, image codecs, catalog or filesystem executor is selected.
//! Storage and provider implementations enforce their application contracts.
pub mod cache;
pub mod chat;
#[cfg(all(unix, feature = "file-journal"))]
pub mod file_journal;
pub mod harness;
pub mod overflow;
pub mod payload;
pub mod pricing;
pub mod retry;
pub mod strict_json;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(std::io::Error::other(message.into()).into())
}
