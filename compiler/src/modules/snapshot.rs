use super::{Failure, Graph};
use crate::artifact;
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::project::Manifest;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

impl Graph {
    pub(crate) fn inputs<'a>(
        &'a self,
        manifests: &'a [Manifest],
    ) -> impl Iterator<Item = (&'a Path, &'a str)> {
        self.files
            .iter()
            .map(|file| (file.path.as_path(), file.source.as_str()))
            .chain(
                self.additional
                    .iter()
                    .map(|(path, source)| (path.as_path(), source.as_str())),
            )
            .chain(
                manifests
                    .iter()
                    .map(|input| (input.path.as_path(), input.source.as_str())),
            )
    }

    pub(crate) fn verify(&self, manifests: &[Manifest]) -> Result<(), Failure> {
        let mut seen = BTreeMap::new();
        for (path, source) in self.inputs(manifests) {
            let failure = |error| Failure {
                path: path.to_owned(),
                source: String::new(),
                errors: vec![error],
            };
            let expected = artifact::digest(source.as_bytes());
            let actual = match seen.entry(path) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let mut hash = Sha256::new();
                    let mut read = || {
                        if !fs::metadata(path)?.is_file() {
                            return Err(io::Error::other("expected a regular file"));
                        }
                        let file = fs::File::open(path)?;
                        io::copy(&mut file.take(source.len() as u64 + 1), &mut hash)
                    };
                    read().map_err(|err| {
                        failure(Diagnostic::new(
                            "E501",
                            format!("cannot verify input {}: {err}", path.display()),
                            Span::default(),
                        ))
                    })?;
                    entry.insert(format!("sha256:{:x}", hash.finalize()))
                }
            };
            if &expected != actual {
                return Err(failure(Diagnostic::new(
                    "E501",
                    format!("source changed during snapshot, expected {expected}, found {actual}"),
                    Span::default(),
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::modules::tests::graph;
    use crate::project::Manifest;
    use std::fs;

    #[test]
    pub(super) fn input_changes_fail_before_compilation_and_accepted_graphs_keep_their_bytes() {
        let (tmp, tree) = graph(&[
            ("main.mwy", r#"a:@"./dep.mwy";x:a.value"#),
            ("dep.mwy", "->value:7"),
        ]);
        let path = tmp.path.join("dep.mwy");
        tree.verify(&[]).unwrap();
        fs::write(&path, "->value:8").unwrap();
        let bad = tree.verify(&[]).unwrap_err();
        assert_eq!(bad.path, path);
        assert_eq!(bad.errors[0].code, "E501");
        assert!(bad.errors[0].message.contains("sha256:"));
        fs::write(&path, "invalid:missing").unwrap();
        tree.compile().unwrap();

        fs::write(&path, "->value:7").unwrap();
        let config = tmp.path.join("mod.mwy");
        fs::write(&config, "->build:{}\n").unwrap();
        let inputs = [Manifest::load(config.clone()).unwrap()];
        tree.verify(&inputs).unwrap();
        fs::write(&config, "->build:{}\r\n").unwrap();
        assert_eq!(tree.verify(&inputs).unwrap_err().path, config);
    }
}
