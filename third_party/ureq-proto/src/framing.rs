//! Transfer-Encoding syntax and ordered framing, shared by readers and writers.

use http::HeaderValue;

use crate::Error;

/// None means no header. Some(true) means the final coding is chunked.
/// Other valid sequences must be delimited by connection close on responses.
/// Decoding transfer codings other than chunked remains the caller's job.
pub(crate) fn transfer_encoding<'a>(
    values: impl Iterator<Item = &'a HeaderValue>,
) -> Result<Option<bool>, Error> {
    let mut last = None;
    let mut seen_chunked = false;
    for value in values {
        let mut remaining = value.as_bytes();
        loop {
            let coding = token(&mut remaining)?;
            let chunked = coding.eq_ignore_ascii_case(b"chunked");
            if chunked && seen_chunked {
                return Err(Error::BadTransferEncodingHeader);
            }
            seen_chunked |= chunked;
            ows(&mut remaining);
            while remaining.first() == Some(&b';') {
                // Chunked has no parameters (RFC 9112 section 7.1).
                if chunked {
                    return Err(Error::BadTransferEncodingHeader);
                }
                remaining = &remaining[1..];
                token(&mut remaining)?;
                ows(&mut remaining);
                if remaining.first() != Some(&b'=') {
                    return Err(Error::BadTransferEncodingHeader);
                }
                remaining = &remaining[1..];
                ows(&mut remaining);
                if remaining.first() == Some(&b'"') {
                    quoted(&mut remaining)?;
                } else {
                    token(&mut remaining)?;
                }
                ows(&mut remaining);
            }
            last = Some(chunked);
            if remaining.is_empty() {
                break;
            }
            if remaining[0] != b',' {
                return Err(Error::BadTransferEncodingHeader);
            }
            remaining = &remaining[1..];
        }
    }
    Ok(last)
}

fn ows(input: &mut &[u8]) {
    while matches!(input.first(), Some(b' ' | b'\t')) {
        *input = &input[1..];
    }
}

fn token<'a>(input: &mut &'a [u8]) -> Result<&'a [u8], Error> {
    ows(input);
    let length = input
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(byte))
        .count();
    if length == 0 {
        return Err(Error::BadTransferEncodingHeader);
    }
    let result = &input[..length];
    *input = &input[length..];
    Ok(result)
}

fn quoted(input: &mut &[u8]) -> Result<(), Error> {
    *input = &input[1..];
    while let Some((&byte, rest)) = input.split_first() {
        *input = rest;
        match byte {
            b'"' => return Ok(()),
            b'\\' => {
                let Some((&escaped, rest)) = input.split_first() else {
                    return Err(Error::BadTransferEncodingHeader);
                };
                if !(escaped == b'\t' || escaped >= b' ' && escaped != 0x7f) {
                    return Err(Error::BadTransferEncodingHeader);
                }
                *input = rest;
            }
            b'\t' | b' ' | b'!' | b'#'..=b'[' | b']'..=b'~' | 0x80..=0xff => {}
            _ => return Err(Error::BadTransferEncodingHeader),
        }
    }
    Err(Error::BadTransferEncodingHeader)
}
