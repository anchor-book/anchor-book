# Configuration



`anchorbook.toml` maps a project into the Book model. Directory names are project
choices. Role names describe responsibilities, independently of page titles.

## Anchors

> **`A-check-book-selection`** (accepted): **Check the intended Book wherever the caller starts**
> Property: An engineer or agent can select the intended Book explicitly and check its configured format without relying on conventional directory names or page titles. For the same configuration file and filesystem state, the selected Book, source, output, and section roles are the same regardless of the caller's working directory. Directory names and titles do not determine section roles.
> Authority: `R-configured-structure`; `D-explicit-configuration`
> - Criterion `invocation-directory` [test]: Invoke from different working directories with arguments naming the same configuration file; compare resolved paths, roles, and findings.
> - Criterion `alternative-layout` [test]: Check equivalent fixtures under book, docs, and md with different display titles; role interpretation and conformance are equivalent.

> **`A-check-configuration-validity`** (accepted): **Configuration problems cannot produce a misleading format check**
> Property: The checker reports invalid or unresolvable configuration so an engineer or agent can correct the intended layout before relying on structural findings. It never reports a pass from such input. Evaluation requires valid schema fields and distinct section mappings, paths within their declared roots, and separate source and output locations that neither coincide nor contain one another, including through symlink aliases.
> Authority: `R-repair-feedback`; `R-configured-structure`; `R-truthful-results`; `D-explicit-configuration`
> - Criterion `schema-rejection` [test]: Fixtures with missing or unknown fields, invalid types, unsupported versions, invalid project phases, and duplicate section mappings produce configuration errors identifying the affected field and expected form. Correcting the seeded errors permits structural evaluation; invalid configuration never produces a pass.
> - Criterion `path-boundaries` [test]: Reject empty or absolute paths, escapes, overlaps, and symlink aliases that violate containment or separation; include both directions of source/output containment.
> - Criterion `missing-paths` [test]: Accept a resolvable separate output that does not exist without creating it; classify a resolvable missing source as a structural violation and unresolved path relationships as errors.

## Initial schema

A minimal schema-1 configuration:

```toml
schema-version = 1

[project]
phase = "prototyping"

[book]
source = "book"
output = "target/anchorbook"
mdbook = "book.toml"

[book.sections]
design = "design/index.md"
authority = "authority/index.md"
implementation-roadmaps = "implementation-roadmaps/index.md"
```

All shown fields are required in the first schema. The `[verification]` section,
used only by `verify`, is defined in [Running Verification](verification-evidence.md#configuration); the `[engine]` version declaration is defined in [Project Integration](project-integration.md#running-the-engine). Reject unknown fields and
unsupported schema versions so a typo cannot silently change behavior. The loader
accepts `[verification]` without interpreting it; `verify` validates it.
The library rejects invalid input without creating or repairing configuration.

The three section roles are the initial required set. Each identifies a distinct local chapter at the top level of `SUMMARY.md`. A string mapping selects that chapter and its nested chapters. An explicit part mapping selects a navigation group through its first real chapter, as described below. Display titles can differ, and no role requires an index page. Later schemas can add more detailed roles and policies; the initial mapping does not establish semantic validity of requirements, decisions, or anchors.

## Navigation groups without index pages

A Book can present Design, Authority, and Implementation Roadmaps as plain mdBook part headings, with their chapters listed directly beneath them. `SUMMARY.md` owns both that presentation and the group boundaries. Configuration identifies each role by its first chapter's path, independently of the heading's wording or the directory name:

```toml
[book.sections]
design = { path = "design/system-overview.md", scope = "part" }
authority = { path = "authority/requirements.md", scope = "part" }
implementation-roadmaps = { path = "implementation-roadmaps/verification-evidence.md", scope = "part" }
project-guidance = "working-on-anchor-book.md"
```

```markdown
# Design

- [System Overview](design/system-overview.md)
- [Configuration](design/configuration.md)

# Authority

- [Requirements](authority/requirements.md)
- [Decisions](authority/decisions.md)

# Implementation Roadmaps

- [Verification Evidence](implementation-roadmaps/verification-evidence.md)
- [Project Integration](implementation-roadmaps/project-integration.md)
```

The mapping's `path` follows the existing section-path rules. `scope` is explicitly `chapter` or `part`; a string retains the original `chapter` meaning. A part mapping requires its path to be the first top-level numbered chapter after an mdBook part heading. Its scope includes every numbered chapter in that part, including nested chapters, and ends at the next part heading or the end of the numbered chapters. Separators do not end a part; unnumbered prefix and suffix chapters are outside it. Drafts and external links retain their ordinary navigation meaning and cannot serve as the mapped first chapter. A missing heading, a later, nested, or multiply aliased entry point, or overlapping roles produces a located structural finding rather than a guessed boundary.

All operations use the same section membership. In particular, roadmap validation, rendering, and verification include every roadmap in the selected group; moving from an index subtree to a part must not hide sibling milestones or their completion claims. For part mappings, the renderer receives the selected source paths and rejects a request that omits one, rather than silently rendering a smaller scope. Chapter paths, record and milestone identifiers, acceptance, status, and evidence keep their meaning through navigation changes.

This is an additive schema-1 form. Existing string mappings retain their subtree scope, including within parts; adopting a part is explicit. Older engines reject the table form, so update the selected engine before adopting it. Project guidance remains a single mapped page, and the separate draft RFD extension is not enabled by using parts. The `section` library accessor continues to return the mapped chapter path; its scope is exposed separately. Checking reports issues without migrating configuration, creating pages, or rewriting navigation.

## Project guidance section

Schema 1 also accepts `book.sections.project-guidance`, naming the engine-managed
[project guidance page](project-guidance.md#project-guidance):

```toml
[book.sections]
design = "design/index.md"
authority = "authority/index.md"
implementation-roadmaps = "implementation-roadmaps/index.md"
project-guidance = "working-on-anchor-book.md"
```

The guidance page follows the same containment, distinct-path, and top-level
navigation rules as the three required roles. Its title and filename are project
choices. A review guide or developer workflow belongs here, not in the roadmap
role. The field is optional for compatibility with existing schema-1 Books;
new setup and assigned reconciliation establish it. Omission never guesses a
page from navigation. Older engines reject the new field, so upgrade all entry
points before adding it. No operation silently migrates configuration or content.

## Optional RFD section

The [RFD structural extension](rfds.md#optional-book-structure) in schema 2 adds optional
`book.sections.rfds`, mapping a proposal index under the ordinary path rules.
The three initial roles remain required. The optional mapping both enables RFD
support and locates its index; no separate boolean or plugin package is needed.
Omitting it leaves RFD support off, even if an `rfds/` folder exists. Explicitly
mapped alternative locations support existing project layouts. Ordinary Book
checks continue to apply when this optional capability is disabled.

RFD roots and supporting chapters belong beneath that top-level index in
`SUMMARY.md`. [RFD compatibility](rfd-format.md#configuration-and-compatibility)
defines the upgrade: schema 1 remains supported without RFDs, schema 2 adds the
optional mapping, and old engines reject schema 2. Unknown fields remain errors
in versions that do not support them. Check every project entry point before
adopting the new configuration; checking performs no migration.

## Project phase

`[project].phase` selects the working expectations described in the
AI Working Contract (`anchorbook contract`, “Work in the project's phase”).
It belongs in `anchorbook.toml`, alongside the project's Book configuration;
mdBook's `book.toml` only configures rendering.

The field is required and accepts exactly one of these strings:

| Value | Meaning |
| --- | --- |
| `"port"` | Reconstruct an existing system and implement an agreed target. Scoped experiments may use draft design; implementation requires accepted governing design and authority. The configured contract adds port guidance. |
| `"prototyping"` | Explore design and implementation through assigned experiments; draft governing records are allowed. |
| `"building"` | Implement assigned roadmap work against accepted governing design and authority. |
| `"complete"` | Declare the defined goal system complete for a recorded scope and revision, supported by completion and verification evidence. |

Reject missing, unknown, or non-string values; do not silently choose a phase.
The repository's `anchorbook.toml` is the authoritative phase setting.
[Working on Anchor Book](../working-on-anchor-book.md#current-phase) directs agents
to that field. The contract defines phase behavior without declaring a project's
current value.

The configuration reader validates and exposes the phase as data. All
four phases use the same initial structural rules: porting and prototyping do not disable
layout checks, and a structural pass in Complete does not establish implementation
or verification.  The phase value expresses the chosen workflow; it is not evidence.

Phase transitions follow the
AI Working Contract (`anchorbook contract`, “Work in the project's phase”); their
scope and basis are recorded in the roadmap. Later development can begin a new iteration while preserving the prior
completed baseline. A scoped experiment alongside accepted work is described in
its roadmap and assignment; no per-capability override syntax is introduced here.

Port adds a value to the unpublished schema 1. Existing phase values retain their
meaning; earlier engines reject `port` and do not support configured contract
retrieval. Upgrade the project's engine and bootstrap command together before
selecting it. The engineer chooses when porting ends and the next phase; completing
a milestone does not imply that the selected port or source retirement is complete.
Source and target references, compatibility choices, and transition criteria
belong in the Book rather than additional configuration fields.

## Paths

Resolve source and output relative to the directory containing
`anchorbook.toml`. Resolve section paths relative to the source directory.
The CLI resolves its explicit configuration argument relative to the caller's
working directory once; no other paths depend on that directory. The loader
canonicalizes the configuration filename first, so a symlink to a configuration
uses the actual file's parent as its layout root.

For the first schema, require nonempty relative paths within the configuration
directory; section paths must stay within the source directory. Reject absolute
paths and escapes, including escapes through symlinks. Supporting Books spread
across other roots needs an explicit later design.

Source and output must be separate: neither may equal or contain the other.
Compare resolved locations, including existing symlink ancestors. An output
directory may not exist yet; resolve the existing portion and the remaining
components without creating it. If resolution cannot establish a safe relation,
return an error rather than assume separation. A missing source is a structural
finding when its intended location can be resolved.

This check describes the observed filesystem. A future writing operation must
revalidate paths and ownership immediately before applying changes.

## Library interface

`anchor_book::configuration::load(&Path)` reads an explicit configuration and
returns `Result<Configuration, Error>`. It reuses `toml_edit` and Serde; no new
dependency or CLI command is introduced. Private schema, path-resolution, and
error modules keep this capability separate from record parsing and rendering.

The validated configuration exposes its canonical file path, phase, resolved source/output, and section paths selected by `SectionRole`. `section_scope` distinguishes chapter subtrees from parts. After a passing check, `checking::section_chapters` selects the role's local source-relative paths in navigation order; a typed `SectionError` retains the affected path, explanation, and underlying cause when selection fails. Private fields prevent callers constructing unchecked values. Existing symlinks are resolved before comparing paths; missing suffixes are retained without creating directories. Dangling links, loops, inaccessible ancestors, and traversal through a file are resolution errors. Distinct section mappings are checked after resolution.

`SourceState` distinguishes a directory, a missing source, and an existing
non-directory source. The latter two are known structural defects for the future
checker, not configuration-load failures. Their section paths are retained as
intended locations without inspecting nonexistent descendants. Loading does not
check chapter existence, navigation placement, or mdBook settings. The structural
checker performs those operations; successful loading is not a structural pass.

Errors expose a stable category/code, configuration argument, field and UTF-8 byte
range when available, and an explanation of the expected input. Parser and I/O
causes remain available through `std::error::Error`. No library operation prints,
exits, repairs files, or invokes project tools. Observations are a snapshot;
future writing operations must revalidate them.

## Relationship to mdBook

The engine configuration expresses the intended source and output; mdBook's
configuration must resolve to the same locations.

**Where `book.toml` is.** `[book].mdbook` names the Book's mdBook configuration,
relative to the directory containing `anchorbook.toml` and within it, under the
same [path rules](#paths). A project whose repository already has another Book,
such as user documentation, can keep that Book's `book.toml` at the root and give
its Anchor Book its own, for example `mdbook = "anchor-book/book.toml"`, while
`anchorbook.toml` stays at the root, where configured source and verification
paths can reach the project's code. mdBook resolves `book.src` and
`build.build-dir` relative to the directory of its own `book.toml`; the check
compares those resolved locations with `book.source` and `book.output`.

The field is required, like the others, so no Book relies on an implicit
location. Loading resolves it without opening the file; the checker reads it, and a
missing file is a structural finding that points back to `[book].mdbook`.

| Anchor Book setting | mdBook setting |
| --- | --- |
| `book.source` | `book.src` |
| `book.output` | `build.build-dir` |

Interpret mdBook settings, including defaults, according to the declared
supported mdBook version. The initial check compares the file-based settings;
it does not claim to reproduce arbitrary environment or command-line overrides.
The later build adapter must make the effective settings it uses explicit.

`check` reports configuration drift without changing either file. Later,
materialization can reconcile the selected mdBook settings while preserving
unrelated configuration. The renderer continues to consume ordinary
`book.toml`; it need not understand Anchor Book's model.

Optional profiles, extensions, and cross-Book dependencies remain future schema
work. They do not make the
initial required roles optional.
