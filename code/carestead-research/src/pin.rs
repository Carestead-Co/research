// SPDX-License-Identifier: Apache-2.0
//! Refuse an input whose sha256 is not the one its manifest pins. A study
//! reads only what it registered, byte for byte.

use sha2::{Digest, Sha256};

/// The sha256 of `bytes`, as lowercase hex.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// `bytes` when they hash to `pinned`.
///
/// # Errors
///
/// The input's name and both hashes, when they differ.
pub fn verified<'a>(name: &str, bytes: &'a [u8], pinned: &str) -> Result<&'a [u8], String> {
    let got = sha256(bytes);
    if got.eq_ignore_ascii_case(pinned) {
        Ok(bytes)
    } else {
        Err(format!(
            "{name}: sha256 {got}, but the manifest pins {pinned}"
        ))
    }
}

/// Read a file and refuse it unless it hashes to `pinned`.
///
/// # Errors
///
/// An unreadable file, or a hash other than the pinned one.
pub fn read_verified(path: &std::path::Path, pinned: &str) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    verified(&path.display().to_string(), &bytes, pinned)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_hash_passes_and_any_other_is_refused() {
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256(b"abc"), abc);
        assert!(verified("abc", b"abc", abc).is_ok());
        assert!(verified("abc", b"abc", &abc.to_uppercase()).is_ok());
        let err = verified("abd", b"abd", abc).unwrap_err();
        assert!(err.contains("abd") && err.contains(abc), "{err}");
    }
}
