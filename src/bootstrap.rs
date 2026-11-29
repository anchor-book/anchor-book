//! Explicit installation and update of the engine-owned section in `AGENTS.md`.
//!
//! Planning is read-only. Inspect the original and proposed bytes before calling
//! [`Plan::apply`]. The installer never executes the supplied project command,
//! guesses ownership of unmarked prose, or creates an optional `CLAUDE.md`.
mod files;
mod managed;

use crate::configuration::Configuration;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::{
    fmt,
    path::{Path, PathBuf},
};

const TEMPLATE: &str = include_str!("../templates/agent-bootstrap.md");

/// Project-selected bootstrap inputs. Paths passed here follow the caller's cwd.
#[derive(Clone, Debug)]
pub struct Options {
    /// Intended `AGENTS.md` destination, in an existing directory.
    pub agents: PathBuf,
    /// Complete configured contract command, run by the agent from that directory.
    /// This is a single line recorded verbatim, not executed or shell-parsed here.
    pub command: String,
    /// Exact, uniquely occurring whole-line passage to migrate from an unmarked file.
    pub replace: Option<Vec<u8>>,
}

/// A located conflict or operational failure. No conflict authorizes an overwrite.
#[derive(Debug)]
pub struct Error {
    /// File associated with the failure.
    pub path: PathBuf,
    /// One-based line, when the failure concerns a located managed section.
    pub line: Option<usize>,
    /// Explanation and, where applicable, recovery guidance.
    pub message: String,
    /// Files already replaced if a later I/O failure interrupted application.
    pub applied: Vec<PathBuf>,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path.display())?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
        }
        write!(f, ": {}", self.message)?;
        if !self.applied.is_empty() {
            write!(
                f,
                "; already updated: {:?}; rerun bootstrap to reconcile remaining files",
                self.applied
            )?;
        }
        Ok(())
    }
}
impl std::error::Error for Error {}

fn error(path: &Path, line: Option<usize>, message: impl Into<String>) -> Error {
    Error {
        path: path.to_owned(),
        line,
        message: message.into(),
        applied: Vec::new(),
    }
}

/// Original and proposed contents of an instruction file.
#[derive(Debug)]
pub struct FileChange {
    path: PathBuf,
    before: Option<files::Snapshot>,
    after: Vec<u8>,
}

impl FileChange {
    /// Canonical destination (its final component may not exist yet).
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// Original bytes, or `None` when the file was absent.
    pub fn original(&self) -> Option<&[u8]> {
        self.before.as_ref().map(|s| s.bytes.as_slice())
    }
    /// Proposed complete file contents.
    pub fn proposed(&self) -> &[u8] {
        &self.after
    }
    /// Whether installing this plan needs to replace or create this file.
    pub fn is_changed(&self) -> bool {
        self.original() != Some(self.proposed())
    }
}

/// A read-only plan, bound to the observed configuration and instruction files.
#[derive(Debug)]
pub struct Plan {
    destination: PathBuf,
    config: PathBuf,
    configuration: Vec<u8>,
    protected: Vec<PathBuf>,
    changes: Vec<FileChange>,
    // Keep absence as a precondition too: never overwrite a newly created CLAUDE.md.
    claude_absent: bool,
}

impl Plan {
    /// Proposed files, including any already-current file that was inspected.
    pub fn files(&self) -> &[FileChange] {
        &self.changes
    }
    /// Whether all inspected files are already current.
    pub fn is_current(&self) -> bool {
        self.changes.iter().all(|c| !c.is_changed())
    }

    fn validate(&self) -> Result<(), Error> {
        let agents = files::destination(&self.destination)?;
        if agents != self.changes[0].path {
            return Err(error(
                &self.destination,
                None,
                "destination resolution changed; make a new plan",
            ));
        }
        if std::fs::read(&self.config).map_err(|e| error(&self.config, None, e.to_string()))?
            != self.configuration
        {
            return Err(error(
                &self.config,
                None,
                "configuration changed; reload it and make a new plan",
            ));
        }
        let configuration = crate::configuration::load(&self.config)
            .map_err(|e| error(&self.config, None, e.to_string()))?;
        if protected_paths(&configuration) != self.protected {
            return Err(error(
                &self.config,
                None,
                "configured path resolution changed; reload it and make a new plan",
            ));
        }
        for change in &self.changes {
            files::protect(&change.path, &self.protected)?;
            if files::read(&change.path)? != change.before {
                return Err(error(
                    &change.path,
                    None,
                    "file changed after planning; make a new plan",
                ));
            }
        }
        let claude = agents.with_file_name("CLAUDE.md");
        if self.claude_absent && files::read(&claude)?.is_some() {
            return Err(error(
                &claude,
                None,
                "file appeared after planning; make a new plan",
            ));
        }
        Ok(())
    }

    /// Apply after revalidating every observed file and staging complete replacements.
    ///
    /// Each rename is atomic; the set of files is not a filesystem transaction.
    /// An I/O error identifies any files already updated. Coordinate concurrent
    /// writers: there is no lock across the final validation and rename.
    ///
    /// # Errors
    /// Returns a located conflict if the plan is stale, or an I/O failure.
    pub fn apply(self) -> Result<(), Error> {
        self.validate()?;
        let mut staged = Vec::new();
        for change in self.changes.iter().filter(|c| c.is_changed()) {
            if change
                .before
                .as_ref()
                .is_some_and(|s| s.permissions.readonly())
            {
                return Err(error(
                    &change.path,
                    None,
                    "cannot update a read-only instruction file",
                ));
            }
            staged.push((change, files::Staged::write(change)?));
        }
        self.validate()?;
        let mut applied = Vec::new();
        for (change, staged) in staged {
            if let Err(mut e) = staged.commit(&change.path) {
                e.applied = applied;
                return Err(e);
            }
            applied.push(change.path.clone());
        }
        Ok(())
    }
}

/// Plan bootstrap installation against a freshly loaded configuration snapshot.
///
/// No file is written and no project command is executed. An existing adjacent
/// `CLAUDE.md` receives a reference only when none is present. The Book itself need
/// not exist yet; missing guidance is exposed in the generated instructions.
///
/// # Errors
/// Returns a located error for unsafe paths, ambiguous or edited ownership,
/// invalid command text, an inexact migration passage, or unreadable input.
pub fn plan(configuration: &Configuration, options: &Options) -> Result<Plan, Error> {
    let agents = files::destination(&options.agents)?;
    let protected = protected_paths(configuration);
    files::protect(&agents, &protected)?;
    let claude = agents.with_file_name("CLAUDE.md");
    files::protect(&claude, &protected)?;
    let before = files::read(&agents)?;
    let bytes = before.as_ref().map_or(&[][..], |s| s.bytes.as_slice());
    let owned = managed::existing(&agents, bytes)?;
    if owned.is_some() && options.replace.is_some() {
        return Err(error(
            &agents,
            None,
            "--replace is only for an unmarked legacy bootstrap",
        ));
    }
    let range = match (owned, &options.replace) {
        (Some(range), _) => Some(range),
        (None, Some(passage)) => Some(managed::migrate(&agents, bytes, passage)?),
        (None, None) => None,
    };
    let body = render(
        configuration,
        options,
        agents.parent().expect("canonical parent"),
    )?;
    let newline = managed::newline(range.as_ref().map_or(bytes, |r| &bytes[r.clone()]));
    let block = managed::block(&body, env!("CARGO_PKG_VERSION"), newline);
    let mut after = Vec::new();
    if let Some(range) = range {
        after.extend_from_slice(&bytes[..range.start]);
        after.extend_from_slice(&block);
        after.extend_from_slice(&bytes[range.end..]);
    } else {
        after.extend_from_slice(&block);
        if !bytes.is_empty() {
            after.extend_from_slice(newline.as_bytes());
        }
        after.extend_from_slice(bytes);
    }
    let mut changes = vec![FileChange {
        path: agents,
        before,
        after,
    }];
    let before = files::read(&claude)?;
    let claude_absent = before.is_none();
    if let Some(before) = before {
        let mut after = before.bytes.clone();
        if !has_reference(&String::from_utf8_lossy(&after)) {
            let newline = managed::newline(&after);
            if !after.is_empty() {
                if !after.ends_with(b"\n") {
                    after.extend_from_slice(newline.as_bytes());
                }
                after.extend_from_slice(newline.as_bytes());
            }
            after.extend_from_slice(format!("@AGENTS.md{newline}").as_bytes());
        }
        changes.push(FileChange {
            path: claude,
            before: Some(before),
            after,
        });
    }
    Ok(Plan {
        destination: std::env::current_dir()
            .map_err(|e| error(&options.agents, None, e.to_string()))?
            .join(&options.agents),
        config: configuration.path().to_owned(),
        configuration: std::fs::read(configuration.path())
            .map_err(|e| error(configuration.path(), None, e.to_string()))?,
        protected,
        changes,
        claude_absent,
    })
}

fn has_reference(text: &str) -> bool {
    let mut code = false;
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code = true,
            Event::End(TagEnd::CodeBlock) => code = false,
            Event::Text(text) if !code => {
                if text
                    .lines()
                    .any(|line| matches!(line.trim(), "@AGENTS.md" | "@./AGENTS.md"))
                {
                    return true;
                }
            }
            Event::Start(Tag::Link { dest_url, .. })
                if matches!(
                    dest_url.split(['#', '?']).next(),
                    Some("AGENTS.md" | "./AGENTS.md")
                ) =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

fn backticks(text: &str, minimum: usize) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat((longest + 1).max(minimum))
}

fn inline_code(text: &str) -> String {
    let ticks = backticks(text, 1);
    if text.starts_with(['`', ' ']) || text.ends_with(['`', ' ']) {
        format!("{ticks} {text} {ticks}")
    } else {
        format!("{ticks}{text}{ticks}")
    }
}

fn relative(root: &Path, path: &Path) -> Result<String, Error> {
    let base: Vec<_> = root.components().collect();
    let target: Vec<_> = path.components().collect();
    let shared = base.iter().zip(&target).take_while(|(a, b)| a == b).count();
    if shared == 0 {
        return Err(error(
            path,
            None,
            "bootstrap references must share a filesystem root",
        ));
    }
    let mut result = vec![".."; base.len() - shared];
    for c in &target[shared..] {
        let s = c
            .as_os_str()
            .to_str()
            .filter(|s| !s.chars().any(char::is_control) && !s.contains("anchorbook:bootstrap"))
            .ok_or_else(|| {
                error(
                    path,
                    None,
                    "bootstrap paths must be UTF-8 without control characters or bootstrap markers",
                )
            })?;
        result.push(s);
    }
    Ok(inline_code(&result.join("/")))
}

fn render(configuration: &Configuration, options: &Options, root: &Path) -> Result<String, Error> {
    if options.command.trim().is_empty()
        || options.command.chars().any(char::is_control)
        || options.command.contains("anchorbook:bootstrap")
    {
        return Err(error(
            &options.agents,
            None,
            "the contract command must be a nonempty single line without control characters or bootstrap markers",
        ));
    }
    let fence = backticks(&options.command, 3);
    let guidance = match configuration.project_guidance() {
        Some(path) => format!("Read the project guidance at {}.", relative(root, path)?),
        None => "No project-guidance page is configured. Follow any project guidance identified outside this section.".to_owned(),
    };
    let summary = relative(root, &configuration.source().join("SUMMARY.md"))?;
    let config = relative(root, configuration.path())?;
    let mut parts = TEMPLATE.split("{{");
    let mut output = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (key, rest) = part
            .split_once("}}")
            .expect("packaged template placeholder");
        output.push_str(match key {
            "command" => &options.command,
            "fence" => &fence,
            "guidance" => &guidance,
            "summary" => &summary,
            "config" => &config,
            _ => unreachable!("unknown packaged template placeholder"),
        });
        output.push_str(rest);
    }
    Ok(output)
}

fn protected_paths(configuration: &Configuration) -> Vec<PathBuf> {
    [
        configuration.path(),
        configuration.mdbook(),
        configuration.source(),
        configuration.output(),
    ]
    .map(Path::to_path_buf)
    .to_vec()
}
