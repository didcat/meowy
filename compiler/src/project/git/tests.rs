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
        let code = object_size(header, "id", "tree").unwrap_err().code;
        assert_eq!(code, "B002", "{header:?}");
    }
    assert_eq!(
        object_size("id missing\n", "id", "tree").unwrap_err().code,
        "E501"
    );
}
