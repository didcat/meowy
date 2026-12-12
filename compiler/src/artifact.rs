pub(crate) mod distribution;
pub(crate) mod lock;
pub(crate) mod record;

use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

pub(crate) fn file_digest(path: &Path, limit: u64) -> io::Result<(u64, String)> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let file = fs::File::open(path)?;
    let mut hash = Sha256::new();
    let bytes = io::copy(&mut file.take(limit), &mut hash)?;
    Ok((bytes, format!("sha256:{:x}", hash.finalize())))
}

pub(crate) fn digest_text(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|hash| {
        hash.len() == 64
            && hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

pub(crate) fn member(value: &str) -> bool {
    !value.contains(['\0', '\\'])
        && value
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(super) fn file_hashes_read_at_most_the_requested_number_of_bytes() {
        let dir = crate::driver::Scratch::new(&std::env::temp_dir()).unwrap();
        let path = dir.path.join("data");
        let bytes = "é猫".as_bytes();
        fs::write(&path, bytes).unwrap();
        for size in 0..=bytes.len() + 1 {
            let prefix = &bytes[..size.min(bytes.len())];
            assert_eq!(
                file_digest(&path, size as u64).unwrap(),
                (prefix.len() as u64, digest(prefix))
            );
        }
        assert!(file_digest(&dir.path, u64::MAX).is_err());
    }

    #[test]
    pub(super) fn descriptor_identity_hashes_exact_bytes() {
        let bytes = include_bytes!("../../docs/schemas/examples/distribution.json");
        let expected = "sha256:e5ec9a538d4fcc7ea75eacad3a6f73248981cd85642ead7e99edabb180a4d747";
        assert_eq!(digest(bytes), expected);
        assert_ne!(digest(bytes.strip_suffix(b"\n").unwrap()), expected);
    }
}
