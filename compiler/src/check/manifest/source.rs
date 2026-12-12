pub(crate) fn fetch(url: &str) -> Option<String> {
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    let (name, port) = if let Some((name, port)) = host.split_once(':') {
        if !port.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let port = port.parse::<u16>().ok()?;
        match port {
            0 => return None,
            443 => (name, String::new()),
            _ => (name, format!(":{port}")),
        }
    } else {
        (host, String::new())
    };
    if name.len() > 253
        || !name.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
    {
        return None;
    }
    let valid = path.strip_suffix(".git")?.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    });
    valid.then(|| format!("https://{name}{port}/{path}"))
}

pub(crate) fn revision(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) fn selector(kind: &str, value: &str) -> Option<String> {
    match kind {
        "hash" if revision(value) => Some(value.to_owned()),
        "tag" if !value.starts_with("refs/") && refname(value) => Some(value.to_owned()),
        "ref" => {
            let name = value.strip_prefix("refs/heads/").unwrap_or(value);
            if name.starts_with("refs/")
                || name.starts_with('-')
                || name == "HEAD"
                || !refname(name)
            {
                return None;
            }
            Some(format!("refs/heads/{name}"))
        }
        _ => None,
    }
}

pub(super) fn refname(name: &str) -> bool {
    name != "@"
        && !name.ends_with('.')
        && !name.contains("..")
        && !name.contains("@{")
        && !name
            .bytes()
            .any(|b| b.is_ascii_control() || b" ~^:?*[\\".contains(&b))
        && name
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.') && !part.ends_with(".lock"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::manifest::tests::evaluate_source;

    #[test]
    pub(super) fn normalizes_ports_preserving_case_sensitive_source_identity() {
        let source = "https://git-1.example.com/Owner/_cat.1.git";
        assert_eq!(fetch(source).as_deref(), Some(source));
        assert_eq!(
            fetch("https://git-1.example.com:443/Owner/_cat.1.git").as_deref(),
            Some(source)
        );
        assert_eq!(
            fetch("https://example.com:0080/p.git").as_deref(),
            Some("https://example.com:80/p.git")
        );
        for url in [
            "http://example.com/p.git",
            "https://Example.com/p.git",
            "https://example.com/.git",
            "https://user@example.com/p.git",
            "https://example.com//p.git",
            "https://example.com/./p.git",
            "https://example.com/../p.git",
            "https://example.com/.hidden/p.git",
            "https://example.com/p.git/",
            "https://example.com/p.git?x",
            "https://example.com/p.git#x",
            "https://example.com/p%20q.git",
            "https://example.com:65536/p.git",
            "https://example.com:0/p.git",
            "https://example.com:+42/p.git",
            "https://example.com:/p.git",
            "https://bad..host/p.git",
            "https://-example.com/p.git",
            "https://example.com/é.git",
            "https://example.com/p",
            "file:///tmp/pkg.git",
        ] {
            assert_eq!(fetch(url), None, "{url:?}");
        }
    }

    #[test]
    pub(super) fn checks_exact_hashes_tags_and_branches_without_resolution() {
        let hash = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(selector("hash", hash).as_deref(), Some(hash));
        assert!(selector("hash", &hash.to_uppercase()).is_none());
        assert!(selector("hash", &hash[..39]).is_none());
        assert_eq!(selector("tag", "v1.0-rc.1").as_deref(), Some("v1.0-rc.1"));
        assert_eq!(
            selector("ref", "dev/café").as_deref(),
            Some("refs/heads/dev/café")
        );
        assert_eq!(selector("ref", "main"), selector("ref", "refs/heads/main"));
        assert!(selector("tag", "refs/tags/v1").is_none());
        assert!(selector("ref", "refs/tags/v1").is_none());
        assert!(selector("ref", "-dev").is_none());
        for name in [
            "", "@", ".main", "v.", "main~2", "x//y", "/x", "x/", "v.lock/y", "x/.y", "x..y",
            "name@{1}", "x\\y", "x*y", "x:y", "x^", "x[y", "x?y", "x y", "a\nb", "a\u{7f}b",
        ] {
            for key in ["tag", "ref"] {
                assert!(selector(key, name).is_none(), "{key}: {name:?}");
            }
        }
    }

    #[test]
    pub(super) fn invalid_remote_declarations_fail_before_any_lock_or_transport_access() {
        for fields in [
            r#"->fetch:"https://user@example.com/p.git";->tag:"v1""#,
            r#"->fetch:"https://example.com/p.git";->ref:"refs/remotes/upstream/main""#,
            r#"->fetch:"https://example.com/p.git";->hash:"01234567""#,
        ] {
            let source = format!("->import:{{->dep:{{{fields}}}}}");
            let err = evaluate_source(&source).err().unwrap();
            assert_eq!(err.code, "E505");
            assert!(err.message.contains("import.dep."));
            assert!(!err.message.contains("user@"));
        }
    }
}
