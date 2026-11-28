//! Read-only structural checking, independent of rendering and project tools.
mod book_state;
mod inspect;
mod model;
mod navigation;
mod rules;
mod sections;

use crate::configuration::{self, SourceState};
pub use book_state::{
    Availability, BookChapter, BookComponent, BookState, ChapterTarget, GoverningLink,
    ObservedMilestone, ObservedText, StateProblem,
};
pub use model::{
    CheckError, CheckReport, Finding, Group, GroupResult, Kind, Location, Outcome, State,
};
pub use sections::{SectionError, section_chapters};
use std::path::Path;

#[cfg(test)]
#[path = "../tests/support/checking.rs"]
mod fixture;

/// Structural evaluation and independently available Book observations.
#[derive(Debug)]
pub struct BookCheck {
    /// The unchanged structural/v1 report, including incomplete findings.
    pub structure: CheckReport,
    /// Current authored facts, never a computed verification or readiness result.
    pub state: BookState,
}

/// Check structure and collect the current Book state from the same inputs.
///
/// Inspect both `structure.outcome()` and `state.availability()`. Malformed
/// records can make state partial while structure passes. No tools run and no
/// files are written. Unlike [`check`], this also reads chapter contents.
pub fn check_with_state(config_path: &Path) -> BookCheck {
    let (structure, state) = run(config_path, true);
    BookCheck {
        structure: structure.unwrap_or_else(CheckError::into_report),
        state,
    }
}

/// Inspect the configured Book and return a completed report or an incomplete error.
///
/// `Ok` does not necessarily mean conformance: inspect [`CheckReport::outcome`].
/// Structural failures are completed reports. An error retains partial findings
/// and blocked checks. Inputs are observed without executing preprocessors,
/// fetching URLs, running project tests, creating files, or changing the cwd.
///
/// # Errors
/// Invalid configuration, unreadable inputs, or unsupported/malformed navigation
/// prevent complete evaluation and return [`CheckError`]. No Book rendering is
/// required. Observations are a filesystem snapshot, not authorization to write.
///
/// ```no_run
/// use anchor_book::checking::{check, Outcome};
/// let report = check(std::path::Path::new("anchorbook.toml"))?;
/// if report.outcome() == Outcome::Failed {
///     for finding in report.findings() { /* inspect typed findings */ }
/// }
/// # Ok::<(), anchor_book::checking::CheckError>(())
/// ```
pub fn check(config_path: &Path) -> Result<CheckReport, CheckError> {
    run(config_path, false).0
}

fn run(config_path: &Path, collect_state: bool) -> (Result<CheckReport, CheckError>, BookState) {
    let mut report = CheckReport::new(config_path);
    let mut state = BookState::default();
    let (config, config_text) = match configuration::load_with_source(config_path) {
        Ok(config) => config,
        Err(error) => {
            report.base = std::path::absolute(config_path)
                .ok()
                .and_then(|p| p.parent().map(Path::to_owned));
            let path =
                std::path::absolute(error.path()).unwrap_or_else(|_| error.path().to_owned());
            let mut location = Location::file(path);
            if let Some(span) = error.span()
                && let Ok(text) = inspect::text(error.path())
            {
                location = Location::at(&location.path, &text, span.start);
            }
            location.field = error.field().map(str::to_owned);
            let kind = if error.kind() == configuration::ErrorKind::Read {
                Kind::Operation
            } else {
                Kind::Configuration
            };
            let code = error.kind().code();
            if collect_state {
                state.problems.push(StateProblem::new(
                    BookComponent::Configuration,
                    code,
                    location.clone(),
                    error.to_string(),
                ));
            }
            let mut finding = Finding::new(
                Group::Configuration,
                kind,
                code,
                "Book configuration cannot be used",
                location,
            )
            .details(
                "valid schema version 1 configuration with resolvable, separate paths",
                error.to_string(),
                "Resolve the reported configuration or access problem, then rerun the same check.",
            );
            finding.cause = Some(Box::new(error));
            report.push(finding);
            for group in [
                Group::Source,
                Group::Summary,
                Group::Renderer,
                Group::Chapters,
                Group::Roles,
            ] {
                report.block(group, code);
            }
            return (report.finish(), state);
        }
    };
    report.base = config.path().parent().map(Path::to_owned);
    report.pass(Group::Configuration);
    rules::renderer(&config, inspect::renderer(&config), &mut report);
    match config.source_state() {
        SourceState::Directory => {
            report.pass(Group::Source);
            let navigation = inspect::summary(&config);
            if collect_state {
                state = book_state::collect(&config, config_path, &config_text, Some(&navigation));
            }
            rules::navigation(&config, navigation, &mut report);
        }
        other => {
            if collect_state {
                state = book_state::collect(&config, config_path, &config_text, None);
            }
            report.push(
                Finding::new(
                    Group::Source,
                    Kind::Structure,
                    "structure.source-invalid",
                    "Book source is not a directory",
                    Location::file(config.source()),
                )
                .details(
                    "an existing source directory",
                    format!("{other:?}"),
                    "Restore the intended Book source directory, then rerun the check.",
                ),
            );
            for group in [Group::Summary, Group::Chapters, Group::Roles] {
                report.block(group, "structure.source-invalid");
            }
        }
    }
    (report.finish(), state)
}

/// Local chapters and their selected required roles in navigation order.
///
/// For operations that read the Book after a passing check. Reads only the
/// navigation file.
pub(crate) fn chapters(
    config: &configuration::Configuration,
) -> Result<Vec<(std::path::PathBuf, Option<configuration::SectionRole>)>, SectionError> {
    sections::read(config)
}
