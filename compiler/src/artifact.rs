pub(crate) mod lock;
pub(crate) mod record;

use sha2::{Digest, Sha256};

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(super) fn descriptor_identity_hashes_exact_bytes() {
        let bytes = include_bytes!("../../docs/schemas/examples/distribution.json");
        let expected = "sha256:e5ec9a538d4fcc7ea75eacad3a6f73248981cd85642ead7e99edabb180a4d747";
        assert_eq!(digest(bytes), expected);
        assert_ne!(digest(bytes.strip_suffix(b"\n").unwrap()), expected);
    }
}
