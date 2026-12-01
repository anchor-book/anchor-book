//! `verify` against independently specified fixture Books and sources: links,
//! evidence states, claims, configuration, and the actual CLI.
use anchor_book::VerificationMethod;
use anchor_book::verification::{
    ClaimOutcome, FunctionId, Plan, ProofOutcome, ProofResult, ProofRun, Report, RunResults,
    RunnerResult, Scope, State, Target, TestOutcome, evaluate, plan,
};
use std::{collections::BTreeMap, path::PathBuf, process::Command};

#[path = "support/checking.rs"]
mod fixture;

const VERIFICATION: &str = "\n[verification]\nsources = [\"src\", \"tests\", \"other\"]\noutput = \"target/verify\"\nrunners = [\"nextest\"]\n";

/// A line-grammar anchor citing `R-r`; methods are written as in the record, such
/// as `test`, and a criterion requiring proof gets its four scope items.
fn anchor(id: &str, criteria: &[(&str, &str)]) -> String {
    let mut out = format!(
        "> **`{id}`** (draft): **Anchor {id}**\n> Property: A property.\n> Authority: `R-r`\n"
    );
    for (criterion, methods) in criteria {
        out.push_str(&format!(
            "> - Criterion `{criterion}` [{methods}]: Criterion {criterion}.\n"
        ));
        if methods.contains("proof") {
            out.push_str(
                ">   - Domain: All inputs.\n>   - Boundary: The function.\n>   - Assumptions: The verifier is trusted.\n>   - Exclusions: None.\n",
            );
        }
    }
    out.push('\n');
    out
}

fn design() -> String {
    format!(
        "# Fixture design\n\n{}{}{}",
        anchor(
            "A-tests",
            &[("one", "test"), ("two", "test"), ("both", "test")]
        ),
        anchor(
            "A-proof",
            &[("formal", "proof"), ("checked", "test, proof")]
        ),
        anchor("A-unlinked", &[("none", "test")]),
    )
}

const AUTHORITY: &str = "# Authority\n\n> **`R-r`** (draft): **A requirement**\n> Statement: Something must hold.\n> Source: A fixture.\n";

fn milestone(number: u32, status: &str, coverage: &str) -> String {
    format!(
        "## Milestone {number}. Work {number} {{#work-{number}}}\n\n**Outcome:** Something works.\n\n**Status:** {status}\n\n**Identifier:** `work-{number}`\n\n### Completion criteria\n\n#### It works {{#work-{number}-works}}\n\nThe condition.\n\n- **Anchor coverage:** {coverage}\n- **Evidence:** Pending.\n\n### Completion record\n\nPending.\n\n"
    )
}

const LIB: &str = r#"//! Fixture library.

/// anchorbook: A-proof#formal
#[cfg_attr(feature = "verus", verus_spec(r => ensures r == 1))]
pub fn verified() -> u32 {
    1
}

/// anchorbook: A-tests#one
pub fn not_a_test() {}

pub struct Thing;
impl Thing {
    /// anchorbook: A-tests#one
    #[test]
    fn method() {}
}

#[cfg(test)]
mod tests {
    /// Ordinary documentation may surround a link.
    /// anchorbook: A-tests#one
    #[test]
    fn same_name() {}

    mod inner {
        /// anchorbook: A-tests#two
        #[test]
        fn same_name() {}
    }
}
"#;

const TESTS: &str = r#"// anchorbook: A-tests#one
#[test]
fn ordinary_comment() {}

/// anchorbook: A-tests#one
/// anchorbook: A-tests#both
#[tokio::test]
async fn linked_twice() {}

/// anchorbook: A-tests#one
/// anchorbook: A-tests#one
#[test]
fn duplicate() {}

/// anchorbook: no-such#one
#[test]
fn dangling_anchor() {}

/// anchorbook: A-tests#missing
#[test]
fn dangling_criterion() {}

/// anchorbook: A-proof#formal
#[test]
fn method_mismatch() {}

/// anchorbook: A-tests#one extra
#[test]
fn malformed() {}

/// anchorbook: A-proof#checked
#[test]
fn checked_by_test() {}

some_macro! {
    /// anchorbook: A-tests#one
    fn inside() {}
}

/// anchorbook: A-tests#two
#[test]
fn same_name() {}
"#;

fn book(roadmap: &str) -> fixture::Book {
    let book = fixture::Book::new();
    book.write(
        "anchorbook.toml",
        &format!("{}{VERIFICATION}", fixture::CONFIG),
    );
    book.write("docs/design.md", &design());
    book.write("docs/authority.md", AUTHORITY);
    book.write("docs/roadmap.md", &format!("# Work\n\n{roadmap}"));
    book.write(
        "Cargo.toml",
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    );
    book.write("src/lib.rs", LIB);
    book.write("tests/it.rs", TESTS);
    // A second package with a test of the same name in a target of the same name.
    book.write(
        "other/Cargo.toml",
        "[package]\nname = \"other\"\nversion = \"0.1.0\"\n",
    );
    book.write(
        "other/tests/it.rs",
        "/// anchorbook: A-tests#two\n#[test]\nfn same_name() {}\n",
    );
    book
}

fn function(target: Target, module: &[&str], name: &str) -> FunctionId {
    FunctionId {
        package: "fixture".into(),
        target,
        module: module.iter().map(|s| (*s).to_owned()).collect(),
        name: name.into(),
    }
}

fn it(name: &str) -> FunctionId {
    function(Target::Test("it".into()), &[], name)
}

fn whole(book: &fixture::Book) -> Plan {
    plan(&book.config(), Scope::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn state(report: &Report, anchor: &str, criterion: &str) -> (State, Vec<State>) {
    let criterion = report
        .anchors()
        .find(|a| a.id == anchor)
        .unwrap()
        .criteria
        .iter()
        .find(|c| c.id == criterion)
        .unwrap();
    (
        criterion.state,
        criterion.methods.iter().map(|m| m.state).collect(),
    )
}

/// anchorbook: A-verify-links-resolve#link-findings
#[test]
fn links_resolve_to_functions_and_every_misplaced_or_invalid_link_is_located() {
    let book = book("");
    let plan = whole(&book);
    let mut links: Vec<(String, String, FunctionId, usize)> = plan
        .links
        .iter()
        .map(|l| {
            (
                l.anchor.clone(),
                l.criterion.clone(),
                l.function.clone(),
                l.line,
            )
        })
        .collect();
    links.sort();
    let lib = |module: &[&str], name: &str| function(Target::Lib, module, name);
    let mut expected = vec![
        ("A-proof".into(), "formal".into(), lib(&[], "verified"), 3),
        (
            "A-proof".into(),
            "checked".into(),
            it("checked_by_test"),
            31,
        ),
        (
            "A-tests".into(),
            "one".into(),
            lib(&["tests"], "same_name"),
            22,
        ),
        (
            "A-tests".into(),
            "two".into(),
            lib(&["tests", "inner"], "same_name"),
            27,
        ),
        ("A-tests".into(), "one".into(), it("linked_twice"), 5),
        ("A-tests".into(), "both".into(), it("linked_twice"), 6),
        ("A-tests".into(), "one".into(), it("duplicate"), 10),
        ("A-tests".into(), "two".into(), it("same_name"), 40),
        (
            "A-tests".into(),
            "two".into(),
            FunctionId {
                package: "other".into(),
                ..it("same_name")
            },
            1,
        ),
    ];
    expected.sort();
    assert_eq!(links, expected);
    let methods: Vec<_> = plan
        .links
        .iter()
        .map(|l| (l.function.name.as_str(), l.method))
        .collect();
    assert!(methods.contains(&("verified", VerificationMethod::Proof)));
    assert!(methods.contains(&("checked_by_test", VerificationMethod::Test)));

    let findings: Vec<(String, usize, &str)> = plan
        .findings
        .iter()
        .map(|f| (f.path.display().to_string(), f.line, f.code))
        .collect();
    assert_eq!(
        findings,
        [
            ("src/lib.rs".to_owned(), 9, "verify.link-unsupported"),
            ("src/lib.rs".to_owned(), 14, "verify.link-unsupported"),
            ("tests/it.rs".to_owned(), 1, "verify.link-misplaced"),
            ("tests/it.rs".to_owned(), 11, "verify.link-duplicate"),
            ("tests/it.rs".to_owned(), 15, "verify.link-dangling"),
            ("tests/it.rs".to_owned(), 19, "verify.link-dangling"),
            ("tests/it.rs".to_owned(), 23, "verify.link-method-mismatch"),
            ("tests/it.rs".to_owned(), 27, "verify.link-malformed"),
            ("tests/it.rs".to_owned(), 36, "verify.link-unsupported"),
        ]
    );
    let message = |line| {
        &plan
            .findings
            .iter()
            .find(|f| f.line == line)
            .unwrap()
            .message
    };
    assert!(message(9).contains("neither a test"));
    assert!(message(14).contains("methods"));
    assert!(message(23).contains("requires proof"));
    assert!(message(36).contains("macro"));

    // Correcting the ordinary comment turns it into a link and removes its finding.
    book.write(
        "tests/it.rs",
        &TESTS.replacen("// anchorbook", "/// anchorbook", 1),
    );
    let corrected = whole(&book);
    assert!(
        !corrected
            .findings
            .iter()
            .any(|f| f.path.ends_with("it.rs") && f.line == 1)
    );
    assert!(
        corrected
            .links
            .iter()
            .any(|l| l.function == it("ordinary_comment"))
    );
}

/// anchorbook: A-verify-links-resolve#link-findings
#[test]
fn identities_defined_twice_are_ambiguous_and_produce_no_link() {
    let book = book("");
    book.write(
        "tests/twice.rs",
        "/// anchorbook: A-tests#two\n#[cfg(unix)]\n#[test]\nfn twice() {}\n\n/// anchorbook: A-tests#two\n#[cfg(not(unix))]\n#[test]\nfn twice() {}\n",
    );
    let plan = whole(&book);
    let twice = function(Target::Test("twice".into()), &[], "twice");
    assert!(!plan.links.iter().any(|l| l.function == twice));
    let ambiguous: Vec<usize> = plan
        .findings
        .iter()
        .filter(|f| f.code == "verify.link-ambiguous")
        .map(|f| f.line)
        .collect();
    assert_eq!(ambiguous, [1, 6]);
}

/// anchorbook: A-verify-criterion-states#state-per-method
#[test]
fn every_method_state_comes_from_links_and_this_runs_results() {
    let book = book("");
    let plan = whole(&book);
    let lib_test = function(Target::Lib, &["tests"], "same_name");
    let ran = |outcomes: &[(FunctionId, TestOutcome)]| RunResults {
        tests: RunnerResult::Ran(outcomes.iter().cloned().collect::<BTreeMap<_, _>>()),
        proofs: ProofResult::NotRun("no proof runner".into()),
    };
    let passing = [
        (lib_test.clone(), TestOutcome::Passed),
        (it("linked_twice"), TestOutcome::Passed),
        (it("duplicate"), TestOutcome::Passed),
    ];
    use State::*;
    let report = evaluate(&plan, &ran(&passing));
    assert_eq!(
        state(&report, "A-tests", "one"),
        (Satisfied, vec![Satisfied])
    );
    // A linked test absent from the results has no evidence.
    assert_eq!(
        state(&report, "A-tests", "two"),
        (NoEvidence, vec![NoEvidence])
    );
    // A test-only criterion is satisfied when all its linked tests pass.
    assert_eq!(
        state(&report, "A-tests", "both"),
        (Satisfied, vec![Satisfied])
    );
    assert_eq!(
        state(&report, "A-unlinked", "none"),
        (Unlinked, vec![Unlinked])
    );
    let anchor = |id: &str| report.anchors().find(|a| a.id == id).unwrap().state;
    assert_eq!(anchor("A-tests"), Partial);
    assert_eq!(anchor("A-unlinked"), Unlinked);

    let mut failing = passing.to_vec();
    failing[2].1 = TestOutcome::Failed;
    assert_eq!(
        state(&evaluate(&plan, &ran(&failing)), "A-tests", "one").0,
        Failed
    );
    failing[2].1 = TestOutcome::Skipped;
    assert_eq!(
        state(&evaluate(&plan, &ran(&failing)), "A-tests", "one").0,
        NoEvidence
    );

    let runner = |tests: RunnerResult<TestOutcome>| RunResults {
        tests,
        proofs: ProofResult::NotRun("no proof runner".into()),
    };
    let unusable = evaluate(
        &plan,
        &runner(RunnerResult::Unusable("did not build".into())),
    );
    assert_eq!(state(&unusable, "A-tests", "one").0, Inconclusive);
    let not_run = evaluate(&plan, &runner(RunnerResult::NotRun("not installed".into())));
    assert_eq!(state(&not_run, "A-tests", "one").0, NotEvaluated);
    // A runner that cannot run never hides that a criterion is unlinked.
    assert_eq!(state(&not_run, "A-unlinked", "none").0, Unlinked);

    let proofs = |proofs: ProofResult| RunResults {
        tests: RunnerResult::NotRun("no test runner".into()),
        proofs,
    };
    let verified = function(Target::Lib, &[], "verified");
    let run = |complete, outcome: Option<ProofOutcome>, elsewhere: &[&str]| {
        proofs(ProofResult::Ran(ProofRun {
            complete,
            functions: outcome.map(|o| (verified.clone(), o)).into_iter().collect(),
            failures_elsewhere: elsewhere.iter().map(|s| (*s).to_owned()).collect(),
            guards: BTreeMap::new(),
        }))
    };
    let formal = |results: &RunResults| state(&evaluate(&plan, results), "A-proof", "formal").0;
    assert_eq!(formal(&run(true, Some(ProofOutcome::Failed), &[])), Failed);
    // A linked function's own failure outranks failures elsewhere and incompleteness.
    assert_eq!(
        formal(&run(false, Some(ProofOutcome::Failed), &["lemma"])),
        Failed
    );
    assert_eq!(
        formal(&run(
            true,
            Some(ProofOutcome::Verified),
            &["lemma at x.rs:3"]
        )),
        Inconclusive
    );
    assert_eq!(
        formal(&run(false, Some(ProofOutcome::Verified), &[])),
        Inconclusive
    );
    assert_eq!(formal(&run(true, None, &[])), NoEvidence);
    // Verified functions still lack the proof guards the proof method needs.
    assert_eq!(
        formal(&run(true, Some(ProofOutcome::Verified), &[])),
        NoEvidence
    );
    assert_eq!(
        formal(&proofs(ProofResult::Unusable("no report".into()))),
        Inconclusive
    );
    assert_eq!(
        formal(&proofs(ProofResult::NotRun("absent".into()))),
        NotEvaluated
    );
}

/// anchorbook: A-verify-criterion-states#scope-and-limits
#[test]
fn a_scoped_run_reports_what_it_excludes_and_plans_only_its_scope() {
    let book = book("");
    let scope = Scope {
        anchors: vec!["A-tests".into()],
        methods: vec![VerificationMethod::Test],
    };
    let plan = plan(&book.config(), scope).unwrap();
    assert_eq!(
        plan.anchors
            .iter()
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>(),
        ["A-tests"]
    );
    let mut tests = plan.tests.clone();
    tests.sort();
    let mut expected = vec![
        function(Target::Lib, &["tests"], "same_name"),
        function(Target::Lib, &["tests", "inner"], "same_name"),
        it("linked_twice"),
        it("duplicate"),
        it("same_name"),
        FunctionId {
            package: "other".into(),
            ..it("same_name")
        },
    ];
    expected.sort();
    assert_eq!(tests, expected);
    assert!(plan.proof_targets.is_empty());
    let report = evaluate(&plan, &RunResults::not_run("none"));
    let (_, methods) = state(&report, "A-tests", "both");
    assert_eq!(methods, [State::NotEvaluated]);
    let excluded = &report.anchors().find(|a| a.id == "A-proof");
    assert!(
        excluded.is_none(),
        "excluded anchors must not enter the scoped report"
    );

    let whole_plan = whole(&book);
    assert_eq!(
        whole_plan.proof_targets,
        [("fixture".to_owned(), Target::Lib)]
    );
}

/// anchorbook: A-verify-claims-evidenced#unchecked-claims
/// anchorbook: A-verify-claims-evidenced#claim-failures
#[test]
fn complete_milestones_claim_their_full_coverage_and_fail_the_run_until_it_holds() {
    let roadmap = [
        milestone(
            1,
            "Complete",
            "`A-tests` · `one` — Full; `A-tests` · `two` — Partial: one case",
        ),
        milestone(2, "In progress", "`A-unlinked` · `none` — Full"),
        milestone(
            3,
            "Complete — merged",
            "`A-unlinked` · `none` — Partial: setup",
        ),
        milestone(4, "Complete", "`A-tests` · `both` — Full"),
    ]
    .concat();
    let book = book(&roadmap);
    let plan = whole(&book);
    let claimed: Vec<_> = plan
        .claims
        .iter()
        .map(|c| {
            (
                c.milestone.as_str(),
                c.completion_criterion.as_str(),
                c.anchor.as_str(),
                c.criterion.as_str(),
            )
        })
        .collect();
    assert_eq!(
        claimed,
        [
            ("work-1", "work-1-works", "A-tests", "one"),
            ("work-4", "work-4-works", "A-tests", "both")
        ]
    );
    let outcome = |report: &Report, criterion: &str| {
        report
            .claims
            .iter()
            .find(|c| c.claim.criterion == criterion)
            .unwrap()
            .outcome
            .clone()
    };

    // Linked but not run: unchecked, never satisfied, and the run does not fail.
    let none = evaluate(&plan, &RunResults::not_run("not installed"));
    assert!(matches!(outcome(&none, "one"), ClaimOutcome::Unchecked(_)));
    assert_eq!(none.exit_code(), 0);

    let results = |outcome: TestOutcome| RunResults {
        tests: RunnerResult::Ran(
            [
                (function(Target::Lib, &["tests"], "same_name"), outcome),
                (it("linked_twice"), outcome),
                (it("duplicate"), outcome),
            ]
            .into_iter()
            .collect(),
        ),
        proofs: ProofResult::NotRun("none".into()),
    };
    let failing = evaluate(&plan, &results(TestOutcome::Failed));
    assert_eq!(
        outcome(&failing, "one"),
        ClaimOutcome::Unsatisfied(State::Failed)
    );
    assert_eq!(failing.exit_code(), 1);
    let passing = evaluate(&plan, &results(TestOutcome::Passed));
    assert_eq!(outcome(&passing, "one"), ClaimOutcome::Satisfied);
    assert_eq!(outcome(&passing, "both"), ClaimOutcome::Satisfied);
    assert_eq!(passing.exit_code(), 0);

    // An unlinked claimed criterion fails the run even when no runner ran.
    let book = self::book(&milestone(5, "Complete", "`A-unlinked` · `none` — Full"));
    let report = evaluate(&whole(&book), &RunResults::not_run("not installed"));
    assert_eq!(
        outcome(&report, "none"),
        ClaimOutcome::Unsatisfied(State::Unlinked)
    );
    assert_eq!(report.exit_code(), 1);
    // Outside the requested anchors, the claim is unchecked.
    let scoped = plan_scoped(&book, "A-tests");
    let report = evaluate(&scoped, &RunResults::not_run("not installed"));
    assert!(
        matches!(outcome(&report, "none"), ClaimOutcome::Unchecked(r) if r.contains("outside"))
    );
    assert_eq!(report.exit_code(), 0);
}

fn plan_scoped(book: &fixture::Book, anchor: &str) -> Plan {
    plan(
        &book.config(),
        Scope {
            anchors: vec![anchor.into()],
            methods: Vec::new(),
        },
    )
    .unwrap()
}

fn cli(book: &fixture::Book, args: &[&str]) -> (Option<i32>, String, String) {
    // No cargo at this path, so nextest is never found and nothing is run.
    cli_with(book, args, &[("CARGO", "/nonexistent/cargo".into())])
}

fn cli_with(
    book: &fixture::Book,
    args: &[&str],
    env: &[(&str, std::ffi::OsString)],
) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .arg("verify")
        .arg("--config")
        .arg(book.config())
        .args(args)
        .envs(env.iter().map(|(k, v)| (*k, v.clone())))
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// anchorbook: A-verify-runs-linked-checks#source-preservation
/// anchorbook: A-verify-progress-report#incomplete-runs
/// anchorbook: A-verify-progress-report#progress-output
#[test]
fn the_cli_reports_progress_claims_and_incomplete_runs_and_changes_no_files() {
    let book = book(&milestone(1, "Complete", "`A-unlinked` · `none` — Full"));
    let before = book.snapshot();
    let (code, stdout, stderr) = cli(&book, &[]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.is_empty());
    for expected in [
        "anchorbook verify: claims unsatisfied",
        "scope: all anchors; methods test, proof",
        "Fixture design (design.md)",
        "  A-tests (draft) — not-evaluated, 0 of 3 criteria satisfied",
        "    one [test]: not-evaluated — cargo-nextest is not installed; install it with `cargo install cargo-nextest --version 0.9.151 --locked`",
        "    none [test]: unlinked — no test link names the criterion",
        "  verify.link-misplaced: tests/it.rs:1:",
        "claims: 1 claim: 0 satisfied, 1 unsatisfied, 0 unchecked",
        "  unsatisfied: A-unlinked#none (unlinked), claimed by work-1-works at roadmap.md:",
        "no Git revision",
        "files changed: none",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in\n{stdout}"
        );
    }
    // The library and the CLI agree on every anchor's state.
    let report = evaluate(
        &whole(&book),
        &RunResults::not_run("cargo-nextest is not installed"),
    );
    for anchor in report.anchors() {
        assert!(stdout.contains(&format!(
            "  {} (draft) — {},",
            anchor.id,
            anchor.state.as_str()
        )));
    }
    let (code, stdout, _) = cli(&book, &["--anchor", "A-tests", "--method", "test"]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("scope: anchors A-tests; methods test"));
    assert!(!stdout.contains("A-unlinked (draft)"));

    for (args, message) in [
        (vec!["--anchor", "no-such"], "verify.invalid-scope"),
        (vec!["--anchor", "R-r"], "verify.invalid-scope"),
        (vec!["--method", "guess"], "Usage"),
    ] {
        let (code, stdout, stderr) = cli(&book, &args);
        assert_eq!(code, Some(2), "{args:?}");
        assert!(stdout.is_empty());
        assert!(stderr.contains(message), "{stderr}");
    }
    book.write("docs/SUMMARY.md", "# Summary\n\n- [Design](design.md)\n");
    let (code, _, stderr) = cli(&book, &[]);
    assert_eq!(code, Some(2));
    assert!(stderr.contains("verify.check-failed"), "{stderr}");
    book.write("docs/SUMMARY.md", fixture::SUMMARY);
    let after = book.snapshot();
    let changed: Vec<_> = before
        .keys()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    assert_eq!(changed, Vec::<&PathBuf>::new());
    assert!(
        !book.path("target").exists(),
        "verify created runner output"
    );
}

/// anchorbook: A-verify-progress-report#incomplete-runs
#[test]
fn verification_configuration_is_validated_by_verify_and_ignored_by_check() {
    let book = book("");
    let config = |section: &str| format!("{}\n[verification]\n{section}", fixture::CONFIG);
    for (section, message) in [
        (
            "sources = [\"src\"]\noutput = \"target/v\"\nrunners = []\nextra = 1\n",
            "unknown field",
        ),
        (
            "sources = []\noutput = \"target/v\"\nrunners = []\n",
            "at least one",
        ),
        (
            "sources = [\"missing\"]\noutput = \"target/v\"\nrunners = []\n",
            "not a directory",
        ),
        (
            "sources = [\"src\", \"src\"]\noutput = \"target/v\"\nrunners = []\n",
            "twice",
        ),
        (
            "sources = [\"src\"]\noutput = \"src/out\"\nrunners = []\n",
            "separate from source",
        ),
        (
            "sources = [\"src\"]\noutput = \"docs/out\"\nrunners = []\n",
            "Book source",
        ),
        (
            "sources = [\"src\"]\noutput = \"generated/site\"\nrunners = []\n",
            "Book source and output",
        ),
        (
            "sources = [\"src\"]\noutput = \"../out\"\nrunners = []\n",
            "escapes",
        ),
        (
            "sources = [\"src\"]\noutput = \"target/v\"\nrunners = [\"cargo\"]\n",
            "not supported",
        ),
        (
            "sources = [\"src\"]\noutput = \"target/v\"\nrunners = [\"nextest\", \"nextest\"]\n",
            "twice",
        ),
        ("sources = [\"src\"]\nrunners = []\n", "output"),
    ] {
        book.write("anchorbook.toml", &config(section));
        let error = plan(&book.config(), Scope::default())
            .unwrap_err()
            .to_string();
        assert!(error.starts_with("verify.invalid-configuration"), "{error}");
        assert!(error.contains(message), "{section}: {error}");
        let report = anchor_book::checking::check(&book.config()).unwrap();
        assert_eq!(
            report.outcome(),
            anchor_book::checking::Outcome::Passed,
            "{section}"
        );
    }
    book.write("anchorbook.toml", fixture::CONFIG);
    let error = plan(&book.config(), Scope::default())
        .unwrap_err()
        .to_string();
    assert!(error.contains("needs a [verification] section"), "{error}");
}

/// anchorbook: A-verify-links-resolve#link-findings
#[test]
fn every_supported_target_and_function_form_is_identified() {
    let book = book("");
    let link = |criterion: &str, attr: &str, name: &str| {
        format!("/// anchorbook: {criterion}\n{attr}\nfn {name}() {{}}\n")
    };
    let test = |name: &str| link("A-tests#two", "#[test]", name);
    book.write("src/nested.rs", &test("in_file_module"));
    book.write("src/main.rs", &test("in_main"));
    book.write("src/bin/tool.rs", &test("in_bin"));
    book.write("src/bin/multi/main.rs", "mod part;\nfn main() {}\n");
    book.write("src/bin/multi/part.rs", &test("in_bin_module"));
    book.write("tests/dir/main.rs", "mod helper;\n");
    book.write("tests/dir/helper.rs", &test("in_test_module"));
    book.write("tests/support/helper.rs", &test("in_helper"));
    book.write(
        "src/direct.rs",
        &link(
            "A-proof#formal",
            "#[verus_spec(r => ensures r == 1)]",
            "direct",
        ),
    );
    book.write(
        "src/witness.rs",
        &[
            link(
                "A-proof#formal witness verified",
                "#[cfg_attr(feature = \"verus\", verus_spec)]",
                "witness_fn",
            ),
            link("A-tests#two witness verified", "#[test]", "test_witness"),
        ]
        .concat(),
    );
    book.write(
        "src/block.rs",
        "/**\n * anchorbook: A-tests#two\n */\n#[test]\nfn block_doc() {}\n",
    );
    book.write(
        "src/misplaced.rs",
        "/// anchorbook: A-tests#two\npub struct Thing;\n",
    );
    let plan = whole(&book);
    let find = |name: &str| plan.links.iter().find(|l| l.function.name == name);
    for (name, target, module) in [
        ("in_file_module", Target::Lib, vec!["nested"]),
        ("in_main", Target::Bin("fixture".into()), vec![]),
        ("in_bin", Target::Bin("tool".into()), vec![]),
        ("in_bin_module", Target::Bin("multi".into()), vec!["part"]),
        ("in_test_module", Target::Test("dir".into()), vec!["helper"]),
        ("direct", Target::Lib, vec!["direct"]),
        ("block_doc", Target::Lib, vec!["block"]),
    ] {
        let link = find(name).unwrap_or_else(|| panic!("no link for {name}"));
        assert_eq!(link.function, function(target, &module, name));
    }
    assert_eq!(find("direct").unwrap().method, VerificationMethod::Proof);
    assert_eq!(find("block_doc").unwrap().line, 2);
    let witness = find("witness_fn").unwrap();
    assert_eq!(witness.witness.as_deref(), Some("verified"));
    assert_eq!(witness.method, VerificationMethod::Proof);
    assert!(find("in_helper").is_none());
    assert!(find("test_witness").is_none());
    let finding = |path: &str| {
        plan.findings
            .iter()
            .find(|f| f.path == std::path::Path::new(path))
            .unwrap_or_else(|| panic!("no finding in {path}"))
    };
    assert_eq!(
        finding("tests/support/helper.rs").code,
        "verify.link-unsupported"
    );
    assert!(
        finding("tests/support/helper.rs")
            .message
            .contains("crate target")
    );
    assert_eq!(finding("src/witness.rs").code, "verify.link-malformed");
    assert!(
        finding("src/witness.rs")
            .message
            .contains("verified function")
    );
    assert_eq!(finding("src/misplaced.rs").code, "verify.link-misplaced");
    assert!(
        finding("src/misplaced.rs")
            .message
            .contains("not on a module-level function")
    );
    assert!(!plan.findings.iter().any(|f| f.path.ends_with("block.rs")));
    let ordinary = plan
        .findings
        .iter()
        .find(|f| f.path.ends_with("it.rs") && f.line == 1)
        .unwrap();
    assert!(ordinary.message.contains("ordinary comment"));
    // Only linked tests are planned for the test runner; verified functions are proof targets.
    assert!(
        !plan
            .tests
            .iter()
            .any(|f| f.name == "verified" || f.name == "direct")
    );
    assert!(plan.tests.iter().any(|f| f.name == "in_main"));
}

/// anchorbook: A-verify-claims-evidenced#claim-failures
#[test]
fn roadmaps_are_the_role_chapter_and_its_subtree() {
    let book = book("");
    book.write(
        "docs/SUMMARY.md",
        "# Summary\n\n- [Design](design.md)\n- [Authority](authority.md)\n- [Work](roadmap.md)\n  - [More work](more.md)\n    - [Deeper](deeper.md)\n- [Glossary](glossary.md)\n",
    );
    book.write(
        "docs/more.md",
        &format!(
            "# More\n\n{}",
            milestone(7, "Complete", "`A-unlinked` · `none` — Full")
        ),
    );
    book.write(
        "docs/deeper.md",
        &format!(
            "# Deeper\n\n{}",
            milestone(8, "Complete", "`A-tests` · `one` — Full")
        ),
    );
    // Outside the role, milestone-like text is ordinary prose, not a malformed milestone.
    book.write(
        "docs/glossary.md",
        "# Glossary\n\n## Milestone x. Not a milestone\n",
    );
    let plan = whole(&book);
    let milestones: Vec<&str> = plan.claims.iter().map(|c| c.milestone.as_str()).collect();
    assert_eq!(milestones, ["work-7", "work-8"]);
}

/// anchorbook: A-verify-progress-report#incomplete-runs
#[test]
fn invalid_records_and_roadmaps_make_the_run_incomplete_with_their_causes() {
    use std::error::Error;
    let book = book("");
    book.write("docs/design.md", &design().replace("(draft)", "(sure)"));
    let error = plan(&book.config(), Scope::default()).unwrap_err();
    assert!(
        error.to_string().starts_with("verify.invalid-records"),
        "{error}"
    );
    assert!(error.source().is_some());
    let book = self::book(&milestone(
        1,
        "Complete",
        "`A-tests` · `one` — Full for now",
    ));
    let error = plan(&book.config(), Scope::default()).unwrap_err();
    assert!(
        error.to_string().starts_with("verify.invalid-roadmaps"),
        "{error}"
    );
    assert!(error.source().is_some());
}

/// anchorbook: A-verify-criterion-states#state-per-method
#[test]
fn the_worst_linked_test_decides_and_reasons_name_the_function() {
    let book = book("");
    let plan = whole(&book);
    let lib_test = function(Target::Lib, &["tests"], "same_name");
    let run = |outcomes: Vec<(FunctionId, TestOutcome)>| {
        evaluate(
            &plan,
            &RunResults {
                tests: RunnerResult::Ran(outcomes.into_iter().collect()),
                proofs: ProofResult::NotRun("none".into()),
            },
        )
    };
    let one = |report: &Report| report.anchors().next().unwrap().criteria[0].methods[0].clone();
    // The lib test is absent and comes first; a later failure still decides.
    let report = run(vec![
        (it("linked_twice"), TestOutcome::Failed),
        (it("duplicate"), TestOutcome::Passed),
    ]);
    assert_eq!(one(&report).state, State::Failed);
    let reason = one(&report).reason;
    assert!(
        reason.contains("tests::same_name (fixture lib) is absent from the results"),
        "{reason}"
    );
    assert!(
        reason.contains("linked_twice (fixture test it) failed"),
        "{reason}"
    );
    // A passing test after an absent one does not hide the missing evidence.
    let report = run(vec![
        (it("linked_twice"), TestOutcome::Passed),
        (it("duplicate"), TestOutcome::Passed),
    ]);
    assert_eq!(one(&report).state, State::NoEvidence);
    let report = run(vec![
        (lib_test, TestOutcome::Passed),
        (it("linked_twice"), TestOutcome::Passed),
        (it("duplicate"), TestOutcome::Passed),
    ]);
    assert_eq!(one(&report).reason, "3 linked tests passed");

    let verified = function(Target::Lib, &[], "verified");
    let proof = |functions: Vec<(FunctionId, ProofOutcome)>| {
        let report = evaluate(
            &plan,
            &RunResults {
                tests: RunnerResult::NotRun("none".into()),
                proofs: ProofResult::Ran(ProofRun {
                    complete: true,
                    functions: functions.into_iter().collect(),
                    failures_elsewhere: Vec::new(),
                    guards: BTreeMap::new(),
                }),
            },
        );
        report
            .anchors()
            .find(|a| a.id == "A-proof")
            .unwrap()
            .criteria[0]
            .methods[0]
            .clone()
    };
    let absent = proof(vec![]);
    assert!(
        absent
            .reason
            .contains("verified (fixture lib) is absent from the result"),
        "{}",
        absent.reason
    );
    let done = proof(vec![(verified, ProofOutcome::Verified)]);
    assert!(done.reason.contains("proof guards"), "{}", done.reason);
}

/// anchorbook: A-verify-claims-evidenced#unchecked-claims
/// anchorbook: A-verify-progress-report#progress-output
#[test]
fn the_text_report_counts_states_and_claims() {
    let roadmap = [
        milestone(1, "Complete", "`A-tests` · `one` — Full"),
        milestone(2, "Complete", "`A-tests` · `both` — Full"),
    ]
    .concat();
    let book = book(&roadmap);
    let (_, stdout, _) = cli(&book, &[]);
    assert!(
        stdout.contains("\nsummary: 3 anchors: 0 satisfied, 2 unlinked, 1 not-evaluated\n"),
        "{stdout}"
    );
    assert!(
        stdout.contains("\n         6 criteria: 0 satisfied, 2 unlinked, 4 not-evaluated\n"),
        "{stdout}"
    );
    let plan = whole(&book);
    let passing = RunResults {
        tests: RunnerResult::Ran(
            [
                (
                    function(Target::Lib, &["tests"], "same_name"),
                    TestOutcome::Passed,
                ),
                (it("linked_twice"), TestOutcome::Passed),
                (it("duplicate"), TestOutcome::Passed),
            ]
            .into_iter()
            .collect(),
        ),
        proofs: ProofResult::NotRun("none".into()),
    };
    let text = anchor_book::adapters::verify::format_report(&evaluate(&plan, &passing));
    assert!(text.starts_with("anchorbook verify: progress\n"), "{text}");
    assert!(
        text.contains("claims: 2 claims: 2 satisfied, 0 unsatisfied, 0 unchecked"),
        "{text}"
    );
    assert!(!text.contains("  unchecked: A-tests#both"), "{text}");
    assert!(
        text.contains("summary: 3 anchors: 0 satisfied, 1 partial, 1 no-evidence, 1 unlinked\n"),
        "{text}"
    );
    assert!(
        text.contains("6 criteria: 2 satisfied, 2 no-evidence, 1 unlinked, 1 not-evaluated\n"),
        "{text}"
    );
}

/// anchorbook: A-verify-programmatic-only#methods
#[test]
fn flags_are_parsed_strictly() {
    let book = book("");
    let (code, stdout, _) = cli(&book, &["--method", "proof", "--method", "test"]);
    assert_eq!(code, Some(0));
    assert!(
        stdout.contains("scope: all anchors; methods proof, test"),
        "{stdout}"
    );
    let (code, stdout, stderr) = cli(&book, &["--method", "review"]);
    assert_eq!(code, Some(2));
    assert!(stdout.is_empty());
    assert!(stderr.contains("test|proof"));
    let config = book.config();
    let (code, _, stderr) = cli(&book, &["--config", config.to_str().unwrap()]);
    assert_eq!(code, Some(2));
    assert!(stderr.contains("Usage"));
}

/// anchorbook: A-verify-runs-linked-checks#selected-run
#[test]
fn input_identities_follow_the_criteria_and_the_checkout() {
    let book = book("");
    let first = whole(&book).inputs;
    book.write(
        "docs/design.md",
        &design().replace("Criterion none.", "Criterion none, changed."),
    );
    let changed = whole(&book).inputs;
    assert_ne!(first.criteria, changed.criteria);
    assert_eq!(first.configuration, changed.configuration);
    assert_eq!((first.revision, first.dirty), (None, None));

    let git = |args: &[&str]| {
        let status = Command::new("git")
            .arg("-C")
            .arg(&book.root)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "{}",
            String::from_utf8_lossy(&status.stderr)
        );
        String::from_utf8(status.stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fixture"]);
    let head = git(&["rev-parse", "HEAD"]).trim().to_owned();
    let clean = whole(&book).inputs;
    assert_eq!(
        (clean.revision.as_deref(), clean.dirty),
        (Some(head.as_str()), Some(false))
    );
    book.write("docs/authority.md", &format!("{AUTHORITY}\nEdited.\n"));
    assert_eq!(whole(&book).inputs.dirty, Some(true));
}

/// anchorbook: A-verify-links-resolve#link-findings
#[test]
fn comment_like_text_inside_string_literals_is_not_a_link() {
    let book = book("");
    book.write(
        "tests/strings.rs",
        concat!(
            "const RAW: &str = r#\"\n",
            "// anchorbook: A-tests#one\n",
            "/// anchorbook: A-tests#one\n",
            "\"#;\n",
            "const PLAIN: &str = \"\n// anchorbook: A-tests#one\n\";\n",
            "const BYTES: &[u8] = b\"\n/// anchorbook: A-tests#one\n\";\n",
            "/// A real link after the strings still links.\n",
            "/// anchorbook: A-tests#two\n",
            "#[test]\n",
            "fn real() {}\n",
            "fn f() { let _s = \"x\"; // anchorbook: A-tests#one\n}\n",
            "fn g() {\n    let _ = \"\n// anchorbook: A-tests#one\n\";\n}\n",
        ),
    );
    let plan = whole(&book);
    let findings: Vec<(usize, &str)> = plan
        .findings
        .iter()
        .filter(|f| f.path.ends_with("strings.rs"))
        .map(|f| (f.line, f.code))
        .collect();
    // Only the ordinary comment after a string on line 15 is a finding.
    assert_eq!(findings, [(15, "verify.link-misplaced")]);
    let real = function(Target::Test("strings".into()), &[], "real");
    assert!(
        plan.links
            .iter()
            .any(|l| l.function == real && l.line == 12)
    );
}

/// A stand-in for `cargo` that records each invocation and, for `nextest run`,
/// writes a prepared JUnit report where the tool configuration puts the store.
const RECORDING_CARGO: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$RECORD"
if [ "$1 $2" = "nextest --version" ]; then
    if [ "$EDIT_AT" = before ]; then cp "$REPLACEMENT" "$EDIT_FILE" || exit 1; fi
    echo "cargo-nextest 9.9.9 (recording)"
    exit 0
fi
for argument; do
    case "$argument" in anchorbook:*) tool="${argument#anchorbook:}" ;; esac
done
store=$(sed -n 's/^dir = "\(.*\)"$/\1/p' "$tool")
mkdir -p "$store/anchorbook-verify"
if [ -n "$TOUCH" ]; then echo "// changed" >> "$TOUCH"; fi
if [ "$MODE" = unbuildable ]; then exit 101; fi
if [ "$MODE" = no-report ]; then exit 0; fi
cp "$JUNIT" "$store/anchorbook-verify/junit.xml" || exit 1
if [ "$EDIT_AT" = during ]; then cp "$REPLACEMENT" "$EDIT_FILE" || exit 1; fi
if [ "$MODE" = unreadable-input ]; then ln -s "$EDIT_FILE" "$EDIT_FILE" || exit 1; fi
if [ "$RUN_EXIT" = TERM ]; then kill -TERM "$$"; fi
exit "$RUN_EXIT"
"#;

fn junit(cases: &[(&str, &str, &str)]) -> String {
    let mut xml = String::from("<testsuites><testsuite name=\"fixture\">\n");
    for (class, name, outcome) in cases {
        match *outcome {
            "pass" => xml.push_str(&format!(
                "<testcase name=\"{name}\" classname=\"{class}\"/>\n"
            )),
            "fail" => xml.push_str(&format!(
                "<testcase name=\"{name}\" classname=\"{class}\"><failure>no</failure></testcase>\n"
            )),
            _ => xml.push_str(&format!(
                "<testcase name=\"{name}\" classname=\"{class}\"><skipped/></testcase>\n"
            )),
        }
    }
    xml.push_str("</testsuite></testsuites>\n");
    xml
}

struct Recording {
    record: PathBuf,
    env: Vec<(&'static str, std::ffi::OsString)>,
}
fn recording(book: &fixture::Book, cases: &[(&str, &str, &str)]) -> Recording {
    let exit = if cases.iter().any(|(_, _, outcome)| *outcome == "fail") {
        "100"
    } else {
        "0"
    };
    recording_report(book, &junit(cases), exit)
}

fn recording_report(book: &fixture::Book, xml: &str, exit: &str) -> Recording {
    use std::os::unix::fs::PermissionsExt;
    book.write("runner/cargo", RECORDING_CARGO);
    let cargo = book.path("runner/cargo");
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    book.write("runner/junit.xml", xml);
    let record = book.path("runner/record.txt");
    Recording {
        env: vec![
            ("CARGO", cargo.into()),
            ("RECORD", record.clone().into()),
            ("JUNIT", book.path("runner/junit.xml").into()),
            ("RUN_EXIT", exit.into()),
        ],
        record,
    }
}

/// anchorbook: A-verify-runs-linked-checks#source-preservation
/// anchorbook: A-verify-runs-linked-checks#selected-run
#[test]
fn the_runner_selects_exactly_the_linked_tests_and_reads_only_this_runs_report() {
    let book = book(&milestone(1, "Complete", "`A-tests` · `one` — Full"));
    let runner = recording(
        &book,
        &[
            ("fixture", "tests::same_name", "pass"),
            ("fixture::it", "linked_twice", "pass"),
            ("fixture::it", "duplicate", "pass"),
            ("fixture::it", "same_name", "fail"),
            ("fixture::it", "checked_by_test", "skip"),
            ("other::it", "same_name", "pass"),
        ],
    );
    let before: Vec<_> = book
        .snapshot()
        .into_iter()
        .filter(|(path, _)| !path.starts_with("runner"))
        .collect();
    let (code, stdout, stderr) = cli_with(&book, &[], &runner.env);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    let record = std::fs::read_to_string(&runner.record).unwrap();
    let runs: Vec<&str> = record
        .lines()
        .filter(|l| l.starts_with("nextest run"))
        .collect();
    assert_eq!(runs.len(), 2, "one run per package:\n{record}");
    let tool = book.path("target/verify/nextest/tool.toml");
    let expected = |manifest: &str, filter: &str| {
        format!(
            "nextest run --manifest-path {} --locked --no-fail-fast --no-tests=pass --run-ignored all --profile anchorbook-verify --tool-config-file anchorbook:{} -E {filter}",
            book.path(manifest).display(),
            tool.display()
        )
    };
    assert_eq!(
        runs[0],
        expected(
            "Cargo.toml",
            "(binary_id(=fixture) & test(=tests::same_name)) | (binary_id(=fixture) & test(=tests::inner::same_name)) | (binary_id(=fixture::it) & test(=checked_by_test)) | (binary_id(=fixture::it) & test(=duplicate)) | (binary_id(=fixture::it) & test(=linked_twice)) | (binary_id(=fixture::it) & test(=same_name))"
        )
    );
    assert_eq!(
        runs[1],
        expected(
            "other/Cargo.toml",
            "(binary_id(=other::it) & test(=same_name))"
        )
    );
    for expected in [
        "runners: cargo-nextest 9.9.9 (recording)",
        "    one [test]: satisfied — 3 linked tests passed",
        "    two [test]: failed — tests::inner::same_name (fixture lib) is absent from the results; same_name (fixture test it) failed",
        "      test: no-evidence — checked_by_test (fixture test it) was skipped",
        "claims: 1 claim: 1 satisfied, 0 unsatisfied, 0 unchecked",
    ] {
        assert!(
            stdout.contains(expected),
            "missing {expected:?} in\n{stdout}"
        );
    }
    // Runner output lands only under the configured output directory.
    let after: Vec<_> = book
        .snapshot()
        .into_iter()
        .filter(|(path, _)| {
            // Only the configured output directory may be new: target/ and target/verify/.
            !path.starts_with("runner")
                && !path.starts_with("target/verify")
                && *path != std::path::Path::new("target")
        })
        .collect();
    assert_eq!(before, after);
    assert!(book.path("target/verify/nextest/fixture.log").is_file());
}

/// anchorbook: A-verify-runs-linked-checks#selected-run
/// anchorbook: A-verify-progress-report#incomplete-runs
#[test]
fn stale_reports_changed_inputs_and_failed_builds_are_never_evidence() {
    let book = book("");
    let cases = [("fixture::it", "linked_twice", "pass")];
    let state_of_one = |env: &[(&str, std::ffi::OsString)]| {
        let (code, stdout, _) = cli_with(&book, &["--anchor", "A-tests"], env);
        assert_eq!(code, Some(0), "{stdout}");
        stdout
            .lines()
            .find(|l| l.starts_with("    one [test]:"))
            .unwrap()
            .to_owned()
    };
    // A report left by an earlier run is removed before the run, so a runner
    // that writes none produces no evidence.
    let runner = recording(&book, &cases);
    book.write(
        "target/verify/nextest/store/anchorbook-verify/junit.xml",
        &junit(&[
            ("fixture", "tests::same_name", "pass"),
            ("fixture::it", "linked_twice", "pass"),
            ("fixture::it", "duplicate", "pass"),
        ]),
    );
    let mut env = runner.env.clone();
    env.push(("MODE", "no-report".into()));
    let line = state_of_one(&env);
    assert!(
        line.ends_with(
            "inconclusive — cargo nextest for package `fixture` produced no report (exit 0); see target/verify/nextest/fixture.log"
        ),
        "{line}"
    );

    let mut env = runner.env.clone();
    env.push(("TOUCH", book.path("src/lib.rs").into()));
    let line = state_of_one(&env);
    assert!(
        line.contains("inconclusive — `src/lib.rs` changed during the nextest run"),
        "{line}"
    );

    // If the old path cannot be cleared, even a runner that would pass must
    // not start. A directory at the report path works regardless of file permissions.
    let report = book.path("target/verify/nextest/store/anchorbook-verify/junit.xml");
    std::fs::remove_file(&report).unwrap();
    std::fs::create_dir(&report).unwrap();
    let prior_runs = std::fs::read_to_string(&runner.record).unwrap();
    let line = state_of_one(&runner.env);
    assert!(
        line.contains("inconclusive — cannot clear the previous nextest report"),
        "{line}"
    );
    let record = std::fs::read_to_string(&runner.record).unwrap();
    assert_eq!(
        record.strip_prefix(&prior_runs),
        Some("nextest --version\n")
    );
}

/// anchorbook: A-verify-criterion-states#scope-and-limits
#[test]
fn the_runner_runs_only_when_configured_and_needed() {
    let book = book("");
    let runner = recording(&book, &[]);
    let (_, stdout, _) = cli_with(&book, &["--method", "proof"], &runner.env);
    assert!(
        !runner.record.exists(),
        "a proof-only run must not start nextest"
    );
    assert!(!stdout.contains("runners:"));
    book.write(
        "anchorbook.toml",
        &format!(
            "{}{}",
            fixture::CONFIG,
            VERIFICATION.replace("[\"nextest\"]", "[]")
        ),
    );
    let (_, stdout, _) = cli_with(&book, &[], &runner.env);
    assert!(!runner.record.exists());
    assert!(
        stdout.contains(
            "    one [test]: not-evaluated — nextest is not listed in [verification] runners"
        ),
        "{stdout}"
    );
}

/// anchorbook: A-verify-runs-linked-checks#selected-run
/// The build loop against cargo-nextest itself: a completed claim follows a
/// passing test, a failed assertion, a build error, and the restored test.
#[test]
#[ignore = "runs the installed cargo-nextest; run with --ignored when it is on PATH"]
fn native_nextest_follows_a_change_through_the_build_loop() {
    let book = fixture::Book::new();
    book.write(
        "anchorbook.toml",
        &format!("{}\n[verification]\nsources = [\"src\", \"tests\"]\noutput = \"target/verify\"\nrunners = [\"nextest\"]\n", fixture::CONFIG),
    );
    book.write(
        "docs/design.md",
        &format!("# Design\n\n{}", anchor("A-loop", &[("works", "test")])),
    );
    book.write("docs/authority.md", AUTHORITY);
    book.write(
        "docs/roadmap.md",
        &format!(
            "# Work\n\n{}",
            milestone(1, "Complete", "`A-loop` · `works` — Full")
        ),
    );
    book.write("Cargo.toml", "[package]\nname = \"loop-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n");
    book.write("src/lib.rs", "pub fn value() -> u32 { 2 }\n");
    // The runner passes --locked, so the project must have its lockfile.
    let lock = Command::new(env!("CARGO"))
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(book.path("Cargo.toml"))
        .status()
        .unwrap();
    assert!(lock.success());
    let test = |expected: u32| {
        format!(
            "/// anchorbook: A-loop#works\n#[test]\nfn value_is_right() {{ assert_eq!(loop_fixture::value(), {expected}); }}\n\n#[test]\n#[ignore]\nfn ignored_but_run() {{}}\n"
        )
    };
    let env = [("CARGO", std::ffi::OsString::from(env!("CARGO")))];
    let state = |book: &fixture::Book, expected_code| {
        let (code, stdout, stderr) = cli_with(book, &[], &env);
        assert_eq!(code, Some(expected_code), "{stdout}{stderr}");
        assert!(stdout.contains("runners: cargo-nextest"), "{stdout}");
        stdout
            .lines()
            .find(|l| l.starts_with("    works [test]:"))
            .unwrap()
            .to_owned()
    };
    book.write("tests/loop.rs", &test(2));
    assert_eq!(
        state(&book, 0),
        "    works [test]: satisfied — 1 linked test passed"
    );
    book.write("tests/loop.rs", &test(3));
    assert!(
        state(&book, 1).starts_with(
            "    works [test]: failed — value_is_right (loop-fixture test loop) failed"
        )
    );
    book.write(
        "tests/loop.rs",
        &test(2).replace("loop_fixture::value()", "loop_fixture::missing()"),
    );
    let build_error = state(&book, 1);
    assert!(
        build_error.starts_with("    works [test]: inconclusive — cargo nextest")
            && build_error.contains("101"),
        "{build_error}"
    );
    book.write("tests/loop.rs", &test(2));
    assert_eq!(
        state(&book, 0),
        "    works [test]: satisfied — 1 linked test passed"
    );
}

#[test]
fn the_code_identity_covers_a_member_packages_lockfile_at_the_root() {
    let book = book("");
    // Only the second package has links; its lockfile is at the configuration root.
    book.write("src/lib.rs", "pub fn f() {}\n");
    book.write("tests/it.rs", "#[test]\nfn t() {}\n");
    book.write("Cargo.lock", "version = 4\n");
    let first = whole(&book);
    assert_eq!(first.manifests.keys().collect::<Vec<_>>(), ["other"]);
    book.write("Cargo.lock", "version = 4\n# changed\n");
    assert_ne!(whole(&book).inputs.code, first.inputs.code);
}

mod structured {
    use super::*;
    use anchor_book::adapters::verify::{json_error, json_report};
    use serde_json::{Value, json};

    fn run(
        book: &fixture::Book,
        args: &[&str],
        env: &[(&str, std::ffi::OsString)],
    ) -> (i32, Value) {
        let mut flags = vec!["--format", "json"];
        flags.extend(args);
        let (code, stdout, stderr) = cli_with(book, &flags, env);
        assert!(stderr.is_empty(), "{stderr}");
        let result: Value = serde_json::from_str(&stdout).expect("one JSON result on stdout");
        assert_eq!(result["kind"], "anchorbook.verify");
        assert_eq!(result["schema_version"], 1);
        assert_eq!(result["exit_code"], code.unwrap());
        assert!(
            !stdout.contains(book.root.to_str().unwrap()),
            "machine root in {stdout}"
        );
        (code.unwrap(), result)
    }

    fn criterion<'a>(result: &'a Value, anchor: &str, criterion: &str) -> &'a Value {
        result["chapters"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["anchors"].as_array().unwrap())
            .find(|a| a["id"] == anchor)
            .unwrap()["criteria"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == criterion)
            .unwrap()
    }

    /// anchorbook: A-verify-progress-report#progress-output
    /// anchorbook: A-verify-criterion-states#scope-and-limits
    /// anchorbook: A-verify-runs-linked-checks#source-preservation
    #[test]
    fn json_reports_context_locations_scope_and_claims_without_creating_files() {
        let book = book(&milestone(1, "Complete", "`A-unlinked` · `none` — Full"));
        let env = [("CARGO", "/nonexistent/cargo".into())];
        let before = book.snapshot();
        let (code, result) = run(&book, &[], &env);
        assert_eq!(code, 1);
        assert_eq!(result["complete"], true);
        assert_eq!(result["outcome"], "claims-unsatisfied");
        assert_eq!(result["book_source"], "docs");
        assert_eq!(
            result["scope"],
            json!({"anchors": [], "methods": ["test", "proof"]})
        );
        assert_eq!(result["summary"]["criteria"]["total"], 6);
        // The mixed test/proof criterion also lacks a proof link.
        assert_eq!(result["summary"]["criteria"]["states"]["unlinked"], 2);
        assert_eq!(result["summary"]["anchors"]["total"], 3);
        assert_eq!(result["claims"][0]["outcome"], "unsatisfied");
        assert_eq!(result["claims"][0]["milestone"], "work-1");
        assert_eq!(result["claims"][0]["state"], "unlinked");
        assert_eq!(result["claims"][0]["location"]["path"], "roadmap.md");
        assert_eq!(result["claims"][0]["location"]["relative_to"], "book");
        assert_eq!(
            result["chapters"][0]["anchors"][0]["location"],
            json!({
                "path": "design.md", "relative_to": "book", "line": 3, "column": 1
            })
        );
        assert_eq!(
            criterion(&result, "A-tests", "one")["statement"],
            "Criterion one."
        );
        let link = result["evidence_links"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["function"]["name"] == "linked_twice")
            .unwrap();
        assert_eq!(
            link["function"]["target"],
            json!({"kind": "test", "name": "it"})
        );
        assert_eq!(link["location"]["path"], "tests/it.rs");
        assert_eq!(link["location"]["line"], 5);
        assert_eq!(link["location"]["relative_to"], "configuration");
        assert!(
            result["limits"][0]
                .as_str()
                .unwrap()
                .contains("sufficiency")
        );
        assert!(result["proof_targets"]["complete"].is_boolean());
        assert!(result["inputs"]["revision"].is_null());
        let library = evaluate(&whole(&book), &RunResults::not_run("no runner"));
        let projected = json_report(&library);
        assert_eq!(projected["summary"], result["summary"]);
        assert_eq!(projected["claims"], result["claims"]);
        assert_eq!(projected["inputs"], result["inputs"]);
        let (code, scoped) = run(&book, &["--anchor", "A-tests", "--method", "test"], &env);
        assert_eq!(code, 0);
        assert_eq!(
            scoped["scope"],
            json!({"anchors": ["A-tests"], "methods": ["test"]})
        );
        assert_eq!(scoped["summary"]["anchors"]["total"], 1);
        assert_eq!(scoped["claims"][0]["outcome"], "unchecked");
        assert!(
            scoped["claims"][0]["reason"]
                .as_str()
                .unwrap()
                .contains("outside")
        );
        assert_eq!(
            criterion(&scoped, "A-tests", "both")["methods"][0]["state"],
            "not-evaluated"
        );
        assert_eq!(
            before,
            book.snapshot(),
            "formatting creates neither sources nor report history"
        );
        let (_, default, _) = cli(&book, &[]);
        let (_, explicit, _) = cli(&book, &["--format", "text"]);
        assert_eq!(default, explicit);
    }

    fn one_test() -> fixture::Book {
        let book = book("");
        book.write(
            "docs/design.md",
            &format!("# Design\n\n{}", anchor("A-test", &[("works", "test")])),
        );
        book.write(
            "src/lib.rs",
            "/// anchorbook: A-test#works\n#[test]\nfn behavior() {}\n",
        );
        book.write("tests/it.rs", "");
        book.write("other/tests/it.rs", "");
        book
    }

    fn claimed_test() -> fixture::Book {
        let book = one_test();
        book.write(
            "docs/roadmap.md",
            &format!(
                "# Work\n\n{}",
                milestone(1, "Complete", "`A-test` · `works` — Full")
            ),
        );
        book
    }

    fn assert_claimed_test(book: &fixture::Book, xml: &str, exit: &str, state: &str) {
        let runner = recording_report(book, xml, exit);
        let (code, result) = run(book, &[], &runner.env);
        assert_unsatisfied_claim(code, &result, state);
    }

    fn assert_unsatisfied_claim(code: i32, result: &Value, state: &str) {
        assert_eq!(code, 1, "{result}");
        assert_eq!(result["complete"], true);
        assert_eq!(result["outcome"], "claims-unsatisfied");
        let criterion = criterion(result, "A-test", "works");
        assert_eq!(criterion["state"], state);
        assert_eq!(criterion["methods"][0]["state"], state);
        assert_eq!(result["claims"][0]["milestone"], "work-1");
        assert_eq!(result["claims"][0]["outcome"], "unsatisfied");
        assert_eq!(result["claims"][0]["state"], state);
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn nextest_checks_planned_inputs_before_execution_and_before_accepting_a_pass() {
        for when in ["before", "during"] {
            for (path, original, replacement) in [
                (
                    "docs/design.md",
                    "Criterion works.",
                    "A different obligation.",
                ),
                ("anchorbook.toml", "target/verify", "target/new-output"),
                ("src/lib.rs", "/// anchorbook: A-test#works", "// unlinked"),
                ("Cargo.toml", "0.1.0", "0.2.0"),
                ("Cargo.lock", "version = 3", "version = 4"),
                ("build.rs", "", "fn main() {}\n"),
            ] {
                let book = claimed_test();
                book.write("Cargo.lock", "version = 3\n");
                let contents = if path == "build.rs" {
                    assert!(!book.path(path).exists());
                    String::new()
                } else {
                    std::fs::read_to_string(book.path(path)).unwrap()
                };
                assert!(contents.contains(original));
                book.write(
                    "runner/replacement",
                    &contents.replace(original, replacement),
                );
                let mut runner = recording(&book, &[("fixture", "behavior", "pass")]);
                runner.env.extend([
                    ("EDIT_AT", when.into()),
                    ("EDIT_FILE", book.path(path).into()),
                    ("REPLACEMENT", book.path("runner/replacement").into()),
                ]);
                let (code, result) = run(&book, &[], &runner.env);
                assert_unsatisfied_claim(code, &result, "inconclusive");
                let reason = criterion(&result, "A-test", "works")["methods"][0]["reason"]
                    .as_str()
                    .unwrap();
                assert!(reason.contains(path) && reason.contains(when), "{reason}");
                let record = std::fs::read_to_string(runner.record).unwrap();
                assert_eq!(record.contains("nextest run"), when == "during", "{record}");
            }
        }
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn nextest_pass_with_unchanged_planned_inputs_satisfies_a_completed_claim() {
        let book = claimed_test();
        let runner = recording(&book, &[("fixture", "behavior", "pass")]);
        let (code, result) = run(&book, &[], &runner.env);
        assert_eq!(code, 0, "{result}");
        assert_eq!(criterion(&result, "A-test", "works")["state"], "satisfied");
        assert_eq!(result["claims"][0]["milestone"], "work-1");
        assert_eq!(result["claims"][0]["outcome"], "satisfied");
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn nextest_names_an_unreadable_input_and_rejects_the_pass() {
        let book = claimed_test();
        let mut runner = recording(&book, &[("fixture", "behavior", "pass")]);
        // A self-referential link reliably makes metadata fail, even when run as root.
        runner.env.extend([
            ("MODE", "unreadable-input".into()),
            ("EDIT_FILE", book.path("src/unreadable.rs").into()),
        ]);
        let (code, result) = run(&book, &[], &runner.env);
        assert_unsatisfied_claim(code, &result, "inconclusive");
        let reason = criterion(&result, "A-test", "works")["methods"][0]["reason"]
            .as_str()
            .unwrap();
        assert!(
            reason.contains("cannot read verification input `src/unreadable.rs`"),
            "{reason}"
        );
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    #[test]
    fn nextest_tracks_the_entry_point_that_resolves_a_nested_test_link() {
        let book = claimed_test();
        book.write(
            "anchorbook.toml",
            &format!(
                "{}{}",
                fixture::CONFIG,
                VERIFICATION.replace(
                    "[\"src\", \"tests\", \"other\"]",
                    "[\"tests/suite/nested\"]"
                )
            ),
        );
        book.write("tests/suite/main.rs", "mod nested;\n");
        book.write(
            "tests/suite/nested/mod.rs",
            "/// anchorbook: A-test#works\n#[test]\nfn behavior() {}\n",
        );
        let mut runner = recording(&book, &[("fixture::suite", "nested::behavior", "pass")]);
        let (code, control) = run(&book, &[], &runner.env);
        assert_eq!(code, 0, "{control}");
        assert_eq!(control["claims"][0]["outcome"], "satisfied");
        book.write("runner/replacement", "fn main() {}\n");
        runner.env.extend([
            ("EDIT_AT", "during".into()),
            ("EDIT_FILE", book.path("tests/suite/main.rs").into()),
            ("REPLACEMENT", book.path("runner/replacement").into()),
        ]);
        let (code, result) = run(&book, &[], &runner.env);
        assert_unsatisfied_claim(code, &result, "inconclusive");
        let reason = criterion(&result, "A-test", "works")["methods"][0]["reason"]
            .as_str()
            .unwrap();
        assert!(reason.contains("tests/suite/main.rs"), "{reason}");
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    #[ignore = "runs the installed cargo-nextest; run with --ignored when it is on PATH"]
    fn native_nextest_pass_is_inconclusive_when_the_book_criterion_changes() {
        native_edit(
            "docs/design.md",
            "Criterion works.",
            "A different obligation.",
        );
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    #[ignore = "runs the installed cargo-nextest; run with --ignored when it is on PATH"]
    fn native_nextest_pass_is_inconclusive_when_the_configuration_changes() {
        native_edit("anchorbook.toml", "target/verify", "target/new-output");
    }

    fn native_edit(path: &str, original: &str, replacement: &str) {
        let book = claimed_test();
        book.write(
            "src/lib.rs",
            r#"
/// anchorbook: A-test#works
#[test]
fn behavior() {
    if let Some(path) = std::env::var_os("FIXTURE_EDIT_FILE") {
        std::fs::copy("runner/replacement", path).unwrap();
    }
}
"#,
        );
        let cargo = env!("CARGO");
        let lock = Command::new(cargo)
            .current_dir(&book.root)
            .args(["generate-lockfile", "--offline"])
            .status()
            .unwrap();
        assert!(lock.success());
        let env = [("CARGO", cargo.into())];
        let contents = std::fs::read_to_string(book.path(path)).unwrap();
        assert!(contents.contains(original));
        let edited = contents.replace(original, replacement);
        book.write("runner/replacement", &edited);
        let mut editing = env.to_vec();
        editing.push(("FIXTURE_EDIT_FILE", book.path(path).into()));
        let (code, result) = run(&book, &[], &editing);
        assert_eq!(std::fs::read_to_string(book.path(path)).unwrap(), edited);
        assert_unsatisfied_claim(code, &result, "inconclusive");
        let reason = criterion(&result, "A-test", "works")["methods"][0]["reason"]
            .as_str()
            .unwrap();
        assert!(reason.contains(path), "{reason}");
        book.write(path, &contents);
        let (code, result) = run(&book, &[], &env);
        assert_eq!(code, 0);
        assert_eq!(criterion(&result, "A-test", "works")["state"], "satisfied");
        assert_eq!(result["claims"][0]["outcome"], "satisfied");
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn malformed_junit_cannot_satisfy_a_completed_claim() {
        let book = claimed_test();
        let passed = junit(&[("fixture", "behavior", "pass")]);
        for xml in [
            passed.replace("</testsuite></testsuites>", ""),
            format!("{passed}<unexpected/>"),
            passed.replace("</testsuite>", "<testcase></wrong></testsuite>"),
            passed.replace("testsuites", "log"),
            passed.replace("<testcase ", "<testcase classname='second' "),
            passed.replace(
                "</testsuites>",
                "<testsuite name='other'><testcase name='missing-class'/></testsuite></testsuites>",
            ),
            passed.replace("<testsuites>", "<testsuites tests='2'>"),
            passed.replace("<testsuite name=", "<testsuite failures='1' name="),
        ] {
            assert_claimed_test(&book, &xml, "0", "inconclusive");
        }
        let failed = junit(&[("fixture", "behavior", "fail")]);
        assert_claimed_test(
            &book,
            &failed.replace("</testsuites>", ""),
            "100",
            "inconclusive",
        );
    }

    /// anchorbook: A-verify-progress-report#incomplete-runs
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn runner_errors_with_junit_are_inconclusive_for_a_completed_claim() {
        let book = claimed_test();
        let passed = junit(&[("fixture", "behavior", "pass")]);
        let failed = junit(&[("fixture", "behavior", "fail")]);
        for (xml, exit) in [
            (&passed, "1"),
            (&passed, "101"), // Build error despite a readable report.
            (&failed, "105"), // Setup script error despite a failure entry.
            (&passed, "TERM"),
            (&passed, "100"), // nextest reported failed tests, JUnit reports none.
            (&failed, "0"),
        ] {
            assert_claimed_test(&book, xml, exit, "inconclusive");
        }
    }

    /// anchorbook: A-verify-runs-linked-checks#selected-run
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    #[test]
    fn genuine_nextest_test_failures_fail_a_completed_claim() {
        let book = claimed_test();
        let failed = junit(&[("fixture", "behavior", "fail")]);
        assert_claimed_test(&book, &failed, "100", "failed");
        assert_claimed_test(&book, &failed.replace("failure", "error"), "100", "failed");
    }

    /// anchorbook: A-verify-criterion-states#state-per-method
    #[test]
    fn json_preserves_partial_evidence_and_outstanding_proof_guards() {
        let book = book("");
        book.write("docs/design.md", &design().replace("(draft)", "(accepted)"));
        book.write(
            "docs/authority.md",
            &AUTHORITY.replace("(draft)", "(accepted)"),
        );
        book.write(
            "src/bin/tool.rs",
            "/// anchorbook: A-tests#one\n#[test]\nfn same_name() {}\n",
        );
        let plan = whole(&book);
        let result = evaluate(
            &plan,
            &RunResults {
                tests: RunnerResult::Ran(
                    plan.tests
                        .iter()
                        .cloned()
                        .map(|f| (f, TestOutcome::Passed))
                        .collect(),
                ),
                proofs: ProofResult::Ran(ProofRun {
                    complete: true,
                    functions: plan
                        .links
                        .iter()
                        .filter(|l| l.method == VerificationMethod::Proof)
                        .map(|l| (l.function.clone(), ProofOutcome::Verified))
                        .collect(),
                    failures_elsewhere: vec![],
                    guards: BTreeMap::new(),
                }),
            },
        );
        let output = json_report(&result);
        assert_eq!(output["outcome"], "progress");
        assert_eq!(output["chapters"][0]["anchors"][0]["status"], "accepted");
        assert_eq!(criterion(&output, "A-tests", "one")["state"], "satisfied");
        assert_eq!(criterion(&output, "A-tests", "both")["state"], "satisfied");
        assert_eq!(
            criterion(&output, "A-proof", "formal")["state"],
            "no-evidence"
        );
        assert_eq!(output["summary"]["criteria"]["states"]["satisfied"], 3);
        assert_eq!(output["summary"]["criteria"]["states"]["partial"], 1);
        let links = output["evidence_links"].as_array().unwrap();
        assert!(
            links
                .iter()
                .any(|l| l["function"]["target"] == json!({"kind": "bin", "name": "tool"}))
        );
        assert!(links.iter().any(|l| l["function"]["target"]
            == json!({"kind": "lib", "name": null})
            && l["mode"] == "exec"));
    }

    /// anchorbook: A-verify-progress-report#progress-output
    /// anchorbook: A-verify-claims-evidenced#claim-failures
    /// anchorbook: A-verify-criterion-states#state-per-method
    /// anchorbook: A-verify-runs-linked-checks#selected-run
    #[test]
    fn json_follows_a_runner_failure_correction_and_input_change_without_an_archive() {
        let book = one_test();
        let runner = recording(&book, &[("fixture", "behavior", "fail")]);
        let (code, failure) = run(&book, &[], &runner.env);
        assert_eq!(code, 0, "an unclaimed failure is progress");
        assert_eq!(criterion(&failure, "A-test", "works")["state"], "failed");
        assert_eq!(failure["summary"]["criteria"]["states"]["failed"], 1);
        assert!(
            criterion(&failure, "A-test", "works")["methods"][0]["reason"]
                .as_str()
                .unwrap()
                .contains("behavior")
        );
        book.write(
            "docs/roadmap.md",
            &format!(
                "# Work\n\n{}",
                milestone(1, "Complete", "`A-test` · `works` — Full")
            ),
        );
        assert_eq!(run(&book, &[], &runner.env).0, 1);
        let runner = recording(&book, &[("fixture", "behavior", "pass")]);
        let before = book.snapshot();
        let (code, corrected) = run(&book, &[], &runner.env);
        assert_eq!(code, 0);
        assert_eq!(
            criterion(&corrected, "A-test", "works")["state"],
            "satisfied"
        );
        assert_eq!(corrected["claims"][0]["outcome"], "satisfied");
        assert!(corrected["claims"][0]["state"].is_null());
        assert_eq!(corrected["summary"]["criteria"]["states"]["satisfied"], 1);
        assert_eq!(
            corrected["tools"],
            json!(["cargo-nextest 9.9.9 (recording)"])
        );
        let after = book.snapshot();
        assert_eq!(
            before.keys().collect::<Vec<_>>(),
            after.keys().collect::<Vec<_>>(),
            "no new report files per run"
        );
        for key in before.keys().filter(|p| {
            !p.starts_with("target") && p.as_path() != std::path::Path::new("runner/record.txt")
        }) {
            assert_eq!(before[key], after[key], "changed {key:?}");
        }
        assert_eq!(
            std::fs::read_to_string(&runner.record)
                .unwrap()
                .lines()
                .filter(|l| l.contains("nextest run"))
                .count(),
            3
        );
        let mut changed_env = runner.env.clone();
        changed_env.push(("TOUCH", book.path("src/lib.rs").into()));
        let (code, changed) = run(&book, &[], &changed_env);
        assert_eq!(code, 1);
        assert_eq!(
            criterion(&changed, "A-test", "works")["state"],
            "inconclusive"
        );
        let mut missing_env = runner.env.clone();
        missing_env.push(("MODE", "unbuildable".into()));
        let (_, missing) = run(&book, &[], &missing_env);
        assert_eq!(
            criterion(&missing, "A-test", "works")["state"],
            "inconclusive"
        );
        assert_ne!(missing["inputs"]["code"], corrected["inputs"]["code"]);
        book.write(
            "runner/junit.xml",
            &junit(&[("fixture", "behavior", "skip")]),
        );
        let (_, skipped) = run(&book, &[], &runner.env);
        assert_eq!(
            criterion(&skipped, "A-test", "works")["state"],
            "no-evidence"
        );
    }

    /// anchorbook: A-verify-progress-report#incomplete-runs
    #[test]
    fn json_incomplete_results_have_located_findings_and_no_invented_evidence() {
        for case in ["structure", "records", "roadmap", "configuration", "scope"] {
            let book = one_test();
            let mut args = Vec::new();
            let expected = match case {
                "structure" => {
                    book.write("docs/SUMMARY.md", "# Summary\n");
                    "structure.role-missing"
                }
                "records" => {
                    book.write(
                        "docs/design.md",
                        &anchor("A-test", &[("works", "test")]).replace("(draft)", "(bogus)"),
                    );
                    "record."
                }
                "roadmap" => {
                    book.write(
                        "docs/roadmap.md",
                        &milestone(1, "Complete", "`A-test` · `works` — Full for now"),
                    );
                    "roadmap."
                }
                "configuration" => {
                    book.write(
                        "anchorbook.toml",
                        &format!(
                            "{}\n[verification]\nrunners = [\"unknown\"]\n",
                            fixture::CONFIG
                        ),
                    );
                    "verify.invalid-configuration"
                }
                _ => {
                    args.extend(["--anchor", "A-missing"]);
                    "verify.invalid-scope"
                }
            };
            let before = book.snapshot();
            let (code, result) = run(&book, &args, &[("CARGO", "/nonexistent/cargo".into())]);
            assert_eq!(code, 2);
            assert_eq!(result["complete"], false);
            assert_eq!(result["outcome"], "incomplete");
            assert!(result["inputs"].is_null());
            assert!(result["summary"].is_null());
            assert_eq!(result["claims"], json!([]));
            assert_eq!(result["chapters"], json!([]));
            let findings = result["findings"].as_array().unwrap();
            assert!(!findings.is_empty());
            assert!(
                findings
                    .iter()
                    .any(|f| f["code"].as_str().unwrap().starts_with(expected)),
                "{case}: {result}"
            );
            if matches!(case, "structure" | "records" | "roadmap") {
                assert!(findings[0]["location"]["path"].is_string());
                if case != "structure" {
                    assert!(findings[0]["location"]["line"].as_u64().unwrap() > 0);
                }
            }
            if case == "structure" {
                assert_eq!(
                    result["structural_check"]["groups"]
                        .as_array()
                        .unwrap()
                        .len(),
                    6
                );
            }
            assert_eq!(before, book.snapshot());
        }
        let error = anchor_book::verification::VerifyError::Read("inputs changed; rerun".into());
        let output = json_error(&error, &Scope::default(), std::path::Path::new(""));
        assert_eq!(output["findings"][0]["code"], "verify.read-failed");
        assert_eq!(output["findings"][0]["message"], "inputs changed; rerun");
    }

    #[test]
    fn json_bad_format_or_arguments_are_usage_errors_without_running_checks() {
        let book = one_test();
        let before = book.snapshot();
        for args in [
            vec!["--format", "yaml"],
            vec!["--format"],
            vec!["--format", "json", "--format", "text"],
            vec!["--format", "json", "--method", "bogus"],
        ] {
            let (code, stdout, stderr) = cli(&book, &args);
            assert_eq!(code, Some(2));
            assert!(stdout.is_empty());
            assert!(stderr.contains("Usage:"));
        }
        assert_eq!(before, book.snapshot());
    }

    #[test]
    fn json_preserves_diagnostic_text_without_guessing_external_locations() {
        let base = std::path::Path::new("/project");
        let text = "cannot read /project/file.rs or /project-other/file.rs";
        let error = anchor_book::verification::VerifyError::Read(text.into());
        let output = json_error(&error, &Scope::default(), base);
        assert_eq!(output["findings"][0]["message"], text);
        assert!(output["findings"][0]["location"].is_null());
        let book = one_test();
        let mut report = evaluate(&whole(&book), &RunResults::not_run("fixture"));
        report
            .findings
            .push(anchor_book::verification::LinkFinding {
                path: std::path::PathBuf::from("/external/file.rs"),
                line: 7,
                code: "verify.read-failed",
                message: text.into(),
            });
        let output = json_report(&report);
        let finding = output["findings"].as_array().unwrap().last().unwrap();
        assert_eq!(finding["message"], text);
        assert!(finding["location"]["path"].is_null());
        assert_eq!(finding["location"]["line"], 7);
    }
}

/// anchorbook: A-verify-programmatic-only#methods
#[test]
fn review_criteria_are_invalid_even_with_an_accepting_record() {
    for methods in ["review", "test, review", "review, proof"] {
        let b = book("");
        b.write(
            "docs/design.md",
            &anchor("A-judgment", &[("approved", methods)]),
        );
        b.write(
            "verification/assessments/approved.json",
            r#"{"criterion":"A-judgment#approved","conclusion":"accepted"}"#,
        );
        let before = b.snapshot();
        let (code, stdout, stderr) = cli(&b, &[]);
        assert_eq!(code, Some(2), "{stderr}");
        assert!(
            stdout.is_empty(),
            "invalid records must not produce a progress report"
        );
        assert!(stderr.contains("design.md"), "{stderr}");
        assert!(
            stderr.contains("review is not verification evidence"),
            "{stderr}"
        );
        assert_eq!(b.snapshot(), before);
    }
}

/// anchorbook: A-verify-criterion-states#all-criteria
#[test]
fn every_declared_criterion_needs_current_passing_evidence_through_the_cli() {
    let b = fixture::Book::new();
    b.write("anchorbook.toml", &format!("{}\n[verification]\nsources = [\"src\"]\noutput = \"target/verify\"\nrunners = [\"nextest\"]\n", fixture::CONFIG));
    b.write(
        "Cargo.toml",
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    );
    b.write("docs/authority.md", AUTHORITY);
    b.write(
        "docs/design.md",
        &anchor("A-borrowing", &[("runtime", "test"), ("compiler", "test")]),
    );
    b.write(
        "docs/roadmap.md",
        &format!(
            "# Work\n\n{}",
            milestone(
                1,
                "Complete",
                "`A-borrowing` · `runtime`, `compiler` — Full"
            )
        ),
    );
    let runtime = "/// anchorbook: A-borrowing#runtime\n#[test]\nfn runtime_borrows() {}\n";
    let compiler =
        "/// anchorbook: A-borrowing#compiler\n#[test]\nfn compiler_rejects_overlap() {}\n";
    b.write("src/lib.rs", runtime);
    let assert_run =
        |cases: &[(&str, &str, &str)], expected: &str, compiler_state: &str, code: i32| {
            let runner = recording(&b, cases);
            let (actual_code, stdout, stderr) = cli_with(&b, &["--format", "json"], &runner.env);
            assert_eq!(actual_code, Some(code), "{stdout}{stderr}");
            let result: serde_json::Value = serde_json::from_str(&stdout).unwrap();
            let anchor = &result["chapters"][0]["anchors"][0];
            assert_eq!(anchor["state"], expected);
            assert_eq!(anchor["criteria"][0]["state"], "satisfied");
            assert_eq!(anchor["criteria"][1]["state"], compiler_state);
            assert_eq!(anchor["criteria"].as_array().unwrap().len(), 2);
            let (_, text, _) = cli_with(&b, &[], &runner.env);
            assert!(
                text.contains(&format!("A-borrowing (draft) — {expected}")),
                "{text}"
            );
            assert!(
                text.contains(&format!("compiler [test]: {compiler_state}")),
                "{text}"
            );
        };
    let runtime_pass = ("fixture", "runtime_borrows", "pass");
    assert_run(&[runtime_pass], "partial", "unlinked", 1);
    b.write("src/lib.rs", &format!("{runtime}{compiler}"));
    assert_run(&[runtime_pass], "partial", "no-evidence", 1);
    assert_run(
        &[
            runtime_pass,
            ("fixture", "compiler_rejects_overlap", "skip"),
        ],
        "partial",
        "no-evidence",
        1,
    );
    assert_run(
        &[
            runtime_pass,
            ("fixture", "compiler_rejects_overlap", "fail"),
        ],
        "partial",
        "failed",
        1,
    );
    assert_run(
        &[
            runtime_pass,
            ("fixture", "compiler_rejects_overlap", "pass"),
        ],
        "satisfied",
        "satisfied",
        0,
    );
    // Losing a link cannot reduce the authored obligation set.
    b.write("src/lib.rs", runtime);
    assert_run(&[runtime_pass], "partial", "unlinked", 1);
    b.write("src/lib.rs", &format!("{runtime}{compiler}"));
    for args in [
        vec!["--format", "json"],
        vec!["--format", "json", "--method", "proof"],
    ] {
        let (_, stdout, _) = cli(&b, &args);
        let result: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(
            result["chapters"][0]["anchors"][0]["state"],
            "not-evaluated"
        );
        assert_eq!(result["summary"]["criteria"]["states"]["satisfied"], 0);
    }
}
