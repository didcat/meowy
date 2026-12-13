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

pub(crate) fn branch(case: &Case, source: &str, body: &str) -> String {
    let pkg = package(case, source, &[("mod.mwy", body)]);
    let id = pkg["revision"].as_str().unwrap();
    select(case, source, "heads/main", id);
    id.to_owned()
}

pub(crate) fn request(source: &str, name: &str) -> String {
    format!("->{name}:{{->fetch:\"{source}\";->ref:\"main\"}}")
}

#[test]
pub(crate) fn named_updates_preserve_shared_requests_and_advance_exclusive_requests() {
    let case = Case::new(
        r#"l:@"left";r:@"right";d:@"debug";d.print(l.own.n);d.print(l.common.child.n);d.print(r.common.child.n)"#,
    );
    let common = "https://example.com/common.git";
    let leaf = "https://example.com/leaf.git";
    let root = case.path.join("mod.mwy");
    let other = case.path.join("other/mod.mwy");
    fs::create_dir(case.path.join("other")).unwrap();
    let project = format!(
        "->import:{{{};->right:{{->path:\"other\"}}}};->build:{{->entry:\"main.mwy\"}}",
        request(SOURCE, "left")
    );
    fs::write(&root, &project).unwrap();

    let parent = format!(
        "->import:{{{}}};->export:{{->common:@\"common\"}}",
        request(common, "common")
    );
    fs::write(&other, &parent).unwrap();
    let left = format!(
        "->import:{{{};{}}};->export:{{->common:@\"common\";->own:@\"own\"}}",
        request(common, "common"),
        request(leaf, "own")
    );
    branch(&case, SOURCE, &left);
    branch(
        &case,
        common,
        &format!(
            "->import:{{{}}};->export:{{->child:@\"child\"}}",
            request(leaf, "child")
        ),
    );
    let old = branch(&case, leaf, "->export:{->n:1}");
    resolve(&case);
    let new = branch(&case, leaf, "->export:{->n:2}");
    branch(&case, SOURCE, &format!("{left}\n# moved #"));
    for alias in ["right", "unknown"] {
        rejected(&case, &["deps", "update", alias], "E505");
    }
    fs::write(&other, parent.replace("main", "other")).unwrap();
    let error = rejected(&case, &["deps", "update", "left"], "E503");
    assert!(error.contains("right"), "{error}");
    fs::write(&other, &parent).unwrap();
    let result = run(&case, &["deps", "update", "left"]);
    assert!(result.status.success(), "{result:?}");
    let bytes = fs::read_to_string(case.path.join("mod.lock")).unwrap();
    assert!(bytes.contains(&old) && bytes.contains(&new));
    let ran = run(&case, &["run"]);
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(ran.stdout, b"2\n1\n1\n");

    let all = run(&case, &["deps", "update"]);
    assert!(all.status.success(), "{all:?}");
    let ran = run(&case, &["run"]);
    assert_eq!(ran.stdout, b"2\n2\n2\n");
    assert!(
        !fs::read_to_string(case.path.join("mod.lock"))
            .unwrap()
            .contains(&old)
    );
    assert_eq!(fs::read_to_string(root).unwrap(), project);
    assert_eq!(fs::read_to_string(other).unwrap(), parent);
}

#[test]
pub(crate) fn only_an_update_of_all_dependencies_adopts_a_different_distribution() {
    let case = Case::new("unresolved");
    let root = case.path.join("mod.mwy");
    fs::write(&root, format!("->import:{{{}}}", request(SOURCE, "item"))).unwrap();
    branch(&case, SOURCE, "->export:{->n:1}");
    let path = case.path.join("mod.lock");
    let initial = resolve(&case);
    let mut changed = initial.clone();
    changed["distribution"]["version"] = "previous".into();
    fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
    rejected(&case, &["deps", "resolve"], "E507");
    rejected(&case, &["deps", "update", "item"], "E507");
    let output = super::Command::new(env!("CARGO_BIN_EXE_meowy"))
        .current_dir(&case.path)
        .env("XDG_CACHE_HOME", case.path.join("cache"))
        .args(["deps", "update", "--offline"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.contains("previous")
            && text.contains(initial["distribution"]["digest"].as_str().unwrap())
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap(),
        initial
    );
}

#[test]
pub(crate) fn facade_failures_leave_the_lock_untouched_and_checks_never_run_initializers() {
    let case = Case::new("unresolved");
    let path = case.path.join("mod.mwy");
    fs::write(&path, format!("->import:{{{}}}", request(SOURCE, "item"))).unwrap();
    branch(&case, SOURCE, "->export:{->ok:1}");
    let first = resolve(&case);
    for (body, code) in [
        (r#"->export:{->api:@"./gone.mwy"}"#, "E501"),
        (r#"->export:{->x<int32>:"wrong"}"#, "E207"),
        (r#"->export:{->x:@"../outside.mwy"}"#, "E501"),
    ] {
        branch(&case, SOURCE, body);
        rejected(&case, &["deps", "update"], code);
        assert_eq!(resolve(&case), first);
    }
    let body = r#"->export:{->module:@"./data.mwy"}"#;
    for (source, code) in [
        (r#"x:@"./data.mwy""#, Some("E502")),
        (r#"@"debug".print("not run");->value:1"#, None),
    ] {
        let pkg = package(&case, SOURCE, &[("mod.mwy", body), ("data.mwy", source)]);
        select(
            &case,
            SOURCE,
            "heads/main",
            pkg["revision"].as_str().unwrap(),
        );
        if let Some(code) = code {
            rejected(&case, &["deps", "update"], code);
        } else {
            let result = run(&case, &["deps", "update"]);
            assert!(
                result.status.success() && result.stdout.is_empty(),
                "{result:?}"
            );
            assert_eq!(resolve(&case)["packages"][0], pkg);
        }
    }
    assert!(!case.path.join("build").exists());
}

#[test]
pub(crate) fn dependency_commands_protect_the_existing_file_and_coordinate_writers() {
    use std::os::unix::fs::{MetadataExt, symlink};

    let case = Case::new("unresolved");
    let path = case.path.join("mod.lock");
    fs::write(case.path.join("mod.mwy"), "->export:{}").unwrap();
    let first = resolve(&case);
    let inode = fs::metadata(&path).unwrap().ino();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(resolve(&case), first);
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(fs::read(&path).unwrap(), bytes);

    let writer = fs::File::open(&case.path).unwrap();
    writer.lock().unwrap();
    let error = rejected(&case, &["deps", "resolve"], "B002");
    assert!(error.contains("lock project directory"), "{error}");
    drop(writer);

    let saved = case.path.join("saved");
    fs::rename(&path, &saved).unwrap();
    symlink(&saved, &path).unwrap();
    rejected(&case, &["deps", "update"], "E503");
    assert!(path.is_symlink());
    assert_eq!(fs::read(saved).unwrap(), bytes);
}

#[test]
pub(crate) fn invalid_dependency_commands_do_not_write_a_lock() {
    let case = Case::new("unresolved");
    fs::write(case.path.join("mod.mwy"), "->export:{}").unwrap();
    for args in [
        &["deps"][..],
        &["deps", "fetch"],
        &["deps", "resolve", "file.mwy"],
        &["deps", "update", "a", "b"],
        &["deps", "update", ""],
        &["deps", "resolve", "--profile", "release"],
        &["deps", "update", "--standalone"],
        &["deps", "update", "--target", "x86_64-unknown-linux-gnu"],
        &["deps", "resolve", "--output", "mod.lock"],
        &["deps", "update", "--", "arg"],
    ] {
        let output = run(&case, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
        assert!(!case.path.join("mod.lock").exists());
    }
}

#[test]
pub(crate) fn updates_report_both_revisions_and_never_repin_changed_content() {
    let case = Case::new("unresolved");
    let path = case.path.join("mod.lock");
    fs::write(
        case.path.join("mod.mwy"),
        format!("->import:{{{}}}", request(SOURCE, "item")),
    )
    .unwrap();
    let old = branch(&case, SOURCE, "->export:{->n:1}");
    let first = resolve(&case);
    let new = branch(&case, SOURCE, "->export:{->n:2}");
    let nested = case.path.join("nested");
    fs::create_dir(&nested).unwrap();
    let output = super::Command::new(env!("CARGO_BIN_EXE_meowy"))
        .current_dir(&nested)
        .env("XDG_CACHE_HOME", case.path.join("cache"))
        .args(["deps", "update", "item", "--offline"])
        .output()
        .unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(!nested.join("mod.lock").exists());

    let mut second = resolve(&case);
    let before = first["packages"][0]["digest"].as_str().unwrap();
    let after = second["packages"][0]["digest"].as_str().unwrap();
    assert_ne!(before, after);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "remove local:. item {SOURCE} {old} {before}\nselect local:. item {SOURCE} {new} {after}\n"
        )
    );

    second["packages"][0]["digest"] = before.into();
    fs::write(&path, serde_json::to_vec(&second).unwrap()).unwrap();
    for args in [
        &["deps", "resolve"][..],
        &["deps", "update", "item"],
        &["deps", "update"],
    ] {
        rejected(&case, args, "E504");
    }
}

#[test]
pub(crate) fn first_resolution_verifies_every_object_in_a_tagged_tree_before_writing() {
    let case = Case::new("unresolved");
    let repo = store(&case, SOURCE);
    let manifest = format!("->import:{{->item:{{->fetch:\"{SOURCE}\";->tag:\"release\"}}}}");
    fs::write(case.path.join("mod.mwy"), manifest).unwrap();

    let chain = |body: &str| {
        let package = package(&case, SOURCE, &[("mod.mwy", body)]);
        let commit = package["revision"].as_str().unwrap().to_owned();
        let tree = git(&repo, &["rev-parse", &format!("{commit}^{{tree}}")], b"");
        let blob = git(&repo, &["hash-object", "--stdin"], body.as_bytes());
        let tag = |kind: &str, id: &str| {
            let text = format!(
                "object {id}\ntype {kind}\ntag release\ntagger fixture <test@example.invalid> 1000000000 +0000\n\nrelease\n"
            );
            git(
                &repo,
                &["hash-object", "-w", "-t", "tag", "--stdin"],
                text.as_bytes(),
            )
        };
        let inner = tag("commit", &commit);
        let outer = tag("tag", &inner);
        [outer, inner, commit, tree, blob]
    };
    let correct = chain("->export:{->x:1}");
    let other = chain("->export:{->x:2}");
    select(&case, SOURCE, "tags/release", &correct[0]);
    let object = |id: &str| repo.join("objects").join(&id[..2]).join(&id[2..]);
    let saved = case.path.join("saved");
    for (id, changed) in correct.iter().zip(&other) {
        fs::rename(object(id), &saved).unwrap();
        fs::hard_link(object(changed), object(id)).unwrap();
        let error = rejected(&case, &["deps", "resolve"], "E504");
        assert!(
            error.contains(id) && error.contains(changed) && error.contains(SOURCE),
            "{error}"
        );
        assert!(!case.path.join("mod.lock").exists());
        fs::rename(&saved, object(id)).unwrap();
    }
    git(&repo, &["repack", "-a", "-d", "-q"], b"");
    assert!(correct.iter().all(|id| !object(id).exists()));
    let lock = resolve(&case);
    assert_eq!(lock["packages"][0]["revision"], correct[2]);
}
