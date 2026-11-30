//! RustE combines an application-neutral loop with trusted tool and launch policy.
//! Hosts choose their tools and own the authority of their implementations.
pub use local_agent_core::{Result, chat, fail, harness};
pub use local_agent_openai as openai;

pub mod authority;
mod schema;

#[cfg(target_os = "linux")]
pub mod approval;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub mod cli;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod config;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod mcp;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod network;
#[cfg(target_os = "linux")]
mod platform;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod workspace;

pub(crate) fn sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex(&Sha256::digest(bytes))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    output
}
