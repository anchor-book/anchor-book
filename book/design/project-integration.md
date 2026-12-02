# Project Integration

This chapter defines how other Rust projects use Anchor Book.

A project adopts Anchor Book by depending on the published crate and adding
configuration. Its ordinary tools then apply Anchor Book: `cargo test` checks
the Book, `mdbook build` renders its records, CI runs those same commands,
`anchorbook verify` reports evidence for its criteria, and its agents start
from the contract. The project keeps its own layout, commands, toolchains, and
dependencies. Verus is optional: a project that does not verify its code with
Verus needs neither Verus nor `vstd`, and `verify` reports its tests. A project
that does can use Anchor Book to formally verify its own code with Verus against
the proof criteria in its Book.

The engine directs how it is used; projects choose which integration points
they adopt. This Book is the first project; the cases below describe the
situations other projects bring.

## Anchors

> **`A-project-native-commands`**: **A project applies Anchor Book through its ordinary commands**
> Property: After a project adds the crate and its configuration, its own `cargo test`, `mdbook build`, and CI apply Anchor Book checking and rendering without wrapper scripts or replacement commands. A check run through the project's test suite reaches the same outcome and findings as the CLI for the same Book, and a Book that fails checking is not rendered.
> Authority: `R-project-adoption`; `D-native-tool-integration`
> - Criterion `consumer-fixture` [test]: A fixture workspace outside this repository depends on the crate as a package dependency. Its integration test and the CLI report the same outcome and findings for passing, failing, and incomplete Books, and its mdbook build with the preprocessor renders only the passing Book.

> **`A-project-one-engine-version`**: **Every entry point in a project runs the declared engine version**
> Property: A project declares one exact engine version. Its library calls, CLI invocations, and mdBook preprocessor run that version, or stop before evaluating with a diagnostic stating the declared and running versions. A missing, malformed, or non-exact engine declaration, or a Book or configuration declaring an unsupported schema or record-syntax version, produces an incomplete result, never a pass or a partial interpretation.
> Authority: `R-project-adoption`; `D-library-cli-entry`
> - Criterion `same-version-entry-points` [test]: In a fixture workspace, a project-local binary built from the library and an installed binary of the same version produce identical reports; an installed binary of a different version stops with the declared and running versions.
> - Criterion `exact-version-declaration` [test]: Every entry point accepts an exact Cargo version requirement such as =0.2.0 and rejects missing, malformed, or non-exact declarations before evaluation. A different version is rejected even when it would satisfy a broader compatible range.
> - Criterion `unsupported-versions` [test]: Configurations and Books declaring unsupported schema or record-syntax versions produce incomplete results identifying the declared and supported versions.

> **`A-project-no-imposed-dependencies`**: **Depending on the engine does not constrain the project's own tools**
> Property: Adding the crate as a dependency, with any published feature selection, builds no formal-verification library and adds no exact-version requirement on a package that a project may use for its own work, so a project can choose its Verus and vstd versions independently. Ordinary builds need neither Verus nor the engine's verification toolchain, and the engine builds with a project's pinned toolchain at or above its minimum Rust version, including nightly. The mdBook versions the preprocessor supports are declared, and an unsupported version fails with a diagnostic naming them.
> Authority: `R-project-adoption`; `D-isolate-engine-verification`
> - Criterion `verifier-isolation` [test]: The published manifest, feature set, lockfile, and resolved dependency graph contain no engine Verus dependencies. Default and all-feature consumers build on the minimum and stable Rust toolchains; a consumer can independently select a different vstd version. The private verification workspace is excluded from the package.
> - Criterion `independent-resolution` [test]: A fixture workspace that depends on the crate and on a different vstd version resolves and builds, and the crate's default dependency tree contains no vstd, Verus, or exact-version requirement on shared packages.
> - Criterion `dependency-review` [test]: Inspect packaged Cargo metadata and feature-resolution fixtures with an executable dependency audit: require optional verifier dependencies to be absent from ordinary builds and every exact-version requirement to match the declared compatibility policy and recorded reason. Reject an undeclared pin or default verifier dependency.
> - Criterion `renderer-versions` [test]: The preprocessor accepts each declared supported mdBook version and rejects an unsupported one with a diagnostic naming the supported versions.

> **`A-project-agent-bootstrap`**: **A project's agents start from the contract and the project's Book**
> Property: A project's agent bootstrap directs agents to read the working contract for the project's engine version, including guidance selected by its configured phase, then the project's guidance and Book. The engine maintains a delimited section of AGENTS.md and preserves project instructions outside it. The contract is retrieved from the engine and contains no project-specific content; project state, paths, commands, and policies stay in the project's Book.
> Authority: `R-project-adoption`; `R-managed-content-boundary`; `D-engine-managed-bootstrap`
> - Criterion `contract-retrieval` [test]: anchorbook contract prints the contract packaged with the running engine version, without reading project files, and the output is identical for different projects.
> - Criterion `phase-guidance` [test]: Through the library and actual CLI, configured Port returns the common contract plus port guidance exactly once; other phases return the common text. Different invocation directories select the same explicit configuration. Missing or malformed configuration and unsupported phases produce exit 2, diagnostics, and no partial contract; no project files change. Retrieval needs no valid Book, and Port preserves ordinary structural checks.
> - Criterion `fresh-session` [test]: A fixture harness records a fresh agent session using the documented bootstrap, asserts retrieval of the checkout contract and access to project guidance and Book chapters, and compares the reported phase and supported commands with independently specified expectations. Record agent versions and assistance.
> - Criterion `managed-section` [test]: Independent fixtures install the packaged bootstrap into missing and existing AGENTS.md files, with explicit configuration paths and supported engine entry points. Assert the exact generated instructions require full current-contract reading and preserve failure handling. Repeated installation is unchanged; an engine upgrade or changed integration inputs updates the one managed section without duplication. An absent CLAUDE.md remains absent; an existing one receives a reference to AGENTS.md only when missing, without a second bootstrap or duplicate reference.
> - Criterion `managed-section-preservation` [test]: Mixed-content fixtures preserve all bytes outside the managed section through insertion and upgrade, including existing CLAUDE.md content when adding its reference. Locally edited managed text, duplicate or malformed boundaries, changed text at an explicitly selected migration range, and unsafe destination aliases yield located conflicts without writes. Missing-file creation claims only the new section; headings or similar unmarked prose never establish engine ownership.

> **`A-project-verus-evidence`**: **A project's Verus proofs are evidence for its own criteria**
> Property: For a project whose criteria require proof, verify runs the project's own Verus installation and verification toolchain over the project's code and reports a proof method satisfied only when every function linked to the criterion verified in a complete run under the configured no-trusted-assumption policy. The engine's own proofs never count as evidence for a project's criteria, and a Verus version whose report the engine does not support leaves the method inconclusive.
> Authority: `R-project-verification`; `D-isolate-engine-verification`
> - Criterion `separate-toolchain` [test]: A fixture workspace with its own Verus version and a verification toolchain different from its build toolchain reports satisfied, failed, and inconclusive proof states from that installation.
> - Criterion `trusted-assumptions` [test]: Linked functions relying on assumed or trusted bodies, a partial-crate run, and an unsupported report version never produce a satisfied proof method.

## How a project uses Anchor Book

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false}}}%%
flowchart LR
    crate["anchor-book crate<br/>library and CLI entry"]
    subgraph project["Rust project"]
      config["anchorbook.toml<br/>and existing mdBook"]
      tests["cargo test<br/>library check"]
      render["mdbook build<br/>anchorbook md"]
      agents["AGENTS.md bootstrap<br/>anchorbook contract"]
      code["Code, tests, and proofs<br/>with evidence links"]
    end
    crate --> tests
    crate --> render
    crate --> agents
    config --> tests
    config --> render
    crate --> verify["anchorbook verify"]
    code --> verify
    verify -->|"project's runners"| runners["nextest, Verus"]
    class config,code,agents guide-context
    class crate,tests,render,verify,runners guide-build
```

| Integration point | What the project adds | Operation |
| --- | --- | --- |
| Configuration | `anchorbook.toml` beside its mdBook configuration | All |
| Book check in tests | An integration test calling the library check | [Check](structural-checking.md) |
| Rendering | `anchorbook md` in its mdBook preprocessors | [Record Rendering](record-rendering.md) |
| CI | Nothing beyond its existing `cargo test` and `mdbook build` steps | Check, render |
| Evidence | Evidence links beside tests and proofs; a `[verification]` section | [Verify](verification-evidence.md) |
| Agents | A bootstrap section in `AGENTS.md` | Contract |

A project adopts any subset. Each integration point uses the same library and
configuration, so the results agree whichever one runs.

## Adding Anchor Book

The project adds the crate as a development dependency and an `anchorbook.toml`
at its workspace root, mapping its existing Book source, output, and section
roles as defined in [Configuration](configuration.md). Directory names, titles,
and the rest of the mdBook configuration remain the project's choices.

The required roles keep the [configured structure](structural-checking.md#A-check-navigation-conformance) in every project: each maps to a distinct top-level chapter, selecting either its subtree or the part that starts with it. [Part mappings](configuration.md#navigation-groups-without-index-pages) let projects list their designs, authority chapters, and roadmaps directly beneath plain headings without adding index pages. A nested chapter cannot identify a role; adopt an appropriate top-level entry and explicit scope while preserving the intended content.

A new project can initialize the required structure. An existing project adopts:
the engine maps its Book into roles, reports what is missing, and applies agreed
changes; [Operations](system-overview.md#operations) defines both.

A project whose existing Book serves another purpose, such as user
documentation, keeps it and adds a separate Anchor Book with its own source and
[mdBook configuration](configuration.md#relationship-to-mdbook). Agents adapt the
project's existing design notes and decision records into the new Book's design
chapters, records, and roadmaps; the existing Book is not restructured.

A project with its own anchor or specification conventions replaces them with
records in the [record syntax](anchor-definitions.md#record-syntax), rewriting
or dropping them explicitly. The engine reads one canonical format; it does not
interpret other conventions or accept aliases for them.

## Running the engine

A dependency provides the library, but mdBook, CI, and agents invoke a binary,
and Cargo does not run binaries belonging to dependencies. The library therefore
exposes the CLI entry point, and the published `anchorbook` binary is a thin
wrapper around it. A project runs the engine in either of two ways:

| Way | Version source | Suited to |
| --- | --- | --- |
| A small binary in the project's workspace that calls the library entry point, with a Cargo alias | The project's `Cargo.lock`, shared with its tests | Workspaces that already run internal tools through Cargo |
| An installed `anchorbook` binary | The version installed by the project's setup and CI | Projects that prefer not to add a workspace member |

Until the crate is published, a project installs a pinned engine revision from
the repository, with the engine's own lock file:

```sh
cargo install --git https://github.com/anchor-book/anchor-book --rev <commit> --locked anchor-book
```

Give `--rev` the full commit hash; Cargo does not resolve a shortened one.
`anchorbook --version` prints the package version and the commit the binary was
built from, read from the packaged crate's `.cargo_vcs_info.json` or from Git when
the source is the root of its own checkout, as in a `cargo install --git` build;
otherwise it says the revision is unknown. The revision names a commit, not
uncommitted changes. Its `book.toml` then runs the installed binary as the preprocessor command,
`anchorbook md`. This Book keeps its `cargo run` command so engine and Book changes
land together, and its CI installs the revision under test this way and requires
the same check findings, contract, and rendered Book as the in-repository build.

The project declares one exact engine version in `anchorbook.toml`. Every entry
point compares its own version with that declaration and stops before evaluating
when they differ, so a stale installation cannot silently check or render with
different rules than the project's tests.

```toml
[engine]
version = "=0.2.0"
```

The value must be an exact Cargo version requirement: `=` followed by a full
version. Missing, malformed, or non-exact declarations make evaluation incomplete.
This keeps all entry points on one version; upgrades update the declaration,
locked dependency, and installed binary together as applicable.

Configuration, record syntax, and the contract are versioned with the engine;
a Book declares the configuration schema and record syntax it uses, and an engine
that does not support them reports incomplete evaluation. Compatibility and
migration rules for those versions are part of
[release readiness](rust-engine.md#rust-development-conventions).

[Book Migrations](book-migrations.md) defines how projects inspect and apply an upgrade. The release notes identify the [upgrade path for formats the engine has retired](book-migrations.md#retiring-a-migration).

## Registry distribution

One crates.io package, `anchor-book`, distributes the `anchor_book` library and
`anchorbook` executable. Projects select the same exact released version in
Cargo dependencies and CLI installation. A registry release packages its own
contract, templates, licenses, and source identity; installing it does not depend
on this checkout. Publication does not by itself provide automatic version
mismatch enforcement, project initialization, or optional tool installation.
Those capabilities retain their own design and work.

A release PR presents the version, changelog, supported interfaces and toolchains,
and migrations for review. Compatibility includes library APIs, CLI behavior,
configuration and record formats, and changes to the working contract. Automated
Rust API comparison assists this review but cannot judge every compatibility
change. Early versions state their supported prototype scope explicitly.

The release flow uses release-plz with release-PR-controlled publication:
ordinary changes reach `main`, automation proposes a release PR, normal checks
and engineer review establish the release, and publication uses the validated
release commit. Publication cannot race ahead of checks for that exact commit.
The workflow must select and validate a fixed revision rather than looking up
whatever `main` names later. Repeated execution must not create a second version
or move an existing release tag; recovery retains the crate/version/commit identity.

The GitHub automation identity needs permission to update release branches, PRs,
tags, and releases while allowing their events to trigger CI. Crates.io
publication uses its separate trusted-publisher identity, bound to the repository
and publishing workflow, and an environment if selected. The first publication
establishes crate ownership through the registry's supported bootstrap procedure;
subsequent releases use OIDC. Merging a release PR is the recurring release
control; setup does not add another routine approval ceremony.

The release workflow selects the source revision release-plz will publish and
passes it to reusable validation jobs. Publication depends on their successful
completion through GitHub Actions job dependencies. This supports release-plz's
merge and squash behavior without a separate service that interprets CI history.
Package validation and library compatibility checks exercise the published feature
set; the engine's Verus dependencies exist only in its private proof workspace.
The [dependency](#what-the-crate-must-not-impose) and
[packaged-source](verified-code-packaging.md#A-package-verified-bodies) guarantees
still apply. Release notes report unresolved scope honestly rather than treating
successful Cargo packaging as full verification of those guarantees.

Crates.io installation is the initial distribution path. Prebuilt CLI archives
can follow for supported and tested platforms, built from the same release tag
with locked dependencies and checksums. They contain the `anchorbook` executable;
ACP extension metadata is not part of this engine's distribution. Project guidance
owns the concrete release commands, workflow locations, credentials setup, and
recovery procedure.

## What the crate must not impose

The engine is a development tool inside someone else's build, so its
dependencies are constraints on that build:

- **Formal verification.** The engine's own proofs, `vstd`, and the Verus
  toolchain stay out of what a project builds. A project that verifies its own
  code chooses its own Verus and vstd versions. The
  [proof packaging design](verified-code-packaging.md#proof-packaging-for-consumers)
  and its roadmap own that boundary.
- **Exact pins.** The published crate avoids exact-version requirements on
  packages a project may also use. Where an exact requirement is necessary, such
  as a parser whose behavior defines supported input, it is internal, recorded,
  and reviewed.
- **Toolchains.** The engine builds on the project's toolchain at or above its
  minimum Rust version, including pinned nightly toolchains. Verification
  toolchains are configured separately and never replace the project's build
  toolchain.
- **mdBook.** The preprocessor supports a declared set of mdBook versions and
  rejects others with a diagnostic naming them, so a project can upgrade mdBook
  deliberately. The set is 0.5.4, because the
  checker's navigation parser and configuration defaults come from that version's
  crates; a project pins its mdBook to a declared version. Accepting newer 0.5.x
  releases could be justified later by a scheduled job that renders this Book with
  the newest mdBook and a warning when the running version is newer than the
  tested one; without them, a changed parser would silently diverge from the
  checker.
- **Layout and commands.** No fixed directory names, wrapper scripts, or
  replacement commands.

## Agent bootstrap

The engine maintains a [marked section of `AGENTS.md`](#managed-bootstrap-section). It identifies the command and project paths needed to follow the working contract:

1. At the start of a project session, run the project's configured `anchorbook contract --config PATH` command and read its output in full. The command prints the contract embedded in the engine build, including any guidance selected by the project's phase.
2. Read the page mapped by `book.sections.project-guidance`, following the
   [standard guidance structure](project-guidance.md#project-guidance). It
   identifies the phase setting, commands, authoring references, and terminology
   page with its separately owned standard and project tables.
3. Read the Book's `SUMMARY.md` and every chapter it lists in full, then run the project's structural check.

The contract comes from the engine version the project declares; no generated
copy is checked in. Project-specific instructions belong in the guidance chapter,
not in the contract or a modified copy of it. Other agent integrations, such as a
skill that retrieves the contract, follow the same three steps.

The [guidance and terminology design](project-guidance.md) defines the pages'
responsibilities and ownership. Local instructions and domain terms remain
project-authored content when the engine's standard terminology is updated.

Configured retrieval selects the common contract and any additional phase section;
Port adds guidance for reconstructing the source, asking the engineer for missing
intent and constraints, defining the target, and carrying out the agreed port.
If startup retrieved only the common contract, agents retrieve the configured
form before phase-specific work. When configuration cannot load, the command
without arguments remains available for diagnosis; correct the configuration and
retry configured retrieval. Projects without configuration can still retrieve the
common contract. Use an engine supporting Port and configured retrieval before
changing bootstrap instructions to that form.

After reading and checking, agents give the [session orientation](user-guidance.md#opening-a-project-session). A request to read the Book ends with that orientation. A request that also names assigned work continues directly into it. An explicit request for a full readiness report selects the contract's exhaustive template.

The common contract also delivers [conversational guidance](user-guidance.md#get-useful-guidance-in-the-conversation) for workflow and next-step questions. The contract owns the response formats. Projects supply the facts, source links, and commands through their own Books.

The engine supplies `anchorbook template project-guidance` to print the guidance
starter. The agent reconciles it with project practices, adds the dedicated
mapping and top-level navigation, and preserves existing instructions. The bootstrap installer maintains its section of `AGENTS.md`. The project owns its guidance page. Older configurations can omit the mapping
during migration; [setup and compatibility](project-guidance.md#setup-and-compatibility)
defines that transition.

### Managed bootstrap section

The engine packages the canonical bootstrap text and owns its update rules. Setup and adoption inject one clearly delimited section near the start of `AGENTS.md`, creating the file when absent. They add a missing reference in an existing `CLAUDE.md` without creating that optional file or changing its other content. Project integration supplies the intended destination, explicit configuration path, and supported engine invocation; the engine renders those inputs into its template without inventing project policy. The section supplies the contract command, directs the agent to read its output in full, and identifies the project guidance and Book index.

Engine upgrades reconcile this section against the selected engine version and current integration inputs. Recognizable boundaries and generation identity establish ownership; a heading or similar prose does not. Preserve all content outside the section, including other tools' instructions. Already-current content produces no changes. Duplicate or malformed boundaries, local edits to managed text, unsafe paths, or ambiguous ownership produce conflicts instead of an overwrite. Hand-written startup instructions require explicit migration into the managed section; do not silently adopt or remove them.

The managed section is checked into the project so a new agent can discover the first command. The contract command prints the engine's packaged instructions. Installation and update are explicit bootstrap operations. These boundaries apply [the managed-content guarantee](system-overview.md#A-materialize-owned-content).

`anchorbook bootstrap --config PATH --agents PATH --command COMMAND` installs or updates the section. All three inputs are explicit: the configuration to load, the destination named `AGENTS.md` in an existing directory, and the complete configured contract-retrieval command the project supports. That command is a single line, interpreted by the agent from the directory containing `AGENTS.md`; installation records it without executing it or inferring wrapper behavior. The engine derives portable paths to configuration, project guidance, and the Book index from these inputs. No Book build is required. Missing guidance remains a reported context gap rather than invented instructions.

Add `--check` for a read-only comparison: exit 0 means current, 1 means installation or update is needed, and 2 means a conflict or invalid input. Installation returns 0 after applying the planned changes and 2 on failure. The library exposes a read-only plan with original and proposed bytes, followed by explicit application. An unmarked legacy bootstrap can be migrated with `--replace FILE`, where FILE contains exactly the reviewed passage to replace. It must occur once, on whole-line boundaries, in the destination; missing, changed, or ambiguous passages conflict. This option cannot replace a managed section or infer ownership from a heading. Without it, insertion preserves all unmarked text.

The owned range begins with `<!-- anchorbook:bootstrap:start v1 -->` and ends with `<!-- anchorbook:bootstrap:end -->`, including the terminating line break when present. A generated metadata line records the engine package version and a stable FNV-1a 64-bit identity of the generated body. This identity detects accidental local edits; it is not an authentication mechanism. Normalize CRLF to LF for this comparison so ordinary checkout line-ending conversion remains supported. Validate the recorded body before updating it, then compare the complete proposed block; changes to template or integration inputs refresh the block even at the same package version. Unsupported marker versions or malformed metadata require reconciliation rather than an overwrite. Put local additions outside this range.

Resolve destination parents before planning, reject symlinks and nonregular destination files, and keep both instruction files separate from configured inputs, Book sources, and generated Book output. On Unix, reject multiply linked destination files as aliases. Preserve all bytes outside the owned range and preserve existing file permissions. An existing adjacent `CLAUDE.md` needs no change when it has an active `@AGENTS.md` or `@./AGENTS.md` import or a Markdown link to that file; quoted code examples do not establish a reference. Otherwise append `@AGENTS.md`, retaining all original bytes. A missing `CLAUDE.md` stays absent.

Validate both instruction files and the migration selection before writing. Immediately before application, recheck configuration, destination resolution, and original file contents; a changed baseline invalidates the plan. Stage complete replacements beside their destinations, recheck the plan, then rename each file. Conflicts cause no destination writes. Each replacement is atomic; this is not a transaction across files, so an I/O failure reports any already updated file and a retry reconciles the remaining change. Concurrent writers must coordinate; validation does not promise protection against a filesystem change between the final check and rename. General Book materialization and other agent entry points remain separate work.

## Formal verification in a project

A project uses Anchor Book to verify its own code: its anchors declare proof
criteria, its specifications and proofs live with its production code, and
`verify` reports which criteria those proofs establish. The engine adds what
Verus alone does not: the association between proofs and criteria, selection
of the proofs in scope, the [guards](verification.md#guards) that check a proof
establishes its criterion, and an evidence state that never overstates a result.
[Verification](verification.md) defines that capability.

The project configures its Verus installation and verification toolchain in its
[verification configuration](verification-evidence.md#configuration), separate
from its build toolchain. `verify` runs that installation, reads its report, and
checks that every linked function verified in the complete selected target under
the recorded trust policy. The [Verus runner design](verification-evidence.md#verus-runner)
defines mode-aware matching, complete reports, assumptions, and failure states.
An unsupported report version is inconclusive.

A proof criterion's scope (claim, domain, boundary, assumptions, and
exclusions, as defined in [Anchor Definitions](anchor-definitions.md#required-scope-of-a-proof-criterion))
remains the project's statement of what the proof must establish. The engine
checks what it can observe from the run and its guards; whether the
specification faithfully expresses the criterion stays a review obligation,
examined through [specification review](verification.md#review-and-verification),
separately from verification state.

The engine's proofs of its own logic, such as its
[authority proof](rust-engine.md#authority-proof), are evidence only for this
Book's criteria.

Consumer acceptance fixtures use a packaged dependency outside this checkout:
ordinary builds need no engine verifier, and a project with its own `vstd` uses
its own Verus installation and a verification toolchain separate from its build
toolchain. Their cases include proof success, deliberate failure and correction,
unsupported reports, and excluded integration boundaries.

## Projects as acceptance cases

The engine's acceptance cases include independent fixture workspaces with
different layouts, existing Books, multi-crate workspaces, pinned toolchains, and
their own Verus versions. Trials in other projects use disposable copies or
branches and record findings in this Book's roadmaps. Design chapters describe
situations, not the projects they came from; the
[Project Integration](../implementation-roadmaps/project-integration.md) and
[Symposium Integration](../implementation-roadmaps/symposium-integration.md)
roadmaps name the projects they integrate.

## Open questions

Unresolved choices for this capability are tracked with their owning work in
[Open questions](../open-questions.md#project-adoption).
