//! The test runner: runs exactly the linked tests in scope with cargo-nextest and
//! reads that run's JUnit report.
//!
//! Each package with linked tests is run once with an exact filter, ignored tests
//! included. A tool configuration under `[verification] output` selects the
//! profile and puts nextest's report store there, so the project's own nextest
//! configuration is untouched. The `cargo` named by the `CARGO` environment
//! variable is used, as Cargo itself does for subcommands, or else `cargo`.
mod junit;

use super::{FunctionId, Plan, RunnerResult, Target, TestOutcome, identity};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

/// The nextest release this engine is tested against.
pub const NEXTEST_VERSION: &str = "0.9.151";
const PROFILE: &str = "anchorbook-verify";
/// `NextestExitCode::TEST_RUN_FAILED` indicates that one or more tests failed.
const TEST_RUN_FAILED: i32 = 100;

/// nextest's binary identity for a crate target.
fn binary_id(function: &FunctionId) -> String {
    match &function.target {
        Target::Lib => function.package.clone(),
        Target::Bin(name) => format!("{}::bin/{name}", function.package),
        Target::Test(name) => format!("{}::{name}", function.package),
    }
}

/// A filterset selecting exactly `tests`.
pub(super) fn filter(tests: &[&FunctionId]) -> String {
    tests
        .iter()
        .map(|f| format!("(binary_id(={}) & test(={}))", binary_id(f), f.path()))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn read_report(path: &Path, status: ExitStatus) -> Result<junit::Cases, String> {
    let Some(code @ (0 | TEST_RUN_FAILED)) = status.code() else {
        return Err(format!("ended with {status}"));
    };
    let xml = fs::read_to_string(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            format!("produced no report (exit {code})")
        } else {
            format!("produced an unreadable JUnit report ({error})")
        }
    })?;
    junit::parse(&xml, code == TEST_RUN_FAILED)
        .map_err(|error| format!("produced unusable JUnit (exit {code}): {error}"))
}

/// Files whose contents define the run's inputs: the configured sources and the
/// manifests and lockfiles of the packages with linked tests.
pub(super) fn input_paths(plan: &Plan) -> Vec<PathBuf> {
    let mut paths = plan.settings.sources.clone();
    let verification_manifests = plan
        .settings
        .verus
        .iter()
        .flat_map(|settings| &settings.targets)
        .map(|target| &target.manifest);
    for manifest in plan.manifests.values().chain(verification_manifests) {
        paths.push(manifest.clone());
        // Build scripts select proof configuration and are evidence inputs too.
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
            if dir == plan.base {
                break;
            }
            directory = dir.parent();
        }
    }
    paths
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

/// The installed nextest's version line, or `None` when it cannot run.
pub(super) fn version() -> Option<String> {
    let output = Command::new(cargo())
        .args(["nextest", "--version"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    String::from_utf8(output.stdout)
        .ok()?
        .lines()
        .next()
        .map(str::to_owned)
}

/// Run the plan's linked tests. Returns the result and the nextest version used.
pub(super) fn run(plan: &Plan) -> (RunnerResult<TestOutcome>, Option<String>) {
    if !plan.settings.runners.iter().any(|r| r == "nextest") {
        return (
            RunnerResult::NotRun("nextest is not listed in [verification] runners".into()),
            None,
        );
    }
    if plan.tests.is_empty() {
        return (RunnerResult::Ran(BTreeMap::new()), None);
    }
    let Some(version) = version() else {
        return (
            RunnerResult::NotRun(format!(
                "cargo-nextest is not installed; install it with `cargo install cargo-nextest --version {NEXTEST_VERSION} --locked`"
            )),
            None,
        );
    };
    let result = run_packages(plan);
    (result, Some(version))
}

fn run_packages(plan: &Plan) -> RunnerResult<TestOutcome> {
    let directory = plan.settings.output.join("nextest");
    let store = directory.join("store");
    let tool = directory.join("tool.toml");
    let report = store.join(PROFILE).join("junit.xml");
    let written = fs::create_dir_all(&directory).and_then(|()| {
        fs::write(
            &tool,
            format!(
                "# Written by anchorbook verify for its own runs.\n[store]\ndir = {}\n\n[profile.{PROFILE}]\nfail-fast = false\n\n[profile.{PROFILE}.junit]\npath = \"junit.xml\"\n",
                toml_string(&store.to_string_lossy())
            ),
        )
    });
    if let Err(error) = written {
        return RunnerResult::Unusable(format!(
            "cannot write runner output under {}: {error}",
            directory.display()
        ));
    }
    let inputs = input_paths(plan);
    let before = identity::snapshot(&inputs);
    let mut by_package: BTreeMap<&str, Vec<&FunctionId>> = BTreeMap::new();
    for test in &plan.tests {
        by_package.entry(&test.package).or_default().push(test);
    }
    let mut outcomes = BTreeMap::new();
    for (package, tests) in by_package {
        let Some(manifest) = plan.manifests.get(package) else {
            continue;
        };
        // An earlier report must never be read as this run's.
        if let Err(error) = fs::remove_file(&report)
            && error.kind() != io::ErrorKind::NotFound
        {
            return RunnerResult::Unusable(format!(
                "cannot clear the previous nextest report {}: {error}",
                display(&report, &plan.base)
            ));
        }
        let log = directory.join(format!("{package}.log"));
        let mut tool_option = OsString::from("anchorbook:");
        tool_option.push(&tool);
        let output = Command::new(cargo())
            .current_dir(&plan.base)
            .args(["nextest", "run", "--manifest-path"])
            .arg(manifest)
            .args([
                "--locked",
                "--no-fail-fast",
                "--no-tests=pass",
                "--run-ignored",
                "all",
                "--profile",
                PROFILE,
                "--tool-config-file",
            ])
            .arg(&tool_option)
            .arg("-E")
            .arg(filter(&tests))
            .output();
        let output = match output {
            Ok(output) => output,
            Err(error) => {
                return RunnerResult::Unusable(format!("cannot start cargo nextest: {error}"));
            }
        };
        let mut text = output.stdout.clone();
        text.extend(&output.stderr);
        let _ = fs::write(&log, &text);
        let cases = match read_report(&report, output.status) {
            Ok(cases) => cases,
            Err(reason) => {
                return RunnerResult::Unusable(format!(
                    "cargo nextest for package `{package}` {reason}; see {}",
                    display(&log, &plan.base)
                ));
            }
        };
        for test in tests {
            if let Some(outcome) = cases.get(&(binary_id(test), test.path())) {
                outcomes.insert(test.clone(), *outcome);
            }
        }
    }
    if identity::snapshot(&inputs) != before {
        return RunnerResult::Unusable(
            "sources, manifests, or lockfiles changed during the run, so its results may not describe the current files".into(),
        );
    }
    RunnerResult::Ran(outcomes)
}

/// A TOML basic string holding `value`.
fn toml_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn display(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn paths_become_toml_strings_that_read_back_unchanged() {
        for path in ["/tmp/a b", "C:\\dir\\x", "quote\"d", "tab\tnew\nline", "é"] {
            let text = format!("dir = {}\n", super::toml_string(path));
            let document = toml_edit::Document::parse(text.as_str()).unwrap();
            assert_eq!(document.get("dir").unwrap().as_str(), Some(path), "{text}");
        }
    }
}
