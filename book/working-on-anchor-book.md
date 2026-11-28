# Working on Anchor Book

This chapter provides the project-specific context for developing the Anchor Book
engine with its own Book. Read it after the AI Working Contract, which `AGENTS.md`
directs agents to retrieve with `anchorbook contract`.
The contract defines the reusable working method; this chapter identifies the
current state and resources for applying it in this repository.

## Project context

We develop the engine described in the [System Overview](design/system-overview.md).
This page is our configured, project-owned instance of
[Project Guidance](design/project-guidance.md#project-guidance), with additional
sections for this engine's verification and development needs. The
[current phase](#current-phase) points to its authoritative configuration setting.

## Book sources and authoring references

Read `book/SUMMARY.md` and every chapter it lists from the current checkout.
Edit sources under `book/`; generated output belongs in `target/anchorbook/`.

Design, Authority, and Implementation Roadmaps use plain part headings with actual chapters directly underneath. `anchorbook.toml` maps each role to its first chapter with `scope = "part"`; keep the mapping aligned when changing that first chapter. [Configuration](design/configuration.md#navigation-groups-without-index-pages) defines the boundaries. No section index pages or separate chapter lists are needed.

Use these definitions and conventions while authoring this Book:

- [Anchor Definitions](design/anchor-definitions.md) defines the goal record syntax
  and anchor fields.
- [Authority Definitions](design/authority-definitions.md) defines requirements,
  decisions, and authority-reference rules.
- [Requests for Discussion](design/rfds.md) defines optional proposal structure,
  review disposition, and relationships across design and implementation work.
- [RFD Source Format](design/rfd-format.md) specifies the proposed schema-2
  extension, format-1 blocks, templates, and compatibility. These are design
  targets; use the implementation state below to determine supported commands.
- [Terminology](glossary.md) separates standard Anchor Book terms from this
  project's vocabulary. Maintain project terms from agreed design, surface new
  meanings or conflicts, and preserve the ownership of both tables. This engine's
  checkout supplies its standard definitions; consumers identify their selected
  revision and use matching authoring references. Reconcile terminology after
  changes to its owning design, distinguishing record acceptance, milestone
  progress, and computed verification. The glossary does not supply runtime
  capability: use the available-tool descriptions below.
- [Roadmap Definitions](design/roadmap-definitions.md) defines milestone
  structure, identifiers, planned coverage, statuses, and evidence records.

Write records in the [record syntax](design/anchor-definitions.md#record-syntax),
following the existing records; the engine reads no other form.

The record syntax and fields are unpublished drafts that we are refining through use.
Follow their documented evolution policy and update the syntax, affected records,
and validation expectations together. Per-capability phase configuration is not
currently defined.

## Research, questions, and design ownership

[Research](research.md) holds source observations and exploratory comparisons.
[Open questions](open-questions.md) collects unresolved choices for the linked
design work and experiments. Neither supplies governing target behavior. Keep
agreed behavior, interfaces, responsibilities, and failure cases in owning design
chapters, with requirements and decisions supporting key correctness anchors.
An overview may link those definitions; routine testable details need no anchor.

Roadmaps retain work, dependencies, scoped findings, evidence, and remaining gaps.
Keep evidence tied to its tested revision when moving definitions or condensing
history. Reuse existing milestones for the same outcome. When an independent
verification obligation is missing, expose it as an unlinked criterion instead
of leaving it only in a roadmap caveat beside a satisfied criterion.

For process help, use [the conversational guide](design/user-guidance.md). The
agent should relate its recommendation to the current Book and the engineer's
stated goal; a guidance question does not cancel an existing assignment.

## Diagrams

Use Mermaid for small flow and ownership diagrams. The shared theme supplies
light/dark colors, typography, and print styling; use the existing `guide-context`,
`guide-choice`, `guide-design`, and `guide-build` classes where those meanings fit.
Keep labels readable, express relationships in text as well as color, and inspect
changed diagrams in light, dark, narrow, and print layouts. Contributor setup
pins the Mermaid preprocessor and regenerates its assets; do not paste rendered
SVG or a separate theme into each chapter.

## Current phase

Read `[project].phase` in the repository-root `anchorbook.toml` for the current
phase. That file is the single authoritative setting; this chapter does not
repeat its value. The configuration reader validates the field without inferring
design acceptance, implementation progress, or completion.

## Available tools and checks

The record library, configuration loader, structural checker, and `anchorbook md`
preprocessor are implemented. Run `anchorbook check --config anchorbook.toml` to
inspect this Book's format; the checker reports findings without repairing files.
The binary also supports `anchorbook md supports html`, `anchorbook contract`,
`anchorbook verify --config anchorbook.toml`, help, and version. `verify --format json` emits structured current results on standard output; text
remains the default, and neither format creates report history. `verify` reports
each anchor criterion's evidence state and checks the Book's claims of completion;
it runs linked tests with cargo-nextest and configured library proofs with Verus,
which CONTRIBUTING describes installing. `anchorbook proof --config anchorbook.toml`
uses the same Verus runner as a strict proof-target gate. Target success leaves
criterion guards outstanding. This Book's tests are linked to its anchors' criteria
with `/// anchorbook:` doc comments. Materialization remains planned. Loading configuration
alone does not check Book format.

The CLI check also shows the [current Book state](design/book-state.md), including recorded milestone statuses and links to the chapters that define them. [Project Integration milestone 8](implementation-roadmaps/project-integration.md#project-integration-8) covers the library and CLI behavior.

`book.sections.project-guidance` maps this page. Structural checking enforces its
file, top-level navigation, and separation from other roles. The engine prints a
portable starter with `anchorbook template project-guidance`; agents adapt it or
reconcile existing instructions without overwriting project content. In this
checkout, invoke it through `cargo run --quiet --locked --bin anchorbook --
template project-guidance`. The common contract explains the role and ownership.
Standard terminology delivery and automatic content synchronization remain
[contributor setup and materialization work](implementation-roadmaps/project-integration.md#project-integration-4);
the engine does not enforce or synchronize the terminology page.

The contract includes conditional RFD guidance. The optional RFD role, source
format reader, broader Book relationship index, template commands, and RFD views are planned in the
[RFD roadmap](implementation-roadmaps/rfds.md); the current engine does not check
those relationships. This Book does not enable RFD support; the planned optional
book.sections.rfds setting must be implemented before adding it to configuration.
Its RFD design chapter defines the capability, not an active proposal collection.

The RFD design specifies proposal-scoped definitions and the repository contains
template sources under templates/rfds. Template commands and proposal validation
are not implemented. For now, illustrative definitions belong in fenced Markdown
examples and have no typed proposal validation. Do not place ordinary anchor
blocks in an RFD and assume that marking them draft keeps them out of the current
record inventory.

The test runner trusts project test outcomes as described in
[Trusting project test results](design/verification-evidence.md#trusting-project-test-results).
Symposium owns the semantics of its agent-mode tests. No additional execution
report protocol or agent instrumentation is required by Anchor Book.

Read `CONTRIBUTING.md` at the repository root for the supported Rust and mdBook
versions and exact commands for tests, formatting, Clippy, builds, and previews.
The [Rust Engine design](design/rust-engine.md) describes package and API boundaries.
Use current stable Rust for development; `rust-toolchain.toml` selects that
channel. Rust 1.88 is the minimum tested in CI. The verifier continues to use
its separately pinned toolchain.

Engine verification uses independent fixtures and a separate acceptance test
against this Book. For engine changes, exercise the supported Rust toolchains and
checks relevant to the work. For Book changes, build it and check rendered records,
links, and affected diagrams. Engine compilation and independent tests must remain
usable when this Book is broken.

The Book workflow calls the reusable Engine workflow before its build job.
`mdbook build` runs the structural check in the Anchor Book preprocessor before
rendering; rendered-output acceptance then gates publication.

The contract's pre-PR testing policy is being developed during prototyping.
Mutation testing uses pinned cargo-mutants with local commands and a pull-request
workflow; read `CONTRIBUTING.md` for scope, runtime budgets, results, and the
agent correction loop. The **Protect main** ruleset requires the engine, Book,
installed-engine, proof, and mutation checks to pass, for a revision current with
`main`, before a pull request merges; CONTRIBUTING lists the check names, and the
[Mutation Testing roadmap](implementation-roadmaps/mutation-testing.md#mutation-testing-2-enforcement-evidence)
records the demonstration.

The unpublished `verification/` workspace holds the engine's verifier dependency
and lockfile. Its library target is the production `src/lib.rs`; the public crate
has no Verus feature or dependency. Use the configured native proof command,
which selects this private manifest.

The [authority proof](design/rust-engine.md#authority-proof) is a Verus proof of the
production authority-validation functions, run locally and in a GitHub workflow.
Its [roadmap](implementation-roadmaps/formal-verification.md) records evidence and
remaining work. CONTRIBUTING documents the pinned tools, native command, and mutation-coverage gap.
Criterion-level required methods are supported by
the record parser and renderer; they declare obligations without executing any
verification tool or consuming results.

## Proof verification today

The shared native Verus runner and its trust policy are implemented. Both
commands below use that runner; they report different levels of evidence:

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false, "nodeSpacing": 25, "padding": 12}}}%%
flowchart TD
    request["Agent or CI:<br/>proof or verify"] --> run["Shared Verus runner<br/>with --no-cheating"]
    run --> complete{"Target gate passes?"}
    complete -->|No| gap["Report failed, missing,<br/>or incomplete evidence"]
    complete -->|Yes| gate["proof:<br/>target gate passes"]
    complete -->|Yes| progress["verify:<br/>target contracts passed<br/>Proof: no-evidence<br/>Further checks pending"]
    class request guide-context
    class run guide-build
    class complete,gap,progress guide-choice
    class gate guide-design
```

The gate passes only when current complete target evidence verifies every
required function. The proof method still needs its further programmatic guards.

The [full workflow](design/proof-guards.md) additionally
checks witnesses and runs sensitivity
changes through Verus. Those operations belong to
[Verification Evidence milestone 6](implementation-roadmaps/verification-evidence.md#verification-evidence-6).
They are not performed by the current runner. The existing native failure tests
demonstrate specific defects and trust-policy rejections; they are not the
automatic sensitivity guard for arbitrary project proofs.

[Milestone 2](implementation-roadmaps/verification-evidence.md#verification-evidence-2-proof-states)
includes independent fixtures that exercise proof-state handling using simulated
guard outcomes, such as a missing witness or a timed-out sensitivity run. The
evidence model keeps these results per criterion and requires every obligation
to pass before satisfying the proof method. They test Anchor Book's reporting
logic; simulated outcomes supply no evidence for a project's proof. The native
runner supplies no guard results until milestone 6 implements the actual checks.

## Development priority

The [current sequence](implementation-roadmaps/symposium-integration.md#first-major-milestone-symposium-adopts-anchor-book)
centers on agents building Symposium from its Book's system definition. Direct
structured verification results and conversational contract guidance are available.
The [RFD design](design/rfds.md) remains an unselected draft; its preparation
has merged, but the [decision to implement it](open-questions.md#rfd-support) is
open. It is not a prerequisite for the current development sequence.
The coding experience remains the priority: understanding a proposed change, then using
the Book and feedback to implement, correct, and reassess it. Shared rendering,
reproducible commands, and CI remain work; durable retention is optional.
New Symposium tests and coding trials belong
to later project adoption and do not block this engine work. A readiness report
and the earlier verification trial do not establish that the full development
workflow has been demonstrated.

## Review and project logistics {#public-content}

`CONTRIBUTING.md` at the repository root owns exact development and validation commands.
Review consequential design choices and key correctness anchors with the engineer;
use code and executable verification evidence to assess implementation. Human
review does not satisfy an anchor. Record scoped audit findings and results with
the owning milestone or linked research, keeping reusable review instructions
here. Preserve prior agreements when reorganizing the Book. Use the project's
review workflow for delivery; work on the Book does not itself authorize publishing. The [development priority](#development-priority) links the
current work and its remaining prerequisites.

This repository is public. Keep private reference material, credentials, personal
contact information, and local machine paths out of its content, generated
artifacts, commit messages, and published logs. Context access is not publication
permission. Review the exact files and changes, relevant generated output, and
Git author metadata before committing or publishing. Leave material with uncertain
publication permission outside the repository.

## Registry release planning

[Project Integration milestone 7](implementation-roadmaps/project-integration.md#project-integration-7)
tracks crates.io distribution and release-plz automation, informed by the
[Sparkle assessment](research.md#registry-release-automation). The package and
workflows are being prepared; automatic publication remains disabled until
bootstrap finishes. Existing consumers continue to use their pinned Git installation
until an authorized release supplies a tested registry command. CONTRIBUTING owns
Rust package tests, the private proof workspace, account setup, the automation
switch, reusable validation jobs, and recovery. First publication, ownership, trusted-publisher registration, and
consumer adoption remain outstanding.

## Contract source

Use `anchorbook bootstrap` to install or update the engine-owned section of `AGENTS.md`. `CONTRIBUTING.md` gives the command for this checkout and its `--check` form. Project instructions belong outside the markers. Our `CLAUDE.md` imports `AGENTS.md`.

The engine owns the contract, as the [contract delivery design](design/system-overview.md#contract-delivery)
describes. Its source is the section files in `contract/` at the repository root,
joined in the order listed in `src/contract.rs`; `contract/guidance.md` supplies
conversational guidance and prompt examples, designed in
[Using Anchor Book with an Agent](design/user-guidance.md). The command
`anchorbook contract` prints the
common text, and `--config PATH` adds the Port section when the configured phase
is `port`. `tests/contract.rs` checks section packaging, selection, internal links,
and retrieval with invalid configuration or an absent Book.
Edit the contract there, keeping it to reusable guidance; project state and
instructions belong in Book chapters such as this one. The contract is not a Book
chapter, so the Book refers to its sections by name. In this repository, agents
run the command through `cargo run` so they read the contract of the checkout.
