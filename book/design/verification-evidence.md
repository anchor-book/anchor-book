# Running Verification



This chapter defines the operation that produces the evidence described in
[Verification](verification.md). `anchorbook verify` reports the project's
progress toward its goal design: for
each anchor and each criterion's required methods, what current tests and proofs
establish. It finds the linked test functions and proof targets required by the
criteria in scope, runs them through the project's own tools, and reports each
criterion's state by design chapter and anchor. Proof targets are verified as
whole crates; the report distinguishes requested criteria from executed scope.

It is a status tool, not a gate. A Book describes a system that is still being
built, so unlinked or unsatisfied criteria are progress to report, not errors.
The same command serves an agent in the build loop, checking the anchor it is
working on after each change, and CI, reporting the whole Book. It complements
`check`, which evaluates Book structure only.

## Anchors

> **`A-verify-criterion-states`**: **A criterion is satisfied only when every required method passes in the current run**
> Property: For every anchor criterion in the evaluated scope, and each verification method it requires, verify reports exactly one state from a closed set. A criterion is satisfied only when every required method has passing evidence from the current run. Failed, inconclusive, missing, unlinked, or unevaluated evidence never counts as satisfied, and a satisfied criterion is reported as linked tests or proofs passing, not as proof that they are sufficient.
> Authority: `R-criterion-evidence`; `D-project-test-results-trusted`
> - Criterion `state-per-method` [test]: Independent fixtures produce each state for test and proof methods, including criteria requiring several methods with only some satisfied; assert the per-method and per-criterion states and that only fully satisfied criteria are satisfied.
> - Criterion `scope-and-limits` [test]: A run scoped to fewer methods or anchors reports the excluded parts as not evaluated, never as satisfied, and every report states what a satisfied criterion does not establish.
> - Criterion `all-criteria` [test]: Through the actual CLI and text/JSON reports, a fixture anchor with passing runtime checks and an unlinked compiler criterion is partial. Adding the missing link without a passing result still prevents satisfaction; missing, skipped, failed, unavailable, and excluded required results never satisfy the anchor. Only current passing results for every criterion satisfy it, and removing a required link makes it partial again.

> **`A-verify-progress-report`**: **Verify reports progress, not failure, for a Book in progress**
> Property: A completed verify run reports every anchor in scope, grouped by design chapter, with each criterion's state and its linked tests or proofs, and summary counts of satisfied, partial, failing, and unlinked anchors and criteria. Unsatisfied and unlinked criteria are reported as progress and do not make the run fail, unless the Book [claims](#A-verify-claims-evidenced) them; the run is incomplete only when it cannot evaluate the scope, such as invalid configuration, an invalid Book, or invalid records.
> Authority: `R-criterion-evidence`
> - Criterion `progress-output` [test]: For a fixture Book with satisfied, partial, failing, and unlinked anchors, the library and actual CLI report every anchor under its chapter with the expected states, links, and summary counts, and the CLI exits 0.
> - Criterion `incomplete-runs` [test]: Invalid configuration, structure, or records make the run incomplete with a located diagnostic and a nonzero exit; a runner that cannot build or start makes only its method inconclusive.

> **`A-verify-links-resolve`**: **Links between code and criteria cannot drift silently**
> Property: Every evidence link in the configured sources names an existing anchor criterion that requires the link's method, and every criterion requiring a linkable method has at least one link or is reported as unlinked. A link naming an unknown anchor or criterion, or a criterion that does not require its method, is reported at the link's source location.
> Authority: `R-criterion-evidence`; `D-evidence-links-in-code`
> - Criterion `link-findings` [test]: Fixtures with dangling anchor and criterion links, method mismatches, misplaced and duplicate links, and unlinked criteria each produce the expected located finding; correcting them removes it.

> **`A-verify-runs-linked-checks`**: **Verify runs linked checks in their declared scope and changes no sources**
> Property: Verify runs only the configured runners, selecting linked test functions and the complete proof targets required by criteria in scope, and reports what actually ran. It reads only results from that run, so its states describe the current inputs. A linked function absent, ambiguous, or skipped in the results has no evidence. Verify changes no Book or source files; runner output is written only under the configured output directory.
> Authority: `D-verify-runs-linked-checks`
> - Criterion `selected-run` [test]: With fixture runners that record their invocation, a scoped run selects exactly the linked tests and only the complete proof targets required by criteria in scope. The report identifies requested criteria, executed targets and features, and current inputs; earlier reports or changed inputs cannot produce satisfied evidence.
> - Criterion `source-preservation` [test]: Compare Book and source file contents and directory entries before and after passing, failing, and incomplete runs; they are unchanged, and runner output appears only under the output directory.

> **`A-verify-claims-evidenced`**: **Work the Book records as done must have current evidence**
> Property: When a roadmap milestone has status Complete, each anchor criterion that one of its completion criteria covers in full is claimed. Verify fails the run when a claimed criterion in its scope is not satisfied, naming the claiming milestone and the criterion's state, so work cannot be recorded as done while its evidence is missing, stale, or failing. Partial or no coverage claims nothing. A claimed method the run does not evaluate is reported as unchecked, never as satisfied.
> Authority: `R-criterion-evidence`; `D-completion-claims-checked`
> - Criterion `claim-failures` [test]: In a fixture Book, a Complete milestone covering a criterion in full fails the run when that criterion is unlinked, failing, or no-evidence, naming the milestone and state, and passes once linked tests pass; the same coverage in an In progress milestone, or Partial coverage in a Complete one, does not fail the run.
> - Criterion `unchecked-claims` [test]: A run scoped to fewer anchors or methods, or a method whose runner is unavailable, lists the claims it did not check and never reports them as satisfied; a full-scope run checks every claim.

## Using verify

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false}}}%%
flowchart LR
    caller["Agent, engineer, or CI"] --> verify["anchorbook verify"]
    book["Book records<br/>criteria and methods"] --> verify
    sources["Configured sources<br/>contracts and evidence links"] --> verify
    verify -->|"linked tests"| nextest["cargo nextest"]
    verify -->|"complete linked proof targets"| verus["Project's cargo verus"]
    nextest -->|"JUnit report"| verify
    verus -->|"JSON report"| verify
    verify --> report["Progress by chapter, anchor, and criterion"]
```

```sh
anchorbook verify --config anchorbook.toml [--anchor ID]... [--method test|proof]... [--format text|json]
                  [--skip-sensitivity] [--brief]
```

In the build loop, an agent runs `verify` with `--anchor <id>` after a change to
see that anchor's criteria against the current files; `--method test` skips proof
runs while iterating on tests, and `--skip-sensitivity` skips the slowest proof
guard, leaving it `not-evaluated`. CI runs it for the whole Book with every guard.

**Brief.** `--brief` runs no tools. For each criterion in scope it prints what an
agent needs before writing or changing its tests or proof: the statement and proof
scope, the required methods, the linked functions with their identities and modes,
current input identities, and each exclusion
with the criterion covering it and that criterion's linked tests. Exclusions that
name no covering criterion are listed as gaps. States that need a run are shown as
`not-evaluated`.

`verify` first reads the Book's chapters through the configured navigation and
its records through the record library. A structurally invalid Book or invalid
records make the run incomplete rather than reporting progress against them.

| Exit status | Meaning |
| --- | --- |
| `0` | The report completed and every claimed criterion it checked is satisfied |
| `1` | The report completed, and a [claimed](#claims-of-completion) criterion is not satisfied |
| `2` | Invalid invocation, configuration, Book, or records; no progress report |

`verify` is a library capability separate from `checking`, reusing
`configuration`, `records`, and the navigation reader. The library selects
functions, invokes runners, interprets their output, and returns the report as
typed data; the CLI handles invocation and presentation.

[Verification](verification.md#responsibilities) divides the work between the
project, Verus, Anchor Book, and review. Successful function verification does
not establish that its contract expresses the criterion or covers the system's
runtime path. Programmatic [guards](verification.md#guards) check specific limits;
[review](verification.md#review-and-verification) examines the design correspondence
outside verification state. A criterion also requiring tests remains unsatisfied
until those tests have current evidence.

## Evidence links

A link is a doc-comment line on a function, naming one anchor criterion:

```rust
/// anchorbook: A-check-observation-only#file-preservation
#[test]
fn checks_preserve_files_and_directory_entries() { /* ... */ }
```

The line `/// anchorbook: <anchor-id>#<criterion-id>` belongs to the function item
it documents. Rust treats a doc comment as a `#[doc]` attribute of that item, so
the parser attaches the link to its function without inferring position, and the
project needs no dependency. A link line may sit among other documentation lines.
One function may link several criteria, one per line. An ordinary
`// anchorbook:` comment is not a link; the engine reports it as a misplaced link
at its location rather than ignoring it, including a comment that follows code on
its line. A line's comment starts at its first `//` or `/*` outside a string
literal, so text inside strings, such as fixture source in a test, and a quoted
`///` inside a comment are never read as links. A link claims that the function addresses
the criterion; it does not show that the function is sufficient. Links are read
only from the configured source directories, and the engine derives the reverse
view from each criterion to its linked functions. Keeping links beside the code
means renaming or moving a function moves its link, and the Book records only
criteria.

**Method.** An ordinary function marked `#[test]` links the `test` method. A Verus
executable function with a verified contract, or a verified proof function, links
the `proof` method. A specification supplies claim context; its declaration alone
is not passing evidence. Membership in a `verus!` block does not determine the
function's mode. A misplaced link, or a link on an unsupported function form, is
a located finding.

**Witnesses.** A verified function whose link line ends with `witness <function>`
is the [vacuity witness](verification.md#A-verify-proof-nonvacuous) for the named
linked function of the same criterion. It constructs an input and calls that
function with it, so Verus checks the call against the function's preconditions;
a witness whose input cannot meet them fails verification. The runner confirms
that the witness calls the named function rather than trusting the link. A
witness is executable code that the system never runs, so the project compiles it
only under verification, for example with `#[cfg(verus_keep_ghost)]` and that cfg
declared for Rust's `unexpected_cfgs` check.

**Identity.** Each linked function is resolved by package, crate target, module
path, name, and verification mode, with its source location, and must match
exactly one result for the selected target and features. Equal names in different
modules or packages never select an arbitrary result; unsupported,
macro-generated, or ambiguous identities are reported rather than guessed. The
first implementation supports module-level functions, including those in inline
modules such as `mod tests`, in a Cargo package's `src/` (the library),
`src/main.rs` and `src/bin/` (binaries), and `tests/<name>.rs` or
`tests/<name>/main.rs` (integration tests). A function is a test when it carries
an attribute whose last path segment is `test`, such as `#[test]` or
`#[tokio::test]`, and verified when it carries `#[verus_spec]` or
`#[verus_verify]`, directly or inside `cfg_attr`. Links on methods, inside macro
invocations, in other files such as `tests/support/`, or on any other function
are located findings; `#[path]` module attributes and a `[lib] path` other than
`src/lib.rs` are not followed. Verus code takes two forms: functions inside
`verus!` blocks, which ordinary Rust parsers such as `syn` leave as macro tokens,
and ordinary Rust functions carrying Verus attributes such as `#[verus_spec(...)]`,
possibly under `cfg_attr`. Recognizing modes requires reading both.
The parser and its dependencies are selected and reviewed under the
[Rust dependency conventions](rust-engine.md#rust-development-conventions) and
the [proof-isolation goal](verified-code-packaging.md#proof-packaging-for-consumers).

## Evidence states

For each criterion in scope, each required method gets exactly one state. States
describe the current run only: reports from earlier runs are never inputs, and
inputs that change during the run make affected evidence inconclusive whatever
the runner reported.

| State | Test method | Proof method |
| --- | --- | --- |
| `satisfied` | Every linked test passed once | Every required target has a [complete result](#verus-runner), each linked function verified once in its expected mode, and every [guard](#proof-guards) holds |
| `failed` | A linked test failed | A linked function or witness failed verification, the target violated the trust policy, or a sensitivity survivor is unclassified |
| `inconclusive` | The runner could not build or run, or its results are malformed | Without a failure above: a required target has no complete result, verification failed outside the criterion's links, or a sensitivity run timed out |
| `no-evidence` | A linked test was absent, ambiguous, or skipped in usable results | A linked function was absent, ambiguous, in the wrong mode, or skipped in a complete result; a precondition has no witness; or a required guard has no result |
| `unlinked` | No test link names the criterion | No proof link names the criterion |
| `not-evaluated` | Outside the requested scope, or the runner is unavailable or unsupported | Outside the requested scope, the runner is unavailable or unsupported, or sensitivity was skipped |

Only `satisfied` counts as evidence. A criterion is `satisfied` when every
required method is satisfied, `partial` when some are, and otherwise takes the
first applicable state in the order `failed`, `inconclusive`, `no-evidence`,
`unlinked`, `not-evaluated`. An anchor is satisfied when all its criteria are,
partial when some are, and otherwise takes the same order. Aggregation includes
all authored criteria, including criteria with no links and methods excluded from
the requested run. Evidence for one criterion cannot satisfy another. Follow
[independent criteria](anchor-definitions.md#independently-verifiable-criteria)
to make all known obligations visible to this computation.

Reviews and approval records never contribute a method or guard result. A legacy
`review` declaration makes the Book invalid, with a diagnostic directing migration
to executable checks. An unavailable check stays outstanding.

## Running linked checks

Runners implement the [shared adapter boundary](verification.md#shared-verification-adapters). The engine and consuming projects use the same invocation and result interpretation for a supported verifier; project configuration selects its tools and targets.

`verify` runs only the configured runners, invoked the way the engine documents,
and reads only that run's output, written under the configured output directory.
A runner that is not installed leaves its method `not-evaluated`, with the reason.
A runner that cannot build or produces no usable report leaves its method
`inconclusive`. Neither stops the rest of the report.

### Test runner

| Run | Evidence for a link |
| --- | --- |
| `cargo nextest run` with a JUnit report, an exact filter for the linked tests, and ignored tests included | The linked test's report entry is present once, without `failure`, `error`, or `skipped` |

Each package run needs a complete nextest JUnit document. Its suite and report totals, when present, must agree with the testcase entries. Exit `0` requires zero failed or errored testcases. Exit `100` requires at least one and preserves the outcome of each linked test, including passes in the same run. A malformed report, a disagreement with the exit status, or any other runner exit leaves the test method `inconclusive`. A Complete milestone that claims the criterion in full then makes `anchorbook verify` exit `1`.

Stable `cargo test` has no machine-readable per-test output, so test runs use
nextest. The engine maps a linked test to its report entry by Cargo's and
nextest's naming: integration tests by their `tests/` file and function, unit
tests by their module path in the library. A link that maps to no entry, or to
several, has no evidence and is reported.

The runner supports cargo-nextest 0.9.151. It runs each package with
linked tests in scope once, with that package's manifest, `--locked`, an exact
filterset of `binary_id(=…) & test(=…)` terms, `--run-ignored all`,
`--no-fail-fast`, and `--no-tests=pass`, from the configuration directory. Its own
profile and report store come from a tool configuration it writes under
`[verification] output`, so the project's nextest configuration is unchanged; the
store is cleared before each run, so an earlier report is never read. It uses the
`cargo` that the `CARGO` environment variable names, as Cargo does for its
subcommands, or else `cargo`. nextest's binary names are the package for the
library, `<package>::<test>` for integration tests, and `<package>::bin/<name>` for
binaries. The report names the nextest version that ran. Builds go to the project's ordinary Cargo target directory.

Before running each package and before accepting its JUnit results, the runner compares the current files with the verification plan. The comparison covers the authored Book (including criteria and milestone claims), the configuration file, the sources and Cargo target files that resolve criterion-to-test links, and the selected packages' manifests, build scripts, and lockfiles. If an input changes or cannot be read, the runner names the affected path and reports the linked test evidence as `inconclusive`. A failed build or missing report also leaves the evidence `inconclusive`. A missing or unconfigured nextest leaves its method `not-evaluated`.

A linked test must establish its criterion from the inputs of the current run. An
ignored test that reads only current sources, such as an acceptance test of the
Book's records, can be linked; one that reads output a separate build produced
earlier, such as rendered pages, cannot, because that output may describe other
inputs.

### Trusting project test results

The project owns its tests: setup, assertions, internal execution, and the meaning
of their outcomes. Under [D-project-test-results-trusted](../authority/decisions.md#D-project-test-results-trusted),
Anchor Book treats the supported runner's result as authoritative for each linked
test. It checks that results identify the selected tests, come from the current
run, and satisfy the existing evidence-state rules. It does not inspect agent
activity or require a second execution report from project test code.

A passing result counts as passing test evidence even if the test internally
returns early. A skip reported by the runner remains no-evidence, and a reported
failure remains failed. If a project considers an early return an invalid pass,
its test or harness must express the intended outcome. Anchor Book does not
reinterpret a passing result from project logs or knowledge of its internals.

The project's choice to trust a test and link it to a criterion is distinct from
the engine's result handling. Known coverage limitations can be recorded and
reviewed by the project outside verification. Project tests must make executable
assertions about behavior; relaying a human or agent approval does not satisfy the
authoring contract. The runner does not inspect test internals to enforce this.
A satisfied test method reports passing linked tests, not independent proof of
their quality or sufficiency. Proof verification continues to require its own
contracts and programmatic guards.

### Verus runner

**Tools.** The project selects its Verus installation and verification toolchain
separately from its build toolchain. The runner checks the actual verifier
identity against the configured version and a supported report adapter. Support
starts with the release pinned for the engine's
[authority proof](rust-engine.md#authority-proof); another version is added only with
real passing and failing report fixtures and native-run acceptance. An
unsupported report version makes the proof method `inconclusive`.

**Scope.** Verus verifies whole crate targets, so a proof criterion in scope
selects its complete configured target, run with `cargo verus verify` and JSON
output. An anchor filter narrows the reported criteria, not the proof obligations
inside the target. Each required target runs once, and the report discloses its
package, target, and features, including verification beyond the requested
criteria. Other workspace and target forms require measured support; a
successful library-target run does not imply them.

The supported configuration is `[verification.verus]` with `version`, `rust-toolchain`, an optional `installation` directory, and `targets`. Each target declares `manifest`, `package`, `target = "lib"`, and `features`. Manifests resolve within the project; an explicit tool installation can be external. Without an installation directory the runner finds the tools on PATH. Actual Verus, Rust, and Z3 identities are checked and retained. An explicit installation must contain `verus`, `cargo-verus`, and `z3`; missing tools cannot fall back to another installation on PATH. The first adapter supports Verus 0.2026.10.18.7d82994, Rust 1.99.1, and Z3 4.16.0. Library names come from the Cargo manifest, including an explicit `[lib].name`. An alternate, unpublished proof manifest is supported when its library root resolves to the identical production file and module directory and it is the unique matching configured target. Its package name may differ; reports identify both the linked production package and the package selected for verification. A separate copy or redirected library is rejected. Both manifests, their lockfiles, and enabled build scripts contribute to input identity; changing them during verification makes its result incomplete. The [packaging design](verified-code-packaging.md) owns the configuration and executable-source correspondence obligations.

The first proof links use ordinary Rust functions with Verus contract attributes;
`#[verifier::proof]` identifies proof mode, including inside `cfg_attr`.
Links inside `verus!` macros remain unsupported and produce findings. This keeps
function attachment in the Rust parser while supporting both verified modes.

**Complete result.** A target result is complete when the command succeeds and a
supported report shows full-target verification with nonzero coverage and zero
verification errors. A successful command that produces no new report is not a
result. Missing, duplicate, skipped, partial, or malformed evidence never
satisfies the method.

**Linked and supporting failures.** Verus checks each function separately, using
the [contracts](https://verus-lang.github.io/verus/guide/requires_ensures.html)
of the functions it calls, so a linked caller can verify while a supporting
lemma's own proof fails. A linked function's own failure, or a trust-policy
violation, makes the method `failed`. A failure elsewhere in the target makes a
criterion linked only to passing functions `inconclusive`, and the report lists
the failing obligations and their locations. This directs repair without treating
a passing caller as established evidence.

**Trust policy.** The runner uses the engine proof's `--no-cheating` policy
initially. In the pinned release it rejects `assume`, `admit`,
`#[verifier::external_body]`, the project's own `assume_specification`,
`#[verifier::assume_termination]`, and calls to undeclared external functions in
the crates it applies to. It does not cover the contracts of `vstd` and other
dependencies, their broadcast lemmas, or dependency crates verified without the
flag. For each supported version, rejection of deliberate assumptions and trusted
project bodies is demonstrated before the policy is claimed. Reports record the
trusted compiler, verifier, solver, standard-library, and dependency contracts;
zero errors alone cannot establish the absence or adequacy of assumptions.
Unproved conversions, callers, diagnostics, and other excluded behavior keep
their test obligations.

**Fresh runs.** Proof runs use fresh target and report directories under the
configured output, with locked dependencies. Cache reuse is introduced only after
measuring runtime, with explicit applicability checks, and never silently
consumes an earlier report.

**Adapter.** Raw Verus report parsing stays private to the adapter, which
normalizes results into the typed evidence model used for tests. The expected
functions come from resolved links, in executable and proof modes. Native report
fixtures define the supported format; CI uses this adapter and has no separate
function inventory or result parser.

### CI proof gate

A CI job enforcing required proof targets uses an engine-owned gate backed by
the same runner as `verify`. Tool installation is explicit and pinned by the
project; invocation, report interpretation, and resolved function matching belong
to the engine. The workflow does not maintain another report parser or expected
function inventory.

`anchorbook proof --config PATH [--anchor ID]...` runs that gate over the selected
proof criteria. It returns a versioned JSON target report and exits 0 only when
the gate passes, 1 when the target evidence cannot pass, and 2 for invalid input.
The report retains input identities, actual tools, target invocations, function
results, and reasons; it omits raw source and proof-note payloads. Local raw logs
remain under the verification output directory. `verify` uses the same execution
and interpretation but retains its criterion-progress exit policy.

The gate succeeds only when every required target has a current complete result
from the expected verifier, under the trust policy, and each required linked
function is present exactly once in its expected mode and verified. A failed,
absent, stale, unsupported, skipped, or incomplete result cannot pass. The gate
also rejects an empty required scope. Invalid inputs and unavailable tools cannot
silently remove an obligation.

This gate establishes target verification against its contracts. It reports
criterion guards separately: a complete target does not satisfy
a proof criterion with outstanding obligations. The progress command retains its
[exit policy](#using-verify), including explicitly unchecked claims; exit 0 from
that command alone does not establish that the strict proof gate passed. Test-only
projects need no Verus installation or proof gate.

### Proof guards

The post-verification guard stage starts after a complete successful target
result; the trust policy is enforced during the original Verus run.
[Proof Guards](proof-guards.md) shows the timing and execution sequence. The
following sections define how each check produces evidence.

**Sensitivity.** For each linked executable function, the runner generates
changes to its executable statements and expressions: negated or constant
conditions, swapped comparison and boolean operators, replaced return values,
replaced arguments and constructed field values, replaced enum variants, and
removed calls that change state. Specifications, proof blocks, invariants, and
proof functions are not changed: a changed specification can only alter rules it
states, and every weakening still verifies, so only changes to code reveal
behavior the specification leaves unconstrained. Each change is applied in a fresh copy and
the complete target is verified once. A change that fails verification is
reported with the obligation that failed; one rejected only by overflow, bounds,
or termination obligations is reported as such, since the claim did not detect
it. A change that verifies is a survivor. The runner then runs the linked tests
of the criteria named in the exclusions against each survivor; a survivor they
detect is classified as excluded. Other survivors remain unresolved and fail the
method; a reviewer's equivalence judgment cannot clear them. Changes are identified
by function, location, and original and replacement text. Changes that do not build are unviable;
timeouts are inconclusive. The number of changes and the time budget are reported.
Ordinary mutation tools find no mutations inside `verus!` bodies and judge changes
only by tests, so the runner generates these changes with the same parser that
reads links and modes.

**Witnesses.** Each linked function with preconditions needs a linked witness
that verified in the same complete result. The report lists functions without
one.

**Current inputs.** The runner binds results to the evaluated criteria, source,
configuration, and tool identities, checking input snapshots before and after
execution. Changed inputs invalidate the affected evidence; no assessment file
can make a result current or supply a guard result.

## Claims of completion

The Book makes a claim about evidence in one place: a roadmap milestone with
status **Complete** whose completion criterion lists an anchor criterion with
**Full** coverage. Recording that milestone as done asserts that the criterion is
established, so `verify` checks it, under the
[completion-claims decision](../authority/decisions.md#D-completion-claims-checked).

- A claimed criterion that is satisfied in the run passes.
- A claimed criterion in any other state, including `unlinked`, fails the run with
  exit status `1`. The report names the claiming milestone, its completion
  criterion, and the anchor criterion's state.
- Partial and None coverage, and milestones in any other status, claim nothing;
  their criteria remain progress.
- A claim outside the run's scope, or on a method the run cannot evaluate yet,
  such as proof with an unavailable verifier, is listed as unchecked. It never
  counts as satisfied, and only a full-scope run with every method evaluated
  checks every claim.

`verify` reads roadmap status and coverage through the same roadmap reader the
renderer uses. Agents and CI therefore cannot mark work Complete without linked,
passing evidence, and a later regression in that evidence fails the run that
finds it. Unclaimed work stays a progress report.

## Report

The report lists chapters in navigation order with their anchors and criteria. Text headings show the anchor identifier and its verification state. Version 1 JSON retains the `status` field for compatibility. Its value is `"accepted"` for every Book anchor. The `state` field reports what has been verified.

```text
anchorbook verify: progress
scope: all anchors; methods test, proof

Structural Checking (design/structural-checking.md)
  A-check-observation-only — partial, 1 of 2 criteria
    file-preservation [test]: satisfied — 3 linked tests passed
    no-execution [test]: unlinked
  A-check-navigation-conformance — unlinked

summary: 18 anchors: 1 satisfied, 2 partial, 0 failing, 15 unlinked
         41 criteria: 5 satisfied, 1 failed, 35 unlinked
satisfied means linked tests and proofs passed in this run; it does not show
they are sufficient
files changed: none (runner output under target/anchorbook-verify)
```

Link findings, failed tests, and inconclusive runners appear in the report and do
not change the exit status. Reports follow the
[diagnostics conventions](check-diagnostics.md) for codes, locations,
deterministic order, and output without color.

### Structured output and retention

`verify --format json` emits one `anchorbook.verify` result with
`schema_version = 1` on standard output. Text remains the default. Both formats
present the same current evaluation and retain exit 0 for progress, 1 for an
unsatisfied completion claim, and 2 for incomplete evaluation. A valid JSON-mode
invocation returns a structured incomplete result when evaluation cannot proceed;
invalid CLI arguments print usage to standard error and run no checks.

The result contains requested scope, input identities, chapters, anchors and
criterion statements, per-method states and reasons, linked function identities
and locations, findings, completion claims, summary counts, and evidence limits.
Native proof-target results remain separate from criterion satisfaction. Locations
name their base explicitly: `book` for authored records and `configuration` for
code and structural findings. Unknown positions remain absent. The Book source
path connects those bases when evaluation succeeds.

The JSON projection belongs to the shared library adapter and performs no I/O.
It creates no report file or history; a caller can consume standard output,
pass the result directly, or redirect it to a temporary file. A schema version
identifies the format, not a requirement to retain successive runs. Consumers
must check that version and may not treat a saved result as current merely
because it parses. The build handoff below validates applicability when it
consumes evidence.

Local development needs only current results. CI may retain temporary diagnostic
artifacts under an explicit expiration policy. Durable completion evidence belongs
in the roadmap: tested revisions, checks, outcomes, coverage, and limitations.
Preserve a full report only when a concrete evidence need justifies it. Report
history, automatic uploads, and durable storage are not prerequisites for the
coding workflow. Raw process logs are not embedded. Diagnostic text is preserved, including any
paths it names; review project-authored text and diagnostics before publishing
selected results. Structured location fields use the declared relative base,
with null paths when a location cannot be expressed under that base.

### Run identity

Each result retains the information needed to assess its scope:

| Information | Content |
| --- | --- |
| Inputs | Content identities for the evaluated criteria, configuration, code, and lockfile; revision and dirty state when Git is available. |
| Selection | Requested anchors and methods, actual packages/targets/features, and resolved function identities and modes. |
| Execution | Run identity, executed argument vector, exit status, and actual verifier, solver, and Rust toolchain versions. |
| Evidence | Target completeness, per-function results, assumptions, exclusions, and source locations; sensitivity changes, their outcomes, and their classifications. |

A Git revision alone does not identify uncommitted inputs, so relevant inputs are
snapshotted before and after execution. Local execution remains usable without
Git. Retained public artifacts omit private machine paths and raw source or
proof-note payloads.

### Book build evidence

The Book build supplies agents with the current state of deterministic checks and anchor evidence, under [A-build-current-evidence](system-overview.md#A-build-current-evidence). The library, CLI, versioned structured output, and rendered Book present the same evaluated model. Results retain stable identifiers, source locations, findings, per-method states, scope and limits, and checked or unchecked completion claims. The rendered Book shows this evidence beside criteria and keeps it separate from the agreed design and recorded milestone status.

The [Anchor Graph Viewer](anchor-graph-viewer.md#from-a-criterion-to-its-evidence) uses the same handoff to link a criterion to its checks and their run receipts. A receipt identifies an individual test execution or proof result within the assessed run. A check used by multiple criteria retains its identity and scope at each point of use. An unavailable result or supporting artifact has an explicit state or availability message.

The native project pipeline checks the Book, evaluates evidence, then hands the
completed report to rendering. Verification either invokes the configured tools
or consumes their reports from that pipeline run after validating their inputs
and executed scope. CI need not run the same tests twice. The mdBook preprocessor
never starts tests, proofs, or another Book build. Tests that require rendered
output run afterward and cannot supply evidence to the build they depend on.

The handoff binds results to the current Book inventory, configuration, code,
evidence links, lockfiles, and actual tool and selection identities.
Input snapshots cover uncommitted changes and are compared before and after
evaluation and rendering. A configured report that is absent, malformed, from an
unsupported schema, or mismatched makes the current-evidence build incomplete
with located diagnostics; an earlier successful artifact cannot stand in for it.
Missing, failed, skipped, and unevaluated methods inside a valid current report
retain their own states. Rendering does not change the completion-claim exit
policy or the separate strict proof gate.

Evidence integration is explicit in project build configuration. Record-only
rendering without that integration stays usable and labels verification as not
evaluated. It cannot imply that checks or verification ran. Results are derived
output; neither evaluation nor rendering writes them into authored Book sources.

## Configuration

```toml
[verification]
sources = ["src", "tests"]
output = "target/anchorbook-verify"
runners = ["nextest", "verus"]
```

`sources` are the directories scanned for links; `output` is where runner reports
are written;
`runners` lists the supported runners the project uses. Paths follow the existing
[path rules](configuration.md#paths). `output` must be separate from the Book, the
configured source directories. The section is required for
`verify` and ignored by `check`; its absence makes `verify` incomplete. `verify`
validates the section itself, so an invalid one never affects `check` or
record-only rendering. A build configured to consume evidence additionally
validates the report handoff described above.
Runner names are `nextest` and `verus`.
Content identities in reports are 64-bit FNV-1a hashes: stable identities for
recognizing changed inputs, not a security measure.

A project that verifies its own code also identifies here its Verus installation,
expected verifier version, verification Rust toolchain, and the manifest,
package, crate target, and features to verify;
[Project Integration](project-integration.md#formal-verification-in-a-project)
defines that use. Project manifests and source paths follow the containment rules
above; an explicitly selected tool installation may be outside the project root.


## Boundaries

- `verify` adds selection by criterion to the project's existing tools; it does
  not replace `cargo test`, the project's CI test jobs, or their commands.
- Its states describe linked results, not the property. Passing tests may still
  miss part of a criterion; reviewing sufficiency remains a design activity outside
  verification state.
- [Mutation testing](verification.md#tests-that-match-the-design) assesses test
  sensitivity and is not evidence for any method.
- Results are not written into Book sources. Agent reports and rendered evidence
  are derived from the same current evaluation through the build handoff.

## Open questions

Unresolved choices for this capability are tracked with their owning work in
[Open questions](../open-questions.md#evidence-integration).
