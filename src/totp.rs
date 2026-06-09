//! TOTP (RFC 6238) code generation for app-based MFA.
//!
//! Robinhood accounts secured with an authenticator app are set up from a
//! base32 *secret*. The login flow needs the current 6-digit code, which this
//! module derives from that secret (HMAC-SHA1, 30-second period, 6 digits) —
//! the Rust equivalent of `pyotp.TOTP(secret).now()`.

use hmac::{Hmac, Mac};
use sha1::Sha1;

use crate::error::{Error, Result};

type HmacSha1 = Hmac<Sha1>;

/// The TOTP time step, in seconds.
const PERIOD: u64 = 30;
/// Number of digits in the generated code.
const DIGITS: u32 = 6;

/// Generates the current 6-digit TOTP code for a base32 `secret`.
///
/// Whitespace and `=` padding in the secret are ignored and it is treated
/// case-insensitively.
pub fn generate_totp(secret: &str) -> Result<String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| Error::Auth(format!("system clock is before the Unix epoch: {e}")))?
        .as_secs();
    generate_totp_at(secret, now)
}

/// Generates the 6-digit TOTP code for a base32 `secret` at a specific Unix time
/// (in seconds). Useful for testing against fixed RFC 6238 vectors.
pub fn generate_totp_at(secret: &str, unix_seconds: u64) -> Result<String> {
    let key = base32_decode(secret).ok_or_else(|| Error::Auth("invalid base32 TOTP secret".into()))?;
    if key.is_empty() {
        return Err(Error::Auth("empty TOTP secret".into()));
    }

    let counter = (unix_seconds / PERIOD).to_be_bytes();
    let mut mac =
        HmacSha1::new_from_slice(&key).map_err(|e| Error::Auth(format!("invalid TOTP key: {e}")))?;
    mac.update(&counter);
    let hash = mac.finalize().into_bytes();

    // RFC 4226 dynamic truncation.
    let offset = (hash[hash.len() - 1] & 0x0f) as usize;
    let binary = (u32::from(hash[offset] & 0x7f) << 24)
        | (u32::from(hash[offset + 1]) << 16)
        | (u32::from(hash[offset + 2]) << 8)
        | u32::from(hash[offset + 3]);

    let modulo = 10u32.pow(DIGITS);
    Ok(format!("{:0width$}", binary % modulo, width = DIGITS as usize))
}

/// Decodes an RFC 4648 base32 string, ignoring whitespace/`=` and case.
fn base32_decode(input: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

    let mut buffer: u64 = 0;
    let mut bits: u32 = 0;
    let mut out = Vec::new();

    for byte in input.bytes() {
        if byte.is_ascii_whitespace() || byte == b'=' {
            continue;
        }
        let symbol = byte.to_ascii_uppercase();
        let value = ALPHABET.iter().position(|&a| a == symbol)? as u64;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1u64 << bits) - 1;
        }
    }
    Some(out)
}
