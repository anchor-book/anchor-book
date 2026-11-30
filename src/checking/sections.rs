//! One navigation-based section selection for consumers after structural checking.
use super::{inspect, navigation};
use crate::configuration::{self, Configuration, SectionRole};
use std::{
    error::Error,
    fmt,
    path::{Path, PathBuf},
};

/// A navigation read or selection failure after configuration has been loaded.
#[derive(Debug)]
pub struct SectionError {
    path: PathBuf,
    message: String,
    cause: Option<Box<dyn Error + Send + Sync>>,
}
impl SectionError {
    /// The configuration, navigation, or chapter path that could not be used.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Why the requested section could not be selected completely.
    pub fn message(&self) -> &str {
        &self.message
    }

    fn new(path: &Path, message: impl Into<String>) -> Self {
        Self {
            path: path.to_owned(),
            message: message.into(),
            cause: None,
        }
    }
}
impl fmt::Display for SectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "navigation.selection-failed: {}: {}",
            self.path.display(),
            self.message
        )
    }
}
impl Error for SectionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

pub(super) fn read(
    config: &Configuration,
) -> Result<Vec<(PathBuf, Option<SectionRole>)>, SectionError> {
    let path = config.source().join("SUMMARY.md");
    let text = inspect::text(&path).map_err(|cause| SectionError {
        path: path.clone(),
        message: cause.to_string(),
        cause: Some(Box::new(cause)),
    })?;
    let entries = navigation::parse(&text).map_err(|failure| SectionError {
        path: path.clone(),
        message: failure.message,
        cause: failure.cause,
    })?;
    let positions: Vec<_> = entries.iter().map(|entry| entry.position).collect();
    let resolved: Vec<_> = entries
        .iter()
        .map(|entry| {
            let Some(target) = entry.target.as_ref() else {
                return Ok(None);
            };
            if navigation::is_external(&target.to_string_lossy()) {
                return Ok(None);
            }
            configuration::resolve_within(config.source(), &target.to_string_lossy(), true)
                .map(Some)
                .map_err(|cause| SectionError {
                    path: config.source().join(target),
                    message: cause.to_string(),
                    cause: Some(Box::new(cause)),
                })
        })
        .collect::<Result<_, _>>()?;
    let roles = select(config, &positions, &resolved)?;
    Ok(entries
        .into_iter()
        .zip(resolved)
        .zip(roles)
        .filter_map(|((entry, resolved), role)| {
            resolved.map(|_| {
                (
                    entry.target.expect("resolved local entry has a target"),
                    role,
                )
            })
        })
        .collect())
}

/// Select roles from already captured navigation, without another file read.
pub(super) fn select(
    config: &Configuration,
    positions: &[navigation::Position],
    resolved: &[Option<PathBuf>],
) -> Result<Vec<Option<SectionRole>>, SectionError> {
    let path = config.source().join("SUMMARY.md");
    let mut roles = vec![None; resolved.len()];
    for role in SectionRole::ALL {
        if config.section_scope(role) == configuration::SectionScope::Part
            && resolved
                .iter()
                .filter(|target| target.as_deref() == Some(config.section(role)))
                .count()
                > 1
        {
            return Err(SectionError::new(
                &path,
                format!(
                    "{} has multiple navigation entries; rerun check",
                    role.as_str()
                ),
            ));
        }
        let root = resolved
            .iter()
            .position(|target| target.as_deref() == Some(config.section(role)))
            .ok_or_else(|| {
                SectionError::new(
                    &path,
                    format!("{} has no mapped chapter; rerun check", role.as_str()),
                )
            })?;
        let members = navigation::members(positions, root, config.section_scope(role))
            .map_err(|message| SectionError::new(&path, format!("{}: {message}", role.as_str())))?;
        for index in members {
            if roles[index].replace(role).is_some() {
                return Err(SectionError::new(
                    &path,
                    "mapped sections overlap; rerun check",
                ));
            }
        }
    }
    Ok(roles)
}

/// Select a section's local source-relative chapter paths in navigation order.
///
/// Use after a passing structural check. Reads current navigation and resolves
/// paths; does not read chapter content, render, run tools, or change files.
/// Chapter mappings select a subtree; part mappings include its sibling chapters.
///
/// # Errors
/// Returns a located error for unreadable, malformed, or changed navigation,
/// unsafe paths, or section boundaries that cannot be selected completely.
pub fn section_chapters(
    config: &Configuration,
    role: SectionRole,
) -> Result<Vec<PathBuf>, SectionError> {
    Ok(read(config)?
        .into_iter()
        .filter_map(|(path, selected)| (selected == Some(role)).then_some(path))
        .collect())
}
