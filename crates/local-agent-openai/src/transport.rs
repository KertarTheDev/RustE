//! Transport extracted from Photosorter; no catalog, image or file executor.
use crate::retry::{RetryDelay, delay};
use crate::{Config, Result, TransportError, fail};
use local_agent_core::chat::{PartialReply, ReplyFailure, ReplyFailureKind};
use local_agent_core::overflow::{ContextOverflow, context_overflow};
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

pub fn is_lan(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private(),
        IpAddr::V6(ip) => ip
            .to_ipv4_mapped()
            .map_or(ip.is_loopback() || ip.is_unique_local(), |ip| {
                is_lan(IpAddr::V4(ip))
            }),
    }
}
#[derive(Debug)]
struct GuardedResolver {
    allow_remote: bool,
    inner: DefaultResolver,
}
impl GuardedResolver {
    fn check(
        &self,
        uri: &ureq::http::Uri,
        addresses: &[SocketAddr],
    ) -> std::result::Result<(), ureq::Error> {
        if addresses.is_empty() {
            return Err(ureq::Error::HostNotFound);
        }
        if addresses.iter().any(|a| !is_lan(a.ip()))
            && (!self.allow_remote || uri.scheme_str() != Some("https"))
        {
            return Err(ureq::Error::Other(Box::new(std::io::Error::other(
                "Inference endpoint violates the configured network policy",
            ))));
        }
        Ok(())
    }
}
impl Resolver for GuardedResolver {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        let host = uri.host().ok_or(ureq::Error::HostNotFound)?;
        // The offline default must not rely on DNS, NSS or a hosts-file alias.
        let addresses = if host.trim_end_matches('.').eq_ignore_ascii_case("localhost") {
            let port = uri
                .port_u16()
                .unwrap_or(if uri.scheme_str() == Some("https") {
                    443
                } else {
                    80
                });
            let mut addresses = self.empty();
            addresses.push(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port));
            addresses.push(SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), port));
            addresses
        } else {
            self.inner.resolve(uri, config, timeout)?
        };
        self.check(uri, &addresses)?;
        Ok(addresses)
    }
}

#[derive(Clone)]
pub struct Cancellation {
    cancelled: Arc<AtomicBool>,
    agent: ureq::Agent,
}
impl Cancellation {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.agent.clone().shutdown();
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(TransportError::Cancelled.into())
        } else {
            Ok(())
        }
    }
    fn wait(&self, delay: Duration) -> Result<()> {
        let end = Instant::now() + delay;
        while Instant::now() < end {
            self.check()?;
            std::thread::sleep(
                end.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(25)),
            );
        }
        self.check()
    }
}

pub struct Client {
    config: Config,
    agent: ureq::Agent,
    cancellation: Cancellation,
    requests: u64,
    http_idle_timeout: Option<Duration>,
    pub(crate) reply_failure: Option<local_agent_core::chat::ReplyFailure>,
    pub(crate) retry_delay: RetryDelay,
    retry_allowed: bool,
}
impl Client {
    pub fn new(config: &Config) -> Result<Self> {
        config.validate()?;
        let timeout = Duration::from_secs_f64(config.timeout);
        let transport = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .max_response_header_size(65536)
            .timeout_global(Some(timeout))
            .timeout_connect(Some(timeout.min(Duration::from_secs(30))))
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .provider(ureq::tls::TlsProvider::Rustls)
                    .root_certs(ureq::tls::RootCerts::WebPki)
                    .build(),
            )
            .build();
        let agent = ureq::Agent::with_parts(
            transport,
            DefaultConnector::default(),
            GuardedResolver {
                allow_remote: config.allow_remote,
                inner: DefaultResolver::default(),
            },
        );
        let cancellation = Cancellation {
            cancelled: Arc::new(AtomicBool::new(false)),
            agent: agent.clone(),
        };
        Ok(Self {
            config: config.clone(),
            agent,
            cancellation,
            requests: 0,
            http_idle_timeout: None,
            reply_failure: None,
            retry_delay: RetryDelay::Absent,
            retry_allowed: true,
        })
    }
    pub fn cancellation(&self) -> Cancellation {
        self.cancellation.clone()
    }
    pub fn requests(&self) -> u64 {
        self.requests
    }
    pub fn identity(&self) -> Value {
        json!({"endpoint":self.config.base_url,"model":self.config.model})
    }
    pub fn config(&self) -> &Config {
        &self.config
    }
    /// Consume inspection metadata from the most recent failed stream. No
    /// request is made; starting any exchange clears an unconsumed snapshot.
    pub fn take_reply_failure(&mut self) -> Option<local_agent_core::chat::ReplyFailure> {
        self.reply_failure.take()
    }
    pub(crate) fn failed(&mut self, kind: ReplyFailureKind, partial: Option<PartialReply>) {
        let kind = if kind == ReplyFailureKind::Transient
            && (!self.retry_allowed || self.retry_delay == RetryDelay::Invalid)
        {
            ReplyFailureKind::Permanent
        } else {
            kind
        };
        self.reply_failure = Some(ReplyFailure { kind, partial });
    }
    fn wait_retry(&mut self, delay: Duration) -> Result<()> {
        if self.config.request_limit > 0 && self.requests >= self.config.request_limit {
            return Err(TransportError::RequestBudget.into());
        }
        self.cancellation
            .wait(delay)
            .inspect_err(|_| self.failed(ReplyFailureKind::Cancelled, None))
    }
    fn sdk_retry_delay(&self, attempt: u32) -> Option<Duration> {
        if self
            .reply_failure
            .as_ref()
            .is_none_or(|f| f.kind != ReplyFailureKind::Transient)
        {
            return None;
        }
        let delay = self
            .retry_delay
            .hint()
            .unwrap_or(Duration::from_secs((1_u64 << attempt).min(60)));
        (delay <= Duration::from_secs(60)).then_some(delay)
    }
    /// Bound response-header receipt and each physical read of future requests.
    /// `None` disables this limit; the configured global deadline still applies.
    /// Existing responses retain their request's timeout and cancellation state.
    pub fn set_http_idle_timeout(&mut self, timeout: Option<Duration>) -> Result<()> {
        if timeout.is_some_and(|value| {
            value < Duration::from_millis(1) || value > Duration::from_secs(86400)
        }) {
            return fail("HTTP idle timeout must be disabled or between 1 ms and 24 hours");
        }
        self.http_idle_timeout = timeout;
        Ok(())
    }
    /// Also used by the native agent transport; redirects and proxy inheritance
    /// remain disabled for every request. Does not accept caller-supplied URLs.
    pub fn chat(&mut self, payload: &Value) -> Result<ureq::http::Response<ureq::Body>> {
        self.exchange(payload, Ok)
    }
    fn exchange<T>(
        &mut self,
        payload: &Value,
        mut consume: impl FnMut(ureq::http::Response<ureq::Body>) -> std::result::Result<T, ureq::Error>,
    ) -> Result<T> {
        self.reply_failure = None;
        self.retry_delay = RetryDelay::Absent;
        self.retry_allowed = true;
        self.cancellation.check()?;
        let bytes = local_agent_core::payload::encode(payload)?;
        let url = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );
        // Read credentials only for an actual exchange, never from a file or CLI flag.
        let token = match std::env::var(&self.config.api_key_env) {
            Ok(token) => Some(token).filter(|s| !s.is_empty()),
            Err(std::env::VarError::NotPresent) => None,
            Err(_) => return fail("Invalid inference credential format"),
        };
        let authorization = token
            .map(|token| {
                if token.len() > 16384 || token.chars().any(char::is_control) {
                    return fail("Invalid inference credential format");
                }
                let mut header = ureq::http::HeaderValue::from_str(&format!("Bearer {token}"))
                    .map_err(|_| "Invalid inference credential format")?;
                header.set_sensitive(true);
                Ok(header)
            })
            .transpose()?;
        for attempt in 0..=self.config.retries {
            self.cancellation.check()?;
            if self.config.request_limit > 0 && self.requests >= self.config.request_limit {
                return Err(TransportError::RequestBudget.into());
            }
            self.requests += 1;
            self.reply_failure = None;
            self.retry_delay = RetryDelay::Absent;
            self.retry_allowed = true;
            let mut request = self
                .agent
                .post(&url)
                .config()
                .timeout_recv_response(self.http_idle_timeout)
                .timeout_per_read(self.http_idle_timeout)
                .build()
                .header("Content-Type", "application/json")
                .header("Accept", "application/json, text/event-stream");
            if let Some(header) = &authorization {
                request = request.header("Authorization", header.clone());
            }
            let response = request.send(bytes.as_slice());
            if let Err(error) = self.cancellation.check() {
                self.failed(ReplyFailureKind::Cancelled, None);
                return Err(error);
            }
            match response {
                Ok(mut response) => {
                    // Ureq handles chunk framing, but does not decode arbitrary
                    // transfer codings. Never interpret encoded bytes as JSON
                    // or SSE just because they happen to have plausible syntax.
                    let mut transfer_encodings =
                        response.headers().get_all("transfer-encoding").iter();
                    if let Some(encoding) = transfer_encodings.next()
                        && (transfer_encodings.next().is_some()
                            || !encoding.as_bytes().eq_ignore_ascii_case(b"chunked"))
                    {
                        self.failed(ReplyFailureKind::Permanent, None);
                        return Err(TransportError::TransferEncoding.into());
                    }
                    let status = response.status().as_u16();
                    self.retry_delay = delay(response.headers(), std::time::SystemTime::now());
                    let mut overrides = response.headers().get_all("x-should-retry").iter();
                    let override_retry = overrides.next().and_then(|h| h.to_str().ok()).and_then(
                        |value| match value {
                            "true" => Some(true),
                            "false" => Some(false),
                            _ => None,
                        },
                    );
                    self.retry_allowed =
                        override_retry != Some(false) && overrides.next().is_none();
                    if (200..300).contains(&status) {
                        let result = consume(response);
                        if let Err(error) = self.cancellation.check() {
                            self.failed(ReplyFailureKind::Cancelled, None);
                            return Err(error);
                        }
                        match result {
                            Ok(value) => return Ok(value),
                            Err(error) => {
                                self.failed(
                                    if retryable(&error) {
                                        ReplyFailureKind::Transient
                                    } else {
                                        ReplyFailureKind::Permanent
                                    },
                                    None,
                                );
                                if attempt < self.config.retries
                                    && let Some(wait) = self.sdk_retry_delay(attempt)
                                {
                                    self.wait_retry(wait)?;
                                    continue;
                                }
                                return fail(
                                    "Inference response incomplete, oversized or timed out",
                                );
                            }
                        }
                    }
                    if (300..400).contains(&status) {
                        self.failed(ReplyFailureKind::Permanent, None);
                        return fail("Inference redirects are disabled");
                    }
                    // Inspect only a bounded, complete error body. Neither the
                    // body nor its parser diagnostics leave this classification.
                    let body = response
                        .body_mut()
                        .with_config()
                        .limit(local_agent_core::retry::MAX_ERROR_BYTES as u64)
                        .read_to_vec();
                    if let Err(error) = self.cancellation.check() {
                        self.failed(ReplyFailureKind::Cancelled, None);
                        return Err(error);
                    }
                    let parsed = body
                        .as_ref()
                        .ok()
                        .and_then(|b| local_agent_core::strict_json::parse(b).ok());
                    let overflow = parsed.as_ref().is_some_and(|v| {
                        v.is_object() && context_overflow(v.get("error").unwrap_or(v))
                    });
                    if [400, 413, 422].contains(&status) && overflow {
                        self.failed(ReplyFailureKind::ContextOverflow, None);
                        return Err(ContextOverflow.into());
                    }
                    let transient = override_retry == Some(true)
                        || [408, 409, 429].contains(&status)
                        || (500..600).contains(&status);
                    let kind = if [401, 403, 407].contains(&status) || overflow {
                        ReplyFailureKind::Permanent
                    } else if let Some(value) = parsed.as_ref() {
                        local_agent_core::retry::classify_provider_error(value, transient)
                    } else {
                        body.as_ref()
                            .ok()
                            .and_then(|bytes| std::str::from_utf8(bytes).ok())
                            .map_or(ReplyFailureKind::Permanent, |text| {
                                // A malformed JSON error is not reinterpreted as a
                                // permissive text error, including duplicate keys.
                                if text.trim_start().starts_with(['{', '[', '"']) {
                                    ReplyFailureKind::Permanent
                                } else {
                                    local_agent_core::retry::classify_text(text, transient)
                                }
                            })
                    };
                    self.failed(kind, None);
                    let wait = self.sdk_retry_delay(attempt);
                    if attempt == self.config.retries || wait.is_none() {
                        return Err(TransportError::HttpStatus(status).into());
                    }
                    drop(response);
                    self.wait_retry(wait.unwrap())?;
                }
                Err(error) => {
                    // Do not echo URLs, response bodies or library errors. TLS,
                    // policy and protocol failures are not retried blindly.
                    let retry = retryable(&error);
                    self.failed(
                        if retry {
                            ReplyFailureKind::Transient
                        } else {
                            ReplyFailureKind::Permanent
                        },
                        None,
                    );
                    let wait = self.sdk_retry_delay(attempt);
                    if !retry || attempt == self.config.retries || wait.is_none() {
                        return Err(TransportError::Connection.into());
                    }
                    self.wait_retry(wait.unwrap())?;
                }
            }
        }
        fail("Inference retries exhausted")
    }
    pub fn json_chat(&mut self, payload: &Value) -> Result<Value> {
        let bytes = self.exchange(payload, |mut response| {
            response
                .body_mut()
                .with_config()
                .limit(4 * 1024 * 1024)
                .read_to_vec()
        })?;
        local_agent_core::strict_json::parse(&bytes).map_err(|_| {
            self.failed(ReplyFailureKind::Permanent, None);
            std::io::Error::other("Malformed inference response").into()
        })
    }
}
fn retryable(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::Io(error) => matches!(
            error.kind(),
            std::io::ErrorKind::TimedOut
                | std::io::ErrorKind::UnexpectedEof
                | std::io::ErrorKind::ConnectionRefused
                | std::io::ErrorKind::ConnectionReset
                | std::io::ErrorKind::ConnectionAborted
                | std::io::ErrorKind::BrokenPipe
                | std::io::ErrorKind::NotConnected
                | std::io::ErrorKind::Interrupted
                | std::io::ErrorKind::WouldBlock
        ),
        ureq::Error::Timeout(_) | ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_address_policy_checks_every_actual_address() {
        for address in [
            "127.0.0.1",
            "10.2.3.4",
            "172.16.0.1",
            "192.168.2.1",
            "::1",
            "fd12::1",
            "::ffff:192.168.1.2",
        ] {
            assert!(is_lan(address.parse().unwrap()), "{address}");
        }
        for address in [
            "0.0.0.0",
            "8.8.8.8",
            "169.254.1.2",
            "172.15.1.1",
            "192.0.0.1",
            "::",
            "fe80::1",
            "2001:4860::1",
            "::ffff:8.8.8.8",
        ] {
            assert!(!is_lan(address.parse().unwrap()), "{address}");
        }
        let private = "127.0.0.1:80".parse().unwrap();
        let public = "8.8.8.8:80".parse().unwrap();
        for allow_remote in [false, true] {
            let resolver = GuardedResolver {
                allow_remote,
                inner: DefaultResolver::default(),
            };
            assert!(
                resolver
                    .check(&"http://host/v1".parse().unwrap(), &[private])
                    .is_ok()
            );
            assert!(
                resolver
                    .check(&"http://host/v1".parse().unwrap(), &[private, public])
                    .is_err()
            );
            assert_eq!(
                resolver
                    .check(&"https://host/v1".parse().unwrap(), &[private, public])
                    .is_ok(),
                allow_remote
            );
            assert!(
                resolver
                    .check(&"https://host/v1".parse().unwrap(), &[])
                    .is_err()
            );
        }
        assert_eq!(log::STATIC_MAX_LEVEL, log::LevelFilter::Off);
    }
}
