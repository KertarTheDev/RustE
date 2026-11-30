//! Transport failures carry no response bytes, credentials or storage claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportError {
    Cancelled,
    RequestBudget,
    TransferEncoding,
    HttpStatus(u16),
    Connection,
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => f.write_str("Inference cancelled"),
            Self::RequestBudget => f.write_str("Request budget reached"),
            Self::TransferEncoding => f.write_str("Unsupported inference transfer encoding"),
            Self::HttpStatus(status) => write!(f, "Inference endpoint HTTP {status}"),
            Self::Connection => f.write_str(
                "Inference connection failed (network policy, TLS, protocol or reachability)",
            ),
        }
    }
}
impl std::error::Error for TransportError {}
