//! Independent navigation fixtures: parts preserve all roadmap work across consumers.
use anchor_book::{
    adapters::mdbook::preprocess_with_roadmap_chapters,
    checking::{self, Outcome},
    configuration::{self, SectionRole, SectionScope},
    verification::{self, Scope},
};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

#[path = "support/checking.rs"]
mod fixture;

const SUMMARY: &str = "# Summary\n\n[Introduction](intro.md)\n\n# Behavior\n\n- [Overview](design.md)\n  - [Detail](nested/design.md)\n- [Limits](limits.md)\n\n# Governing choices\n\n- [Requirements](authority.md)\n- [Decisions](decisions.md)\n\n# Delivery\n\n- [First](roadmap.md)\n  - [Nested](nested/work.md)\n---\n- [Sibling](other/work.md)\n\n[Tail](tail.md)\n";
const PATHS: &[&str] = &[
    "intro.md",
    "design.md",
    "nested/design.md",
    "limits.md",
    "authority.md",
    "decisions.md",
    "roadmap.md",
    "nested/work.md",
    "other/work.md",
    "tail.md",
];

fn milestone(n: u32) -> String {
    format!(
        "# Work\n\n## Milestone {n}. Result {{#work-{n}}}\n\n**Outcome:** A result.\n\n**Status:** Complete\n\n**Identifier:** `work-{n}`\n\n### Completion criteria\n\n#### Result holds {{#work-{n}-result}}\n\nAn observable result.\n\n- **Anchor coverage:** `A-result` · `holds` — Full\n- **Evidence:** A recorded pass.\n\n### Completion record\n\nComplete.\n"
    )
}

fn book() -> fixture::Book {
    let book = fixture::Book::new();
    let mut config = fixture::CONFIG.to_owned();
    for (role, path) in [
        ("design", "design.md"),
        ("authority", "authority.md"),
        ("implementation-roadmaps", "roadmap.md"),
    ] {
        config = config.replace(
            &format!("{role} = \"{path}\""),
            &format!("{role} = {{ path = \"{path}\", scope = \"part\" }}"),
        );
    }
    config.push_str("\n[verification]\nsources = [\"src\"]\noutput = \"target/verify\"\nrunners = [\"nextest\"]\n");
    book.write("anchorbook.toml", &config);
    book.write("docs/SUMMARY.md", SUMMARY);
    for path in PATHS {
        book.write(&format!("docs/{path}"), "# Context\n");
    }
    book.write("docs/design.md", "# Overview\n\n> **`A-result`** (draft): **The result holds**\n> Property: The defined result holds.\n> Authority: `R-result`\n> - Criterion `holds` [test]: Assert the result.\n");
    book.write("docs/authority.md", "# Requirements\n\n> **`R-result`** (draft): **Require a result**\n> Statement: The result must hold.\n> Source: The fixture.\n");
    for (path, number) in [
        ("roadmap.md", 1),
        ("nested/work.md", 2),
        ("other/work.md", 3),
        ("intro.md", 8),
        ("tail.md", 9),
    ] {
        book.write(&format!("docs/{path}"), &milestone(number));
    }
    book.write(
        "Cargo.toml",
        "[package]\nname = \"section-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    book.write("src/lib.rs", "// No verification has run.\n");
    book
}

fn request(book: &fixture::Book) -> String {
    let mut items = vec![json!({"PartTitle":"Renderer title need not determine the role"})];
    for path in PATHS {
        items.push(json!({"Chapter": {
            "name":path, "source_path":path, "path":path, "sub_items":[],
            "content":fs::read_to_string(book.path(&format!("docs/{path}"))).unwrap(),
        }}));
    }
    json!([{"root":book.root,"renderer":"html","mdbook_version":"0.5.4",
        "config":{"preprocessor":{"anchorbook":{"config":"anchorbook.toml"}}}},
        {"items":items}])
    .to_string()
}

fn md(input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .arg("md")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// anchorbook: A-check-navigation-conformance#section-membership
/// anchorbook: A-check-observation-only#file-preservation
#[test]
fn parts_keep_siblings_nested_work_and_completion_claims_in_all_consumers() {
    let book = book();
    let before = book.snapshot();
    assert_eq!(
        checking::check(&book.config()).unwrap().outcome(),
        Outcome::Passed
    );
    let config = configuration::load(&book.config()).unwrap();
    let work = checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).unwrap();
    assert_eq!(
        work,
        ["roadmap.md", "nested/work.md", "other/work.md"].map(PathBuf::from)
    );
    assert_eq!(
        checking::section_chapters(&config, SectionRole::Design).unwrap(),
        ["design.md", "nested/design.md", "limits.md"].map(PathBuf::from)
    );
    let plan = verification::plan(&book.config(), Scope::default()).unwrap();
    assert_eq!(
        plan.claims
            .iter()
            .map(|claim| claim.milestone.as_str())
            .collect::<Vec<_>>(),
        ["work-1", "work-2", "work-3"]
    );
    let output = md(&request(&book));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rendered: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        rendered["items"][0]["PartTitle"],
        "Renderer title need not determine the role"
    );
    for item in rendered["items"].as_array().unwrap().iter().skip(1) {
        let chapter = &item["Chapter"];
        let path = chapter["source_path"].as_str().unwrap();
        assert_eq!(
            chapter["content"]
                .as_str()
                .unwrap()
                .contains("<section class=\"ab-milestone\">"),
            work.contains(&PathBuf::from(path)),
            "{path}"
        );
    }
    assert_eq!(book.snapshot(), before);
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[test]
fn titles_do_not_select_roles_and_moving_a_chapter_updates_membership() {
    let book = book();
    book.write(
        "docs/SUMMARY.md",
        &SUMMARY
            .replace("# Behavior", "# Entirely different")
            .replace("# Delivery", "# Entirely different"),
    );
    let config = configuration::load(&book.config()).unwrap();
    assert_eq!(
        checking::check(&book.config()).unwrap().outcome(),
        Outcome::Passed
    );
    assert_eq!(
        checking::section_chapters(&config, SectionRole::ImplementationRoadmaps)
            .unwrap()
            .len(),
        3
    );
    book.write(
        "docs/SUMMARY.md",
        &SUMMARY.replace(
            "- [Sibling](other/work.md)",
            "# Background\n\n- [Sibling](other/work.md)",
        ),
    );
    assert_eq!(
        checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).unwrap(),
        ["roadmap.md", "nested/work.md"].map(PathBuf::from)
    );
    assert_eq!(
        verification::plan(&book.config(), Scope::default())
            .unwrap()
            .claims
            .len(),
        2
    );

    book.write("docs/first.md", "# New first chapter\n");
    book.write(
        "docs/SUMMARY.md",
        &SUMMARY.replace("- [Overview]", "- [First](first.md)\n- [Overview]"),
    );
    assert_eq!(
        checking::check(&book.config()).unwrap().outcome(),
        Outcome::Failed
    );
    let updated = fs::read_to_string(book.config())
        .unwrap()
        .replace("path = \"design.md\"", "path = \"first.md\"");
    book.write("anchorbook.toml", &updated);
    assert_eq!(
        checking::check(&book.config()).unwrap().outcome(),
        Outcome::Passed
    );
}

/// anchorbook: A-check-navigation-conformance#section-membership
/// anchorbook: A-check-book-selection#invocation-directory
#[test]
fn part_configuration_is_independent_of_the_invocation_directory() {
    let book = book();
    let run = |dir| {
        Command::new(env!("CARGO_BIN_EXE_anchorbook"))
            .args(["check", "--config"])
            .arg(book.config())
            .current_dir(dir)
            .output()
            .unwrap()
    };
    let root = run(book.root.clone());
    let nested = run(book.path("docs/nested"));
    assert!(
        root.status.success(),
        "{}",
        String::from_utf8_lossy(&root.stderr)
    );
    assert_eq!(root.status.code(), nested.status.code());
    assert_eq!(root.stdout, nested.stdout);
    assert_eq!(root.stderr, nested.stderr);
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[cfg(unix)]
#[test]
fn selection_resolves_aliases_but_returns_the_authored_renderer_path() {
    let book = book();
    std::os::unix::fs::symlink("roadmap.md", book.path("docs/work-alias.md")).unwrap();
    book.write(
        "docs/SUMMARY.md",
        &SUMMARY.replace("[First](roadmap.md)", "[First](work-alias.md)"),
    );
    assert_eq!(
        checking::check(&book.config()).unwrap().outcome(),
        Outcome::Passed
    );
    let config = configuration::load(&book.config()).unwrap();
    let paths = checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).unwrap();
    assert_eq!(paths[0], PathBuf::from("work-alias.md"));
    let request = request(&book).replace("\"roadmap.md\"", "\"work-alias.md\"");
    assert!(md(&request).status.success());
    let plan = verification::plan(&book.config(), Scope::default()).unwrap();
    assert_eq!(plan.claims.len(), 3);
    assert_eq!(plan.claims[0].path, PathBuf::from("work-alias.md"));

    let summary = fs::read_to_string(book.path("docs/SUMMARY.md")).unwrap();
    book.write(
        "docs/SUMMARY.md",
        &summary.replace(
            "[Tail](tail.md)",
            "# Repeated entry\n\n- [Alias](roadmap.md)\n\n[Tail](tail.md)",
        ),
    );
    let report = checking::check(&book.config()).unwrap();
    assert_eq!(report.outcome(), Outcome::Failed);
    assert!(
        report
            .findings()
            .iter()
            .any(|finding| finding.code == "structure.role-ambiguous")
    );
    assert!(checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).is_err());
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[test]
fn invalid_part_roots_and_overlapping_roles_are_explicit_findings() {
    for (summary, mapped_design, extra_guidance, code) in [
        (
            SUMMARY.replace("# Behavior\n", ""),
            "design.md",
            false,
            "structure.role-not-part-start",
        ),
        (
            SUMMARY.replace("- [Overview]", "- [First](spare.md)\n- [Overview]"),
            "design.md",
            false,
            "structure.role-not-part-start",
        ),
        (
            SUMMARY.replace("- [Overview]", "- [Draft]()\n- [Overview]"),
            "design.md",
            false,
            "structure.role-not-part-start",
        ),
        (
            SUMMARY.replace(
                "- [Overview]",
                "- [External](https://example.invalid)\n- [Overview]",
            ),
            "design.md",
            false,
            "structure.role-not-part-start",
        ),
        (
            SUMMARY.to_owned(),
            "nested/design.md",
            false,
            "structure.role-not-top-level",
        ),
        (
            SUMMARY.to_owned(),
            "design.md",
            true,
            "structure.role-overlap",
        ),
    ] {
        let book = book();
        book.write("docs/spare.md", "# Spare\n");
        book.write("docs/SUMMARY.md", &summary);
        let mut config = fs::read_to_string(book.config()).unwrap().replace(
            "path = \"design.md\"",
            &format!("path = \"{mapped_design}\""),
        );
        if extra_guidance {
            config = config.replace(
                "[verification]",
                "project-guidance = \"limits.md\"\n\n[verification]",
            );
        }
        book.write("anchorbook.toml", &config);
        let before = book.snapshot();
        let report = checking::check(&book.config()).unwrap();
        assert_eq!(report.outcome(), Outcome::Failed, "{code}");
        assert!(
            report.findings().iter().any(|finding| finding.code == code),
            "{report:?}"
        );
        assert_eq!(book.snapshot(), before);
    }
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[test]
fn disjoint_parts_can_appear_in_reverse_role_order() {
    let book = book();
    book.write("docs/SUMMARY.md", "# Summary\n\n# Work\n\n- [Plan](roadmap.md)\n\n# Authority\n\n- [Rules](authority.md)\n\n# Design\n\n- [System](design.md)\n");
    let report = checking::check(&book.config()).unwrap();
    assert_eq!(report.outcome(), Outcome::Passed, "{:?}", report.findings());
}

#[test]
fn selection_errors_expose_the_navigation_path_message_and_underlying_io_failure() {
    use std::{error::Error, io};
    let book = book();
    let config = configuration::load(&book.config()).unwrap();
    let summary = book.path("docs/SUMMARY.md");
    fs::remove_file(&summary).unwrap();
    let failure = checking::section_chapters(&config, SectionRole::Design).unwrap_err();
    let cause = failure
        .source()
        .unwrap()
        .downcast_ref::<io::Error>()
        .unwrap();
    assert_eq!(cause.kind(), io::ErrorKind::NotFound);
    assert_eq!(failure.path(), summary);
    assert_eq!(failure.message(), cause.to_string());
    assert_eq!(
        failure.to_string(),
        format!(
            "navigation.selection-failed: {}: {cause}",
            summary.display()
        )
    );

    book.write("docs/SUMMARY.md", "# Summary\n\n- [Plan](roadmap.md)\n");
    let failure = checking::section_chapters(&config, SectionRole::Design).unwrap_err();
    assert_eq!(
        failure.message(),
        "design has no mapped chapter; rerun check"
    );
    assert!(failure.source().is_none());
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[test]
fn string_mappings_still_select_only_their_subtree_inside_a_part() {
    let book = book();
    let config = fs::read_to_string(book.config()).unwrap().replace(
        "{ path = \"roadmap.md\", scope = \"part\" }",
        "\"roadmap.md\"",
    );
    book.write("anchorbook.toml", &config);
    let config = configuration::load(&book.config()).unwrap();
    assert_eq!(
        config.section_scope(SectionRole::ImplementationRoadmaps),
        SectionScope::Chapter
    );
    assert_eq!(
        checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).unwrap(),
        ["roadmap.md", "nested/work.md"].map(PathBuf::from)
    );
    assert_eq!(
        verification::plan(&book.config(), Scope::default())
            .unwrap()
            .claims
            .len(),
        2
    );
}

/// anchorbook: A-check-navigation-conformance#section-membership
#[test]
fn incomplete_renderer_input_and_invalid_later_roadmaps_cannot_hide_work() {
    let book = book();
    let config = configuration::load(&book.config()).unwrap();
    let work = checking::section_chapters(&config, SectionRole::ImplementationRoadmaps).unwrap();
    let mut partial: Value = serde_json::from_str(&request(&book)).unwrap();
    partial[1]["items"]
        .as_array_mut()
        .unwrap()
        .retain(|item| item["Chapter"]["source_path"] != "other/work.md");
    let error = preprocess_with_roadmap_chapters(&partial.to_string(), &work).unwrap_err();
    assert!(error.to_string().contains("other/work.md"));
    assert!(!md(&partial.to_string()).status.success());
    book.write("docs/other/work.md", &milestone(1));
    assert!(matches!(
        verification::plan(&book.config(), Scope::default()),
        Err(verification::VerifyError::Roadmaps(_))
    ));
    assert!(!md(&request(&book)).status.success());
}

/// anchorbook: A-check-configuration-validity#schema-rejection
/// anchorbook: A-check-configuration-validity#path-boundaries
#[test]
fn scoped_mappings_validate_fields_values_and_the_original_path_boundary() {
    let book = book();
    let original = fs::read_to_string(book.config()).unwrap();
    for value in [
        "{ path = \"design.md\" }",
        "{ scope = \"part\" }",
        "{ path = \"design.md\", scope = \"folder\" }",
        "{ path = \"design.md\", scope = \"part\", extra = true }",
        "{ path = 1, scope = \"part\" }",
        "{ path = \"../outside.md\", scope = \"part\" }",
        "{ path = \"\", scope = \"part\" }",
        "{ path = \"authority.md\", scope = \"part\" }",
    ] {
        book.write(
            "anchorbook.toml",
            &original.replace("{ path = \"design.md\", scope = \"part\" }", value),
        );
        assert!(configuration::load(&book.config()).is_err(), "{value}");
        assert_eq!(
            checking::check(&book.config())
                .unwrap_err()
                .report()
                .outcome(),
            Outcome::Incomplete
        );
    }
    book.write(
        "anchorbook.toml",
        &original.replace("scope = \"part\"", "scope = \"chapter\""),
    );
    assert_eq!(
        configuration::load(&book.config())
            .unwrap()
            .section_scope(SectionRole::Design),
        SectionScope::Chapter
    );
}
