//! Bounded text presentation of captured observations; no discovery or I/O.
use super::check::{path, safe};
use crate::{
    checking::{BookComponent, BookState, ChapterTarget, Location, ObservedMilestone},
    configuration::{Phase, SectionScope},
    records::{RecordKind, Status},
};
use std::{collections::BTreeSet, fmt::Write, path::Path};

const ROW_LIMIT: usize = 8;
const EXCERPT_LIMIT: usize = 160;
const LINK_LIMIT: usize = 3;
const CHAPTER_LIMIT: usize = 8;

fn at(location: &Location, base: Option<&Path>) -> String {
    let mut text = path(&location.path, base);
    if let Some((line, column)) = location.position {
        let _ = write!(text, ":{line}:{column}");
    }
    if let Some(field) = &location.field {
        let _ = write!(text, " [{}]", safe(field));
    }
    text
}

fn excerpt(text: &str) -> (String, bool) {
    let mut chars = text.chars();
    let value = chars.by_ref().take(EXCERPT_LIMIT).collect();
    (value, chars.next().is_some())
}

fn owners(
    text: &mut String,
    label: &str,
    milestones: &[&ObservedMilestone],
    base: Option<&Path>,
    navigation: &str,
) {
    let mut seen = BTreeSet::new();
    let chapters: Vec<_> = milestones
        .iter()
        .filter_map(|row| {
            let chapter = &row.milestone.path;
            seen.insert(chapter).then_some(chapter)
        })
        .collect();
    let _ = writeln!(
        text,
        "{label}: {} milestones in {} chapters",
        milestones.len(),
        chapters.len()
    );
    for chapter in chapters.iter().take(CHAPTER_LIMIT) {
        let _ = writeln!(text, "  source: {}", path(chapter, base));
    }
    if chapters.len() > CHAPTER_LIMIT {
        let _ = writeln!(
            text,
            "  {} additional chapter links omitted; full chapter map: {navigation}",
            chapters.len() - CHAPTER_LIMIT
        );
    }
}

/// Format complete observed inventories with explicit excerpts and omissions.
/// This presents at most eight open milestones and three governing links per row.
pub fn format_state(state: &BookState, base: Option<&Path>) -> String {
    let mut text = format!(
        "\nbook state: {} (observations; not readiness)\ncomponents:",
        state.availability().as_str()
    );
    for component in BookComponent::ALL {
        let _ = write!(
            text,
            " {} {};",
            component.as_str(),
            state.component_availability(component).as_str()
        );
    }
    text.push('\n');
    let navigation = state
        .configuration
        .as_ref()
        .map(|config| path(&config.source().join("SUMMARY.md"), base))
        .unwrap_or_else(|| "unavailable navigation".to_owned());
    if let Some(config) = &state.configuration {
        let phase = match config.phase() {
            Phase::Port => "port",
            Phase::Prototyping => "prototyping",
            Phase::Building => "building",
            Phase::Complete => "complete",
        };
        let config_path = path(config.path(), base);
        let _ = writeln!(
            text,
            "phase: {phase} — {config_path} [project.phase]\nsource: {}\nnavigation: {navigation}",
            path(config.source(), base)
        );
        for role in crate::configuration::SectionRole::ALL {
            let scope = match config.section_scope(role) {
                SectionScope::Chapter => "chapter",
                SectionScope::Part => "part",
            };
            let _ = writeln!(
                text,
                "role {}: {} ({scope}; {config_path} [book.sections.{}])",
                role.as_str(),
                path(config.section(role), base),
                role.as_str()
            );
        }
        if let Some(guidance) = config.project_guidance() {
            let _ = writeln!(
                text,
                "project guidance: {} — {config_path} [book.sections.project-guidance]",
                path(guidance, base)
            );
        }
    }
    if let Some(chapters) = &state.navigation {
        let local = chapters
            .iter()
            .filter(|c| matches!(c.target, ChapterTarget::Local(_)))
            .count();
        let drafts = chapters
            .iter()
            .filter(|c| matches!(c.target, ChapterTarget::Draft))
            .count();
        let external = chapters
            .iter()
            .filter(|c| matches!(c.target, ChapterTarget::External(_)))
            .count();
        let unresolved = chapters.len() - local - drafts - external;
        let _ = writeln!(
            text,
            "chapters: {local} local, {drafts} draft, {external} external, {unresolved} unresolved — {navigation}"
        );
    }
    if let Some(records) = &state.records {
        text.push_str("records (design acceptance; observed Book chapters):\n");
        for (kind, label) in [
            (RecordKind::Anchor, "anchors"),
            (RecordKind::Requirement, "requirements"),
            (RecordKind::Decision, "decisions"),
        ] {
            let draft = records
                .records()
                .filter(|r| r.kind() == kind && r.status() == Status::Draft)
                .count();
            let accepted = records
                .records()
                .filter(|r| r.kind() == kind && r.status() == Status::Accepted)
                .count();
            let _ = writeln!(
                text,
                "  {label}: {} ({draft} draft, {accepted} accepted)",
                draft + accepted
            );
        }
    } else {
        text.push_str("records: unavailable; counts are unknown\n");
    }
    if let Some(milestones) = &state.roadmaps {
        text.push_str("milestones (recorded status):");
        for status in ["Proposed", "Ready", "In progress", "Blocked", "Complete"] {
            let count = milestones
                .iter()
                .filter(|row| row.milestone.status == status)
                .count();
            let _ = write!(text, " {status} {count};");
        }
        let open: Vec<_> = milestones
            .iter()
            .filter(|row| row.milestone.status != "Complete")
            .collect();
        let completed: Vec<_> = milestones
            .iter()
            .filter(|row| row.milestone.status == "Complete")
            .collect();
        let _ = writeln!(
            text,
            "\nopen work: showing {} of {} in navigation order; no priority or readiness inferred",
            open.len().min(ROW_LIMIT),
            open.len()
        );
        for row in open.iter().take(ROW_LIMIT) {
            let _ = writeln!(
                text,
                "  {} | recorded {} | {} (#{})",
                row.milestone.id,
                row.milestone.status,
                at(&row.location, base),
                row.milestone.id
            );
            if let Some(outcome) = &row.outcome {
                let (value, truncated) = excerpt(&outcome.value);
                let _ = writeln!(
                    text,
                    "    outcome excerpt{}: {value:?} — {}",
                    if truncated { " (truncated)" } else { "" },
                    at(&outcome.location, base)
                );
            } else {
                text.push_str("    outcome: not recorded\n");
            }
            for link in row.links.iter().take(LINK_LIMIT) {
                let _ = writeln!(
                    text,
                    "    {} link: {:?} — {}",
                    safe(&link.field),
                    link.target,
                    at(&link.location, base)
                );
            }
            if row.links.len() > LINK_LIMIT {
                let _ = writeln!(
                    text,
                    "    {} additional governing links omitted; read the milestone source",
                    row.links.len() - LINK_LIMIT
                );
            }
        }
        owners(
            &mut text,
            "additional open work omitted",
            &open[open.len().min(ROW_LIMIT)..],
            base,
            &navigation,
        );
        owners(
            &mut text,
            "completed work (recorded; evidence not evaluated)",
            &completed,
            base,
            &navigation,
        );
    } else {
        text.push_str("milestones: unavailable; counts and open work are unknown\n");
    }
    for problem in &state.problems {
        let _ = writeln!(
            text,
            "state problem [{}] ({}): {}\n  at: {}",
            problem.code,
            problem.component.as_str(),
            safe(&problem.message),
            at(&problem.location, base)
        );
        for related in &problem.related {
            let _ = writeln!(text, "  related: {}", at(related, base));
        }
    }
    text.push_str("verification: not run by check; recorded statuses and historical evidence establish no current satisfaction\nRelative governing links use their source chapter's directory.\n");
    text
}
