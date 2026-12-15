use std::io::{Read, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SeedCountryInfo {
    pub session_country: Option<String>,
    pub permanent_country: Option<String>,
    pub consistency_version: Option<String>,
    pub has_payload: bool,
    pub has_signature: bool,
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut val = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= buf.len() {
            return Err("Unexpected EOF while reading protobuf varint".to_string());
        }
        let b = buf[*pos];
        *pos += 1;
        val |= ((b & 0x7f) as u64) << shift;
        if (b & 0x80) == 0 {
            return Ok(val);
        }
        shift += 7;
        if shift >= 64 {
            return Err("Protobuf varint overflow".to_string());
        }
    }
}

fn encode_varint(mut val: u64, out: &mut Vec<u8>) {
    loop {
        let byte = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            out.push(byte | 0x80);
        } else {
            out.push(byte);
            break;
        }
    }
}

pub fn inspect_seed_bytes(compressed: &[u8]) -> Result<SeedCountryInfo, String> {
    let mut decoder = zstd::stream::read::Decoder::new(compressed)
        .map_err(|e| format!("Failed to initialize zstd decoder: {e}"))?;
    let mut decompressed = Vec::new();
    decoder
        .read_to_end(&mut decompressed)
        .map_err(|e| format!("Failed to decompress seed: {e}"))?;

    parse_stored_seed_info(&decompressed)
}

pub fn parse_stored_seed_info(buf: &[u8]) -> Result<SeedCountryInfo, String> {
    let mut pos = 0usize;
    let mut info = SeedCountryInfo {
        session_country: None,
        permanent_country: None,
        consistency_version: None,
        has_payload: false,
        has_signature: false,
    };

    while pos < buf.len() {
        let tag = read_varint(buf, &mut pos)?;
        let fnum = tag >> 3;
        let wtype = tag & 7;
        match wtype {
            0 => {
                let _ = read_varint(buf, &mut pos)?;
            }
            1 => {
                if pos + 8 > buf.len() {
                    return Err("Unexpected EOF on fixed64".to_string());
                }
                pos += 8;
            }
            2 => {
                let len = read_varint(buf, &mut pos)? as usize;
                if pos + len > buf.len() {
                    return Err("Unexpected EOF on length-delimited field".to_string());
                }
                let slice = &buf[pos..pos + len];
                pos += len;
                match fnum {
                    1 => info.has_payload = !slice.is_empty(),
                    2 => info.has_signature = !slice.is_empty(),
                    6 => info.session_country = Some(String::from_utf8_lossy(slice).into_owned()),
                    7 => info.permanent_country = Some(String::from_utf8_lossy(slice).into_owned()),
                    8 => info.consistency_version = Some(String::from_utf8_lossy(slice).into_owned()),
                    _ => {}
                }
            }
            5 => {
                if pos + 4 > buf.len() {
                    return Err("Unexpected EOF on fixed32".to_string());
                }
                pos += 4;
            }
            _ => return Err(format!("Unsupported protobuf wire type: {wtype}")),
        }
    }

    Ok(info)
}

pub fn rewrite_seed_country_protobuf(buf: &[u8], target_country: &str) -> Result<(Vec<u8>, bool), String> {
    let mut pos = 0usize;
    let mut out = Vec::with_capacity(buf.len());
    let mut seen_6 = false;
    let mut seen_7 = false;
    let mut changed = false;
    let target_bytes = target_country.as_bytes();

    while pos < buf.len() {
        let start = pos;
        let tag = read_varint(buf, &mut pos)?;
        let fnum = tag >> 3;
        let wtype = tag & 7;
        match wtype {
            0 => {
                let _ = read_varint(buf, &mut pos)?;
                out.extend_from_slice(&buf[start..pos]);
            }
            1 => {
                if pos + 8 > buf.len() {
                    return Err("Unexpected EOF on fixed64".to_string());
                }
                pos += 8;
                out.extend_from_slice(&buf[start..pos]);
            }
            2 => {
                let len = read_varint(buf, &mut pos)? as usize;
                if pos + len > buf.len() {
                    return Err("Unexpected EOF on length-delimited field".to_string());
                }
                let slice = &buf[pos..pos + len];
                pos += len;
                if fnum == 6 || fnum == 7 {
                    if fnum == 6 {
                        seen_6 = true;
                    } else {
                        seen_7 = true;
                    }
                    if slice != target_bytes {
                        changed = true;
                    }
                    encode_varint((fnum << 3) | 2, &mut out);
                    encode_varint(target_bytes.len() as u64, &mut out);
                    out.extend_from_slice(target_bytes);
                } else {
                    out.extend_from_slice(&buf[start..pos]);
                }
            }
            5 => {
                if pos + 4 > buf.len() {
                    return Err("Unexpected EOF on fixed32".to_string());
                }
                pos += 4;
                out.extend_from_slice(&buf[start..pos]);
            }
            _ => return Err(format!("Unsupported protobuf wire type: {wtype}")),
        }
    }

    if !seen_6 {
        encode_varint((6 << 3) | 2, &mut out);
        encode_varint(target_bytes.len() as u64, &mut out);
        out.extend_from_slice(target_bytes);
        changed = true;
    }
    if !seen_7 {
        encode_varint((7 << 3) | 2, &mut out);
        encode_varint(target_bytes.len() as u64, &mut out);
        out.extend_from_slice(target_bytes);
        changed = true;
    }

    Ok((out, changed))
}

pub fn patch_seed_file(path: &Path, target_country: &str) -> Result<bool, String> {
    let raw = std::fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let mut decoder = zstd::stream::read::Decoder::new(raw.as_slice())
        .map_err(|e| format!("Failed to decode zstd {}: {e}", path.display()))?;
    let mut decompressed = Vec::new();
    decoder
        .read_to_end(&mut decompressed)
        .map_err(|e| format!("Failed to decompress {}: {e}", path.display()))?;

    let (patched, changed) = rewrite_seed_country_protobuf(&decompressed, target_country)?;
    if !changed {
        return Ok(false);
    }

    let mut encoder = zstd::stream::write::Encoder::new(Vec::new(), 3)
        .map_err(|e| format!("Failed to create zstd encoder: {e}"))?;
    encoder
        .write_all(&patched)
        .map_err(|e| format!("Failed to compress patched seed: {e}"))?;
    let compressed = encoder
        .finish()
        .map_err(|e| format!("Failed to finish zstd compression: {e}"))?;

    std::fs::write(path, compressed)
        .map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_field_bytes(fnum: u64, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        encode_varint((fnum << 3) | 2, &mut out);
        encode_varint(data.len() as u64, &mut out);
        out.extend_from_slice(data);
        out
    }

    #[test]
    fn rewrites_country_preserving_payload_and_signature() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&make_field_bytes(1, b"signed_payload_abc"));
        raw.extend_from_slice(&make_field_bytes(2, b"sig_96_bytes"));
        raw.extend_from_slice(&make_field_bytes(6, b"cn"));
        raw.extend_from_slice(&make_field_bytes(7, b"cn"));
        raw.extend_from_slice(&make_field_bytes(8, b"157.0.8103.79"));

        let (patched, changed) = rewrite_seed_country_protobuf(&raw, "us").unwrap();
        assert!(changed);

        let info = parse_stored_seed_info(&patched).unwrap();
        assert_eq!(info.session_country.as_deref(), Some("us"));
        assert_eq!(info.permanent_country.as_deref(), Some("us"));
        assert_eq!(info.consistency_version.as_deref(), Some("157.0.8103.79"));
        assert!(info.has_payload);
        assert!(info.has_signature);

        // Verify field 1 & 2 exact bytes remain intact
        assert!(patched.windows(b"signed_payload_abc".len()).any(|w| w == b"signed_payload_abc"));
        assert!(patched.windows(b"sig_96_bytes".len()).any(|w| w == b"sig_96_bytes"));
    }

    #[test]
    fn zstd_round_trip_inspect() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&make_field_bytes(1, b"payload"));
        raw.extend_from_slice(&make_field_bytes(6, b"cn"));
        raw.extend_from_slice(&make_field_bytes(7, b"hk"));

        let mut encoder = zstd::stream::write::Encoder::new(Vec::new(), 3).unwrap();
        encoder.write_all(&raw).unwrap();
        let compressed = encoder.finish().unwrap();

        let info = inspect_seed_bytes(&compressed).unwrap();
        assert_eq!(info.session_country.as_deref(), Some("cn"));
        assert_eq!(info.permanent_country.as_deref(), Some("hk"));
    }
}
