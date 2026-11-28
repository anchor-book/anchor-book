# Rust Engine



## Anchors

> **`A-records-valid-authority`** (draft): **Every anchor resolves to valid authority**
> Property: The engine validates an anchor only when it cites at least one requirement or decision and every authority reference resolves unambiguously to a valid record of the declared kind. An accepted anchor may cite only accepted authorities. Invalid authority relationships produce diagnostics rather than a successfully validated inventory.
> Authority: `R-traceable-properties`
> - Criterion `required-authority` [test]: Accept anchors with a valid requirement or decision reference; reject missing or empty authority lists with an invalid-definition diagnostic.
> - Criterion `resolved-authority` [test]: Use independent fixtures with missing, wrong-kind, invalid, and ambiguous authority targets; return the expected located diagnostics and no validated inventory.
> - Criterion `compatible-status` [test]: Accept draft anchors citing draft or accepted authorities and accepted anchors citing accepted authorities; reject accepted anchors citing draft authorities with an incompatible-status diagnostic.
> - Criterion `formal-authority` [proof]: The production authority validator reports no violations if and only if every successfully decoded record satisfies the authority rules: nonempty anchor authority, distinct references, unique valid targets of the declared kind, and compatible acceptance states, including requirements cited by uncited decisions.
>   - Domain: The complete typed candidate collection, including empty authority lists, duplicates, missing or invalid targets, unknown identities, and incompatible statuses. Invalid relationships must not be excluded from the domain.
>   - Boundary: Executable authority-presence checks, target lookup, and validation across all records and references used by the engine.
>   - Assumptions: The verifier, solver, compiler, and standard-library contracts are trusted. No precondition may assume valid authority relationships. Decoding and conversion fidelity are integration obligations outside this proof.
>   - Exclusions: Parsing, candidate conversion, global identity checks, diagnostic classification and locations, inventory construction, and adapter failure propagation are covered by `production-integration` through tests.
> - Criterion `production-integration` [test]: The engine executes the verified authority-validation functions. Fixture assertions establish faithful parsing and candidate conversion, preserving identities, kinds, statuses, references, and invalid candidates. Global identity checks remain enforced; authority failures produce the expected located diagnostics and prevent a successful inventory or Book JSON. A successful inventory preserves the checked records and relationships. These integration boundaries are tested; required-authority, resolved-authority, and compatible-status provide additional behavioral tests.

> **`A-check-shared-typed-results`** (accepted): **Agents and Rust callers receive consistent format findings**
> Property: Engineers, agents, CI, and Rust integrations receive equivalent structural findings for the same Book inputs, so choosing an interface does not change the required repairs or whether the check passes. The library owns checking behavior and exposes findings, locations, scope, and errors as typed data; callers can distinguish structural failure from incomplete evaluation without parsing display text. The CLI and the mdBook preprocessor handle invocation and presentation through that library. Malformed user input does not cause the library to print, exit, or panic.
> Authority: `R-shared-checker`; `D-typed-check-results`
> - Criterion `equivalent-callers` [test]: Exercise the library, the actual CLI process, and the actual anchorbook md preprocessor process on the same passing, failing, and incomplete fixtures; assert equivalent outcomes, codes, locations, and evaluated scope against independent expectations.
> - Criterion `library-boundary` [test]: Inspect errors through public types and preserved causes; exercise malformed inputs through a library caller and assert returned errors with no output, process exit, or panic.

## Authority proof

Verus proves the `formal-authority` criterion of
[`A-records-valid-authority`](#A-records-valid-authority) over the production
validator. The general method is in [Verification](verification.md#proofs-that-match-the-design);
this section records the engine's claim and boundary.

**Claim.** The validator reports no violations if and only if every decoded
record satisfies the [authority rules](authority-definitions.md#validating-authority-relationships):
an anchor has at least one authority; every reference resolves to exactly one
candidate with its identity, and that candidate decoded successfully and has the
declared kind; a record's references are distinct; and accepted records cite only accepted authorities. The rules cover
the requirements cited by decisions, including decisions no anchor cites. Proving
rejection as well as acceptance prevents a validator that meets a one-way safety
statement by rejecting everything.

**Domain.** The complete typed candidate collection, including empty lists,
duplicate identities, missing or invalid targets, undecodable candidates with or
without a recoverable identity, wrong kinds, repeated references, and
incompatible statuses. Preconditions supply only valid indices; none assumes away
these cases or the claim. This matrix guides assessment of the specification and the
integration tests; the proof quantifies over every collection, not these cases:

| Input | Authority result |
| --- | --- |
| Draft anchor with a nonempty list of distinct, valid requirement or decision targets | Accept; targets may be draft or accepted. |
| Accepted anchor with a nonempty list of distinct, valid, accepted authorities | Accept. |
| Anchor with no authorities | Reject, including in Prototyping. |
| Missing, invalid, ambiguous, wrong-kind, or repeated authority target | Reject. |
| Accepted anchor or decision citing a draft authority | Reject. |
| Decision with no requirements | Accept; requirements are optional for decisions. |
| Decision citing requirements, even if no anchor cites the decision | Check every reference under the same resolution and status rules. |

**Boundary.** The proof covers the functions the engine runs; ordinary builds
execute the bodies Verus verifies, and there is no proof-only validator.

| Boundary | Treatment |
| --- | --- |
| Authority lookup and validation | Proved: the seven executable functions in `src/records/authority.rs` against the specification, including collection traversal and every authority edge. |
| Line-grammar reading and candidate conversion | Tested and reviewed under `production-integration`: identity, kind, status, references, invalid candidates, and existing errors are represented faithfully. Parser correctness is not proved. |
| Inventory construction, duplicate-identity diagnostics, backlinks, and failure classification | Tested and reviewed: validation failures cannot become success, and located diagnostics and the all-or-nothing inventory are preserved. Which failure kind is reported, its wording, and its location are not proved. |
| Public library and mdBook adapter | Tested through the real API and process with independent valid and invalid fixtures: no successful partial inventory or Book JSON on invalid authority. |

`validate_authorities` has no preconditions, so its unverified caller in
`inventory.rs` owes it nothing. In return, its contract guarantees that each
violation names a decoded candidate and, unless authority is missing, one of that
candidate's references. With the tested conversion, which keeps candidates and
references in order, the caller's lookups of the violating record and reference
cannot fail. `validate_reference` has index preconditions, discharged by its
verified caller. The trusted base is the verifier, solver,
compiler, and the `vstd` contracts the code uses, such as string equality and the
character-sequence view of `String`. The proof does not establish that an
authority justifies a property or that a person approved a status; review does.

**Where the detail lives.** The module documentation of `src/records/authority.rs`
explains its call path, candidate model, and specification predicates. The root
`CONTRIBUTING.md` documents the pinned Verus release, the native command, the CI
job and its report check, and the mutation exclusions. The
[Formal Verification roadmap](../implementation-roadmaps/formal-verification.md)
records results and remaining review. The engine follows
[Shipping Verified Code](verified-code-packaging.md): its validator uses Verus's
attribute syntax through a repository-only proof manifest; the distributed crate
has no Verus dependency or public verification feature. Reading, checking,
and rendering a Book never run the verifier.

### CI proof selection

The required authority-proof check selects whether a fresh native campaign is needed before installing verifier tools. Pull requests compare the tested merge commit with its first parent; main pushes compare the selected validation revision with the previous main SHA from the push event, including every commit in that push. Manual runs and pushes without a baseline require a full campaign. An unreadable comparison fails selection rather than passing as an empty change.

Known prose files and descriptive manifest metadata may skip the campaign when no proof inputs change. Source, tests, embedded contract text, build inputs, verification machinery, configuration, navigation, and unclassified paths remain significant. Book Markdown chapters without blockquotes may skip; a changed chapter containing any blockquote in either revision requires proof, conservatively covering records, removals, and changes to their Markdown context without duplicating the record parser. This deliberately also verifies some prose edits in record-bearing chapters.

A selected campaign runs the complete authority proof and native acceptance checks. A valid skip passes the CI scope gate with an explicit notice but creates no proof artifact, reuses no earlier result, and supplies no new anchor evidence. Failed selection or a failed, incomplete, or cancelled required campaign cannot pass the check. Contributor instructions own the selected paths, commands, and tool versions.

## Package and adapters

The distributed Cargo package contains a library and a CLI: package
`anchor-book`, library `anchor_book`, and executable `anchorbook`.
An unpublished, isolated workspace under `verification/` verifies that same library
source with its own dependencies and lockfile. Confirm registry availability before release.

The library owns configuration resolution, the Book model, rules, findings, and
operations. The binary handles arguments, presentation, streams, and exit status.
A project integration test calls the library directly. The initial mdBook adapter
translates between mdBook's protocol and the shared record model.

[Record Rendering](record-rendering.md) establishes parsing, authority resolution,
and `anchorbook md`. The [configuration loader](configuration.md#library-interface)
resolves explicit project configuration; `anchorbook check` evaluates the
configured structure through the same library used by Rust callers. Compiling the
crate requires neither a valid Book nor rendered output.

Cargo supports [library and binary targets in one package](https://doc.rust-lang.org/cargo/reference/cargo-targets.html);
the binary uses the library's public API.

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false}}}%%
flowchart TB
    cli["CLI: arguments and output"] --> api["Library operation API"]
    tests["Project integration tests"] --> api
    md["mdBook adapter"] --> records["Read and validate typed records"]
    api --> records
    records --> render["Record presentation and links"]
    api --> load["Read and resolve configuration"]
    load --> inspect["Inspect Book files and navigation"]
    inspect --> evaluate["Evaluate rules on observed data"]
    evaluate --> report["Typed findings and evaluation scope"]
    report --> caller["Calling adapter formats or asserts results"]
    class cli,tests,md guide-context
    class api,records,render,load,inspect,evaluate,caller guide-build
    class report guide-design
```

## Internal boundaries

Organize the library by capability, each with a small interface and private
implementation modules.

The layout is:

```text
src/
  lib.rs                  Library entry point and initial API re-exports
  main.rs                 CLI entry point
  configuration.rs        Public configuration loader and validated layout
  configuration/          Private schema, path resolution, and errors
  checking.rs             Structural check, check_with_state, and public report APIs
  checking/               Observations, navigation, section selection, rules, and models
  checking/book_state.rs  Current source collection and independently available inventories
  contract.rs             AI Working Contract joined from the section files in contract/
  adapters/check.rs       Plain-text report formatting without process I/O
  adapters/book_state.rs  Bounded state presentation from captured observations
  adapters.rs             External protocol interfaces
  adapters/mdbook.rs       JSON input, validation, and Book transformation
  rendering.rs            Record and roadmap rendering operation and typed errors
  rendering/              Private HTML and link generation
  rendering/assets/       Record and milestone styles and print script, compiled in
  roadmaps.rs             Roadmap milestone reading, coverage levels, and validation
  verification.rs         verify: evidence states, claims, plans, and reports
  verification/           Private configuration, link reading, and input identities
  adapters/verify.rs      Plain-text verify report formatting without process I/O
  records.rs              Public record capability interface
  records/
    model.rs              Record types and chapter input
    lines.rs              Line-grammar record reader, proof scope, and line accounting
    inventory.rs          Identity, reference resolution, and backlinks
    diagnostics.rs        Record-specific findings and source locations
```

Each new capability, such as materialization, gets its own module. Do not create
empty modules or fold new capabilities into `records`.

The dependency direction is from operations and adapters toward shared models
and validation. `records` does not depend on rendering, command handling, or
mdBook. The rendering operation uses the record reader to obtain a validated inventory,
then presents it. The mdBook adapter translates input into that operation and owns
protocol serialization; the CLI owns process streams and exit statuses.
Record diagnostics remain within `records`; extract shared diagnostic primitives
only when another implemented capability demonstrates the need.

Callers can use `anchor_book::records`. The initial crate-root re-exports remain
available. Internal record modules use their capability's interface, and their
construction details are visible only within that capability.

| Boundary | Responsibility |
| --- | --- |
| Configuration | Deserialize input, validate its schema, and resolve paths and roles |
| Book inspection | Read files and parse navigation, retaining relevant source locations |
| Records | Read canonical blocks from supplied chapter text, decode typed records, and resolve authority relationships |
| Rules | Evaluate observed data without further filesystem access |
| Diagnostics | Represent findings, scope, and operational failures |
| Presentation | Render validated records and derived relationships without changing source files |
| Operations | Coordinate the preceding pieces for each supported operation |

Keep raw deserialization types separate from validated configuration. A caller
must not construct an apparently resolved configuration with unchecked fields.
Use private fields and validated construction where invariants matter.

Use `Path` and `PathBuf` for filesystem paths; text displayed to users is not a
path identity. Use enums for the initial finite set of section roles and result
states. Borrow inputs when an operation only needs to inspect them; own the
data that must survive in a returned report.

Start with synchronous Rust and explicit inputs. Avoid global configuration,
changing the process working directory, and a speculative plugin framework.
Internal data structures need not become public extension interfaces.

## Book relationship index

The [RFD relationship model](rfds.md#shared-relationship-model) composes existing
record and roadmap inventories with a distinct RFD reader into a shared Book
index. Its typed entities include RFDs, design sections, authorities, anchors and
criteria, roadmaps, and milestones. RFD disposition is separate from record
acceptance and milestone progress; authored references retain locations and
backlinks are derived.

RFD anchor changes carry typed add/revise/retire payloads. Proposed definitions
are keyed by proposal and intended record identity, with explicit current or
proposal-scoped references; they do not enter the current `RecordInventory`.
Sharing anchor field types must not make a proposed replacement a duplicate
current definition or a source of current authority or verification claims.

The existing record inventory remains the authority-validation boundary. A
proposal edge never becomes an `AuthorityReference`. Broader indexing neither
weakens that validation nor extends its proof claim. Operations supply observed
inputs; the index resolves them without filesystem or process access. CLI and
renderer views use the same index. Add capability modules when implementing this
work rather than empty modules or a separate persisted graph.

[RFD format 1](rfd-format.md) fixes the source and configuration boundary. The
reader parses the reserved TOML fences, retains locations through embedded record
decoding, and supplies proposal-scoped candidates to the index. Ordinary record
reading continues to exclude fenced content. Book-loading callers check enabled
collection ownership and reject unscoped live definitions in it before exposing
an inventory. Template commands return the packaged sources through a shared
library function without loading the Book or writing files.

## Record API

`read_records(&[Chapter<'_>]) -> Result<RecordInventory, RecordErrors>` is the
first library operation. `Chapter` borrows a path and source string; the caller
supplies the chapter inventory. Paths must be nonempty and unique. The operation
does not open files, load configuration, invoke mdBook, or run verification.

The returned inventory owns its validated data. Its private fields prevent
callers from bypassing validation; `get`, `records`, and `backlinks` expose read
access. Criteria expose required verification methods as typed values, preserving
authored order without implying verification results. Records retain typed anchor,
requirement, or decision data, definition and body byte ranges, and locations for
authority references. The renderer
replaces exactly those blocks and resolves links from the same inventory.
Backlinks contain sorted, unique IDs of direct referring records.

Raw Serde deserialization types remain private. Public types use `Path` and
`PathBuf` for filesystem paths, enums for finite states, borrowed inputs, owned
results, and `std::error::Error`. Callers do not need parser-specific types to
inspect records or failures.

An invalid inventory returns diagnostics, never a partially validated inventory.
Each diagnostic exposes a stable code, typed problem, explanation, source
location, and related locations; the line reader has no underlying parser cause to attach. Byte ranges are
half-open; lines and Unicode-scalar columns are one-based. Diagnostics are sorted
by path, byte position, code, and message. Record iteration is sorted by identity.
Both orders are independent of the caller's chapter order.

Invalid definitions retain their identity when it can be decoded reliably.
References to those definitions report an invalid target, rather than a missing
one. When a malformed definition's identity cannot be recovered, unresolved
references report that resolution is blocked by invalid input. Duplicate
identities never select an arbitrary winner.

### Toolchain and dependencies

The package uses **Rust 2024** with **Rust 1.88** as its minimum. Development uses
current stable Rust, selected by `rust-toolchain.toml`; CI checks the minimum and
current stable. The minimum accommodates the selected mdBook 0.5.4 summary parser.
The pinned Verus toolchain remains independent.

| Dependency | Purpose |
| --- | --- |
| `pulldown-cmark` 0.13 | Find code blocks the record reader skips, and render the inline subset of record field text; records are read by a line scanner, never by regular expressions over chapters |
| `toml_edit` 0.25, with `parse` and `serde` | Read `anchorbook.toml` with spans and decode it into the private configuration schema |
| `serde` 1.0 | Decode private schemas with required fields and rejection of unknown fields |
| `serde_json` 1.0 | Decode and encode mdBook protocol data while preserving unknown metadata |
| `mdbook-summary` =0.5.4 | Parse mdBook navigation behind the private checking adapter |
| `mdbook-core` =0.5.4 | Read file-based renderer settings and defaults without running tools |
| `syn` 2.0, with `full` and `parsing` only | Parse Rust sources to attach evidence-link doc comments to their functions; no proc-macro, printing, or Verus dependency |
| `proc-macro2` 1.0, with `span-locations` only | Source line numbers for links and findings |

`Cargo.lock` records the exact tested consumer dependencies. The private
`verification/Cargo.toml` owns `vstd =0.0.0-2026-10-18-0147` and the proof
configuration; it and its lockfile are excluded from publication. The adapter targets
only the repository's pinned **mdBook 0.5.4** preprocessor protocol and rejects
other versions explicitly. The checker uses the standalone summary/core crates,
without the mdBook driver, renderer, or server. Rendered Book output remains
unnecessary for engine compilation and independent tests. The CLI handles `check`,
`md`, renderer capability probes, `contract`, `verify`,
help, and version with a small explicit argument dispatch. Argument-parsing
dependencies can be reconsidered as more commands are implemented.

The crate is not
published until release metadata, packaging, and compatibility policy
are ready. Authority schema changes must update the design, records, and tests
together; schema flexibility does not mean accepting alternate current formats.

## Results and errors

Record operations accept supplied chapter text and locations and return a
validated inventory or diagnostics with source locations. Rendering uses that
inventory without reparsing definitions or independently resolving relationships.
The mdBook adapter handles protocol serialization; the CLI handles process streams
and exit statuses. The checking interface follows the same separation.

A successfully completed check returns a report, even if that report contains
structural violations. Missing required files follow the structural rules;
unexpected read failures and inputs that cannot be interpreted are operational
errors. A caller must distinguish these cases without parsing prose.

`checking::check(&Path)` accepts an explicit configuration path and returns
`Result<CheckReport, CheckError>`. Reports expose the outcome, scoped group states,
findings, configuration argument, and display path base. `CheckError::report`
provides partial results; underlying causes remain available per finding and
through the error source chain. A report includes the findings and evaluated
scope. An error identifies the failed operation and location and can retain
findings collected before the failure; these are partial, not a complete report.

Public errors implement `std::error::Error` and `Display`, preserving underlying
causes where applicable. Library functions do not print, exit the process, or
panic for malformed user input. The CLI owns presentation and status mapping.
Do not expose parser-specific types as the public diagnostic contract.

Return findings in a documented stable order, independent of filesystem
enumeration. Stable rule identifiers support assertions and integrations;
human wording can improve without changing rule identity. A serialized report
format would be a separately versioned interface, not an accidental dump of
internal types.

The [diagnostics design](check-diagnostics.md) defines the information carried
by these types and its CLI presentation. Keep diagnostic code, kind, locations,
expected/found conditions, help, and per-check outcomes available as data rather
than requiring Rust callers to parse rendered messages.

## Rust development conventions

Keep the public API small, with documented behavior, errors, and examples. Use
standard traits where useful; avoid speculative traits or generics. Follow the
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html).

For each implementation increment:

- Keep the declared minimum Rust version compatible with dependencies; exercise
  that version and stable Rust in CI.
- Choose focused dependencies for TOML, argument parsing, Markdown parsing, and
  the mdBook protocol; add navigation-reader dependencies when checking is built.
  Keep dependency choices and versions explicit in the implementation review.
- Run formatting, Clippy, unit and integration tests, and documentation tests
  for usable public examples.
- Test rule behavior with independent expected results, and test CLI status and
  file preservation through its actual process boundary.

The navigation reader uses `mdbook-summary = "=0.5.4"` through a private
adapter, as defined in [Structural Checking](structural-checking.md#navigation-parser).
Use its chapter hierarchy and the existing pulldown-cmark offset events for
supported-input validation and source locations. Keep parser types out of the
public checking API. No parser call may invoke preprocessors or mdBook's
file-creating loader; parser success alone does not establish conformance.

Package the required public core resources with the crate when those resources
are introduced. Installation must work without this development checkout.
Publishing metadata, license expression, packaged files, and compatibility
policy are part of release readiness.

### Mutation testing

Use cargo-mutants as a development tool, separate from engine dependencies and
Book builds. It runs the independent tests against temporary source mutations;
current-Book acceptance remains a separate check. The pinned tool and commands
are in root `CONTRIBUTING.md`, with shared settings in `.cargo/mutants.toml`.
Reviewed equivalent mutations, and mutations that only verification rejects, have
exact exclusions; no engine files are excluded.

Agents run tests locally, investigate findings against the goal design, correct test gaps or implementation defects, and repeat verification. On GitHub, pull requests mutate changed source, contract, and test lines. Changes to mutation settings or scope detection, build scripts, lockfiles, the toolchain, build-affecting manifest values, the private verification workspace, or Rust files outside the usual source and test trees require the full campaign. A main push with mutation inputs changed runs the full campaign, covering effects outside the changed lines. Every manual run also runs the full campaign. Ordinary tests precede mutation tests.

Manifest classification compares parsed TOML after removing only descriptive fields from `[package]`: description, documentation, homepage, repository, authors, keywords, categories, readme, license, and license-file. Unknown or inherited values remain significant, as do package identity, versions, dependencies, features, targets, profiles, lints, and arbitrary metadata. A missing or unparseable manifest requires the full campaign; an unreadable Git comparison fails scope detection. A descriptive manifest edit never hides accompanying source or build changes.

A PR or main push with only documentation or permitted manifest metadata changes passes the required mutation check with an explicit campaign-skipped result. Comparisons use the same event boundaries and failure handling as [CI proof selection](#ci-proof-selection). A skip supplies no mutation-coverage evidence. Timeouts, interrupted runs, and unbuildable mutations are not evidence that tests detected a fault. Equivalent-mutation exclusions require specific reasoning and review; the default is to preserve findings for investigation.

The [Mutation Testing roadmap](../implementation-roadmaps/mutation-testing.md)
separates usable local support from a full reviewed campaign, demonstrated CI,
and branch rules requiring success before merge. Every campaign runs
as four shards on separate runners, each with four workers and a 60-minute budget; the
required **Mutation tests** job passes only when every shard does. Adjust shards and
budgets from measured results without silently reducing scope. The contract retains the reusable testing policy;
tool versions and repository integration remain project guidance.

## Choices still open

Async runtimes and dynamic rules need concrete workflows before design.
