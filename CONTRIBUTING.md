# Contributing

## Working on the Book

Write each prose paragraph on one source line, separated by blank lines, and use editor soft wrapping to read it. Preserve structural line breaks in lists, tables, code blocks, and records. The working contract’s “Keep the Book precise and concise” section supplies the shared authoring rule.

Install the versions used by the Book workflow:

```sh
cargo install mdbook --version 0.5.4 --locked
cargo install mdbook-mermaid --version 0.17.1 --locked
```

From the repository root, prepare diagram assets and build or preview:

```sh
mdbook-mermaid install .
mdbook build
mdbook serve --hostname 127.0.0.1 --port 3000
```

The Anchor Book preprocessor runs the structural checker on the configuration
named by `[preprocessor.anchorbook] config` before rendering any chapter. A failed
or incomplete check prints the `anchorbook check` report and stops `mdbook build`.
`mdbook serve` applies the same check on each rebuild and keeps serving the last
good output until the Book passes again. Record validation also runs during
preprocessing. Current-Book acceptance is a separate test; see below.

Edit sources under `book/`. Rendered output is in `target/anchorbook/`.
The Mermaid installer supplies `mermaid.min.js` and `mermaid-init.js`; these
reproducible assets are ignored by Git and generated in CI. Rerun the installer
when upgrading the pinned diagram preprocessor.

After building, `python tests/browser/anchor_graph.py` exercises the reader’s path from the Introduction through the graph to a definition and back. This optional browser check uses Python Playwright and its Chromium installation.

## Working on the engine

The crate uses Rust 2024 with a minimum supported Rust version of **1.88**.
Develop with current stable Rust, selected by `rust-toolchain.toml`; update it
with `rustup update stable`. The stable channel can advance independently of the
minimum version. Keep `Cargo.lock` checked in. CI tests Rust 1.88.0 and current
stable, with formatting on stable and Clippy on both. The pinned Verus toolchain
remains separate from this development policy.

```sh
rustup update stable
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
scripts/check-engine-independence.sh
cargo test --locked --test current_book -- --ignored
```

The ordinary test suite uses independent fixtures and does not need the Book.
The explicit `current_book` test reads this checkout's Book and checks properties
that hold for any valid Book: records read without diagnostics, every reference
resolves to its kind and matches the derived backlinks, chapter order changes
nothing, the configuration resolves, and the structural check passes. It does not
pin the Book's contents, so design changes need no test edits. It is ignored in the ordinary suite so a broken Book
cannot prevent engine development. The independence script tests a temporary
copy with the Book absent, an invalid definition, a missing chapter, and unsupported
navigation. Independent tests pass in each case; the appropriate acceptance check
rejects the seeded defects. It leaves the checkout untouched. The ordinary
`build_gate` test runs `anchorbook md` against fixture Books: a valid Book is
rendered, while structural failures (exit 1) and invalid or incomplete input
(exit 2) produce the check report, no rendered JSON, and no file changes.
Run the ordinary tests first to populate the dependency cache; the script is offline.

`anchor_book::read_records` accepts chapter text and returns a validated inventory
or located diagnostics. See [Rust Engine](book/design/rust-engine.md) for its
boundaries. `cargo doc --no-deps` builds the public API documentation.

The binary supports `anchorbook check --config PATH`, `anchorbook md`,
`anchorbook md supports html`, `anchorbook contract [--config PATH]`,
`anchorbook bootstrap --config PATH --agents PATH --command COMMAND`,
`anchorbook verify --config PATH [--anchor ID]... [--method test|proof]...`,
`anchorbook proof --config PATH [--anchor ID]...`,
help, and version. The
adapter targets **mdBook 0.5.4** and its HTML renderer. `anchorbook contract`
prints the common AI Working Contract; `--config PATH` adds guidance for the
configured phase, currently the Port section for `port`. Source files live in
`contract/`; see `contract/README.md`. Invalid configuration fails without printing
a partial contract; the command without arguments remains available for diagnosis.

`check` also reports the configured phase, record counts, and recorded milestone statuses. Its bounded list of open milestones links to their roadmap and governing sources. The structural result and state availability are reported separately. See [Book state](book/design/book-state.md) for the output limits and the `checking::check_with_state` library API.

Install or update this checkout's engine-owned startup section with:

```sh
cargo run --quiet --locked --bin anchorbook -- bootstrap \
  --config anchorbook.toml --agents AGENTS.md \
  --command 'cargo run --quiet --locked --bin anchorbook -- contract --config anchorbook.toml'
```

Add `--check` to compare without writing (0 current, 1 update needed, 2 invalid or conflicting). Run it after upgrading the engine or changing integration paths or commands. The selected command is recorded, never executed by installation; consumers supply their actual configured contract command, interpreted from the directory containing `AGENTS.md`. The engine creates that file when absent and updates only its marked section. It preserves project instructions and an existing `CLAUDE.md`, adding a missing `@AGENTS.md` reference there; it never creates `CLAUDE.md`. General Book materialization remains separate work.

For an unmarked legacy bootstrap, first save exactly the reviewed whole-line passage in a temporary file and add `--replace /path/to/passage.md`; use `--check` to validate the selection, then inspect the resulting diff after installation. The passage must occur once. Omit `--replace` on later updates. Local edits within an already managed section cause a conflict: move local additions outside the markers and restore the generated section before updating. The library's `bootstrap::plan` exposes original and proposed bytes for integrations that need a preview before applying. Neither installation nor contract retrieval edits other Book sources.

The configured `book.sections.project-guidance` page is
`book/working-on-anchor-book.md`. It owns local workflow and review instructions.
For a consumer starter, run `cargo run --quiet --locked --bin anchorbook --
template project-guidance`. This prints Markdown without changing files; reconcile
existing guidance rather than overwriting it. Map the adapted page and link it at
the top level of `SUMMARY.md` after upgrading the engine. Materialization remains
future work.

The Book's preprocessor entry runs the local binary through Cargo with locked
dependencies, after mdBook's include/link processing and before Mermaid. A first
build may need to download Cargo dependencies. The preprocessor reads the Book
for its structural check but does not fetch anything or write source files. Source edits rebuild through `mdbook serve`;
after Rust or theme changes, rebuild or restart the preview if needed.

The Book workflow's **Installed engine** job checks the path other projects use. It
installs the revision under test with
`cargo install --git <repository> --rev <commit> --locked anchor-book`, requires its
`anchorbook check` output, exit status, and `anchorbook contract` output to match
the in-repository build, and renders the Book with
`MDBOOK_PREPROCESSOR__ANCHORBOOK__COMMAND="anchorbook md"` before rendered-Book
acceptance. Reproduce it locally by installing from `file://` and this checkout's
`HEAD`.

After `mdbook build`, check the rendered record inventory, fields, and links,
including the combined print view:

```sh
cargo test --locked --test rendered_book -- --ignored --nocapture
```

This separate acceptance test reads `book/` and `target/anchorbook/` at runtime;
it does not build the Book. For another build destination, set
`ANCHORBOOK_TEST_OUTPUT`. Both Book acceptance tests support `ANCHORBOOK_TEST_BOOK`
to select another source directory. Build from those same sources before checking
output. Missing output fails with a build reminder; ordinary `cargo test` skips
these Book-dependent tests. No Python installation is required.

The Book workflow owns push, pull-request, and manual build triggers. Its
**Engine checks** job calls the local reusable Engine workflow, which checks
Rust 1.88.0 and stable, independent tests, current-Book acceptance, and then the failure
experiments, which assume a valid Book. **Build mdBook** depends on that entire job succeeding, runs
`mdbook build` (which applies the structural check), and checks rendered output
before uploading artifacts.
**Publish Book** depends on Build mdBook and only deploys from main outside a
pull request. Validation and build jobs check out the triggering revision; no
separate workflow's latest success is used as evidence. Engine also retains
manual standalone execution.

Failed, skipped, or cancelled prerequisites cannot authorize rendering or
publication. Proof and mutation workflows remain separate; this change does not
add merge protection or make their results prerequisites for Pages. Structural
Checking milestone 3 records the GitHub runs that demonstrate this dependency
chain for valid and deliberately broken Books.

The rendering check uses the engine's typed inventory and test-only HTML and URL
parsers. It checks relative local links without network access; external and
site-root URLs and visual accessibility still need separate review. Independent
record and renderer fixtures remain necessary because this acceptance test shares
the production record parser.

The generated record HTML is self-contained. The local theme supplies appearance
and a small print helper that opens record details for printing; it does not
parse records. Schema examples stay literal. Fields support code spans, emphasis,
strong emphasis, and links; known code-spanned record identifiers become links.
Unsupported Markdown and raw HTML remain literal, as the Record Rendering design
specifies.

Crate publication follows the [release procedure](#preparing-and-publishing-a-crate-release), including checks for the exact release revision and the initial registry bootstrap.

## Configuration loading

`anchor_book::configuration::load(&Path)` reads and resolves an explicit
`anchorbook.toml`. It is also the first step of `anchorbook check`; loading alone
does not establish structural conformance. See [Configuration](book/design/configuration.md#library-interface)
for the API, error and path behavior, and boundaries.

```sh
cargo test --locked --lib --test configuration
cargo test --locked --test current_book -- --ignored
```

Independent tests use disposable filesystem fixtures and subprocesses with different
working directories. They require neither this repository's configuration nor its
Book. The ignored current-Book suite separately reads the real configuration and
Book. The existing Engine workflow runs both suites on supported Rust toolchains.

## Structural checking

```sh
cargo run --locked --bin anchorbook -- check --config anchorbook.toml
cargo test --locked --lib --test checking
cargo test --locked --test current_book -- --ignored
```

The CLI uses `anchor_book::checking::check` and reports structural findings without
changing files. Exit 0 means the declared scope passed, 1 means structural defects,
and 2 means invalid invocation or incomplete evaluation. Completed reports go to
stdout; incomplete reports and partial findings go together to stderr.
The current-Book acceptance suite includes a separate structural check. Independent
fixtures cover the actual process, broken Books, and correction/recheck cases.

GitHub runs mutation tests on changed Rust lines. Use focused ordinary tests
during local development. For an agreed local mutation run, choose the affected
files and a resource budget, and use one worker.

## Evidence for criteria

Only `test` and `proof` are verification methods. Legacy `review` declarations
fail validation: define executable expectations and leave their evidence
outstanding until checks exist. Human or agent approval is not a test pass or a
proof guard. Design and specification reviews remain part of development.

```sh
cargo run --quiet --locked --bin anchorbook -- verify --config anchorbook.toml
```

`verify` reads the `[verification]` section of `anchorbook.toml`, the evidence
links (`/// anchorbook: <anchor-id>#<criterion-id>` on a test or verified
function) in its `sources`, and the Book, and reports every criterion's state by
chapter. It exits 0 when every claim it checked holds, 1 when a Complete
milestone's Full coverage names a criterion that is not satisfied, and 2 when it
cannot evaluate. It runs the linked tests in scope with cargo-nextest, pinned at
the version the engine supports:

```sh
cargo install cargo-nextest --version 0.9.151 --locked
```

For structured feedback while coding, use the same command with a scoped anchor:

```sh
cargo run --quiet --locked --bin anchorbook -- verify --config anchorbook.toml --anchor A-verify-progress-report --method test --format json
```

This emits one `anchorbook.verify` result, schema version 1, on standard output.
The library exposes the same projection as `adapters::verify::json_report` and
`json_error`. It includes criterion statements, definition and evidence-link
locations, current states, input identities, claims, counts, and limitations.
`complete` means evaluation completed, not that criteria passed or the system is
complete. JSON mode preserves the normal exit codes, including structured
incomplete results with exit 2; invalid CLI arguments still print usage to stderr.
Text is the default and can be selected with `--format text`.

Neither output format saves the aggregate result or its history; runners retain
their configured working output. Consume the result directly;
redirect it only when the workflow needs a temporary handoff or selected evidence.
The version names the format, not a history of results. The current command does
not import reports or attach evidence to rendered pages. Those consumers must
validate saved results against current inputs when implemented. CI retention
requires an explicit purpose and expiration policy. Durable milestone evidence
stays summarized in the Book; review authored content and diagnostics before
publishing any selected full result.

`--anchor <id>` and `--method test` narrow the run for the build loop. Without
nextest, linked tests show as not evaluated; ordinary `cargo test` and CI do not
need it. Configured Verus library targets run through the native proof runner;
criterion guards remain outstanding after target success. Runner
output, including each package's log, is under `target/anchorbook-verify/`.
`tests/verification.rs` uses a recording stand-in for `cargo` to exercise runner behavior. With the pinned nextest on `PATH`, run `cargo test --locked --test verification native_nextest -- --ignored` for the native build loop and the Book and configuration change regressions.

## Local authority proof

The production validator in `src/records/authority.rs` has a local Verus proof.
Use [Verus release 0.2026.10.18.7d82994](https://github.com/verus-lang/verus/releases/tag/release/0.2026.10.18.7d82994),
its bundled Z3 4.16.0, and the exactly pinned `vstd` dependency in Cargo.toml.
`vstd` is optional: the `verus` feature enables it and attaches the proof's
specifications, so ordinary builds and projects that depend on the engine need no
Verus crate.
Download the release archive for your platform, check its published SHA-256,
and add the extracted directory containing `verus` and `cargo-verus` to PATH.
The arm64 macOS archive used for local verification has SHA-256
`3fc56c58277b5f0999368f7b3a2b07ba4eb9ec2965454ce7a9f2769c0464d32b`.

The x86-64 Linux release archive and Z3 4.16.0's Linux release require glibc
2.39 or later. On an older Linux system, build both from source at the pinned
tags; Z3 4.16 needs a C++20 compiler with `<format>`, such as GCC 13 or later:

```sh
git clone --depth 1 --branch z3-4.16.0 https://github.com/Z3Prover/z3.git
(cd z3 && CXX=g++-14 CC=gcc-14 python3 scripts/mk_make.py && cd build && make -j"$(nproc)")
git clone --depth 1 --branch release/0.2026.10.18.7d82994 https://github.com/verus-lang/verus.git
cp z3/build/z3 verus/source/z3
cd verus/source && source ../tools/activate && vargo build --release
```

Substitute your distribution's names for the GCC 14 compilers. Add
`verus/source/target-verus/release` to PATH; it contains `verus`, `cargo-verus`,
`vstd`, and Z3. A source build is the same pinned version as the release but not
the same binary, so record local results as built from source; the GitHub proof
job uses the release archive.

Install the verifier's toolchain alongside the normal development toolchains:

```sh
rustup toolchain install 1.99.1 --profile minimal --component rustc-dev,llvm-tools
cargo run --quiet --locked --bin anchorbook -- proof --config anchorbook.toml --anchor A-records-valid-authority
```

The production functions are ordinary Rust carrying Verus attributes such as
`#[cfg_attr(anchorbook_verification, verus_spec(...))]`; specification functions
sit in a guarded `verus!` block. Only the unpublished `verification/` workspace
sets that configuration and depends on vstd. Its manifest points directly to
`../src/lib.rs`; ordinary dependencies must match the public manifest, while the
private lockfile stays separate. The published crate has no Verus feature or
dependency. The configuration may gate only specifications and proofs, never
executable code. Rust package tests reject source divergence and dependency leaks.

Verification uses Rust 1.99.1; ordinary engine builds require Rust 1.88 or later.
No Book build or wrapper script is required. `--no-cheating` rejects project
assumptions and trusted function bodies; the verifier, solver, standard-library
specifications, and Rust compiler remain trusted dependencies.

The `[verification.verus]` configuration pins the verifier and Rust toolchain,
manifest, package, library target, and features. Set its optional `installation`
directory or put the pinned tools on PATH. The engine checks actual Verus, Rust,
and Z3 identities, then verifies each required target once in a fresh directory
under `target/anchorbook-verify/`. It selects expected functions from their
`/// anchorbook:` links and checks modes, unique results, full-target success,
and current inputs. The JSON report's `complete` field and exit 0 mean target
contracts verified; missing tools and incomplete evidence fail the gate. Raw
logs stay in that directory, with their paths in the report. Reverify after changes to
code, specifications, conversion, or dependencies, and run ordinary tests for the
unproved integration boundaries.

Because the validator's bodies are ordinary Rust, cargo-mutants reaches them.
Five loop-counter mutations are excluded in `.cargo/mutants.toml`: they make a
loop run forever, so tests can only time out, while each loop's `decreases` clause
makes verification reject them. Mutation results assess the tests; a deliberate
code defect separately tests that the proof rejects it.

After changing the validator or its specification, demonstrate that the proof still rejects a defect: in a disposable copy, make a deliberate behavioral change, such as letting an anchor with no authority pass, confirm that verification fails, then verify the unchanged source again. A timeout or tool failure is inconclusive. Never weaken a specification or add an assumption to make a proof pass. The planned [sensitivity guard](book/design/verification.md#guards) automates this check.

### GitHub authority proof

`.github/workflows/proof.yml` defines **Formal verification / Authority proof** for PRs targeting `main`, pushes to `main`, and manual dispatch. Its scope check skips native verification for changes confined to `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `AGENTS.md`, `LICENSE`, permitted descriptive Cargo metadata, and Book Markdown chapters containing no blockquotes in either revision. `book/SUMMARY.md` and all unclassified inputs still require proof. Record-bearing chapters are conservatively treated as proof inputs even when only their prose changes; see [CI proof selection](book/design/rust-engine.md#ci-proof-selection). Scope selection runs before downloading tools. A valid skip supplies no new proof evidence or artifact.

When required, the campaign uses Ubuntu 24.04, the pinned Linux Verus archive with a SHA-256 check, and the verifier's Rust toolchain. Ordinary tests run on Rust 1.88.0 against the same checkout; the separate Engine workflow also checks stable Rust. No Book build is required.

The job calls `anchorbook proof` through the checkout's engine. The shared runner
requires exactly one supported report from each fresh target run, full-crate
verification, zero errors, nonzero coverage, and each linked function exactly
once in the expected mode. Missing, partial, malformed, stale, or unsuccessful
results fail the job. There is no separate workflow parser or function list.
The job also runs the native fixture acceptance for linked and supporting
failures, trust violations, and correction. Reproduce it locally with
`ANCHORBOOK_TEST_VERUS=<tool-directory> cargo test --locked --test proof_runner native_proof_failure_support_failure_trust_and_correction -- --ignored --nocapture`.

The job has a 20-minute budget and retains `authority-proof-results` for 14 days,
including failures where evidence is available. The artifact identifies the actual
checkout revision (the merge commit for a PR), run URL, tools, commands, exit codes,
assumptions, and selected proof results. Raw proof-note payloads are omitted;
native diagnostic locations and local log paths are in the report. Raw logs are
not uploaded. Cancelled or incomplete
runs are not passing evidence. Review the anchor interpretation and unproved
boundaries separately; a green job reports only its executable checks; review is outside verification state.

The [Verification Evidence roadmap](book/implementation-roadmaps/verification-evidence.md#verification-evidence-2)
records validation of the shared runner, the CI failure/correction demonstration,
and proof-state aggregation. The broader proof guards remain in milestone 6.
Earlier proof-workflow evidence remains in the Formal Verification roadmap.

## Mutation testing

Use [cargo-mutants](https://mutants.rs/) **27.1.0** to check whether the independent
tests detect changes to engine behavior. Install it with the development stable
toolchain; this developer tool does not change the engine's Rust 1.88 minimum.

```sh
cargo +stable install cargo-mutants --version 27.1.0 --locked
cargo +stable test --locked
# Optional local campaign, only with an agreed scope and resource budget:
cargo +stable mutants --jobs 1 --build-timeout 120 --file 'src/checking/rules.rs'
```

For an installation confined to this checkout, add `--root target/mutation-tools`
to the install command and prepend `target/mutation-tools/bin` to `PATH` when
running from the repository root.

`.cargo/mutants.toml` supplies locked Cargo dependencies, temporary source copies,
and a test timeout of five times the baseline duration, with a 30-second minimum.
The command limits each build to 120 seconds. It runs an unmodified baseline
before testing mutations. Do not use `--in-place` or skip the baseline. Ordinary
tests, including actual-process CLI tests, run for each mutation; the ignored
Book acceptance tests stay separate. One reviewed equivalent mutation in the
record reader's code-block line start is excluded; the configuration records why.
Five loop-counter mutations in `src/records/authority.rs` are also excluded, because
verification rejects them and tests can only time out; see the local authority
proof section. No engine files are excluded, and mutations that remove flags
remain in scope.

CI sets `CARGO_MUTANTS_MINIMUM_TEST_TIMEOUT=60` because four mutation workers share each runner. This gives the complete test suite for each mutant at least 60 seconds to finish. Set the same variable to reproduce that budget locally.

For a bounded local run, select the affected file or capability. For example:

```sh
cargo +stable mutants --list --file 'src/rendering/links.rs'
cargo +stable mutants --jobs 1 --build-timeout 120 --file 'src/rendering/links.rs'
```

A filtered run establishes results only for that scope. Include related behavior
when deciding scope; a changed-line-only run can miss effects elsewhere. The
unfiltered command covers the entire crate with the tool's supported mutations,
not every possible defect. Rust or test changes invalidate affected earlier results.

Choose local mutation runs for affected ordinary Rust behavior, including parsing, conversion, and error propagation. For the verified validator, run the proof as well as tests and mutations. Specification changes also need review against the anchor; a passing weaker claim is not equivalent assurance. Book or workflow-only changes need their relevant checks, not a new local mutation campaign on unchanged engine logic.

The GitHub mutation workflow uses `--in-diff` for every campaign. PRs compare the tested merge commit with its first parent. Main pushes compare the previous main SHA with the selected validation revision, including when release validation checks out the release PR head. This covers every commit in the push. A manual dispatch compares the selected revision with its first parent by default. Supply a full commit SHA in `base` to test a different range. An unavailable baseline fails the check.

When the comparison contains no changed Rust lines, the required mutation check reports a skip. A changelog, version bump, or lockfile update alone therefore needs no mutation shards. Build and test changes can affect behavior elsewhere. Use the bounded file command above when investigating those effects. The [authority-proof workflow](book/design/rust-engine.md#ci-proof-selection) makes its own scope decision. Run the scope tests with `python3 -B -m unittest discover -s .github/scripts -p 'test_*scope.py'` on Python 3.11 or newer.

Scope detection uses Python's standard-library TOML parser; Ubuntu 24.04 supplies a supported Python version. No Python dependency is added to the Rust crate.

Results are in ignored `target/mutants.out/`; the next run rotates the previous
results to `target/mutants.out.old/`. Preserve needed evidence before rerunning.
Review `outcomes.json`, `missed.txt`, `timeout.txt`, and the associated diffs/logs:

- **Caught:** a test failed; inspect the failure to confirm it detects the change.
- **Missed:** tests passed despite a mutation. Add a behavior-based test when this
  exposes a gap. If equivalent, document why it cannot change specified behavior.
- **Unviable:** the mutation did not compile; this is not test detection.
- **Timeout or tool failure:** inconclusive; investigate and rerun. A cancelled
  run or zero selected mutations does not establish coverage.

Do not add blanket exclusions or weaken behavior merely to make the run green.
Any exclusion needs a specific rationale and review. Record the code revision,
toolchain/tool version, filters, counts, survivor analysis, and remaining gaps in
roadmap evidence. Raw local output can contain machine paths and identity metadata;
review it before sharing and do not commit it.

The **Mutation testing** GitHub workflow runs on pull requests targeting `main`, on
pushes to `main`, and on manual dispatch. It runs ordinary tests first, then the
changed-line campaign, split into four shards
(`--shard 0/4` to `3/4`) on separate runners that together test each mutation
once, each with four workers, a 60-minute budget, and its own evidence artifact
retained for 14 days. The **Mutation tests** job, the required check, passes only
when every required shard passes or scope detection records a valid skip. A newer
push cancels a PR's superseded run. Missed mutants and timeouts
fail the job; the result is not suppressed. Budget exhaustion leaves the campaign
incomplete. CI artifacts omit the tool's host/process metadata files.
The **Protect main** repository ruleset enforces these checks. Changes reach
`main` only through a pull request whose required checks pass for a revision
current with `main`: **Engine checks / Rust 1.88.0**, **Engine checks / Rust
stable**, **Build mdBook**, **Installed engine**, **Authority proof**, and
**Mutation tests**. No approving review is required, force-pushes to and deletion
of `main` are blocked. Repository administrators may bypass the ruleset only when merging a pull request; direct pushes remain blocked for everyone. Use the bypass deliberately, for example when a required campaign is not relevant to the change, and record the reason on the pull request. **Publish Book** is not
required; it runs only after a push to `main`. When adding or renaming a required
job, add its check name to the ruleset after it has run on a pull request, so
existing pull requests are not blocked waiting for a check they never run.

Agents make corrections locally and run relevant ordinary tests. GitHub runs
the changed-line mutation campaign on the PR; inspect that result before declaring
readiness. Agents never use the administrator bypass. Use local mutation reruns only for an explicitly agreed bounded scope. Fix test gaps with assertions derived from the Book;
correct implementation when the investigation reveals a behavior defect. Do not
assume every survivor means production code is wrong. Preserve the original finding
and record how the correction addresses it. After an authorized push, inspect the
PR's GitHub results and repeat the loop for remote failures. New commits invalidate
prior CI success; required checks must pass for the revision being merged.
The [Mutation Testing roadmap](book/implementation-roadmaps/mutation-testing.md)
tracks setup, findings, and validation of that loop and merge enforcement.


## Preparing and publishing a crate release

The package is publishable to crates.io, but automation remains off until the
repository Actions variable `RELEASE_AUTOMATION_ENABLED` is `true`. Adding the
GitHub token alone cannot publish. `release-plz.toml` and
`.github/workflows/release-plz.yml` own recurring release configuration.

For a local package trial, with mdBook and Rust 1.88.0 installed:

```sh
cargo test --locked --test package
cargo test --locked --test package -- --ignored --nocapture
```

The ordinary tests reject verifier declarations and configuration-dependent
executable source. The explicit acceptance test packages with all public features,
checks source identity and dependency isolation, builds with stable and Rust 1.88,
installs the CLI, checks and renders a fixture Book, and runs separate library
consumers, including one choosing its own vstd. It also checks private/public
ordinary dependency declarations. For a local uncommitted trial only, set
`ANCHORBOOK_PACKAGE_ALLOW_DIRTY=1`; release CI requires a clean checkout.

Release-plz uses cargo-semver-checks 0.51.0 with its normal feature selection.
The public crate's features cannot enable the private verifier. API comparison
begins after the first registry publication supplies a baseline. Review CLI,
configuration, record-format, and contract migrations separately.

### One-time bootstrap

1. Sign into crates.io through GitHub and verify the account email. Confirm the
   intended crate owners and the initial version and release notes before publishing.
2. Create a fine-grained token in **personal GitHub settings**, with resource owner
   `anchor-book`, repository `anchor-book/anchor-book`, and **Contents** and
   **Pull requests** read/write permissions. Obtain organization approval if its
   policy requires it. Save it in this repository's Actions secrets as
   `RELEASE_PLZ_TOKEN`. Use it only for GitHub automation, never as a Cargo token.
3. After release authorization, publish the first crate manually from the exact
   merged revision whose engine, Book, installed-engine, proof, mutation, and
   package checks passed. Use a crates.io credential with `cargo publish --locked`;
   the first crate cannot bootstrap itself through trusted publishing. Keep the
   initial version's changelog, crate source revision, `vVERSION` tag, and GitHub
   release consistent. Test installation from the registry before advertising it.
4. On the crate's crates.io settings page, register a trusted publisher for owner
   `anchor-book`, repository `anchor-book`, and workflow **`release-plz.yml`**.
   This workflow has no GitHub environment. Subsequent publications request the
   registry credential through OIDC; no persistent Cargo token belongs in Actions.
5. Enable `RELEASE_AUTOMATION_ENABLED=true` in repository Actions variables. Run
   **Main and release** manually on `main` to create the first automated release PR.
   This dispatch prepares a PR; publication waits for a release-PR merge and CI.

### Recurring releases and recovery

Release-plz proposes version and changelog updates after changes reach `main`.
Review scope, compatibility, migrations, and required checks before merging.
Both merge commits and squash merges are supported.

`Main and release` selects the revision release-plz will publish: a merged release
PR's head when it is an ancestor, otherwise the main commit produced by squash or
rebase. It passes that immutable revision to the reusable Book, proof, mutation,
and Package workflows. Those same workflows run directly on PRs. Publication uses
GitHub Actions `needs` dependencies and starts only if every validation job succeeds;
there is no service that queries CI history to decide readiness. The Book workflow
includes both Rust versions and installed-engine acceptance. Automatic publication
is disabled during bootstrap, while main validation continues to run.

If validation fails, fix it through a PR and rerun the affected checks. For an
interrupted publication, inspect crates.io, the tag, and the GitHub release before
retrying the original `Main and release` run for the same revision. Do not change
the version, republish different bytes, move an existing tag, or delete a published
crate to recover. If a retry leaves a tag or GitHub release missing, complete those
only after confirming the published crate's version and source SHA. A conflict
requires inspection before manual repair. GitHub/OIDC publication and interruption
recovery still need live trials after bootstrap; local package tests do not establish
them.

If a release PR merged but validation stopped before publication, `main` can already carry the pending version while crates.io still has the previous one. A manual **Main and release** run can then report that the repository is up to date. If the original revision is still the intended release, rerun its failed jobs. If later fixes belong in the release, first confirm that the pending version has no crate, tag, or GitHub release. Prepare a replacement PR from current `main` on a `release-plz-` branch in this repository, update the release notes, and keep the pending version. Merging that PR triggers validation and publication of its revision.
