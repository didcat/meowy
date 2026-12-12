use super::git_packages::{SOURCE, git, package, run, store};
use super::{Case, fs};
use serde_json::Value;

pub(crate) fn resolve(case: &Case) -> Value {
    let result = run(case, &["deps", "resolve"]);
    assert!(result.status.success(), "{result:?}");
    let bytes = fs::read(case.path.join("mod.lock")).unwrap();
    assert!(bytes.ends_with(b"\n"));
    serde_json::from_slice(&bytes).unwrap()
}

pub(crate) fn rejected(case: &Case, args: &[&str], code: &str) -> String {
    let path = case.path.join("mod.lock");
    let before = fs::read(&path).ok();
    let result = run(case, args);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(result.stdout.is_empty());
    let error: Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(error["code"], code, "{error}");
    assert_eq!(fs::read(path).ok(), before);
    error["message"].as_str().unwrap().into()
}

pub(crate) fn select(case: &Case, source: &str, name: &str, id: &str) {
    let path = store(case, source).join("refs").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("{id}\n")).unwrap();
}

#[test]
pub(crate) fn resolve_peels_annotated_tags_and_preserves_pins_without_consulting_moved_names() {
    let case = Case::new("unresolved");
    let manifest = case.path.join("mod.mwy");
    let input = format!(
        "->import:{{->tagged:{{->fetch:\"{SOURCE}\";->tag:\"v1\"}};->branch:{{->fetch:\"{SOURCE}\";->ref:\"main\"}}}}"
    );
    fs::write(&manifest, &input).unwrap();
    let pkg = package(&case, SOURCE, &[("mod.mwy", "->export:{->n:1}")]);
    let id = pkg["revision"].as_str().unwrap();
    let tag = format!(
        "object {id}\ntype commit\ntag v1\ntagger fixture <test@example.invalid> 1000000000 +0000\n\nrelease\n"
    );
    let annotated = git(
        &store(&case, SOURCE),
        &["hash-object", "-t", "tag", "-w", "--stdin"],
        tag.as_bytes(),
    );
    select(&case, SOURCE, "tags/v1", &annotated);
    select(&case, SOURCE, "heads/main/sub", id);
    rejected(&case, &["deps", "resolve"], "E501");
    fs::rename(
        store(&case, SOURCE).join("refs/heads/main"),
        case.path.join("prior"),
    )
    .unwrap();
    select(&case, SOURCE, "heads/main", id);
    let lock = resolve(&case);
    assert_eq!(lock["packages"], serde_json::json!([pkg]));
    assert_eq!(lock["requests"][0]["selector"]["value"], "refs/heads/main");
    assert_eq!(lock["requests"][1]["selector"]["value"], "v1");
    let next = package(&case, SOURCE, &[("mod.mwy", "->export:{->n:2}")]);
    select(
        &case,
        SOURCE,
        "heads/main",
        next["revision"].as_str().unwrap(),
    );
    select(&case, SOURCE, "tags/v1", next["revision"].as_str().unwrap());
    assert_eq!(resolve(&case), lock);
    assert_eq!(fs::read_to_string(&manifest).unwrap(), input);
    fs::write(&manifest, input.replace("main", "other")).unwrap();
    rejected(&case, &["deps", "resolve"], "E503");
    fs::write(&manifest, "->export:{}").unwrap();
    let pruned = resolve(&case);
    assert!(pruned["packages"].as_array().unwrap().is_empty());
    assert!(pruned["requests"].as_array().unwrap().is_empty());
    assert!(!case.path.join("build").exists());
}
