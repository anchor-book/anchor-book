//! Current Book observations, collected without tools or a saved state source.
use super::{Location, inspect, sections};
use crate::{
    configuration::{self, Configuration, SectionRole},
    records::{self, RecordInventory},
    roadmaps::{self, Milestone},
};
use pulldown_cmark::{Event, Parser, Tag};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Availability of observations, independent of structural or verification results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    /// Every component was observed completely.
    Complete,
    /// Some components are available; others could not be observed completely.
    Partial,
    /// No complete component is available.
    Unavailable,
}
impl Availability {
    /// Stable display spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Partial => "partial",
            Self::Unavailable => "unavailable",
        }
    }
}

/// An independently available part of the state view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookComponent {
    /// Explicitly selected configuration and resolved layout.
    Configuration,
    /// The supported chapter inventory, including drafts and external entries.
    Navigation,
    /// The complete validated anchor and authority inventory.
    Records,
    /// The complete validated milestone inventory in the configured roadmap role.
    Roadmaps,
}
impl BookComponent {
    /// Components in presentation order.
    pub const ALL: [Self; 4] = [
        Self::Configuration,
        Self::Navigation,
        Self::Records,
        Self::Roadmaps,
    ];

    /// Stable display spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Configuration => "configuration",
            Self::Navigation => "navigation",
            Self::Records => "records",
            Self::Roadmaps => "roadmaps",
        }
    }
}

/// A supported navigation destination. External entries are never fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChapterTarget {
    /// A targetless draft chapter.
    Draft,
    /// The authored external destination.
    External(PathBuf),
    /// A resolved local path; reading its contents can still fail.
    Local(PathBuf),
    /// An authored local path whose identity could not be resolved safely.
    Unresolved(PathBuf),
}

/// One navigation entry in authored order, including its source position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookChapter {
    /// Title as supplied by the shared mdBook navigation reader.
    pub title: String,
    /// The declared target and its resolution category.
    pub target: ChapterTarget,
    /// Nesting depth, with zero for a top-level entry.
    pub depth: usize,
    /// Location of this entry in SUMMARY.md.
    pub location: Location,
}

/// Authored field text, not an inferred dependency or readiness result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedText {
    /// Complete field value supplied by the roadmap reader.
    pub value: String,
    /// Field's source location.
    pub location: Location,
}

/// An explicit Markdown link in a milestone's design basis or dependencies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoverningLink {
    /// Authored field name: Design basis or Dependencies.
    pub field: String,
    /// Destination as authored or resolved by Markdown reference definitions.
    /// Relative links use the owning chapter's directory, not the invocation cwd.
    pub target: String,
    /// Location of the link in the field, not the destination.
    pub location: Location,
}

/// A validated milestone plus source references for bounded presentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedMilestone {
    /// Authored work, acceptance-independent status, tasks, and planned coverage.
    pub milestone: Milestone,
    /// Location of the milestone heading; its identifier supplies a stable fragment.
    pub location: Location,
    /// Authored outcome, when present.
    pub outcome: Option<ObservedText>,
    /// Explicit governing links in field and source order; no prose-inferred edges.
    pub links: Vec<GoverningLink>,
}

/// A located obstacle to complete state collection, separate from structural rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateProblem {
    /// Component whose complete inventory is unavailable.
    pub component: BookComponent,
    /// Reader diagnostic code, or a state collection diagnostic.
    pub code: &'static str,
    /// Source of the problem.
    pub location: Location,
    /// Other locations retained from the underlying reader.
    pub related: Vec<Location>,
    /// Explanation, never a result of evaluating project behavior.
    pub message: String,
}
impl StateProblem {
    pub(super) fn new(
        component: BookComponent,
        code: &'static str,
        location: Location,
        message: impl Into<String>,
    ) -> Self {
        Self {
            component,
            code,
            location,
            related: Vec::new(),
            message: message.into(),
        }
    }
}

/// Complete in-memory observations. `None` means unavailable, never an empty inventory.
///
/// This type contains no computed verification or readiness state. Formatting it
/// performs no further discovery. An empty successful inventory is `Some(empty)`.
#[derive(Debug, Default)]
pub struct BookState {
    /// Configuration used for both structural evaluation and this collection.
    pub configuration: Option<Configuration>,
    /// Full supported navigation in authored order.
    pub navigation: Option<Vec<BookChapter>>,
    /// Complete validated records and their authored relationships.
    pub records: Option<RecordInventory>,
    /// Complete milestones in chapter and definition order.
    pub roadmaps: Option<Vec<ObservedMilestone>>,
    /// Located unavailable-input explanations, including reader diagnostics.
    pub problems: Vec<StateProblem>,
}
impl BookState {
    /// Availability of one complete inventory; subsets are not counted as complete.
    pub fn component_availability(&self, component: BookComponent) -> Availability {
        let available = match component {
            BookComponent::Configuration => self.configuration.is_some(),
            BookComponent::Navigation => self.navigation.is_some(),
            BookComponent::Records => self.records.is_some(),
            BookComponent::Roadmaps => self.roadmaps.is_some(),
        };
        if available {
            Availability::Complete
        } else {
            Availability::Unavailable
        }
    }

    /// Overall availability, independent of the structural report's outcome.
    pub fn availability(&self) -> Availability {
        match BookComponent::ALL
            .into_iter()
            .filter(|&c| self.component_availability(c) == Availability::Complete)
            .count()
        {
            0 => Availability::Unavailable,
            4 => Availability::Complete,
            _ => Availability::Partial,
        }
    }

    fn invalidate(&mut self, component: BookComponent) {
        if component == BookComponent::Configuration {
            self.configuration = None;
        }
        if matches!(
            component,
            BookComponent::Configuration | BookComponent::Navigation
        ) {
            self.navigation = None;
        }
        if component != BookComponent::Roadmaps {
            self.records = None;
        }
        self.roadmaps = None;
    }
}

struct Captured {
    requested: PathBuf,
    path: PathBuf,
    text: String,
    component: BookComponent,
    role: Option<SectionRole>,
}
impl Captured {
    fn unchanged(&self) -> bool {
        // Do not read a newly retargeted symlink, including one outside the Book.
        fs::canonicalize(&self.requested).is_ok_and(|path| path == self.path)
            && fs::read_to_string(&self.path).is_ok_and(|text| text == self.text)
    }
}

struct Collector<'a> {
    configuration: &'a Configuration,
    requested_config: &'a Path,
    config_text: &'a str,
    state: BookState,
    captured: Vec<Captured>,
}
impl<'a> Collector<'a> {
    fn new(
        configuration: &'a Configuration,
        requested_config: &'a Path,
        config_text: &'a str,
    ) -> Self {
        Self {
            configuration,
            requested_config,
            config_text,
            state: BookState {
                configuration: Some(configuration.clone()),
                ..BookState::default()
            },
            captured: Vec::new(),
        }
    }

    fn navigation(&mut self, input: Option<&inspect::Input<Vec<inspect::Chapter>>>) {
        let Some(input) = input else {
            self.state.problems.push(StateProblem::new(
                BookComponent::Navigation,
                "state.source-unavailable",
                Location::file(self.configuration.source()),
                "Book source is unavailable; navigation, records, and roadmaps were not collected",
            ));
            return;
        };
        let entries = match &input.value {
            Ok(Some(entries)) => entries,
            Ok(None) => {
                self.state.problems.push(StateProblem::new(
                    BookComponent::Navigation,
                    "state.navigation-missing",
                    Location::file(&input.path),
                    "Navigation is missing; record and roadmap inventories are unavailable",
                ));
                return;
            }
            Err(error) => {
                self.state.problems.push(StateProblem::new(
                    BookComponent::Navigation,
                    error.code,
                    (*error.location).clone(),
                    &error.message,
                ));
                return;
            }
        };
        if let Some(source) = &input.source {
            self.captured.push(Captured {
                requested: input.path.clone(),
                path: source.path.clone(),
                text: source.text.clone(),
                component: BookComponent::Navigation,
                role: None,
            });
        }
        self.state.navigation = Some(
            entries
                .iter()
                .map(|entry| BookChapter {
                    title: entry.title.clone(),
                    target: match &entry.target {
                        inspect::Target::Draft => ChapterTarget::Draft,
                        inspect::Target::External => ChapterTarget::External(
                            entry.declared_target.clone().unwrap_or_default(),
                        ),
                        inspect::Target::Local { path, .. } => ChapterTarget::Local(path.clone()),
                        inspect::Target::Unresolved { path, .. } => {
                            ChapterTarget::Unresolved(path.clone())
                        }
                    },
                    depth: entry.position.depth,
                    location: entry.location.clone(),
                })
                .collect(),
        );
        let positions: Vec<_> = entries.iter().map(|entry| entry.position).collect();
        let resolved: Vec<_> = entries
            .iter()
            .map(|entry| match &entry.target {
                inspect::Target::Local { path, .. } => Some(path.clone()),
                _ => None,
            })
            .collect();
        let roles = match sections::select(self.configuration, &positions, &resolved) {
            Ok(roles) => Some(roles),
            Err(error) => {
                self.state.problems.push(StateProblem::new(
                    BookComponent::Roadmaps,
                    "state.section-unavailable",
                    Location::file(error.path()),
                    error.message(),
                ));
                None
            }
        };
        let mut complete = true;
        let mut seen = BTreeSet::new();
        for (index, entry) in entries.iter().enumerate() {
            let (path, text) = match &entry.target {
                inspect::Target::Draft | inspect::Target::External => continue,
                inspect::Target::Local { path, metadata } => {
                    let result = match metadata {
                        Ok(meta) if meta.is_file() => {
                            fs::read_to_string(path).map_err(|error| error.to_string())
                        }
                        Ok(_) => Err("Chapter target is not a regular file".to_owned()),
                        Err(error) => Err(error.to_string()),
                    };
                    (path, result)
                }
                inspect::Target::Unresolved { path, error } => (path, Err(error.to_string())),
            };
            match text {
                Ok(text) if seen.insert(path.clone()) => self.captured.push(Captured {
                    requested: self
                        .configuration
                        .source()
                        .join(entry.declared_target.as_deref().unwrap_or(path)),
                    path: path.clone(),
                    text,
                    component: BookComponent::Records,
                    role: roles.as_ref().and_then(|roles| roles[index]),
                }),
                result => {
                    complete = false;
                    let mut problem = StateProblem::new(BookComponent::Records, "state.chapter-unavailable", Location::file(path), result.err().unwrap_or_else(|| "Multiple navigation entries resolve to this chapter; the complete inventory is ambiguous".to_owned()));
                    problem.related.push(entry.location.clone());
                    self.state.problems.push(problem);
                }
            }
        }
        if complete {
            self.inventories(roles.is_some());
        }
    }

    fn inventories(&mut self, roles_available: bool) {
        let chapters: Vec<_> = self
            .captured
            .iter()
            .filter(|c| c.component == BookComponent::Records)
            .map(|c| records::Chapter::new(&c.path, &c.text))
            .collect();
        let records = match records::read_records(&chapters) {
            Ok(records) => records,
            Err(errors) => {
                for diagnostic in errors.diagnostics() {
                    let mut problem = StateProblem::new(
                        BookComponent::Records,
                        diagnostic.code().as_str(),
                        record_location(diagnostic.location()),
                        diagnostic.message(),
                    );
                    problem.related = diagnostic
                        .related_locations()
                        .iter()
                        .map(record_location)
                        .collect();
                    self.state.problems.push(problem);
                }
                return;
            }
        };
        if roles_available {
            let roadmaps: Vec<_> = self
                .captured
                .iter()
                .filter(|c| c.role == Some(SectionRole::ImplementationRoadmaps))
                .map(|c| records::Chapter::new(&c.path, &c.text))
                .collect();
            match roadmaps::read_roadmaps(&roadmaps, &records) {
                Ok(milestones) => {
                    let mut observed = Vec::new();
                    // Parse Markdown links once per owning chapter, including its reference definitions.
                    for chapter in &roadmaps {
                        let links: Vec<_> = Parser::new(chapter.content)
                            .into_offset_iter()
                            .filter_map(|(event, range)| match event {
                                Event::Start(Tag::Link { dest_url, .. }) => {
                                    Some((range, dest_url.to_string()))
                                }
                                _ => None,
                            })
                            .collect();
                        for milestone in milestones.iter().filter(|m| m.path == chapter.path) {
                            let mut governing = Vec::new();
                            let mut outcome = None;
                            for field in &milestone.fields {
                                if field.label == "Outcome" {
                                    outcome = Some(ObservedText {
                                        value: field.value.clone(),
                                        location: Location::at(
                                            chapter.path,
                                            chapter.content,
                                            field.line.start,
                                        ),
                                    });
                                }
                                if matches!(field.label.as_str(), "Design basis" | "Dependencies") {
                                    for (range, target) in &links {
                                        if field.line.start <= range.start
                                            && range.end <= field.line.end
                                        {
                                            governing.push(GoverningLink {
                                                field: field.label.clone(),
                                                target: target.clone(),
                                                location: Location::at(
                                                    chapter.path,
                                                    chapter.content,
                                                    range.start,
                                                ),
                                            });
                                        }
                                    }
                                }
                            }
                            observed.push(ObservedMilestone {
                                milestone: milestone.clone(),
                                location: Location::at(
                                    chapter.path,
                                    chapter.content,
                                    milestone.heading.start,
                                ),
                                outcome,
                                links: governing,
                            });
                        }
                    }
                    self.state.roadmaps = Some(observed);
                }
                Err(errors) => {
                    for diagnostic in errors.diagnostics() {
                        self.state.problems.push(StateProblem::new(
                            BookComponent::Roadmaps,
                            diagnostic.code(),
                            Location {
                                path: diagnostic.path().to_owned(),
                                position: Some((diagnostic.line(), 1)),
                                field: None,
                            },
                            diagnostic.message(),
                        ));
                    }
                }
            }
        }
        self.state.records = Some(records);
    }

    fn finish(mut self) -> BookState {
        let changed: Vec<_> = self
            .captured
            .iter()
            .filter(|c| !c.unchanged())
            .map(|c| (c.component, c.requested.clone()))
            .collect();
        for (component, path) in changed {
            self.state.invalidate(component);
            self.state.problems.push(StateProblem::new(
                component,
                "state.input-changed",
                Location::file(path),
                "Input changed during collection; rerun check before using this inventory",
            ));
        }
        // Reuse the configuration loader to detect changed bytes or path bindings.
        if !configuration::load_with_source(self.requested_config)
            .is_ok_and(|(current, text)| current == *self.configuration && text == self.config_text)
        {
            self.state.invalidate(BookComponent::Configuration);
            self.state.problems.push(StateProblem::new(
                BookComponent::Configuration,
                "state.input-changed",
                Location::file(self.requested_config),
                "Configuration or its resolved layout changed during collection; rerun check",
            ));
        }
        self.state
    }
}

fn record_location(source: &records::SourceLocation) -> Location {
    Location {
        path: source.path().to_owned(),
        position: Some((source.line(), source.column())),
        field: None,
    }
}

pub(super) fn collect(
    config: &Configuration,
    requested: &Path,
    config_text: &str,
    navigation: Option<&inspect::Input<Vec<inspect::Chapter>>>,
) -> BookState {
    let mut collector = Collector::new(config, requested, config_text);
    collector.navigation(navigation);
    collector.finish()
}

#[cfg(test)]
use super::fixture;

#[cfg(test)]
mod tests {
    use super::*;

    /// anchorbook: A-book-state-provenance#incomplete-input
    /// anchorbook: A-book-state-provenance#source-derivation
    #[test]
    fn input_changes_between_capture_and_return_invalidate_dependent_inventories() {
        for changed in [
            BookComponent::Configuration,
            BookComponent::Navigation,
            BookComponent::Records,
        ] {
            let book = fixture::Book::new();
            let requested = book.config();
            let (config, text) = configuration::load_with_source(&requested).unwrap();
            let navigation = inspect::summary(&config);
            let mut collector = Collector::new(&config, &requested, &text);
            collector.navigation(Some(&navigation));
            assert_eq!(collector.state.availability(), Availability::Complete);
            match changed {
                BookComponent::Configuration => book.write(
                    "anchorbook.toml",
                    &fixture::CONFIG.replace("prototyping", "port"),
                ),
                BookComponent::Navigation => book.write("docs/SUMMARY.md", "# Summary\n"),
                BookComponent::Records => book.write("docs/design.md", "# Changed after capture\n"),
                BookComponent::Roadmaps => unreachable!(),
            }
            let before_finish = book.snapshot();
            let state = collector.finish();
            assert!(state.records.is_none());
            assert!(state.roadmaps.is_none());
            assert_eq!(
                state.navigation.is_none(),
                changed != BookComponent::Records
            );
            assert_eq!(
                state.configuration.is_none(),
                changed == BookComponent::Configuration
            );
            assert!(
                state
                    .problems
                    .iter()
                    .any(|p| p.code == "state.input-changed" && p.component == changed)
            );
            assert_eq!(book.snapshot(), before_finish);
        }
    }

    /// anchorbook: A-book-state-provenance#incomplete-input
    #[cfg(unix)]
    #[test]
    fn unchanged_config_bytes_do_not_hide_a_retargeted_source_directory() {
        use std::os::unix::fs::symlink;
        let book = fixture::Book::new();
        for chapter in ["design.md", "authority.md", "roadmap.md"] {
            book.write(&format!("other/{chapter}"), "# Other source\n");
        }
        book.write("other/SUMMARY.md", fixture::SUMMARY);
        symlink(book.path("docs"), book.path("alias")).unwrap();
        book.write(
            "anchorbook.toml",
            &fixture::CONFIG.replace("source = \"docs\"", "source = \"alias\""),
        );
        let requested = book.config();
        let (config, text) = configuration::load_with_source(&requested).unwrap();
        let navigation = inspect::summary(&config);
        let mut collector = Collector::new(&config, &requested, &text);
        collector.navigation(Some(&navigation));
        fs::remove_file(book.path("alias")).unwrap();
        symlink(book.path("other"), book.path("alias")).unwrap();
        let state = collector.finish();
        assert_eq!(state.availability(), Availability::Unavailable);
        assert!(state.problems.iter().any(
            |p| p.code == "state.input-changed" && p.component == BookComponent::Configuration
        ));
    }
}
