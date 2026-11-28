//! CLI invocation, streams, and exit statuses for engine adapters.
#[path = "cli/bootstrap.rs"]
mod bootstrap;
use std::{
    io::{self, Read, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "check") {
        return check(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "verify") {
        return verify(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "proof") {
        return proof(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "md") {
        return md(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "contract") {
        return contract(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "template") {
        return template(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "bootstrap") {
        return bootstrap::run(&args[1..]);
    }
    if args.len() == 1 && (args[0] == "--version" || args[0] == "-V") {
        return if writeln!(
            io::stdout().lock(),
            "anchorbook {} ({})",
            env!("CARGO_PKG_VERSION"),
            match env!("ANCHORBOOK_REVISION") {
                "" => "revision unknown",
                revision => revision,
            }
        )
        .is_ok()
        {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let help = "Anchor Book engine prototype\n\nUsage: anchorbook check --config PATH | verify --config PATH | proof --config PATH | md [supports html] | contract [--config PATH] | bootstrap --config PATH --agents PATH --command COMMAND [--check] [--replace FILE] | template project-guidance | --help | --version\n\nRecord reading is available through the Rust library.\nThe mdBook 0.5.4 HTML adapter is available through md; it checks structure before rendering.\ncheck reports structural findings and a bounded Book state view from current sources; it runs no project tools.\ncontract prints the common AI Working Contract; --config appends guidance for the configured phase.\ntemplate project-guidance prints a starter for project-owned working instructions without changing files.\nbootstrap installs or updates the engine-owned AGENTS.md section; --check compares without writing. General Book materialization is not implemented.\n";
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        return if writeln!(io::stdout().lock(), "{help}").is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let _ = writeln!(io::stderr().lock(), "Unknown or missing operation.\n{help}");
    ExitCode::from(2)
}

fn template(args: &[std::ffi::OsString]) -> ExitCode {
    if args.len() != 1 || args[0] != "project-guidance" {
        let _ = writeln!(
            io::stderr().lock(),
            "Usage: anchorbook template project-guidance"
        );
        return ExitCode::from(2);
    }
    if io::stdout()
        .lock()
        .write_all(anchor_book::templates::PROJECT_GUIDANCE.as_bytes())
        .is_ok()
    {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn contract(args: &[std::ffi::OsString]) -> ExitCode {
    let text = if args.is_empty() {
        anchor_book::contract::text().to_owned()
    } else if args.len() == 2 && args[0] == "--config" && !args[1].is_empty() {
        match anchor_book::configuration::load(std::path::Path::new(&args[1])) {
            Ok(configuration) => anchor_book::contract::for_phase(configuration.phase()),
            Err(error) => {
                let _ = writeln!(io::stderr().lock(), "{error}");
                return ExitCode::from(2);
            }
        }
    } else {
        let _ = writeln!(
            io::stderr().lock(),
            "Usage: anchorbook contract [--config PATH]"
        );
        return ExitCode::from(2);
    };
    if io::stdout().lock().write_all(text.as_bytes()).is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn md(args: &[std::ffi::OsString]) -> ExitCode {
    if args.len() == 2 && args[0] == "supports" {
        return if args[1] == "html" {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    if !args.is_empty() {
        let _ = writeln!(io::stderr().lock(), "Usage: anchorbook md [supports html]");
        return ExitCode::from(2);
    }
    // stdout carries only Book JSON; mdBook stops the build on any failure status.
    let result = (|| -> Result<ExitCode, Box<dyn std::error::Error>> {
        let mut request = String::new();
        io::stdin().read_to_string(&mut request)?;
        let config = anchor_book::adapters::mdbook::configuration_path(&request)?;
        let report = structural_report(&config);
        let outcome = report.outcome();
        if outcome != anchor_book::checking::Outcome::Passed {
            let text = anchor_book::adapters::check::format_report(&report);
            io::stderr().lock().write_all(text.as_bytes())?;
            return Ok(ExitCode::from(outcome.exit_code()));
        }
        // Use the same section selection as verification, including part siblings.
        let configuration = anchor_book::configuration::load(&config)?;
        use anchor_book::configuration::{SectionRole, SectionScope};
        let role = SectionRole::ImplementationRoadmaps;
        let output = match configuration.section_scope(role) {
            SectionScope::Chapter => {
                let root = configuration
                    .section(role)
                    .strip_prefix(configuration.source())?;
                anchor_book::adapters::mdbook::preprocess_with_roadmaps(&request, Some(root))?
            }
            SectionScope::Part => {
                let roadmaps = anchor_book::checking::section_chapters(&configuration, role)?;
                anchor_book::adapters::mdbook::preprocess_with_roadmap_chapters(
                    &request, &roadmaps,
                )?
            }
        };
        writeln!(io::stdout().lock(), "{output}")?;
        Ok(ExitCode::SUCCESS)
    })();
    match result {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::FAILURE
        }
    }
}

fn structural_report(config: &std::path::Path) -> anchor_book::checking::CheckReport {
    match anchor_book::checking::check(config) {
        Ok(report) => report,
        Err(error) => error.into_report(),
    }
}

fn check(args: &[std::ffi::OsString]) -> ExitCode {
    if args.len() != 2 || args[0] != "--config" || args[1].is_empty() {
        let _ = writeln!(io::stderr().lock(), "Usage: anchorbook check --config PATH");
        return ExitCode::from(2);
    }
    let observation = anchor_book::checking::check_with_state(std::path::Path::new(&args[1]));
    let outcome = observation.structure.outcome();
    let text = anchor_book::adapters::check::format_observation(&observation);
    let written = if outcome == anchor_book::checking::Outcome::Incomplete {
        io::stderr().lock().write_all(text.as_bytes())
    } else {
        io::stdout().lock().write_all(text.as_bytes())
    };
    if written.is_err() {
        ExitCode::from(2)
    } else {
        ExitCode::from(outcome.exit_code())
    }
}

fn verify(args: &[std::ffi::OsString]) -> ExitCode {
    use anchor_book::{VerificationMethod, verification};
    let usage = "Usage: anchorbook verify --config PATH [--anchor ID]... [--method test|proof]... [--format text|json]";
    let mut config = None;
    let mut format = None;
    let mut scope = verification::Scope::default();
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .and_then(|v| v.to_str())
            .filter(|v| !v.is_empty());
        match (flag.to_str(), value) {
            (Some("--config"), Some(path)) if config.is_none() => config = Some(path.to_owned()),
            (Some("--anchor"), Some(id)) => scope.anchors.push(id.to_owned()),
            (Some("--format"), Some(value @ ("text" | "json"))) if format.is_none() => {
                format = Some(value);
            }
            (Some("--method"), Some(method)) => match method {
                "test" => scope.methods.push(VerificationMethod::Test),
                "proof" => scope.methods.push(VerificationMethod::Proof),
                _ => {
                    let _ = writeln!(io::stderr().lock(), "{usage}");
                    return ExitCode::from(2);
                }
            },
            _ => {
                let _ = writeln!(io::stderr().lock(), "{usage}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(config) = config else {
        let _ = writeln!(io::stderr().lock(), "{usage}");
        return ExitCode::from(2);
    };
    let result = verification::verify(std::path::Path::new(&config), scope.clone());
    if format == Some("json") {
        let (value, code) = match result {
            Ok(report) => (
                anchor_book::adapters::verify::json_report(&report),
                report.exit_code(),
            ),
            Err(error) => {
                let absolute =
                    std::path::absolute(&config).unwrap_or_else(|_| config.clone().into());
                let base = absolute.parent().unwrap_or(std::path::Path::new(""));
                (
                    anchor_book::adapters::verify::json_error(&error, &scope, base),
                    2,
                )
            }
        };
        return match serde_json::to_string_pretty(&value) {
            Ok(text) if writeln!(io::stdout().lock(), "{text}").is_ok() => ExitCode::from(code),
            _ => ExitCode::from(2),
        };
    }
    match result {
        Ok(report) => {
            let text = anchor_book::adapters::verify::format_report(&report);
            if io::stdout().lock().write_all(text.as_bytes()).is_err() {
                return ExitCode::from(2);
            }
            ExitCode::from(report.exit_code())
        }
        Err(error) => {
            let _ = writeln!(
                io::stderr().lock(),
                "anchorbook verify: incomplete\n{error}"
            );
            ExitCode::from(2)
        }
    }
}

fn proof(args: &[std::ffi::OsString]) -> ExitCode {
    let mut config = None;
    let mut anchors = Vec::new();
    let usage = "Usage: anchorbook proof --config PATH [--anchor ID]...";
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .and_then(|v| v.to_str())
            .filter(|v| !v.is_empty());
        match (flag.to_str(), value) {
            (Some("--config"), Some(path)) if config.is_none() => config = Some(path),
            (Some("--anchor"), Some(id)) => anchors.push(id.into()),
            _ => {
                let _ = writeln!(io::stderr().lock(), "{usage}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(config) = config else {
        let _ = writeln!(io::stderr().lock(), "{usage}");
        return ExitCode::from(2);
    };
    match anchor_book::verification::proof(std::path::Path::new(config), anchors) {
        Ok(report) => {
            let code = report.exit_code();
            match serde_json::to_string_pretty(&report) {
                Ok(text) if writeln!(io::stdout().lock(), "{text}").is_ok() => ExitCode::from(code),
                _ => ExitCode::from(2),
            }
        }
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "anchorbook proof: incomplete\n{error}");
            ExitCode::from(2)
        }
    }
}
