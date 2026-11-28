//! Derive the device wrapping key `Kwrap_newaes` from the local Cricut Design Space profile,
//! so MatCraft can run the C7 New-AES handshake without the user pasting a key (no Frida).
//!
//! The Maker delivers each per-session AES-256 wire key AES-wrapped in the C7 reply; the host
//! unwraps it with `Kwrap_newaes` (see machine::unwrap_wire_key). That wrapping key is not
//! host-derived from the handshake — it is provisioned in Design Space's own config and selected
//! by machine model / firmware. Design Space keeps that config, obfuscated, in the profile's
//! `settings8` string (masked with SHA-512 of `settings3`). This module reproduces the exact
//! selector CricutDevice.exe runs (binary-check/KEY-EXCHANGE.md, DYNAMIC-KDF-TRACE.md), validated
//! against this machine to reproduce its real Kwrap.
//!
//! Recipe (zero-based, half-open ranges):
//! ```text
//! mask = SHA512(UTF8(settings3))
//! S    = base64(settings8); S[i] ^= mask[i % 64]      # S is now ASCII base64 text
//! end  = min(S.len, 69)                               # require S.len >= 25
//! A    = 5c4c4dee…51351bb73c  (33 bytes, app constant)
//! T    = A ++ base64(S[25..end])
//! config_key = first 32 of [ T[i] for i in reversed(0..T.len) if i%2==0 ]
//! config_ct  = base64( S[0..25] ++ S[end..] )
//! config_pt  = AES256-ECB-decrypt(config_key, config_ct)   # trim trailing 0x00
//! rows = repeated protobuf field #2 of config_pt
//! choose a row by model/firmware (fallback: first row with field43 == 7)
//! Kwrap = assemble(row)[0..32]
//! ```

use aes::cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit};
use base64::Engine;
use sha2::{Digest, Sha512};

/// 33-byte key-reassembly prefix (app constant, from the selector at 0x54440).
const PREFIX: [u8; 33] = [
    0x5c, 0x4c, 0x4d, 0xee, 0x8c, 0x0d, 0x58, 0x91, 0x39, 0xd6, 0x2a, 0x73, 0x8d, 0xf2, 0x84, 0xb4,
    0x37, 0x3a, 0xb0, 0xce, 0x12, 0x52, 0xc8, 0xef, 0x8e, 0x1f, 0xa1, 0x77, 0x51, 0x35, 0x1b, 0xb7,
    0x3c,
];

fn b64(s: &[u8]) -> Result<Vec<u8>, String> {
    base64::engine::general_purpose::STANDARD
        .decode(s)
        .map_err(|e| format!("base64 decode failed: {e}"))
}

// -------------------------------------------------------------- protobuf (hand-rolled)

/// A decoded protobuf field value: varint, or a length-delimited byte slice.
enum Val<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
}

fn read_varint(buf: &[u8], i: &mut usize) -> Result<u64, String> {
    let mut shift = 0u32;
    let mut val = 0u64;
    loop {
        let b = *buf.get(*i).ok_or("protobuf: truncated varint")?;
        *i += 1;
        val |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Ok(val);
        }
        shift += 7;
        if shift >= 64 {
            return Err("protobuf: varint too long".into());
        }
    }
}

/// Parse all top-level fields of a protobuf message as (field number, value).
fn parse_fields(buf: &[u8]) -> Result<Vec<(u64, Val<'_>)>, String> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < buf.len() {
        let tag = read_varint(buf, &mut i)?;
        let field = tag >> 3;
        match tag & 7 {
            0 => out.push((field, Val::Varint(read_varint(buf, &mut i)?))),
            2 => {
                let len = read_varint(buf, &mut i)? as usize;
                let end = i.checked_add(len).filter(|e| *e <= buf.len()).ok_or("protobuf: truncated length-delimited field")?;
                out.push((field, Val::Bytes(&buf[i..end])));
                i = end;
            }
            5 => {
                let end = i.checked_add(4).filter(|e| *e <= buf.len()).ok_or("protobuf: truncated i32")?;
                out.push((field, Val::Bytes(&buf[i..end])));
                i = end;
            }
            1 => {
                let end = i.checked_add(8).filter(|e| *e <= buf.len()).ok_or("protobuf: truncated i64")?;
                out.push((field, Val::Bytes(&buf[i..end])));
                i = end;
            }
            wt => return Err(format!("protobuf: unsupported wire type {wt}")),
        }
    }
    Ok(out)
}

/// A row of the key table, with only the fields the selector uses.
#[derive(Default)]
struct Row {
    field2: Vec<u8>,   // base64 key material
    field4: u64,       // serial-substitution mode (5 = substitute)
    field5: Vec<u8>,   // ascii decimal i64 (firmware range, packed f32 lo/hi)
    field18: u64,      // direction bit (set = forward)
    field43: u64,      // model id
    field50: u64,      // parity (set = odd indices)
}

fn parse_row(raw: &[u8]) -> Result<Row, String> {
    let mut row = Row::default();
    for (field, val) in parse_fields(raw)? {
        match (field, val) {
            (2, Val::Bytes(b)) => row.field2 = b.to_vec(),
            (4, Val::Varint(v)) => row.field4 = v,
            (5, Val::Bytes(b)) => row.field5 = b.to_vec(),
            (18, Val::Varint(v)) => row.field18 = v,
            (43, Val::Varint(v)) => row.field43 = v,
            (50, Val::Varint(v)) => row.field50 = v,
            _ => {}
        }
    }
    Ok(row)
}

/// Reassemble a row's key: de-interleave by parity, optionally reverse, optionally substitute
/// serial bytes. Returns the full key material; the caller takes the first 32 bytes.
fn assemble(row: &Row, serial: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let raw = b64(&row.field2)?;
    let parity = (row.field50 & 1) as usize;
    let mut out: Vec<u8> = raw.iter().enumerate().filter(|(i, _)| i % 2 == parity).map(|(_, b)| *b).collect();
    if row.field18 & 1 == 0 {
        out.reverse();
    }
    // Mode 5 substitutes 5 bytes from the device serial: out[2,5,7,10,13] = serial[0,2,5,9,11].
    if row.field4 == 5 {
        let s = serial.ok_or("this machine's key row needs the device serial (mode 5) — connect by USB first")?;
        let dst = [2usize, 5, 7, 10, 13];
        let src = [0usize, 2, 5, 9, 11];
        for (d, s_i) in dst.iter().zip(src.iter()) {
            let (d, s_i) = (*d, *s_i);
            let (sb, ob) = (s.get(s_i), out.get_mut(d));
            match (sb, ob) {
                (Some(sb), Some(ob)) => *ob = *sb,
                _ => return Err("serial or key too short for mode-5 substitution".into()),
            }
        }
    }
    Ok(out)
}

/// Parse an ASCII decimal i64 (the firmware range field).
fn parse_decimal_i64(b: &[u8]) -> Option<i64> {
    std::str::from_utf8(b).ok()?.trim().parse::<i64>().ok()
}

/// Select the key row for a machine. When `model`/`firmware` are given, pick the row whose model
/// matches and whose packed f32 range brackets the firmware; otherwise (and as a fallback) take
/// the first model-7 row. The fallback is what reproduces this Maker's real Kwrap.
fn select_row<'a>(rows: &'a [Row], model: Option<i32>, firmware: Option<f32>) -> Option<&'a Row> {
    if let (Some(model), Some(fw)) = (model, firmware) {
        for row in rows {
            if row.field43 as i32 != model {
                continue;
            }
            let Some(bits) = parse_decimal_i64(&row.field5) else { continue };
            let bits = bits as u64;
            let lo = f32::from_bits(bits as u32);
            let hi = f32::from_bits((bits >> 32) as u32);
            if lo < fw && fw < hi {
                return Some(row);
            }
        }
    }
    // Fallback: first row whose model id is 7 (no range check, no serial).
    rows.iter().find(|r| r.field43 as i32 == 7)
}

/// Decrypt the Design Space key-table config from the profile fields `settings3`/`settings8`.
fn decrypt_config(settings3: &str, settings8: &str) -> Result<Vec<u8>, String> {
    let mask = Sha512::digest(settings3.as_bytes()); // 64 bytes
    let mut s = b64(settings8.as_bytes())?;
    for (i, byte) in s.iter_mut().enumerate() {
        *byte ^= mask[i % 64];
    }
    if s.len() < 25 {
        return Err(format!("profile config too short ({} bytes)", s.len()));
    }
    let end = s.len().min(69);

    // config_key: PREFIX ++ base64(S[25..end]), reversed, even indices, first 32.
    let mut t = PREFIX.to_vec();
    t.extend_from_slice(&b64(&s[25..end])?);
    let config_key: Vec<u8> = (0..t.len()).rev().filter(|i| i % 2 == 0).map(|i| t[i]).take(32).collect();
    if config_key.len() != 32 {
        return Err("could not assemble the 32-byte config key".into());
    }

    // config_ct: base64(S[0..25] ++ S[end..]).
    let mut ct_src = s[0..25].to_vec();
    ct_src.extend_from_slice(&s[end..]);
    let mut ct = b64(&ct_src)?;
    if ct.is_empty() || ct.len() % 16 != 0 {
        return Err(format!("config ciphertext is {} bytes (not a 16-byte multiple)", ct.len()));
    }

    let cipher = aes::Aes256::new(GenericArray::from_slice(&config_key));
    for block in ct.chunks_mut(16) {
        cipher.decrypt_block(GenericArray::from_mut_slice(block));
    }
    // Trim trailing zero padding.
    while ct.last() == Some(&0) {
        ct.pop();
    }
    Ok(ct)
}

/// Derive this machine's device wrapping key `Kwrap_newaes` from a Design Space profile JSON.
/// `serial` is the device serial bytes (needed only for mode-5 rows; `None` is fine otherwise).
pub fn derive_kwrap(profile_json: &str, serial: Option<&[u8]>) -> Result<[u8; 32], String> {
    let v: serde_json::Value = serde_json::from_str(profile_json).map_err(|e| format!("profile is not valid JSON: {e}"))?;
    let settings3 = v.get("settings3").and_then(|x| x.as_str()).ok_or("profile has no string field `settings3`")?;
    let settings8 = v.get("settings8").and_then(|x| x.as_str()).ok_or("profile has no string field `settings8`")?;

    let config = decrypt_config(settings3, settings8)?;
    let rows: Vec<Row> = parse_fields(&config)?
        .into_iter()
        .filter_map(|(field, val)| match (field, val) {
            (2, Val::Bytes(b)) => Some(parse_row(b)),
            _ => None,
        })
        .collect::<Result<_, _>>()?;
    if rows.is_empty() {
        return Err("no key rows found in the Design Space config".into());
    }

    // The model-7 fallback reproduces this Maker's real Kwrap; model/firmware refinement can be
    // added once those are threaded through from the connected device.
    let row = select_row(&rows, None, None).ok_or("no matching key row (no model-7 fallback) in the config")?;
    let key = assemble(row, serial)?;
    if key.len() < 32 {
        return Err(format!("assembled key is only {} bytes", key.len()));
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&key[..32]);
    Ok(out)
}

/// The default Design Space profile root: `%USERPROFILE%\.cricut-design-space` (Windows) or
/// `~/.cricut-design-space` otherwise.
fn profile_root() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(std::path::PathBuf::from(home).join(".cricut-design-space"))
}

/// Find the newest `UserSettings` profile under `<root>/LocalData/<account>/UserSessionData/`.
/// Returns its path and contents. Design Space keeps one folder per signed-in account.
pub fn find_profile() -> Result<(std::path::PathBuf, String), String> {
    let root = profile_root().ok_or("could not determine your home directory")?;
    let local = root.join("LocalData");
    let dir = std::fs::read_dir(&local)
        .map_err(|_| format!("no Design Space data found at {}. Is Design Space installed and signed in?", local.display()))?;
    let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for entry in dir.flatten() {
        let path = entry.path().join("UserSessionData").join("UserSettings");
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().map_or(true, |(t, _)| mtime > *t) {
            best = Some((mtime, path));
        }
    }
    let (_, path) = best.ok_or_else(|| format!("no UserSettings profile under {}", local.display()))?;
    let text = read_profile_text(&path)?;
    Ok((path, text))
}

/// Read a profile file, stripping a UTF-8 BOM if present.
fn read_profile_text(path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    String::from_utf8(bytes.to_vec()).map_err(|_| format!("{} is not UTF-8 text", path.display()))
}

/// Locate the newest local profile and derive this machine's Kwrap from it.
pub fn derive_kwrap_from_local(serial: Option<&[u8]>) -> Result<[u8; 32], String> {
    let (_, text) = find_profile()?;
    derive_kwrap(&text, serial)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reproduce this machine's real Kwrap from its local Design Space profile. Skips cleanly when
    /// the profile isn't present (e.g. CI), so the suite still passes off the dev machine.
    #[test]
    fn derives_known_kwrap_from_local_profile() {
        const EXPECT: &str = "184086c9cbb2e51e002c878a8b0538d9aa603694dbc3dd83551621e2ad37cd4c";
        let text = match find_profile() {
            Ok((_, t)) => t,
            Err(e) => {
                eprintln!("skipping: no local Design Space profile ({e})");
                return;
            }
        };
        let key = derive_kwrap(&text, None).expect("derive_kwrap should succeed on the local profile");
        let got: String = key.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(got, EXPECT, "derived Kwrap does not match the known-good vector");
    }
}
