use super::*;
use crate::driver::Scratch;

pub(super) const EXAMPLE: &[u8] =
    include_bytes!("../../../../docs/schemas/examples/distribution.json");

pub(super) fn member_file(path: &str, source: &[u8]) -> Member {
    Member {
        path: path.into(),
        bytes: source.len() as u64,
        digest: digest(source),
    }
}

#[test]
pub(super) fn verifies_installed_members_and_hashes_the_original_descriptor_bytes() {
    let dir = Scratch::new(&std::env::temp_dir()).unwrap();
    let root = &dir.path;
    let exe = root.join("bin/meowy");
    let path = root.join("distribution.json");
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::write(&exe, b"compiler").unwrap();
    assert_eq!(installed(&exe).unwrap(), None);
    let mut input = Descriptor::parse(EXAMPLE).unwrap();
    assert!(input.verify(root).is_err());
    input.inventory.push(member_file("bin/meowy", b"compiler"));
    let mut bytes = serde_json::to_vec(&input).unwrap();
    for _ in 0..2 {
        fs::write(&path, &bytes).unwrap();
        let identity = installed(&exe).unwrap().unwrap();
        assert_eq!(identity.digest, digest(&bytes));
        assert_eq!(identity.version, input.release);
        bytes.push(b'\n');
    }
    fs::write(&exe, b"modified").unwrap();
    assert!(installed(&exe).unwrap_err().contains("sha256:"));
    fs::write(&exe, b"short").unwrap();
    assert!(installed(&exe).unwrap_err().contains("bytes"));
}

#[test]
pub(super) fn rejects_invalid_profile_and_unsafe_or_unsorted_inventory() {
    let mut input = Descriptor::parse(EXAMPLE).unwrap();
    let invalid =
        |input: &Descriptor| Descriptor::parse(&serde_json::to_vec(input).unwrap()).is_err();
    input.inventory.push(member_file("bin/meowy", b"compiler"));
    for name in [
        "../app",
        "/sysroot",
        "bin/meowy",
        "bin/earlier",
        "lib/../x",
        "lib//a",
        "lib\\a",
        "distribution.json",
    ] {
        input.inventory.push(member_file(name, b""));
        assert!(invalid(&input), "{name:?}");
        input.inventory.pop();
    }
    input.inventory[0].bytes = 1 << 53;
    assert!(invalid(&input));
    input.inventory[0].bytes = 8;
    input.link_modes.push("invalid".into());
    assert!(invalid(&input));
    input.link_modes.pop();
    input.version = 2;
    assert!(invalid(&input));
    input.version = 1;
    input.target = "other".into();
    assert!(invalid(&input));
}

#[cfg(unix)]
#[test]
pub(super) fn rejects_symlinks_in_directories_and_terminal_members() {
    let dir = Scratch::new(&std::env::temp_dir()).unwrap();
    let root = &dir.path;
    fs::create_dir(root.join("bin")).unwrap();
    fs::write(root.join("bin/meowy"), b"compiler").unwrap();
    std::os::unix::fs::symlink("bin", root.join("alias")).unwrap();
    std::os::unix::fs::symlink("bin/meowy", root.join("tool")).unwrap();
    for name in ["alias/meowy", "tool"] {
        let err = member_file(name, b"compiler").verify(root).unwrap_err();
        assert!(err.contains("symlink"));
    }
}
