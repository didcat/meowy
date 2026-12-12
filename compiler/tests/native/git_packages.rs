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

pub(crate) fn install(case: &Case, mut packages: Vec<Value>, mut requests: Vec<Value>) {
    let mut lock = lockfiles::empty();
    packages.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    requests.sort_by(|a, b| {
        (a["from"].as_str(), a["alias"].as_str()).cmp(&(b["from"].as_str(), b["alias"].as_str()))
    });
    lock["packages"] = packages.into();
    lock["requests"] = requests.into();
    fs::write(
        case.path.join("mod.lock"),
        serde_json::to_vec(&lock).unwrap(),
    )
    .unwrap();
}

pub(crate) fn reject(case: &Case, code: &str) -> String {
    let result = run(case, &["run"]);
    assert!(result.stdout.is_empty(), "{result:?}");
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let error: Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(error["code"], code, "{error}");
    error["message"].as_str().unwrap().to_owned()
}

#[test]
pub(crate) fn selecting_two_revisions_keeps_separate_modules_and_reuses_shared_edges() {
    let case = Case::new(
        r#"p:@"current";q:@"old";r:@"same";x<p.Code>:true;y<q.Code>:255
        d:@"debug";d.print(x);d.print(y);d.print(p.value.n+q.value.n+r.value.n)"#,
    );
    let p = package(
        &case,
        SOURCE,
        &[
            (
                "mod.mwy",
                r#"->export:{-><Code>:<boolean>;->value:@"./data.mwy"}"#,
            ),
            ("data.mwy", r#"@"debug".print("new");->n:1"#),
        ],
    );
    let q = package(
        &case,
        SOURCE,
        &[
            (
                "mod.mwy",
                r#"->export:{-><Code>:<uint8>;->value:@"./data.mwy"}"#,
            ),
            ("data.mwy", r#"@"debug".print("old");->n:5"#),
        ],
    );
    let mut manifest = String::from("->import:{");
    let mut requests = Vec::new();
    for (name, input) in [("old", &q), ("current", &p), ("same", &p)] {
        manifest.push_str(&format!(
            "->{name}:{{->fetch:\"{SOURCE}\";->hash:{}}};",
            input["revision"]
        ));
        requests.push(request("local:.", name, input));
    }
    manifest.push_str("};->build:{->entry:\"main.mwy\"}");
    fs::write(case.path.join("mod.mwy"), manifest).unwrap();
    install(&case, vec![q, p], requests);
    for profile in ["debug", "release"] {
        let output = run(&case, &["run", "--profile", profile]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"new\nold\ntrue\n255\n7\n");
    }
}

pub(crate) fn declare(case: &Case, alias: &str, package: &Value) {
    let source = &package["source"];
    let hash = &package["revision"];
    let declaration = format!(
        "->import:{{->{alias}:{{->fetch:{source};->hash:{hash}}}}};->build:{{->entry:\"main.mwy\"}}"
    );
    fs::write(case.path.join("mod.mwy"), declaration).unwrap();
}

#[test]
pub(crate) fn nested_git_path_packages_use_the_root_lock_and_their_own_request_ids() {
    let case = Case::new(r#"g:@"geometry";@"debug".print(g.inner.dependency.n)"#);
    let helper = "https://example.com/helper.git";
    let child = package(&case, helper, &[("mod.mwy", "->export:{->n:42}")]);
    let sub = format!(
        "->import:{{->helper:{{->fetch:\"{helper}\";->hash:{}}}}};->export:{{->dependency:@\"helper\"}}",
        child["revision"]
    );
    let pkg = package(
        &case,
        SOURCE,
        &[
            (
                "mod.mwy",
                r#"->import:{->local:{->path:"./sub"}};->export:{->inner:@"local"}"#,
            ),
            ("sub/mod.mwy", &sub),
            ("sub/mod.lock", "ignored"),
        ],
    );
    declare(&case, "geometry", &pkg);
    let mut nested = pkg.clone();
    let origin = key(SOURCE, pkg["revision"].as_str().unwrap(), "sub");
    nested["id"] = origin.clone().into();
    nested["directory"] = "sub".into();
    let packages = vec![pkg.clone(), nested, child.clone()];
    let primary = request("local:.", "geometry", &pkg);
    install(&case, packages.clone(), vec![primary.clone()]);
    assert!(reject(&case, "E503").contains(&origin));
    install(
        &case,
        packages,
        vec![primary, request(&origin, "helper", &child)],
    );
    for profile in ["debug", "release"] {
        let output = run(&case, &["run", "--profile", profile]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"42\n");
    }
}

#[test]
pub(crate) fn selected_package_cycles_and_escaping_paths_are_diagnostics() {
    let case = Case::new(r#"g:@"geometry""#);
    let link = format!(
        "->import:{{->self:{{->fetch:\"{SOURCE}\";->ref:\"main\"}}}};->export:{{->link:@\"self\"}}"
    );
    let pkg = package(&case, SOURCE, &[("mod.mwy", &link)]);
    declare(&case, "geometry", &pkg);
    let mut edge = request(pkg["id"].as_str().unwrap(), "self", &pkg);
    edge["selector"] = json!({"kind":"ref","value":"refs/heads/main"});
    install(
        &case,
        vec![pkg.clone()],
        vec![edge, request("local:.", "geometry", &pkg)],
    );
    assert!(reject(&case, "E502").contains("self"));

    for (source, code) in [
        (r#"->import:{->local:{->path:"../outside"}}"#, "E505"),
        (
            r#"->import:{->aliases:{->a:"../private"}};->export:{}"#,
            "E505",
        ),
        (r#"->export:{->a:@"../missing.mwy"}"#, "E501"),
    ] {
        let pkg = package(&case, SOURCE, &[("mod.mwy", source)]);
        declare(&case, "geometry", &pkg);
        install(
            &case,
            vec![pkg.clone()],
            vec![request("local:.", "geometry", &pkg)],
        );
        assert!(reject(&case, code).contains("escap"));
    }
}

#[test]
pub(crate) fn git_diagnostics_and_panic_sites_use_durable_member_paths() {
    let case = Case::new(r#"g:@"geometry";g.api.fail()"#);
    for (source, code) in [
        ("->n:missing", "E201"),
        ("->n:)", "E002"),
        (r#"->fail<null>:(){@"debug".panic("stop")}"#, "P006"),
    ] {
        let pkg = package(
            &case,
            SOURCE,
            &[
                ("mod.mwy", r#"->export:{->api:@"./api.mwy"}"#),
                ("api.mwy", source),
            ],
        );
        let expected = format!("{}/api.mwy", pkg["id"].as_str().unwrap());
        declare(&case, "geometry", &pkg);
        install(
            &case,
            vec![pkg.clone()],
            vec![request("local:.", "geometry", &pkg)],
        );
        let mut first = None;
        for profile in ["debug", "release"] {
            let output = run(&case, &["run", "--profile", profile]);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(error.contains(code) && error.contains(&expected), "{error}");
            assert!(!error.contains(".meowy-"), "{error}");
            if let Some(previous) = first.replace(error.clone()) {
                assert_eq!(error, previous);
            }
        }
    }
}
