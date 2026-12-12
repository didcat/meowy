use super::MAX_SOURCE;
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub(crate) fn manifest(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .map(|dir| dir.join("mod.mwy"))
        .find(|path| !matches!(fs::symlink_metadata(path), Err(err) if err.kind() == io::ErrorKind::NotFound))
}

pub(crate) fn read(path: &Path) -> Result<String, Diagnostic> {
    let error = |message: String| {
        Diagnostic::new(
            "E501",
            format!("cannot read source {}: {message}", path.display()),
            Span::default(),
        )
    };
    let metadata = fs::metadata(path).map_err(|err| error(err.to_string()))?;
    if !metadata.is_file() {
        return Err(error("expected a regular file".into()));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take((MAX_SOURCE + 1) as u64).read_to_end(&mut bytes))
        .map_err(|err| error(err.to_string()))?;
    if bytes.len() > MAX_SOURCE {
        return Err(Diagnostic::unsupported(
            "file-module source budget exhausted",
            Span::default(),
        ));
    }
    String::from_utf8(bytes).map_err(|error| {
        let utf8 = error.utf8_error();
        let offset = utf8.valid_up_to();
        Diagnostic::new(
            "E001",
            "source contains invalid UTF-8",
            Span::new(offset, offset + utf8.error_len().unwrap_or(1)),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Scratch;

    #[test]
    pub(crate) fn nearest_manifest_does_not_skip_unreadable_children() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let parent = tmp.path.join("mod.mwy");
        let child = tmp.path.join("nested/mod.mwy");
        let dir = tmp.path.join("nested/src");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&parent, "").unwrap();
        assert_eq!(manifest(&dir), Some(parent));

        #[cfg(unix)]
        std::os::unix::fs::symlink("missing", &child).unwrap();
        #[cfg(not(unix))]
        fs::create_dir(&child).unwrap();
        assert_eq!(manifest(&dir).as_ref(), Some(&child));
        assert_eq!(read(&child).unwrap_err().code, "E501");
    }

    #[test]
    pub(crate) fn reads_exact_source_limit_and_preserves_utf8_offsets() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let file = tmp.path.join("input.mwy");
        assert_eq!(read(&tmp.path).unwrap_err().code, "E501");
        fs::write(&file, "a".repeat(MAX_SOURCE)).unwrap();
        assert_eq!(read(&file).unwrap().len(), MAX_SOURCE);
        fs::write(&file, "a".repeat(MAX_SOURCE + 1)).unwrap();
        assert_eq!(read(&file).unwrap_err().code, "B001");
        fs::write(&file, b"abc\xff").unwrap();
        let err = read(&file).unwrap_err();
        assert_eq!((err.code, err.span), ("E001", Span::new(3, 4)));
    }
}
