use anchor_book::{bootstrap, configuration};
use std::{
    ffi::OsString,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "Usage: anchorbook bootstrap --config PATH --agents PATH --command COMMAND [--check] [--replace FILE]";

pub(super) fn run(args: &[OsString]) -> ExitCode {
    let result = execute(args);
    match result {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::from(2)
        }
    }
}

fn execute(args: &[OsString]) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let (mut config, mut agents, mut command, mut replacement) = (None, None, None, None);
    let mut check = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--check" && !check {
            check = true;
            continue;
        }
        let target = match arg.to_str() {
            Some("--config") => &mut config,
            Some("--agents") => &mut agents,
            Some("--command") => &mut command,
            Some("--replace") => &mut replacement,
            _ => return Err(USAGE.into()),
        };
        if target.is_some() {
            return Err(USAGE.into());
        }
        *target = Some(args.next().filter(|s| !s.is_empty()).ok_or(USAGE)?);
    }
    let configuration = configuration::load(Path::new(config.ok_or(USAGE)?))?;
    let options = bootstrap::Options {
        agents: agents.ok_or(USAGE)?.into(),
        command: command.and_then(|s| s.to_str()).ok_or(USAGE)?.to_owned(),
        replace: replacement
            .map(|path| {
                std::fs::read(path).map_err(|e| format!("{}: {e}", Path::new(path).display()))
            })
            .transpose()?,
    };
    let plan = bootstrap::plan(&configuration, &options)?;
    let current = plan.is_current();
    let lines: Vec<_> = plan
        .files()
        .iter()
        .map(|change| {
            let action = if !change.is_changed() {
                "current"
            } else if check {
                "needs update"
            } else {
                "updated"
            };
            format!("{}: {action}\n", change.path().display())
        })
        .collect();
    if !check {
        plan.apply()?;
    }
    let mut stdout = io::stdout().lock();
    for line in lines {
        stdout.write_all(line.as_bytes())?;
    }
    Ok(if check && !current {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}
