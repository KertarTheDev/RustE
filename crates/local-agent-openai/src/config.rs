//! Public endpoint/model configuration; never contains credential values.
use crate::{Result, fail};
#[derive(Debug, Clone)]
pub struct Config {
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    pub allow_remote: bool,
    pub timeout: f64,
    pub retries: u32,
    pub max_tokens: u32,
    pub request_limit: u64,
    pub context_window: u32,
    pub pricing: local_agent_core::pricing::PriceBook,
}
impl Config {
    pub fn endpoint(&self) -> Result<ureq::http::Uri> {
        parse_endpoint(&self.base_url)
    }
    pub fn validate(&self) -> Result<()> {
        local_agent_core::pricing::validate_book(&self.pricing)?;
        self.endpoint()?;
        if self.model.trim().is_empty()
            || self.model.len() > 512
            || self.model.chars().any(char::is_control)
            || self.api_key_env.is_empty()
            || self.api_key_env.len() > 128
            || !self
                .api_key_env
                .bytes()
                .enumerate()
                .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || i > 0 && b.is_ascii_digit())
            || !self.timeout.is_finite()
            || !(0.001..=86400.0).contains(&self.timeout)
            || self.retries > 10
            || self.max_tokens == 0
            || self.max_tokens > self.context_window
            || !(1024..=16_777_216).contains(&self.context_window)
        {
            return fail("Invalid model, credential-variable name, timeout or resource limits");
        }
        Ok(())
    }
}

/// Parse the same explicit endpoint policy without copying a full configuration.
pub fn parse_endpoint(base_url: &str) -> Result<ureq::http::Uri> {
    let uri: ureq::http::Uri = base_url.parse().map_err(|_| "Invalid inference base URL")?;
    let authority = uri
        .authority()
        .ok_or("Inference base URL needs a host")?
        .as_str();
    let port = if authority.starts_with('[') {
        authority
            .split_once(']')
            .and_then(|(_, tail)| tail.strip_prefix(':'))
    } else {
        authority.split_once(':').map(|(_, port)| port)
    };
    if port.is_some_and(|p| p.parse::<u16>().ok().is_none_or(|p| p == 0)) {
        return fail("Invalid inference port");
    }
    if !matches!(uri.scheme_str(), Some("http" | "https"))
        || uri.host().is_none_or(str::is_empty)
        || uri.query().is_some()
        || base_url.contains(['#', '@', '\\'])
        || base_url.chars().any(char::is_whitespace)
        || uri.host().is_some_and(|h| h.contains('%'))
        || uri
            .authority()
            .is_some_and(|a| a.port().is_some() && a.port_u16().is_none())
        || uri.port_u16() == Some(0)
    {
        return fail(
            "Use an HTTP(S) base URL without credentials, query, fragment or invalid port",
        );
    }
    Ok(uri)
}
