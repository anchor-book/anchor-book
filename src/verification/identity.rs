//! Identities of the inputs a plan was made from, so a report states what it describes.
use super::{PlannedCriterion, Settings};
use crate::{configuration::Configuration, content_identity::fnv1a};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

/// Content identities of a run's inputs, and the Git state when available.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Inputs {
    /// Identity of the evaluated criteria: their anchors, identifiers, methods, and statements.
    pub criteria: String,
    /// Identity of the configuration file's contents.
    pub configuration: String,
    /// Identity of the configured sources, their package and target inputs,
    /// and the selected packages' manifests, build scripts, and lockfiles.
    pub code: String,
    /// The commit checked out, when the configuration is in a Git checkout.
    pub revision: Option<String>,
    /// Whether the checkout has uncommitted changes, when Git can tell.
    pub dirty: Option<bool>,
}

pub(super) fn inputs(
    config: &Configuration,
    criteria: &[PlannedCriterion],
    configuration: String,
    code: String,
) -> Inputs {
    let mut text = String::new();
    for criterion in criteria {
        let methods: Vec<&str> = criterion.methods.iter().map(|m| m.as_str()).collect();
        // Each field ends with a separator that cannot occur inside identifiers.
        let _ = writeln!(
            text,
            "{}#{}\u{1f}{}\u{1f}{}",
            criterion.anchor,
            criterion.criterion,
            methods.join(","),
            criterion.statement
        );
    }
    let directory = config.path().parent().unwrap_or(Path::new("."));
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(directory)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
    };
    let revision = git(&["rev-parse", "HEAD"]).map(|r| r.trim().to_owned());
    let dirty = revision
        .as_ref()
        .and(git(&["status", "--porcelain", "--untracked-files=no"]))
        .map(|status| !status.trim().is_empty());
    Inputs {
        criteria: fnv1a(text.as_bytes()),
        configuration,
        code,
        revision,
        dirty,
    }
}

/// Link resolution can read an enclosing package manifest or a multi-file test's
/// entry point outside a narrowly configured source directory.
pub(super) fn link_paths(settings: &Settings, base: &Path) -> Vec<PathBuf> {
    let mut paths = settings.sources.clone();
    for source in &settings.sources {
        for directory in source
            .ancestors()
            .skip(1)
            .take_while(|p| p.starts_with(base))
        {
            paths.push(directory.join("Cargo.toml"));
            if directory.parent().is_some_and(|p| p.ends_with("tests")) {
                paths.push(directory.join("main.rs"));
            }
        }
    }
    paths
}

/// Rediscover optional build scripts and the nearest lockfile for each linked package.
pub(super) fn code_paths(
    settings: &Settings,
    manifests: &BTreeMap<String, PathBuf>,
    base: &Path,
) -> Vec<PathBuf> {
    let mut paths = link_paths(settings, base);
    let verification_manifests = settings
        .verus
        .iter()
        .flat_map(|settings| &settings.targets)
        .map(|target| &target.manifest);
    for manifest in manifests.values().chain(verification_manifests) {
        paths.push(manifest.clone());
        if let Some(parent) = manifest.parent() {
            let text = fs::read_to_string(manifest).unwrap_or_default();
            if let Ok(document) = toml_edit::Document::parse(text.as_str()) {
                let build = document.get("package").and_then(|p| p.get("build"));
                if build.and_then(|b| b.as_bool()) != Some(false) {
                    let script = parent.join(build.and_then(|b| b.as_str()).unwrap_or("build.rs"));
                    if script.is_file() {
                        paths.push(script);
                    }
                }
            }
        }
        let mut directory = manifest.parent();
        while let Some(dir) = directory {
            let lock = dir.join("Cargo.lock");
            if lock.is_file() {
                paths.push(lock);
                break;
            }
            if dir == base {
                break;
            }
            directory = dir.parent();
        }
    }
    paths
}

pub(super) type FileHashes = BTreeMap<PathBuf, String>;

fn unreadable(path: &Path, base: &Path, error: io::Error) -> String {
    format!(
        "cannot read verification input `{}`: {error}",
        path.strip_prefix(base).unwrap_or(path).display()
    )
}

fn collect(path: &Path, base: &Path, files: &mut BTreeSet<PathBuf>) -> Result<(), String> {
    let at_path = |error| unreadable(path, base, error);
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(at_path(error)),
    };
    if metadata.is_dir() {
        for entry in fs::read_dir(path).map_err(at_path)? {
            collect(&entry.map_err(at_path)?.path(), base, files)?;
        }
    } else if metadata.is_file() {
        files.insert(path.to_owned());
    }
    Ok(())
}

fn read_files(
    paths: &[PathBuf],
    base: &Path,
    mut record: impl FnMut(&Path, &[u8]),
) -> Result<FileHashes, String> {
    let mut all = BTreeSet::new();
    for path in paths {
        collect(path, base, &mut all)?;
    }
    let mut hashes = FileHashes::new();
    for file in all {
        let contents = fs::read(&file).map_err(|e| unreadable(&file, base, e))?;
        record(&file, &contents);
        hashes.insert(file, fnv1a(&contents));
    }
    Ok(hashes)
}

pub(super) fn snapshot(paths: &[PathBuf], base: &Path) -> Result<FileHashes, String> {
    read_files(paths, base, |_, _| {})
}

/// Preserve the report's aggregate code identity using the same bytes as the per-file checks.
pub(super) fn code_snapshot(
    paths: &[PathBuf],
    base: &Path,
) -> Result<(String, FileHashes), String> {
    let mut bytes = Vec::new();
    let hashes = read_files(paths, base, |file, contents| {
        bytes.extend(file.to_string_lossy().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(contents);
        bytes.push(0);
    })?;
    Ok((fnv1a(&bytes), hashes))
}

pub(super) fn check_files(
    planned: &FileHashes,
    current: &FileHashes,
    base: &Path,
    when: &str,
) -> Result<(), String> {
    if planned == current {
        return Ok(());
    }
    let paths: BTreeSet<_> = planned.keys().chain(current.keys()).collect();
    let changed: Vec<_> = paths
        .into_iter()
        .filter(|path| planned.get(*path) != current.get(*path))
        .map(|path| format!("`{}`", path.strip_prefix(base).unwrap_or(path).display()))
        .collect();
    Err(format!("{} changed {when}", changed.join(", ")))
}
