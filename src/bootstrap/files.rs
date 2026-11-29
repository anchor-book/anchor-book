use super::{Error, FileChange, error};
use std::{
    fs::{self, File, Permissions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub bytes: Vec<u8>,
    pub permissions: Permissions,
}

pub(super) fn read(path: &Path) -> Result<Option<Snapshot>, Error> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(error(path, None, e.to_string())),
    };
    if !metadata.is_file() {
        return Err(error(
            path,
            None,
            "expected a regular file, not a symlink or directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return Err(error(
                path,
                None,
                "multiply linked files are unsafe destination aliases",
            ));
        }
    }
    let bytes = fs::read(path).map_err(|e| error(path, None, e.to_string()))?;
    Ok(Some(Snapshot {
        bytes,
        permissions: metadata.permissions(),
    }))
}

pub(super) fn destination(input: &Path) -> Result<PathBuf, Error> {
    if input.file_name().is_none_or(|name| name != "AGENTS.md") {
        return Err(error(
            input,
            None,
            "the bootstrap destination must be named AGENTS.md",
        ));
    }
    let absolute = std::env::current_dir()
        .map_err(|e| error(input, None, e.to_string()))?
        .join(input);
    let parent =
        fs::canonicalize(absolute.parent().expect("absolute destination")).map_err(|e| {
            error(
                input,
                None,
                format!("destination directory must exist: {e}"),
            )
        })?;
    if !parent.is_dir() {
        return Err(error(input, None, "destination parent is not a directory"));
    }
    Ok(parent.join("AGENTS.md"))
}

pub(super) fn protect(path: &Path, protected: &[PathBuf]) -> Result<(), Error> {
    if protected
        .iter()
        .any(|p| path.starts_with(p) || p.starts_with(path))
    {
        return Err(error(
            path,
            None,
            "instruction files must be separate from configured inputs, Book source, and rendered output",
        ));
    }
    Ok(())
}

pub(super) struct Staged(PathBuf);

// An occupied name is retryable. Other create failures belong to the destination.
fn reserve(path: &Path) -> io::Result<Option<File>> {
    match File::create_new(path) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(None),
        Err(e) => Err(e),
    }
}

impl Staged {
    pub fn write(change: &FileChange) -> Result<Self, Error> {
        let (mut file, temporary) = loop {
            let path = change.path.with_file_name(format!(
                ".anchorbook-bootstrap-{}-{}.tmp",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            if let Some(file) =
                reserve(&path).map_err(|e| error(&change.path, None, e.to_string()))?
            {
                break (file, Self(path));
            }
        };
        let result = (|| {
            file.write_all(&change.after)?;
            if let Some(before) = &change.before {
                file.set_permissions(before.permissions.clone())?;
            }
            file.sync_all()
        })();
        drop(file);
        result.map_err(|e: io::Error| error(&change.path, None, e.to_string()))?;
        Ok(temporary)
    }

    pub fn commit(self, path: &Path) -> Result<(), Error> {
        fs::rename(&self.0, path).map_err(|e| error(path, None, e.to_string()))
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(all(test, unix))]
#[test]
fn a_non_directory_parent_is_neither_a_missing_input_nor_a_staging_collision() {
    let path = std::env::current_exe().unwrap().join("AGENTS.md");
    let expected = fs::symlink_metadata(&path).unwrap_err();
    assert_eq!(expected.kind(), io::ErrorKind::NotADirectory);
    let failure = read(&path).unwrap_err();
    assert_eq!(failure.path, path);
    assert_eq!(failure.message, expected.to_string());
    assert_eq!(reserve(&path).unwrap_err().kind(), expected.kind());
}
