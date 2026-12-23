//! Deterministic CBOR (RFC 8949 §4.2.1 core deterministic encoding).
//!
//! Shortest-form heads, definite lengths only, map keys sorted bytewise by
//! their encoded key bytes, shortest exact floating-point width and the
//! canonical NaN (`f97e00`). Inputs to [`cbor_deterministic_reencode`] may be
//! non-canonical (non-minimal integers, indefinite-length arrays, unsorted
//! maps); the output is always the deterministic encoding of the decoded
//! value.

use ciborium::Value;

use crate::CryptoError;

/// Maximum nesting depth accepted for untrusted CBOR input. Matches
/// `ciborium`'s own recursion limit (`256`), so the pre-scan and the decoder
/// bound recursion identically.
const MAX_CBOR_DEPTH: usize = 256;

/// Encode a serializable value as RFC 8949 §4.2.1 deterministic CBOR.
pub fn cbor_deterministic_encode<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, CryptoError> {
    let mut raw = Vec::new();
    ciborium::into_writer(value, &mut raw).map_err(|_| CryptoError::Encoding)?;
    cbor_deterministic_reencode(&raw)
}

/// Decode CBOR and re-encode it as RFC 8949 §4.2.1 deterministic CBOR.
///
/// Trailing bytes after the first item, the `undefined` simple value (which
/// `ciborium::Value` cannot represent without conflating it with `null`) and
/// duplicate map keys (by canonical encoding) are rejected as
/// [`CryptoError::Malformed`]. Inputs may otherwise be non-canonical
/// (non-minimal integers, indefinite lengths, unsorted maps).
pub fn cbor_deterministic_reencode(cbor: &[u8]) -> Result<Vec<u8>, CryptoError> {
    // `ciborium` decodes both `null` (0xf6) and `undefined` (0xf7) into
    // `Option::None` -> `Value::Null`. Without this structural pre-scan,
    // `f7` would silently re-encode as `f6`, changing the decoded value.
    let mut scan_pos = 0;
    scan_item(cbor, &mut scan_pos, 0)?;

    let mut slice: &[u8] = cbor;
    let value: Value = ciborium::de::from_reader(&mut slice).map_err(|_| CryptoError::Malformed)?;
    if !slice.is_empty() {
        return Err(CryptoError::Malformed);
    }
    let mut out = Vec::with_capacity(cbor.len());
    encode_value(&value, &mut out)?;
    Ok(out)
}

/// Consume and return `n` bytes from `bytes` starting at `pos`.
fn take<'a>(bytes: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], CryptoError> {
    let end = pos.checked_add(n).ok_or(CryptoError::Malformed)?;
    let slice = bytes.get(*pos..end).ok_or(CryptoError::Malformed)?;
    *pos = end;
    Ok(slice)
}

/// Read a CBOR argument. Returns `None` only for the indefinite marker (31).
fn read_argument(
    bytes: &[u8],
    pos: &mut usize,
    additional: u8,
) -> Result<Option<u64>, CryptoError> {
    match additional {
        0..=23 => Ok(Some(u64::from(additional))),
        24 => Ok(Some(u64::from(take(bytes, pos, 1)?[0]))),
        25 => {
            let data = take(bytes, pos, 2)?;
            Ok(Some(u64::from(u16::from_be_bytes([data[0], data[1]]))))
        }
        26 => {
            let data = take(bytes, pos, 4)?;
            let mut raw = [0_u8; 4];
            raw.copy_from_slice(data);
            Ok(Some(u64::from(u32::from_be_bytes(raw))))
        }
        27 => {
            let data = take(bytes, pos, 8)?;
            let mut raw = [0_u8; 8];
            raw.copy_from_slice(data);
            Ok(Some(u64::from_be_bytes(raw)))
        }
        31 => Ok(None),
        _ => Err(CryptoError::Malformed),
    }
}

fn read_definite_argument(
    bytes: &[u8],
    pos: &mut usize,
    additional: u8,
) -> Result<u64, CryptoError> {
    read_argument(bytes, pos, additional)?.ok_or(CryptoError::Malformed)
}

/// Structurally walk one CBOR item to reject `undefined` and bound depth
/// before handing the bytes to `ciborium`.
fn scan_item(bytes: &[u8], pos: &mut usize, depth: usize) -> Result<(), CryptoError> {
    if depth > MAX_CBOR_DEPTH {
        return Err(CryptoError::Malformed);
    }
    let initial = *bytes.get(*pos).ok_or(CryptoError::Malformed)?;
    *pos += 1;
    let major = initial >> 5;
    let additional = initial & 0x1f;
    match major {
        0 | 1 => {
            let _ = read_definite_argument(bytes, pos, additional)?;
        }
        2 | 3 => match read_argument(bytes, pos, additional)? {
            Some(length) => {
                let length = usize::try_from(length).map_err(|_| CryptoError::Malformed)?;
                let _ = take(bytes, pos, length)?;
            }
            None => loop {
                let next = *bytes.get(*pos).ok_or(CryptoError::Malformed)?;
                if next == 0xff {
                    *pos += 1;
                    break;
                }
                if next >> 5 != major {
                    return Err(CryptoError::Malformed);
                }
                let chunk_additional = next & 0x1f;
                if chunk_additional == 31 {
                    return Err(CryptoError::Malformed);
                }
                *pos += 1;
                let length = read_definite_argument(bytes, pos, chunk_additional)?;
                let length = usize::try_from(length).map_err(|_| CryptoError::Malformed)?;
                let _ = take(bytes, pos, length)?;
            },
        },
        4 => match read_argument(bytes, pos, additional)? {
            Some(count) => {
                for _ in 0..count {
                    scan_item(bytes, pos, depth + 1)?;
                }
            }
            None => loop {
                let next = *bytes.get(*pos).ok_or(CryptoError::Malformed)?;
                if next == 0xff {
                    *pos += 1;
                    break;
                }
                scan_item(bytes, pos, depth + 1)?;
            },
        },
        5 => match read_argument(bytes, pos, additional)? {
            Some(count) => {
                for _ in 0..count {
                    scan_item(bytes, pos, depth + 1)?;
                    scan_item(bytes, pos, depth + 1)?;
                }
            }
            None => loop {
                let next = *bytes.get(*pos).ok_or(CryptoError::Malformed)?;
                if next == 0xff {
                    *pos += 1;
                    break;
                }
                scan_item(bytes, pos, depth + 1)?;
                scan_item(bytes, pos, depth + 1)?;
            },
        },
        6 => {
            let _ = read_definite_argument(bytes, pos, additional)?;
            scan_item(bytes, pos, depth + 1)?;
        }
        7 => match additional {
            // false, true and null are representable; undefined is not.
            20..=22 => {}
            23 => return Err(CryptoError::Malformed),
            24 => {
                // Non-minimal simple value encoding (0xf8 <simple>): reject
                // undefined however it is spelled; other unknown simple
                // values are rejected by the `ciborium` decode that follows.
                let simple = take(bytes, pos, 1)?[0];
                if simple == 23 {
                    return Err(CryptoError::Malformed);
                }
            }
            25 => {
                let _ = take(bytes, pos, 2)?;
            }
            26 => {
                let _ = take(bytes, pos, 4)?;
            }
            27 => {
                let _ = take(bytes, pos, 8)?;
            }
            _ => return Err(CryptoError::Malformed),
        },
        _ => return Err(CryptoError::Malformed),
    }
    Ok(())
}

/// Write the shortest-form CBOR head for `major` and a 64-bit `arg`.
fn encode_head(major: u8, arg: u64, out: &mut Vec<u8>) {
    let prefix = major << 5;
    if arg < 24 {
        // The branch guarantees arg fits in five bits.
        #[allow(clippy::cast_possible_truncation)]
        out.push(prefix | (arg as u8));
    } else if let Ok(byte) = u8::try_from(arg) {
        out.push(prefix | 24);
        out.push(byte);
    } else if let Ok(short) = u16::try_from(arg) {
        out.push(prefix | 25);
        out.extend_from_slice(&short.to_be_bytes());
    } else if let Ok(word) = u32::try_from(arg) {
        out.push(prefix | 26);
        out.extend_from_slice(&word.to_be_bytes());
    } else {
        out.push(prefix | 27);
        out.extend_from_slice(&arg.to_be_bytes());
    }
}

/// Encode a CBOR major type 0/1 integer from its `i128` value.
fn encode_integer(value: i128, out: &mut Vec<u8>) -> Result<(), CryptoError> {
    if value >= 0 {
        let arg = u64::try_from(value).map_err(|_| CryptoError::Malformed)?;
        encode_head(0, arg, out);
    } else {
        // Major type 1 encodes -1 - value; `checked_neg` guards `i128::MIN`.
        let arg = value
            .checked_neg()
            .and_then(|negated| negated.checked_sub(1))
            .and_then(|arg| u64::try_from(arg).ok())
            .ok_or(CryptoError::Malformed)?;
        encode_head(1, arg, out);
    }
    Ok(())
}

/// Shortest exact binary16 encoding of `value`, or `None` when not exact.
///
/// Returns the 16-bit half bit pattern. `value` must not be NaN.
fn f64_to_f16_exact(value: f64) -> Option<u16> {
    let bits = value.to_bits();
    let sign = u16::try_from(bits >> 63).map_or(0, |s| s << 15);
    let exponent = i32::try_from((bits >> 52) & 0x7ff).ok()?;
    let fraction = bits & ((1_u64 << 52) - 1);

    if exponent == 0x7ff {
        // Infinities are exact in binary16; NaN is handled by the caller.
        return (fraction == 0).then_some(sign | 0x7c00);
    }
    if exponent == 0 {
        // f64 zero (sign preserved) is exact; subnormals are too small.
        return (fraction == 0).then_some(sign);
    }

    let unbiased = exponent - 1023;

    if (-14..=15).contains(&unbiased) {
        // Normal binary16: the low 42 fraction bits must be zero.
        if fraction & ((1_u64 << 42) - 1) != 0 {
            return None;
        }
        let half_fraction = u16::try_from(fraction >> 42).ok()? & 0x3ff;
        let half_exponent = u16::try_from(unbiased + 15).ok()?;
        return Some(sign | (half_exponent << 10) | half_fraction);
    }

    if (-24..=-15).contains(&unbiased) {
        // Subnormal binary16: value = m * 2^-24 with 1 <= m <= 1023.
        let mantissa = (1_u64 << 52) | fraction;
        let shift = u32::try_from(28 - unbiased).ok()?;
        let mask = (1_u64 << shift) - 1;
        if mantissa & mask != 0 {
            return None;
        }
        let m = u16::try_from(mantissa >> shift).ok()?;
        return (m != 0 && m < 0x400).then_some(sign | m);
    }

    None
}

/// Exact binary32 encoding of `value`, or `None` when not exact.
fn f64_to_f32_exact(value: f64) -> Option<u32> {
    let narrowed = value as f32;
    (f64::from(narrowed).to_bits() == value.to_bits()).then_some(narrowed.to_bits())
}

/// Write the shortest exact floating-point encoding of `value`.
fn encode_float(value: f64, out: &mut Vec<u8>) {
    if value.is_nan() {
        // RFC 8949 §4.2.1: canonical NaN is binary16 0x7e00.
        out.extend_from_slice(&[0xf9, 0x7e, 0x00]);
        return;
    }
    if let Some(bits) = f64_to_f16_exact(value) {
        out.push(0xf9);
        out.extend_from_slice(&bits.to_be_bytes());
    } else if let Some(bits) = f64_to_f32_exact(value) {
        out.push(0xfa);
        out.extend_from_slice(&bits.to_be_bytes());
    } else {
        out.push(0xfb);
        out.extend_from_slice(&value.to_bits().to_be_bytes());
    }
}

/// Append the deterministic encoding of `value` to `out`.
fn encode_value(value: &Value, out: &mut Vec<u8>) -> Result<(), CryptoError> {
    match value {
        Value::Integer(integer) => encode_integer(i128::from(*integer), out)?,
        Value::Bytes(bytes) => {
            encode_head(2, bytes.len() as u64, out);
            out.extend_from_slice(bytes);
        }
        Value::Float(float) => encode_float(*float, out),
        Value::Text(text) => {
            let bytes = text.as_bytes();
            encode_head(3, bytes.len() as u64, out);
            out.extend_from_slice(bytes);
        }
        Value::Bool(flag) => out.push(if *flag { 0xf5 } else { 0xf4 }),
        Value::Null => out.push(0xf6),
        Value::Tag(tag, inner) => {
            encode_head(6, *tag, out);
            encode_value(inner, out)?;
        }
        Value::Array(items) => {
            encode_head(4, items.len() as u64, out);
            for item in items {
                encode_value(item, out)?;
            }
        }
        Value::Map(pairs) => {
            let mut encoded_pairs: Vec<(Vec<u8>, Vec<u8>)> = Vec::with_capacity(pairs.len());
            for (key, map_value) in pairs {
                let mut key_bytes = Vec::new();
                encode_value(key, &mut key_bytes)?;
                let mut value_bytes = Vec::new();
                encode_value(map_value, &mut value_bytes)?;
                encoded_pairs.push((key_bytes, value_bytes));
            }
            // RFC 8949 §4.2.1: bytewise lexicographic order of encoded keys.
            encoded_pairs.sort_by(|left, right| left.0.cmp(&right.0));
            if encoded_pairs
                .windows(2)
                .any(|window| window[0].0 == window[1].0)
            {
                return Err(CryptoError::Malformed);
            }
            encode_head(5, encoded_pairs.len() as u64, out);
            for (key_bytes, value_bytes) in encoded_pairs {
                out.extend_from_slice(&key_bytes);
                out.extend_from_slice(&value_bytes);
            }
        }
        _ => return Err(CryptoError::Malformed),
    }
    Ok(())
}
