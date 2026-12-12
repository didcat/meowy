use super::{Case, Command, Output, fs, lockfiles};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub(crate) const SOURCE: &str = "https://example.com/geometry.git";

pub(crate) fn git(repo: &Path, args: &[&str], data: &[u8]) -> String {
    let mut child = Command::new("/usr/bin/git")
        .current_dir(repo)
        .env_clear()
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{args:?}: {result:?}");
    String::from_utf8(result.stdout).unwrap().trim_end().into()
}

pub(crate) fn store(case: &Case, source: &str) -> PathBuf {
    case.path
        .join("cache/meowy/git")
        .join(format!("{:x}", Sha256::digest(source.as_bytes())))
}

pub(crate) fn key(source: &str, revision: &str, directory: &str) -> String {
    format!(
        "git:{:x}",
        Sha256::digest(format!("{source}\0{revision}\0{directory}"))
    )
}

pub(crate) fn package(case: &Case, source: &str, files: &[(&str, &str)]) -> Value {
    let repo = store(case, source);
    fs::create_dir_all(&repo).unwrap();
    git(
        &repo,
        &[
            "init",
            "--bare",
            "-q",
            "--template=",
            "--object-format=sha1",
        ],
        b"",
    );
    git(&repo, &["read-tree", "--empty"], b"");
    let mut hash = Sha256::new();
    hash.update(b"meowy-tree-v1\0");
    let mut inputs = files.to_vec();
    inputs.sort_unstable();
    for (name, data) in inputs {
        let blob = git(&repo, &["hash-object", "-w", "--stdin"], data.as_bytes());
        git(
            &repo,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("100644,{blob},{name}"),
            ],
            b"",
        );
        hash.update((name.len() as u32).to_be_bytes());
        hash.update(name);
        hash.update([0]);
        hash.update((data.len() as u64).to_be_bytes());
        hash.update(data);
    }
    let tree = git(&repo, &["write-tree"], b"");
    let author = "fixture <test@example.invalid> 1000000000 +0000";
    let raw = format!("tree {tree}\nauthor {author}\ncommitter {author}\n\nfixture\n");
    let revision = git(
        &repo,
        &["hash-object", "-w", "--stdin", "-t", "commit"],
        raw.as_bytes(),
    );
    let digest = format!("sha256:{:x}", hash.finalize());
    json!({"source":source,"revision":revision,"id":key(source,&revision,"."),"directory":".","digest":digest})
}

pub(crate) fn request(from: &str, alias: &str, package: &Value) -> Value {
    json!({"from":from,"alias":alias,"fetch":package["source"],"package":package["id"],
        "selector":{"kind":"hash","value":package["revision"]}})
}

pub(crate) fn run(case: &Case, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_meowy"))
        .current_dir(&case.path)
        .env("XDG_CACHE_HOME", case.path.join("cache"))
        .env("GIT_OBJECT_DIRECTORY", "invalid")
        .env("GIT_CONFIG_COUNT", "invalid")
        .args(args)
        .args(["--json", "--quiet", "--offline"])
        .output()
        .unwrap()
}

#[test]
pub(crate) fn exact_git_content_is_required_before_loading_the_public_facade() {
    let case = Case::new(r#"m:@"geometry";@"debug".print(m.api.n)"#);
    let pkg = package(
        &case,
        SOURCE,
        &[
            ("mod.mwy", r#"->export:{->api:@"./api.mwy"}"#),
            ("api.mwy", r#"@"debug".print("remote");->n:11"#),
            ("unused", "bytes\r\n"),
            ("mod.lock", "included as bytes only"),
        ],
    );
    let revision = &pkg["revision"];
    fs::write(case.path.join("mod.mwy"),format!("->import:{{->geometry:{{->fetch:\"{SOURCE}\";->hash:{revision}}}}};->build:{{->entry:\"main.mwy\"}}")).unwrap();
    let mut lock = lockfiles::empty();
    lock["requests"] = json!([request("local:.", "geometry", &pkg)]);
    lock["packages"] = json!([pkg]);
    let path = case.path.join("mod.lock");
    let mut wrong = lock.clone();
    wrong["packages"][0]["digest"] = format!("sha256:{}", "0".repeat(64)).into();
    for profile in ["debug", "release"] {
        for (input, expected) in [(&wrong, 1), (&lock, 0)] {
            let bytes = serde_json::to_vec(input).unwrap();
            fs::write(&path, &bytes).unwrap();
            let output = run(&case, &["run", "--profile", profile]);
            assert_eq!(output.status.code(), Some(expected), "{output:?}");
            assert_eq!(fs::read(&path).unwrap(), bytes);
            if expected == 0 {
                assert_eq!(output.stdout, b"remote\n11\n");
                assert!(output.stderr.is_empty());
            } else {
                let diag: Value = serde_json::from_slice(&output.stderr).unwrap();
                assert_eq!(diag["code"], "E504");
                let message = diag["message"].as_str().unwrap();
                for text in [
                    SOURCE,
                    revision.as_str().unwrap(),
                    pkg["digest"].as_str().unwrap(),
                ] {
                    assert!(message.contains(text), "{message}");
                }
                assert!(output.stdout.is_empty());
            }
        }
    }
}
