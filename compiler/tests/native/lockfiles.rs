use super::file_modules::case;
use super::projects::{command, rejects};
use super::{Command, fs};
use serde_json::{Value, json};

pub(crate) fn identity() -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_meowy"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let text = String::from_utf8(result.stdout).unwrap();
    let version = text.split_whitespace().nth(1).unwrap();
    let hash = text.split_once("sha256:").unwrap().1;
    let digest = format!("sha256:{}", &hash[..64]);
    json!({"version":version,"digest":digest})
}

pub(crate) fn empty() -> Value {
    json!({"schema":"meowy.lock","version":1,"distribution":identity(),"packages":[],"requests":[]})
}

#[test]
pub(crate) fn locked_projects_require_exact_distribution_label_and_digest_without_rewriting() {
    let tree = case(
        "unresolved",
        &[("mod.mwy", r#"->build:{->entry:"main.mwy"}"#)],
    );
    let path = tree.path.join("mod.lock");
    let current = empty();
    for (name, wrong) in [
        ("version", "other".into()),
        ("digest", format!("sha256:{}", "f".repeat(64))),
    ] {
        let mut lock = current.clone();
        lock["distribution"][name] = Value::String(wrong);
        let bytes = serde_json::to_vec_pretty(&lock).unwrap();
        fs::write(&path, &bytes).unwrap();
        let error = rejects(&tree.path, &["check"], "E507", &path);
        assert!(
            error.contains("distribution") && error.contains("sha256:"),
            "{error}"
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::write(&tree.source, r#"@"debug".print("ok")"#).unwrap();
    let mut bytes = serde_json::to_vec(&current).unwrap();
    bytes.push(b'\n');
    fs::write(&path, &bytes).unwrap();
    let ran = command(&tree.path, &["run", "--profile", "release"]);
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(ran.stdout, b"ok\n");
    fs::hard_link(&path, tree.path.join("alias")).unwrap();
    let blocked = command(&tree.path, &["build", "--output", "alias"]);
    assert_eq!(blocked.status.code(), Some(2), "{blocked:?}");
    assert_eq!(fs::read(tree.path.join("alias")).unwrap(), bytes);
    assert_eq!(fs::read(path).unwrap(), bytes);
}
