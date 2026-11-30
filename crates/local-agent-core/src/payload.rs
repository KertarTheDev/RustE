//! Shared serialized request bound. Counting never allocates a second payload;
//! encoding rejects an oversized value before credentials or network access.
use crate::{Result, fail};
use serde::Serialize;
use std::io::Write;

pub const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;

#[derive(Default)]
struct Count(usize);
impl Write for Count {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self
            .0
            .checked_add(bytes.len())
            .ok_or_else(|| std::io::Error::other("Request size overflow"))?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub fn serialized_size(value: &(impl Serialize + ?Sized)) -> Result<usize> {
    let mut count = Count::default();
    serde_json::to_writer(&mut count, value)?;
    Ok(count.0)
}
struct Bounded {
    bytes: Vec<u8>,
    limit: usize,
}
impl Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.limit.saturating_sub(self.bytes.len()) {
            return Err(std::io::Error::other("Request too large"));
        }
        let required = self.bytes.len() + bytes.len();
        if required > self.bytes.capacity() {
            let capacity = self
                .bytes
                .capacity()
                .max(4096)
                .saturating_mul(2)
                .min(self.limit)
                .max(required);
            self.bytes.reserve_exact(capacity - self.bytes.len());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
pub fn encode(value: &serde_json::Value) -> Result<Vec<u8>> {
    let mut output = Bounded {
        bytes: Vec::new(),
        limit: MAX_REQUEST_BYTES,
    };
    if serde_json::to_writer(&mut output, value).is_err() {
        return fail("Inference request is too large; reduce preview size or context");
    }
    Ok(output.bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn counting_and_bounded_encoding_include_json_escaping_and_multibyte_text() {
        let value = json!({"messages":[{"role":"user","content":"\0\t\n東京\"\\🙂"}],"tools":[]});
        let expected = serde_json::to_vec(&value).unwrap();
        assert_eq!(serialized_size(&value).unwrap(), expected.len());
        assert_eq!(encode(&value).unwrap(), expected);
        for limit in [0, 1, expected.len() - 1, expected.len()] {
            let mut output = Bounded {
                bytes: vec![],
                limit,
            };
            let result = serde_json::to_writer(&mut output, &value);
            assert_eq!(result.is_ok(), limit == expected.len());
            assert!(output.bytes.len() <= limit);
        }
    }
}
