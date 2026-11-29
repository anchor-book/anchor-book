//! Bootstrap ownership and delivery through the public CLI and library.
use anchor_book::{
    bootstrap::{self, Options},
    configuration,
};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

#[allow(dead_code)]
#[path = "support/checking.rs"]
mod fixture;

const COMMAND: &str = "anchorbook contract --config anchorbook.toml";
const OLD: &str = "<!-- anchorbook:bootstrap:start v1 -->\n<!-- anchorbook:bootstrap:generated engine=0.0.1 fnv1a64=1a0533a47e701728 -->\nOld generated instructions.\n<!-- anchorbook:bootstrap:end -->\n";

fn run(book: &fixture::Book, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .args([
            "bootstrap",
            "--config",
            "anchorbook.toml",
            "--agents",
            "AGENTS.md",
            "--command",
            COMMAND,
        ])
        .args(extra)
        .current_dir(&book.root)
        .output()
        .unwrap()
}

fn options(book: &fixture::Book) -> Options {
    Options {
        agents: book.path("AGENTS.md"),
        command: COMMAND.into(),
        replace: None,
    }
}

fn plan(book: &fixture::Book, options: &Options) -> bootstrap::Plan {
    bootstrap::plan(&configuration::load(&book.config()).unwrap(), options).unwrap()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
}

fn assert_conflict(book: &fixture::Book, extra: &[&str], message: &str) {
    let before = book.snapshot();
    let output = run(book, extra);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("AGENTS.md") || stderr.contains("CLAUDE.md"),
        "{stderr}"
    );
    assert!(stderr.contains(message), "{stderr}");
    assert_eq!(book.snapshot(), before);
}

/// anchorbook: A-project-agent-bootstrap#managed-section
#[test]
fn missing_bootstrap_installs_contract_command_and_project_paths_without_a_book_or_claude_file() {
    let book = fixture::Book::new();
    book.write(
        "anchorbook.toml",
        &format!("{}project-guidance = \"workflow.md\"\n", fixture::CONFIG),
    );
    fs::remove_dir_all(book.path("docs")).unwrap();
    let before = book.snapshot();
    let check = run(&book, &["--check"]);
    assert_eq!(check.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&check.stdout).contains("needs update"));
    assert_eq!(book.snapshot(), before);
    assert_success(&run(&book, &[]));
    let text = fs::read_to_string(book.path("AGENTS.md")).unwrap();
    for required in [
        "At the start of a project session",
        "read its output in full",
        "Read the file in full",
        COMMAND,
        "retrieve the working contract for `anchorbook.toml`",
        "If retrieval fails, report the error",
        "`docs/workflow.md`",
        "`docs/SUMMARY.md`",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
    assert_eq!(
        text.matches("<!-- anchorbook:bootstrap:start v1 -->")
            .count(),
        1
    );
    assert!(text.ends_with("<!-- anchorbook:bootstrap:end -->\n"));
    assert!(!book.path("CLAUDE.md").exists());
    assert!(
        !book.path("target").exists(),
        "installation must not retrieve the contract"
    );
    assert_success(&run(&book, &["--check"]));
    let mut after = book.snapshot();
    after.remove(Path::new("AGENTS.md"));
    assert_eq!(after, before);
}

/// anchorbook: A-project-agent-bootstrap#managed-section
#[cfg(unix)]
#[test]
fn startup_shell_example_captures_one_retrieval_and_discards_failed_output() {
    let book = fixture::Book::new();
    let payload = "contract section\n".repeat(4000);
    book.write("payload.md", &payload);
    let captures = book.path("captured contracts");
    fs::create_dir(&captures).unwrap();
    let mut options = options(&book);
    options.command =
        "printf 'called\\n' >> calls; cat payload.md; exit \"$ANCHORBOOK_TRIAL_STATUS\"".into();
    let plan = plan(&book, &options);
    let instructions = std::str::from_utf8(plan.files()[0].proposed()).unwrap();
    let (_, block) = instructions.split_once("```sh\n").unwrap();
    let (script, _) = block.split_once("\n```").unwrap();
    let run_script = |status| {
        Command::new("sh")
            .args(["-c", script])
            .env("TMPDIR", &captures)
            .env("ANCHORBOOK_TRIAL_STATUS", status)
            .current_dir(&book.root)
            .output()
            .unwrap()
    };

    let success = run_script("0");
    assert_success(&success);
    let stdout = String::from_utf8(success.stdout).unwrap();
    let saved = Path::new(stdout.trim_end());
    assert!(saved.starts_with(&captures));
    assert_eq!(fs::read_to_string(saved).unwrap(), payload);
    assert_eq!(fs::read_to_string(book.path("calls")).unwrap(), "called\n");

    let failure = run_script("17");
    assert_eq!(failure.status.code(), Some(17));
    assert!(failure.stdout.is_empty());
    assert_eq!(fs::read_dir(&captures).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(saved).unwrap(), payload);
    assert_eq!(
        fs::read_to_string(book.path("calls")).unwrap(),
        "called\ncalled\n"
    );
}

/// anchorbook: A-project-agent-bootstrap#managed-section
#[test]
fn absolute_inputs_and_supported_entry_points_generate_portable_references() {
    let book = fixture::Book::new();
    book.write(
        "config dir/project.toml",
        &format!("{}project-guidance = \"work`flow.md\"\n", fixture::CONFIG),
    );
    fs::create_dir(book.path("elsewhere")).unwrap();
    let config = book.path("config dir/project.toml");
    let agents = book.path("AGENTS.md");
    for command in [
        "anchorbook contract --config 'config dir/project.toml'",
        "cargo run --quiet --locked --bin anchorbook -- contract --config 'config dir/project.toml'",
        "cargo anchorbook contract --config 'config dir/project.toml'",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
            .arg("bootstrap")
            .arg("--config")
            .arg(&config)
            .arg("--agents")
            .arg(&agents)
            .arg("--command")
            .arg(command)
            .current_dir(book.path("elsewhere"))
            .output()
            .unwrap();
        assert_success(&output);
        let text = fs::read_to_string(&agents).unwrap();
        assert!(text.contains(command));
        for path in [
            "`config dir/project.toml`",
            "`config dir/docs/SUMMARY.md`",
            "``config dir/docs/work`flow.md``",
        ] {
            assert!(text.contains(path), "missing {path}");
        }
        assert!(!text.contains(book.root.to_str().unwrap()));
        assert_eq!(
            text.matches("<!-- anchorbook:bootstrap:start v1 -->")
                .count(),
            1
        );
    }
    // A configuration move updates the same section and all derived references.
    book.write(
        "moved/project.toml",
        &format!("{}project-guidance = \"workflow.md\"\n", fixture::CONFIG),
    );
    let configuration = configuration::load(&book.path("moved/project.toml")).unwrap();
    let options = Options {
        agents: agents.clone(),
        command: "anchorbook contract --config moved/project.toml".into(),
        replace: None,
    };
    bootstrap::plan(&configuration, &options)
        .unwrap()
        .apply()
        .unwrap();
    let text = fs::read_to_string(&agents).unwrap();
    assert!(text.contains("`moved/docs/workflow.md`"));
    assert!(text.contains("`moved/docs/SUMMARY.md`"));
    assert!(!text.contains("config dir"));
    assert_eq!(
        text.matches("<!-- anchorbook:bootstrap:start v1 -->")
            .count(),
        1
    );
}

/// anchorbook: A-project-agent-bootstrap#managed-section
/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn current_installation_is_a_noop_including_file_timestamps() {
    let book = fixture::Book::new();
    book.write("AGENTS.md", "# Project rules\n\nKeep local instructions.\n");
    book.write("CLAUDE.md", "# Tool guidance\n");
    assert_success(&run(&book, &[]));
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(12345);
    for name in ["AGENTS.md", "CLAUDE.md"] {
        fs::File::options()
            .write(true)
            .open(book.path(name))
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(time))
            .unwrap();
    }
    let before = book.snapshot();
    assert_success(&run(&book, &[]));
    assert_success(&run(&book, &["--check"]));
    assert_eq!(book.snapshot(), before);
    for name in ["AGENTS.md", "CLAUDE.md"] {
        assert_eq!(
            fs::metadata(book.path(name)).unwrap().modified().unwrap(),
            time
        );
    }
}

/// anchorbook: A-project-agent-bootstrap#managed-section
/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn engine_and_integration_upgrades_preserve_surrounding_bytes() {
    let book = fixture::Book::new();
    let prefix = b"# Project\r\n\r\nUnmanaged \xff bytes.\r\n\r\n";
    let suffix = b"\r\n## Delivery\r\nDo not publish automatically.";
    let old = OLD.replace('\n', "\r\n");
    fs::write(
        book.path("AGENTS.md"),
        [prefix.as_slice(), old.as_bytes(), suffix.as_slice()].concat(),
    )
    .unwrap();
    book.write("CLAUDE.md", "# Tool specifics\r\n\r\n@AGENTS.md\r\n");
    let claude = fs::read(book.path("CLAUDE.md")).unwrap();
    assert_success(&run(&book, &[]));
    let first = fs::read(book.path("AGENTS.md")).unwrap();
    assert!(first.starts_with(prefix));
    assert!(first.ends_with(suffix));
    assert!(!String::from_utf8_lossy(&first).contains("Old generated instructions."));
    // Simulate an earlier template at the same package version: bytes, not just
    // package version, determine freshness.
    let old = old.replace(
        "engine=0.0.1",
        &format!("engine={}", env!("CARGO_PKG_VERSION")),
    );
    fs::write(
        book.path("AGENTS.md"),
        [prefix.as_slice(), old.as_bytes(), suffix.as_slice()].concat(),
    )
    .unwrap();
    assert_success(&run(&book, &[]));
    assert_eq!(fs::read(book.path("AGENTS.md")).unwrap(), first);
    let mut updated = options(&book);
    updated.command = "cargo anchorbook contract --config anchorbook.toml".into();
    plan(&book, &updated).apply().unwrap();
    let after = fs::read(book.path("AGENTS.md")).unwrap();
    assert!(after.starts_with(prefix));
    assert!(after.ends_with(suffix));
    assert!(String::from_utf8_lossy(&after).contains(&updated.command));
    assert_eq!(fs::read(book.path("CLAUDE.md")).unwrap(), claude);
    assert!(plan(&book, &updated).is_current());
}

/// anchorbook: A-project-agent-bootstrap#managed-section
#[test]
fn checkout_line_ending_conversion_does_not_look_like_a_local_edit() {
    let book = fixture::Book::new();
    assert_success(&run(&book, &[]));
    let text = fs::read_to_string(book.path("AGENTS.md"))
        .unwrap()
        .replace('\n', "\r\n");
    book.write("AGENTS.md", &text);
    assert_success(&run(&book, &["--check"]));
    assert_success(&run(&book, &[]));
    assert_eq!(fs::read_to_string(book.path("AGENTS.md")).unwrap(), text);
}

/// anchorbook: A-project-agent-bootstrap#managed-section
/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn existing_claude_receives_only_a_missing_reference() {
    for text in [
        "",
        "# Claude rules",
        "# Claude rules\r\n",
        "```md\n@AGENTS.md\n```\n",
    ] {
        let book = fixture::Book::new();
        book.write("CLAUDE.md", text);
        assert_success(&run(&book, &[]));
        let after = fs::read_to_string(book.path("CLAUDE.md")).unwrap();
        assert!(after.starts_with(text));
        assert_eq!(
            after.matches("@AGENTS.md").count(),
            text.matches("@AGENTS.md").count() + 1
        );
        assert!(!after.contains("anchorbook:bootstrap"));
        assert_success(&run(&book, &[]));
        assert_eq!(fs::read_to_string(book.path("CLAUDE.md")).unwrap(), after);
    }
    for text in [
        "@AGENTS.md\n",
        "# Existing\n\n@./AGENTS.md\n",
        "Read [project instructions](AGENTS.md).\n",
        "See [rules](./AGENTS.md).\r\n",
        "Read [startup](AGENTS.md#anchor-book-session-startup).\n",
    ] {
        let book = fixture::Book::new();
        book.write("CLAUDE.md", text);
        assert_success(&run(&book, &[]));
        assert_eq!(fs::read_to_string(book.path("CLAUDE.md")).unwrap(), text);
    }
}

/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn unmarked_text_is_preserved_unless_an_exact_passage_is_selected() {
    let book = fixture::Book::new();
    let original =
        "# Required session startup\n\nRun the old command.\n\n## Project rules\nKeep these.\n";
    book.write("AGENTS.md", original);
    assert_success(&run(&book, &[]));
    assert!(
        fs::read_to_string(book.path("AGENTS.md"))
            .unwrap()
            .ends_with(original)
    );
    book.write("AGENTS.md", original);
    book.write(
        "migration.md",
        "# Required session startup\n\nRun the old command.\n",
    );
    let before = book.snapshot();
    let output = run(&book, &["--replace", "migration.md", "--check"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(book.snapshot(), before);
    assert_success(&run(&book, &["--replace", "migration.md"]));
    let text = fs::read_to_string(book.path("AGENTS.md")).unwrap();
    assert!(!text.contains("Run the old command."));
    assert!(text.ends_with("\n## Project rules\nKeep these.\n"));
    assert_conflict(
        &book,
        &["--replace", "migration.md"],
        "only for an unmarked",
    );
}

/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn changed_ambiguous_empty_and_partial_migration_ranges_do_not_write() {
    let book = fixture::Book::new();
    book.write(
        "AGENTS.md",
        "Original instructions.\nOriginal instructions.\n",
    );
    book.write("CLAUDE.md", "Keep these rules.\n");
    for passage in ["Changed instructions.\n", "Original instructions.\n", ""] {
        book.write("migration.md", passage);
        assert_conflict(&book, &["--replace", "migration.md"], "passage");
    }
    book.write("AGENTS.md", "Original instructions.\n");
    book.write("migration.md", "instructions.");
    assert_conflict(&book, &["--replace", "migration.md"], "whole lines");
    book.write("AGENTS.md", "");
    book.write("migration.md", "Original instructions.\n");
    assert_conflict(&book, &["--replace", "migration.md"], "passage");
}

/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn edited_duplicate_malformed_and_unknown_sections_are_located_conflicts() {
    let book = fixture::Book::new();
    book.write("CLAUDE.md", "Unmodified tool policy.\n");
    for section in [
        OLD.replace(
            "Old generated instructions.",
            "Locally edited instructions.",
        ),
        OLD.repeat(2),
        OLD.replace(":start v1", ":start v2"),
        OLD.replace(":end", ":finish"),
        OLD.replace("fnv1a64=1a0533a47e701728", "fnv1a64=garbage"),
        OLD.replace("<!-- anchorbook:bootstrap:end -->\n", ""),
        OLD.replace(
            "<!-- anchorbook:bootstrap:start v1 -->",
            "prefix <!-- anchorbook:bootstrap:start v1 -->",
        ),
        OLD.replace("engine=0.0.1", "engine="),
    ] {
        book.write(
            "AGENTS.md",
            &format!("Project intro.\n\n{section}Keep this tail.\n"),
        );
        let before = book.snapshot();
        let output = run(&book, &[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("AGENTS.md:3:") || stderr.contains("AGENTS.md:5:"),
            "{stderr}"
        );
        assert_eq!(book.snapshot(), before);
    }
}

/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn a_library_plan_rejects_changes_to_either_file_or_configuration() {
    for changed in ["AGENTS.md", "CLAUDE.md", "anchorbook.toml"] {
        let book = fixture::Book::new();
        book.write("AGENTS.md", "Original instructions.\n");
        book.write("CLAUDE.md", "Original tool policy.\n");
        let mut options = options(&book);
        options.replace = Some(b"Original instructions.\n".to_vec());
        let plan = plan(&book, &options);
        book.write(changed, "Changed after planning.\n");
        let before = book.snapshot();
        let error = plan.apply().unwrap_err();
        assert!(error.message.contains("changed"));
        assert!(error.applied.is_empty());
        assert_eq!(book.snapshot(), before);
    }
    let book = fixture::Book::new();
    let plan = plan(&book, &options(&book));
    book.write("CLAUDE.md", "Created concurrently.\n");
    let before = book.snapshot();
    assert!(plan.apply().unwrap_err().message.contains("appeared"));
    assert_eq!(book.snapshot(), before);
}

#[cfg(unix)]
/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn a_library_plan_rejects_changed_configured_path_resolution() {
    use std::os::unix::fs::symlink;
    let book = fixture::Book::new();
    fs::rename(book.path("docs"), book.path("original-docs")).unwrap();
    fs::create_dir(book.path("new-docs")).unwrap();
    symlink(book.path("original-docs"), book.path("docs")).unwrap();
    let plan = plan(&book, &options(&book));
    fs::remove_file(book.path("docs")).unwrap();
    symlink(book.path("new-docs"), book.path("docs")).unwrap();
    let before = book.snapshot();
    assert!(
        plan.apply()
            .unwrap_err()
            .message
            .contains("configured path resolution changed")
    );
    assert_eq!(book.snapshot(), before);
}

/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn unsafe_destinations_and_nonregular_claude_block_the_entire_plan() {
    let book = fixture::Book::new();
    fs::create_dir(book.path("CLAUDE.md")).unwrap();
    assert_conflict(&book, &[], "regular file");
    fs::remove_dir(book.path("CLAUDE.md")).unwrap();
    let config = configuration::load(&book.config()).unwrap();
    let mut options = options(&book);
    for destination in [
        "not-agents.md",
        "missing/AGENTS.md",
        "docs/AGENTS.md",
        "generated/site/AGENTS.md",
    ] {
        options.agents = book.path(destination);
        if destination == "generated/site/AGENTS.md" {
            fs::create_dir_all(book.path("generated/site")).unwrap();
        }
        let before = book.snapshot();
        assert!(bootstrap::plan(&config, &options).is_err(), "{destination}");
        assert_eq!(book.snapshot(), before);
    }
    // An explicitly named configuration must never become an instruction file.
    book.write("AGENTS.md", fixture::CONFIG);
    let config = configuration::load(&book.path("AGENTS.md")).unwrap();
    options.agents = book.path("AGENTS.md");
    let before = book.snapshot();
    assert!(
        bootstrap::plan(&config, &options)
            .unwrap_err()
            .message
            .contains("separate")
    );
    assert_eq!(book.snapshot(), before);
}

#[cfg(unix)]
/// anchorbook: A-project-agent-bootstrap#managed-section-preservation
#[test]
fn symlinks_hardlinks_parent_retargeting_and_permissions_are_respected() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let book = fixture::Book::new();
    book.write("other.md", "Unrelated owned file.\n");
    for file in ["AGENTS.md", "CLAUDE.md"] {
        symlink(book.path("other.md"), book.path(file)).unwrap();
        assert_conflict(&book, &[], "regular file");
        fs::remove_file(book.path(file)).unwrap();
        fs::hard_link(book.path("other.md"), book.path(file)).unwrap();
        assert_conflict(&book, &[], "linked");
        fs::remove_file(book.path(file)).unwrap();
        symlink(book.path("missing.md"), book.path(file)).unwrap();
        assert_conflict(&book, &[], "regular file");
        fs::remove_file(book.path(file)).unwrap();
    }
    fs::create_dir(book.path("one")).unwrap();
    fs::create_dir(book.path("two")).unwrap();
    symlink(book.path("one"), book.path("alias")).unwrap();
    let mut options = options(&book);
    options.agents = book.path("alias/AGENTS.md");
    let old = plan(&book, &options);
    fs::remove_file(book.path("alias")).unwrap();
    symlink(book.path("two"), book.path("alias")).unwrap();
    let before = book.snapshot();
    assert!(
        old.apply()
            .unwrap_err()
            .message
            .contains("resolution changed")
    );
    assert_eq!(book.snapshot(), before);
    book.write("AGENTS.md", "# Private local instructions\n");
    fs::set_permissions(book.path("AGENTS.md"), fs::Permissions::from_mode(0o640)).unwrap();
    assert_success(&run(&book, &[]));
    assert_eq!(
        fs::metadata(book.path("AGENTS.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
    book.write("CLAUDE.md", "Do not overwrite read-only files.\n");
    fs::set_permissions(book.path("CLAUDE.md"), fs::Permissions::from_mode(0o444)).unwrap();
    assert_conflict(&book, &[], "read-only");
}

/// anchorbook: A-project-agent-bootstrap#managed-section
#[test]
fn missing_guidance_is_explicit_and_substitutions_do_not_interpret_command_text() {
    let book = fixture::Book::new();
    let mut options = options(&book);
    options.command =
        "tool '{{guidance}}' '```' `echo not-executed` contract --config anchorbook.toml".into();
    let plan = plan(&book, &options);
    assert!(!book.path("AGENTS.md").exists());
    let text = String::from_utf8(plan.files()[0].proposed().to_owned()).unwrap();
    assert!(text.contains("No project-guidance page is configured"));
    assert!(text.contains(&options.command));
    assert!(text.contains("````sh\n"));
    assert!(
        !text.contains("# AI Working Contract"),
        "the full contract is not copied into AGENTS.md"
    );
}

#[test]
fn invalid_arguments_and_commands_never_write() {
    let book = fixture::Book::new();
    for extra in [
        vec!["--unknown"],
        vec!["--check", "--check"],
        vec!["--command", "other"],
        vec!["--replace"],
    ] {
        let before = book.snapshot();
        let output = run(&book, &extra);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
        assert_eq!(book.snapshot(), before);
    }
    for command in [
        "",
        "  ",
        "anchorbook\ncontract",
        "tool\rcontract",
        "anchorbook:bootstrap",
    ] {
        let mut options = options(&book);
        options.command = command.into();
        let before = book.snapshot();
        let config = configuration::load(&book.config()).unwrap();
        assert!(
            bootstrap::plan(&config, &options)
                .unwrap_err()
                .message
                .contains("command")
        );
        assert_eq!(book.snapshot(), before);
    }
}
