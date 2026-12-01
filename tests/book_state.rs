//! Independent source, meaning, failure, and presentation fixtures for orientation.
#[allow(dead_code)]
#[path = "support/checking.rs"]
mod fixture;

use anchor_book::{
    adapters::check::format_observation,
    checking::{Availability, BookComponent, ChapterTarget, Outcome, check, check_with_state},
    configuration::{Phase, SectionRole, SectionScope},
    records::{RecordData, Status},
    roadmaps::CoverageLevel,
};
use fixture::{Book, CONFIG, SUMMARY};
use std::{fs, path::Path, process::Command};

const RECORDS: &str = "# Design\n\n> **`R-input`**: **Known inputs**\n> Statement: Inputs have a known origin.\n> Source: Engineer.\n\n> **`A-current`**: **Current observations**\n> Property: Observations retain their source.\n> Authority: `R-input`\n> - Criterion `holds` [test]: Inspect independently supplied inputs.\n\n> **`R-future`**: **Future behavior**\n> Statement: Extension inputs have a known origin.\n> Source: The extension interface.\n\n> **`A-preview`**: **Preview property**\n> Property: Preview results retain their source.\n> Authority: `R-future`\n> - Criterion `holds` [test]: Exercise the extension.\n\n> **`D-local`**: **Use local sources**\n> Choice: Read local sources.\n> Requirements: `R-input`\n> Rationale: Sources are inspectable.\n> Alternatives:\n> - A cached catalog.\n> Reconsider when: Distribution is required.\n";

fn milestone(id: &str, status: &str, outcome: &str) -> String {
    format!(
        "## Milestone 1. Observable work {{#{id}}}\n\n**Outcome:** {outcome}\n\n**Status:** {status}\n\n**Identifier:** `{id}`\n\n**Dependencies:** Milestone 99 is only prose; [choice](design.md#D-local).\n\n**Design basis:** [System][system]\n\n**Tasks**\n\n- [x] Record the observation.\n\n### Completion criteria\n\n#### Behavior holds {{#{id}-done}}\n\nAn observable condition.\n\n- **Anchor coverage:** [A-current](design.md#A-current) · `holds` — Full.\n- **Evidence:** Tests passed on an earlier revision.\n\n### Completion record\n\nA historical claim, not a current execution.\n\n[system]: design.md#A-current\n\n"
    )
}

fn populated() -> Book {
    let book = Book::new();
    book.write("docs/design.md", RECORDS);
    book.write(
        "docs/roadmap.md",
        &milestone("work-1", "Proposed", "Retain a source location."),
    );
    book
}

fn cli(book: &Book, directory: &Path, argument: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .args(["check", "--config", argument])
        .current_dir(directory)
        .output()
        .unwrap();
    let expected = check(&book.config())
        .unwrap_or_else(|e| e.into_report())
        .outcome();
    assert_eq!(output.status.code(), Some(i32::from(expected.exit_code())));
    let (text, empty) = if expected == Outcome::Incomplete {
        (output.stderr, output.stdout)
    } else {
        (output.stdout, output.stderr)
    };
    assert!(empty.is_empty());
    String::from_utf8(text).unwrap()
}

/// anchorbook: A-book-state-provenance#source-derivation
/// anchorbook: A-book-state-provenance#state-meaning
/// anchorbook: A-check-observation-only#file-preservation
#[test]
fn current_sources_supply_phase_navigation_records_and_authored_work() {
    let book = populated();
    fs::create_dir(book.path("nested")).unwrap();
    book.write(
        "docs/SUMMARY.md",
        &format!("{SUMMARY}\n- [Future]()\n- [Outside](https://example.invalid/book)\n"),
    );
    let statuses = ["Proposed", "Ready", "In progress", "Blocked", "Complete"];
    book.write(
        "docs/roadmap.md",
        &statuses
            .iter()
            .enumerate()
            .map(|(i, status)| milestone(&format!("work-{}", i + 1), status, "Known outcome."))
            .collect::<String>(),
    );
    for (spelling, phase) in [
        ("prototyping", Phase::Prototyping),
        ("port", Phase::Port),
        ("building", Phase::Building),
        ("complete", Phase::Complete),
    ] {
        book.write("anchorbook.toml", &CONFIG.replace("prototyping", spelling));
        let before = book.snapshot();
        let observed = check_with_state(&book.config());
        assert_eq!(observed.structure.outcome(), Outcome::Passed);
        assert_eq!(
            observed.state.availability(),
            Availability::Complete,
            "{:?}",
            observed.state.problems
        );
        let config = observed.state.configuration.as_ref().unwrap();
        assert_eq!(config.phase(), phase);
        assert_eq!(config.source(), book.path("docs"));
        let navigation = observed.state.navigation.as_ref().unwrap();
        assert_eq!(
            navigation
                .iter()
                .map(|c| c.title.as_str())
                .collect::<Vec<_>>(),
            ["Design", "Authority", "Work", "Future", "Outside"]
        );
        assert_eq!(navigation[0].location.path, book.path("docs/SUMMARY.md"));
        assert_eq!(navigation[0].location.position, Some((3, 3)));
        assert!(matches!(&navigation[3].target, ChapterTarget::Draft));
        assert!(
            matches!(&navigation[4].target, ChapterTarget::External(target) if target == Path::new("https://example.invalid/book"))
        );
        let records = observed.state.records.as_ref().unwrap();
        assert_eq!(records.records().len(), 5);
        let anchor = records.records().find(|r| r.id() == "A-current").unwrap();
        assert_eq!(anchor.status(), Status::Accepted);
        assert_eq!(anchor.location().path(), book.path("docs/design.md"));
        assert_eq!(anchor.location().line(), 7);
        assert_eq!(anchor.references()[0].id, "R-input");
        assert!(matches!(anchor.data(), RecordData::Anchor(_)));
        let milestones = observed.state.roadmaps.as_ref().unwrap();
        assert_eq!(
            milestones
                .iter()
                .map(|r| r.milestone.status.as_str())
                .collect::<Vec<_>>(),
            statuses
        );
        assert_eq!(
            milestones[0].outcome.as_ref().unwrap().value,
            "Known outcome."
        );
        assert_eq!(milestones[0].links.len(), 2); // Prose "Milestone 99" supplies no edge.
        assert_eq!(milestones[0].links[0].field, "Dependencies");
        assert_eq!(milestones[0].links[0].target, "design.md#D-local");
        assert_eq!(milestones[0].links[1].field, "Design basis");
        assert_eq!(milestones[0].links[1].target, "design.md#A-current");
        assert_eq!(milestones[0].milestone.coverage[0].anchor, "A-current");
        assert_eq!(milestones[0].milestone.coverage[0].criteria, ["holds"]);
        assert_eq!(
            milestones[0].milestone.coverage[0].level,
            CoverageLevel::Full
        );
        let text = format_observation(&observed);
        assert!(text.contains("components: configuration complete; navigation complete; records complete; roadmaps complete;"));
        assert!(text.contains("chapters: 3 local, 1 draft, 1 external, 0 unresolved"));
        assert!(text.lines().any(|line| line.trim() == "anchors: 2"));
        assert!(text.lines().any(|line| line.trim() == "requirements: 2"));
        assert!(text.lines().any(|line| line.trim() == "decisions: 1"));
        assert!(text.contains("Proposed 1; Ready 1; In progress 1; Blocked 1; Complete 1;"));
        assert!(text.contains("verification: not run by check"));
        assert!(!text.contains("Tests passed on an earlier revision"));
        for (cwd, argument) in [
            (book.root.clone(), "anchorbook.toml"),
            (book.path("nested"), "../anchorbook.toml"),
        ] {
            let actual = cli(&book, &cwd, argument);
            assert_eq!(
                actual.split_once("\nbook state:").unwrap().1,
                text.split_once("\nbook state:").unwrap().1
            );
        }
        assert_eq!(book.snapshot(), before);
        assert!(!book.path("generated").exists());
        assert!(!book.path(".git").exists());
    }
}

/// anchorbook: A-book-state-provenance#source-derivation
#[test]
fn edits_moves_and_part_membership_change_the_next_view_without_a_state_file() {
    let book = populated();
    book.write(
        "target/anchorbook-state.json",
        "a deliberately false cached state",
    );
    let old = check_with_state(&book.config());
    assert_eq!(old.state.roadmaps.unwrap()[0].milestone.status, "Proposed");
    book.write(
        "docs/roadmap.md",
        &milestone("work-2", "Ready", "Changed target."),
    );
    book.write(
        "docs/later.md",
        &milestone("work-3", "Complete", "Later work."),
    );
    book.write("docs/architecture/start.md", RECORDS);
    fs::remove_file(book.path("docs/design.md")).unwrap();
    book.write(
        "anchorbook.toml",
        &CONFIG
            .replace(
                "design = \"design.md\"",
                "design = \"architecture/start.md\"",
            )
            .replace(
                "implementation-roadmaps = \"roadmap.md\"",
                "implementation-roadmaps = { path = \"roadmap.md\", scope = \"part\" }",
            ),
    );
    book.write("docs/SUMMARY.md", "# Summary\n\n- [Structure](architecture/start.md)\n- [Rules](authority.md)\n\n# Work\n\n- [Now](roadmap.md)\n- [Later](later.md)\n");
    let before = book.snapshot();
    let current = check_with_state(&book.config());
    assert_eq!(
        current.state.availability(),
        Availability::Complete,
        "{:?}",
        current.state.problems
    );
    assert_eq!(
        current
            .state
            .configuration
            .as_ref()
            .unwrap()
            .section_scope(SectionRole::ImplementationRoadmaps),
        SectionScope::Part
    );
    let work = current.state.roadmaps.as_ref().unwrap();
    assert_eq!(
        work.iter()
            .map(|r| r.milestone.id.as_str())
            .collect::<Vec<_>>(),
        ["work-2", "work-3"]
    );
    assert_eq!(work[0].outcome.as_ref().unwrap().value, "Changed target.");
    assert_eq!(
        current
            .state
            .records
            .as_ref()
            .unwrap()
            .records()
            .next()
            .unwrap()
            .location()
            .path(),
        book.path("docs/architecture/start.md")
    );
    assert_eq!(book.snapshot(), before);
    book.write("docs/SUMMARY.md", "# Summary\n\n- [Structure](architecture/start.md)\n- [Rules](authority.md)\n\n# Work\n\n- [Now](roadmap.md)\n");
    fs::remove_file(book.path("docs/later.md")).unwrap();
    assert_eq!(
        check_with_state(&book.config())
            .state
            .roadmaps
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        fs::read_to_string(book.path("target/anchorbook-state.json")).unwrap(),
        "a deliberately false cached state"
    );
}

/// anchorbook: A-book-state-provenance#incomplete-input
/// anchorbook: A-check-observation-only#file-preservation
#[test]
fn invalid_components_are_unknown_and_do_not_change_structural_exit_meaning() {
    for case in [
        "configuration",
        "summary",
        "missing",
        "directory",
        "unreadable",
        "records",
        "duplicates",
        "roadmaps",
        "renderer",
    ] {
        let book = populated();
        let (outcome, availability, records_available) = match case {
            "configuration" => {
                book.write("anchorbook.toml", "schema-version = 999\n");
                (Outcome::Incomplete, Availability::Unavailable, false)
            }
            "summary" => {
                book.write("docs/SUMMARY.md", "> Unsupported navigation\n");
                (Outcome::Incomplete, Availability::Partial, false)
            }
            "missing" => {
                fs::remove_file(book.path("docs/authority.md")).unwrap();
                (Outcome::Failed, Availability::Partial, false)
            }
            "directory" => {
                fs::remove_file(book.path("docs/authority.md")).unwrap();
                fs::create_dir(book.path("docs/authority.md")).unwrap();
                (Outcome::Failed, Availability::Partial, false)
            }
            "unreadable" => {
                fs::write(book.path("docs/authority.md"), [0xff, 0xfe]).unwrap();
                (Outcome::Passed, Availability::Partial, false)
            }
            "records" => {
                book.write(
                    "docs/design.md",
                    &RECORDS.replace("Authority: `R-input`", "Authority: `R-absent`"),
                );
                (Outcome::Passed, Availability::Partial, false)
            }
            "duplicates" => {
                book.write("docs/authority.md", RECORDS);
                (Outcome::Passed, Availability::Partial, false)
            }
            "roadmaps" => {
                book.write(
                    "docs/roadmap.md",
                    &milestone("work-1", "Finished", "Invalid status."),
                );
                (Outcome::Passed, Availability::Partial, true)
            }
            "renderer" => {
                book.write("book.toml", "[book]\nsrc = \"other\"\n");
                (Outcome::Failed, Availability::Complete, true)
            }
            _ => unreachable!(),
        };
        let before = book.snapshot();
        let observed = check_with_state(&book.config());
        assert_eq!(observed.structure.outcome(), outcome, "{case}");
        assert_eq!(
            observed.state.availability(),
            availability,
            "{case}: {:?}",
            observed.state.problems
        );
        assert_eq!(
            observed.state.records.is_some(),
            records_available,
            "{case}"
        );
        if availability != Availability::Complete {
            assert!(!observed.state.problems.is_empty(), "{case}");
            assert!(observed.state.roadmaps.is_none(), "{case}");
        }
        let text = cli(&book, &book.root, "anchorbook.toml");
        if case == "directory" {
            let problem = observed
                .state
                .problems
                .iter()
                .find(|p| p.code == "state.chapter-unavailable")
                .unwrap();
            assert_eq!(problem.message, "Chapter target is not a regular file");
            assert_eq!(problem.location.path, book.path("docs/authority.md"));
            assert_eq!(problem.related[0].path, book.path("docs/SUMMARY.md"));
        }
        assert!(
            text.contains(&format!("book state: {}", availability.as_str())),
            "{case}"
        );
        if !records_available {
            assert!(
                text.contains("records: unavailable; counts are unknown"),
                "{case}"
            );
        }
        assert_eq!(book.snapshot(), before, "{case}");
    }
    let empty = Book::new();
    let observed = check_with_state(&empty.config());
    assert_eq!(observed.state.availability(), Availability::Complete);
    assert_eq!(observed.state.records.unwrap().records().len(), 0);
    assert_eq!(observed.state.roadmaps.unwrap().len(), 0);
}

/// anchorbook: A-book-state-provenance#bounded-view
/// anchorbook: A-book-state-provenance#state-meaning
#[test]
fn large_views_label_excerpts_omissions_and_source_locations_without_copying_evidence() {
    let book = populated();
    let long = format!("{} end", "é界".repeat(120));
    let mut work = String::new();
    for i in 1..=13 {
        let row = milestone(&format!("open-{i}"), "Proposed", &long).replace("**Design basis:** [System][system]", "**Design basis:** [System][system], [Two](two.md), [Three](three.md), [Four](four.md), [Five](five.md)");
        work.push_str(&row);
    }
    book.write("docs/roadmap.md", &work);
    let mut summary = SUMMARY.to_owned();
    for i in 1..=10 {
        summary.push_str(&format!("  - [Archive {i}](archive-{i}.md)\n"));
        book.write(
            &format!("docs/archive-{i}.md"),
            &milestone(&format!("done-{i}"), "Complete", "Completed work."),
        );
    }
    book.write("docs/SUMMARY.md", &summary);
    let observed = check_with_state(&book.config());
    assert_eq!(
        observed.state.availability(),
        Availability::Complete,
        "{:?}",
        observed.state.problems
    );
    let work = observed.state.roadmaps.as_ref().unwrap();
    assert_eq!(work.len(), 23);
    assert_eq!(work[0].outcome.as_ref().unwrap().value, long);
    assert_eq!(work[0].links.len(), 6);
    let text = format_observation(&observed);
    assert!(text.contains("showing 8 of 13 in navigation order"));
    assert_eq!(text.lines().filter(|l| l.starts_with("  open-")).count(), 8);
    assert!(text.contains("additional open work omitted: 5 milestones in 1 chapters"));
    assert!(text.contains(
        "completed work (recorded; evidence not evaluated): 10 milestones in 10 chapters"
    ));
    assert!(text.contains("2 additional chapter links omitted; full chapter map: docs/SUMMARY.md"));
    assert_eq!(
        text.matches("3 additional governing links omitted").count(),
        8
    );
    let expected_excerpt: String = long.chars().take(160).collect();
    assert!(text.contains(&format!(
        "outcome excerpt (truncated): {expected_excerpt:?}"
    )));
    assert!(!text.contains(&long));
    assert!(!text.contains("Tests passed on an earlier revision"));
    assert!(!text.contains("  open-9 |"));
    assert!(text.contains("docs/roadmap.md:1:1 (#open-1)"));
    // Formatting must use the captured state even if every source disappears later.
    fs::remove_dir_all(book.path("docs")).unwrap();
    let before = book.snapshot();
    assert_eq!(format_observation(&observed), text);
    assert_eq!(book.snapshot(), before);
}

/// anchorbook: A-book-state-provenance#bounded-view
#[test]
fn exactly_eight_chapter_sources_and_three_governing_links_fit_without_omissions() {
    let book = populated();
    let work = milestone("open-1", "Proposed", "Open work.")
        .replace("[System][system]", "[System][system], [Limits](limits.md)");
    book.write("docs/roadmap.md", &work);
    let mut summary = SUMMARY.to_owned();
    for i in 1..=8 {
        summary.push_str(&format!("  - [Done {i}](done-{i}.md)\n"));
        book.write(
            &format!("docs/done-{i}.md"),
            &milestone(&format!("done-{i}"), "Complete", "Recorded work."),
        );
    }
    book.write("docs/SUMMARY.md", &summary);
    let text = cli(&book, &book.root, "anchorbook.toml");
    assert!(text.contains("8 milestones in 8 chapters"));
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("  source: docs/done-"))
            .count(),
        8
    );
    assert_eq!(text.matches(" link: ").count(), 3);
    assert!(!text.contains("additional chapter links omitted"));
    assert!(!text.contains("additional governing links omitted"));
}

/// anchorbook: A-book-state-provenance#source-derivation
/// anchorbook: A-book-state-provenance#state-meaning
/// anchorbook: A-render-roadmap-milestones#roadmap-validation
#[test]
fn wrapped_fields_retain_the_complete_paragraph_and_explicit_reference_links() {
    let book = populated();
    let outcome =
        "Preserve the start of an outcome\n**including** the continuation that states its limit.";
    let source = milestone("work-1", "Proposed", outcome).replace("**Design basis:** [System][system]", "**Design basis:** The governing choice is\n[System][system] and [decision](design.md#D-local).");
    book.write("docs/roadmap.md", &source);
    let observed = check_with_state(&book.config());
    assert_eq!(
        observed.state.availability(),
        Availability::Complete,
        "{:?}",
        observed.state.problems
    );
    let row = &observed.state.roadmaps.as_ref().unwrap()[0];
    assert_eq!(row.outcome.as_ref().unwrap().value, outcome);
    assert_eq!(row.links.len(), 3);
    assert_eq!(row.links[1].target, "design.md#A-current");
    assert_eq!(row.links[2].target, "design.md#D-local");
    let design = row
        .milestone
        .fields
        .iter()
        .find(|f| f.label == "Design basis")
        .unwrap();
    assert!(source[design.line.clone()].ends_with("[decision](design.md#D-local)."));
    assert!(
        format_observation(&observed)
            .contains("\\n**including** the continuation that states its limit.")
    );
    let rendered = anchor_book::rendering::render_chapters(&[
        anchor_book::rendering::RenderChapter {
            source: anchor_book::Chapter::new(&book.path("docs/design.md"), RECORDS),
            output_path: Path::new("design.html"),
            roadmap: false,
        },
        anchor_book::rendering::RenderChapter {
            source: anchor_book::Chapter::new(&book.path("docs/roadmap.md"), &source),
            output_path: Path::new("roadmap.html"),
            roadmap: true,
        },
    ])
    .unwrap();
    assert_eq!(
        rendered[1]
            .matches("the continuation that states its limit")
            .count(),
        1
    );
    // The existing field grammar also permits adjacent labels without blank lines.
    book.write(
        "docs/roadmap.md",
        &source
            .replace("\n\n**Status:", "\n**Status:")
            .replace("\n\n**Identifier:", "\n**Identifier:"),
    );
    let adjacent = check_with_state(&book.config());
    assert_eq!(adjacent.state.availability(), Availability::Complete);
    let row = &adjacent.state.roadmaps.as_ref().unwrap()[0];
    assert_eq!(row.outcome.as_ref().unwrap().value, outcome);
    assert_eq!(
        row.milestone
            .fields
            .iter()
            .find(|f| f.label == "Status")
            .unwrap()
            .value,
        "Proposed"
    );
}

/// anchorbook: A-book-state-provenance#incomplete-input
/// anchorbook: A-check-observation-only#no-execution
#[cfg(unix)]
#[test]
fn external_targets_symlink_escapes_and_source_text_execute_nothing() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let book = populated();
    fs::create_dir(book.path("tools")).unwrap();
    for name in ["git", "cargo", "mdbook", "verus", "curl", "wget"] {
        book.write(
            &format!("tools/{name}"),
            "#!/bin/sh\nprintf called > tool-was-run\nexit 99\n",
        );
        fs::set_permissions(
            book.path(&format!("tools/{name}")),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    book.write(
        "docs/roadmap.md",
        &milestone(
            "work-1",
            "Proposed",
            "Literal \u{1b}[31m $(touch tool-was-run) `cargo test`.",
        ),
    );
    book.write(
        "docs/SUMMARY.md",
        &format!("{SUMMARY}\n- [Outside](https://example.invalid/book)\n"),
    );
    let before = book.snapshot();
    let output = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .args(["check", "--config", "anchorbook.toml"])
        .current_dir(&book.root)
        .env("PATH", book.path("tools"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("\\u{1b}"));
    assert_eq!(book.snapshot(), before);
    book.write("outside.md", "PRIVATE-FIXTURE-CONTENT");
    symlink(book.path("outside.md"), book.path("docs/escape.md")).unwrap();
    book.write(
        "docs/SUMMARY.md",
        &format!("{SUMMARY}\n- [Unsafe](escape.md)\n"),
    );
    let observed = check_with_state(&book.config());
    assert_eq!(observed.structure.outcome(), Outcome::Failed);
    assert!(
        format_observation(&observed)
            .contains("chapters: 3 local, 0 draft, 0 external, 1 unresolved")
    );
    assert!(
        observed
            .structure
            .findings()
            .iter()
            .any(|finding| finding.code == "structure.chapter-invalid")
    );
    assert_eq!(
        observed
            .state
            .component_availability(BookComponent::Records),
        Availability::Unavailable
    );
    assert!(!format_observation(&observed).contains("PRIVATE-FIXTURE-CONTENT"));
    fs::remove_file(book.path("docs/escape.md")).unwrap();
    symlink(book.path("docs/design.md"), book.path("docs/alias.md")).unwrap();
    book.write(
        "docs/SUMMARY.md",
        &format!("{SUMMARY}\n- [Alias](alias.md)\n"),
    );
    let duplicate = check_with_state(&book.config());
    assert!(duplicate.state.records.is_none());
    assert!(
        duplicate
            .state
            .problems
            .iter()
            .any(|p| p.message.contains("Multiple navigation entries"))
    );
    assert!(!book.path("tool-was-run").exists());
}
