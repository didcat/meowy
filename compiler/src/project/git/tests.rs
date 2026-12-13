use super::*;

pub(super) fn repository_fixture() -> Scratch {
    let dir = Scratch::new(&env::temp_dir()).unwrap();
    let init = command()
        .unwrap()
        .current_dir(&dir.path)
        .args([
            "init",
            "--bare",
            "--quiet",
            "--template=",
            "--object-format=sha1",
        ])
        .output()
        .unwrap();
    assert!(init.status.success(), "{init:?}");
    dir
}

pub(super) fn put(dir: &Scratch, kind: &str, data: &[u8]) -> String {
    let mut child = command()
        .unwrap()
        .current_dir(&dir.path)
        .args(["hash-object", "-t", kind, "--literally", "-w", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim_end().into()
}

pub(super) fn commit(dir: &Scratch, tree: &str) -> String {
    let identity = "fixture <test@example.invalid> 1000000000 +0000";
    put(
        dir,
        "commit",
        format!("tree {tree}\nauthor {identity}\ncommitter {identity}\n\nfixture\n").as_bytes(),
    )
}

#[test]
pub(super) fn exact_commit_and_blob_reads_ignore_repository_settings_and_replace_refs() {
    let dir = repository_fixture();
    let bytes = b"raw\0\xff\r\n";
    let blob = put(&dir, "blob", bytes);
    let other = put(&dir, "blob", b"replacement");
    let tree = put(&dir, "tree", b"");
    let revision = commit(&dir, &tree);
    fs::create_dir_all(dir.path.join("refs/replace")).unwrap();
    fs::write(
        dir.path.join("refs/replace").join(&blob),
        format!("{other}\n"),
    )
    .unwrap();
    fs::write(dir.path.join("config"), "unreadable as a Git config").unwrap();

    Objects::read(&dir.path, |git| {
        assert_eq!(git.root(&revision)?, tree);
        assert_eq!(git.object(&blob, "blob")?, bytes);
        assert_eq!(git.object(&tree, "tree")?, b"");
        Ok(())
    })
    .unwrap();
}

#[test]
pub(super) fn invalid_missing_and_excessive_objects_fail_closed() {
    let dir = repository_fixture();
    let blob = put(&dir, "blob", b"abc");
    for id in [
        blob.as_str(),
        "main",
        "00112233445566778899aabbccddeeff00112233",
    ] {
        let error = Objects::read(&dir.path, |git| git.root(id)).unwrap_err();
        assert_eq!(error.code, "E501");
    }
    let error = Objects::read(&dir.path, |git| {
        git.remaining = 2;
        git.object(&blob, "blob")
    })
    .unwrap_err();
    assert_eq!(error.code, "B001");
    fs::write(dir.path.join("objects/info/alternates"), "/other").unwrap();
    let error = Objects::read(&dir.path, |git| git.root(&blob)).unwrap_err();
    assert!(error.message.contains("self-contained"));
}

#[test]
pub(super) fn missing_or_malformed_protocol_output_is_not_a_source_diagnostic() {
    for header in [
        "",
        "other blob 2\n",
        "id blob 2",
        "id tree\n",
        "id unknown 3\n",
    ] {
        let code = object_header(header, "id", &["tree"]).unwrap_err().code;
        assert_eq!(code, "B002", "{header:?}");
    }
    assert_eq!(
        object_header("id missing\n", "id", &["tree"])
            .unwrap_err()
            .code,
        "E501"
    );
}

pub(super) fn entry(mode: &str, name: &[u8], id: &str) -> Vec<u8> {
    let mut bytes = format!("{mode} ").into_bytes();
    bytes.extend(name);
    bytes.push(0);
    for pair in id.as_bytes().as_chunks::<2>().0 {
        bytes.push(u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap());
    }
    bytes
}

pub(super) fn digest(dir: &Scratch, data: &[u8]) -> Result<String> {
    let tree = put(dir, "tree", data);
    let id = commit(dir, &tree);
    Objects::read(&dir.path, |git| tree::Tree::read(git, &id)).map(|tree| tree.digest())
}

#[test]
pub(super) fn tree_digest_covers_exact_blob_bytes_modes_and_unsigned_utf8_order() {
    let dir = repository_fixture();
    let x = put(&dir, "blob", b"x");
    for (tree, expected) in [
        (
            vec![],
            "66d75c09a27d99f1e01864c1cb596068e86c763a6efd3afbbb4ea9f5ac33a324",
        ),
        (
            entry("100644", b"a", &x),
            "e0dfa6e56b351e70106ff0be5ac8587847f7cebb795edd1c6efb4d01d714dca8",
        ),
        (
            entry("100755", b"a", &x),
            "7a2e30c3fa4a02fbe47a2894e7b3cba65a8655f5d3e08c6a475a9c782f4f23de",
        ),
    ] {
        assert_eq!(digest(&dir, &tree).unwrap(), format!("sha256:{expected}"));
    }
    let binary = put(&dir, "blob", b"\0\xff");
    let sub = put(&dir, "tree", &entry("100644", b"z", &binary));
    let repo = [
        entry("100755", b"lib-1", &put(&dir, "blob", b"bin\r\n")),
        entry("40000", b"lib", &sub),
        entry(
            "100644",
            b"mod.lock",
            &put(&dir, "blob", b"ignored but included"),
        ),
        entry("100644", "é".as_bytes(), &put(&dir, "blob", b"")),
    ]
    .concat();
    assert_eq!(
        digest(&dir, &repo).unwrap(),
        "sha256:8a5a5d9bad2912b02e6f1e86253382eae94d43c8cd3df83cb16173811d0e06eb"
    );
}

#[test]
pub(super) fn malformed_or_unavailable_tree_members_never_produce_a_digest() {
    let dir = repository_fixture();
    let x = put(&dir, "blob", b"x");
    let a = entry("100644", b"a", &x);
    for invalid in [
        entry("120000", b"link", &x),
        entry("160000", b"submodule", &x),
        entry("100664", b"unknown", &x),
        entry("40000", b"wrong_type", &x),
        entry("100644", b".", &x),
        entry("100644", b"..", &x),
        entry("100644", b"foo/bar", &x),
        entry("100644", b"\xff", &x),
        entry("100644", b"", &x),
        entry("100644", b"missing", &"f".repeat(40)),
        [a.clone(), a.clone()].concat(),
        a[..a.len() - 1].to_owned(),
    ] {
        assert_eq!(digest(&dir, &invalid).unwrap_err().code, "E501");
    }
}

#[test]
pub(super) fn extracted_bytes_and_modes_live_only_for_the_snapshot_lifetime() {
    use std::os::unix::fs::PermissionsExt;
    let dir = repository_fixture();
    let binary = b"\xff\0exact\r\n";
    let file = put(&dir, "blob", binary);
    let nested = put(&dir, "tree", &entry("100755", b"tool", &file));
    let tree = put(
        &dir,
        "tree",
        &[
            entry("40000", b"lib", &nested),
            entry("100644", b"plain", &file),
        ]
        .concat(),
    );
    let revision = commit(&dir, &tree);
    let snapshot = Objects::read(&dir.path, |git| tree::Tree::read(git, &revision))
        .unwrap()
        .stage()
        .unwrap();
    let root = snapshot.path.clone();
    assert_eq!(root.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    for (name, mode) in [("plain", 0o644), ("lib/tool", 0o755)] {
        let path = root.join(name);
        assert_eq!(fs::read(&path).unwrap(), binary);
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, mode);
    }
    assert!(!root.join(".git").exists());
    drop(snapshot);
    assert!(!root.exists());
}

#[test]
pub(super) fn extraction_rechecks_even_an_internally_invalid_member() {
    for path in ["../escape", "/absolute", ".git/config", "dir//file"] {
        let file = tree::Blob {
            executable: false,
            data: Vec::new(),
        };
        let input = tree::Tree {
            files: [(path.to_owned(), file)].into(),
        };
        assert_eq!(input.stage().err().unwrap().code, "E501");
    }
}

#[test]
pub(super) fn peeling_requires_a_commit_and_checks_declared_target_types() {
    let dir = repository_fixture();
    let tree = put(&dir, "tree", b"");
    let id = commit(&dir, &tree);
    let tag = |target: &str, kind: &str| {
        let text = format!("object {target}\ntype {kind}\ntag example\n\nmessage\n");
        put(&dir, "tag", text.as_bytes())
    };
    let valid = tag(&id, "commit");
    Objects::read(&dir.path, |git| {
        assert_eq!(git.peel(id.clone())?, id);
        assert_eq!(git.peel(valid.clone())?, id);
        Ok(())
    })
    .unwrap();
    for bad in [
        tree.clone(),
        tag(&tree, "tree"),
        tag(&id, "tag"),
        tag(&valid, "commit"),
        tag("main", "commit"),
        put(&dir, "tag", b"missing"),
    ] {
        let error = Objects::read(&dir.path, |git| git.peel(bad)).unwrap_err();
        assert_eq!(error.code, "E501", "{}", error.message);
    }
}
