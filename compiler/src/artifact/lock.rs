pub(crate) mod validate;

use super::record::{self, Record};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::modules::{Failure, MAX_BYTES};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lock {
    pub(crate) schema: String,
    pub(crate) version: u32,
    #[serde(deserialize_with = "record::one")]
    pub(crate) distribution: Distribution,
    #[serde(deserialize_with = "record::many")]
    pub(crate) packages: Vec<Package>,
    #[serde(deserialize_with = "record::many")]
    pub(crate) requests: Vec<Request>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Distribution {
    pub(crate) version: String,
    pub(crate) digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Package {
    pub(crate) id: String,
    pub(crate) source: String,
    pub(crate) revision: String,
    pub(crate) directory: String,
    pub(crate) digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    pub(crate) from: String,
    pub(crate) alias: String,
    pub(crate) fetch: String,
    #[serde(deserialize_with = "record::one")]
    pub(crate) selector: Selector,
    pub(crate) package: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Selector {
    pub(crate) kind: String,
    pub(crate) value: String,
}

pub(crate) struct Loaded {
    pub(crate) lock: Lock,
    pub(crate) source: String,
}

impl Lock {
    pub(crate) fn load(path: &Path) -> Result<Option<Loaded>, Failure> {
        let failed = |error| Failure {
            path: path.to_owned(),
            source: String::new(),
            errors: vec![error],
        };
        let invalid = |message: String| {
            failed(Diagnostic::new(
                "E503",
                format!("invalid mod.lock: {message}"),
                Span::default(),
            ))
        };
        match fs::symlink_metadata(path) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(invalid(err.to_string())),
            Ok(meta) if !meta.is_file() => return Err(invalid("expected a regular file".into())),
            Ok(_) => {}
        }
        let mut bytes = Vec::new();
        fs::File::open(path)
            .and_then(|file| file.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes))
            .map_err(|err| invalid(err.to_string()))?;
        if bytes.len() > MAX_BYTES {
            return Err(failed(Diagnostic::unsupported(
                "lockfile byte limit",
                Span::default(),
            )));
        }
        let source = String::from_utf8(bytes).map_err(|err| invalid(err.to_string()))?;
        let lock = Self::parse(source.as_bytes()).map_err(invalid)?;
        Ok(Some(Loaded { lock, source }))
    }

    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let Record(lock) =
            serde_json::from_slice::<Record<Self>>(bytes).map_err(|err| err.to_string())?;
        if lock.schema != "meowy.lock" {
            return Err("schema must be meowy.lock".into());
        }
        if lock.version != 1 {
            return Err(format!(
                "unsupported version {}, expected version 1",
                lock.version
            ));
        }
        lock.validate()?;
        Ok(lock)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) const EXAMPLE: &str = include_str!("../../../docs/schemas/examples/mod.lock");

    #[test]
    pub(super) fn accepts_schema_example_and_rejects_invalid_encoding_and_members() {
        let lock = Lock::parse(EXAMPLE.as_bytes()).unwrap();
        assert_eq!(lock.requests[0].alias, "geometry");
        assert_eq!(lock.packages[0].id, lock.requests[0].package);
        for source in [
            format!("\u{feff}{EXAMPLE}"),
            format!("{EXAMPLE} {{}}"),
            EXAMPLE.replace("meowy.lock", "unknown"),
            EXAMPLE.replace("\"version\": 1", "\"version\": 2"),
            EXAMPLE.replace("\"version\": 1", "\"version\": true"),
            EXAMPLE.replace("\"version\": 1", "\"version\": 1, \"version\": 1"),
            EXAMPLE.replace("\"alias\":", "\"alias\":\"other\", \"alias\":"),
            EXAMPLE.replace("\"package\":", "\"wrong\": 0, \"package\":"),
            EXAMPLE.replace("\"hash\"", "\"\\ud800\""),
            EXAMPLE.replace("\"geometry\"", "NaN"),
            EXAMPLE.replace("\"kind\"", "\"unknown\""),
        ] {
            assert!(Lock::parse(source.as_bytes()).is_err(), "{source}");
        }
        assert!(Lock::parse(b"{\"\xff\":1}").is_err());
    }

    #[test]
    pub(super) fn records_never_admit_positional_array_encodings() {
        for path in [
            "",
            "/distribution",
            "/packages/0",
            "/requests/0",
            "/requests/0/selector",
        ] {
            let mut raw: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
            let entry = raw.pointer_mut(path).unwrap();
            let names = match path {
                "" => &["schema", "version", "distribution", "packages", "requests"][..],
                "/distribution" => &["version", "digest"],
                "/packages/0" => &["id", "source", "revision", "directory", "digest"],
                "/requests/0" => &["from", "alias", "fetch", "selector", "package"],
                _ => &["kind", "value"],
            };
            *entry =
                serde_json::Value::Array(names.iter().map(|&name| entry[name].take()).collect());
            let bytes = serde_json::to_vec(&raw).unwrap();
            assert!(Lock::parse(&bytes).is_err(), "{path}");
        }
    }
}
