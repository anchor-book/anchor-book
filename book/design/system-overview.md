# System Overview



Anchor Book connects a project's intended design, its governing authority, the
work agreed for implementation, and evidence about the resulting system.
Agents are the primary consumers: the engineer works with them to maintain the
Book, and they use its design and agreed roadmaps to build the system. The engine
checks the deterministic rules and makes evidence and gaps available to that
work. mdBook presents the same Book and results for people to inspect.

These design chapters describe the agreed system. Start here and with [Using Anchor Book with an Agent](user-guidance.md), then read the capabilities relevant to the work. The Design part groups the remaining chapters under Book Engine, Authoring and Maintaining a Book, Verification, Build Application and CLI, and Rendering Content. The [Anchor Graph](anchor-graph.md) describes how the engine connects an anchor to its authority. The roadmaps record progress and evidence.

Propose a design change by editing the chapters that own it. The Book pull request is the proposal. Reviewers can see how the change affects the design, its guarantees, and the work needed to implement it. After merge, the chapters describe the revised goal. Git history preserves earlier designs.

## Anchors

> **`A-check-independent-build`**: **A broken Book remains diagnosable by its own engine**
> Property: Engineers and agents can still build and use the checker to diagnose a broken Book while developing Anchor Book with that Book. Engine compilation and independent fixture tests do not require a valid or rendered repository Book. Checking the current Book is a separate acceptance step before rendering, so format defects can be reported without first repairing the Book to build its checker.
> Authority: `R-independent-engine`
> - Criterion `broken-book` [test]: In a disposable checkout with deliberately invalid Book navigation and no rendered output, compile the engine and run independent fixture tests successfully; the separate Book check reports the known failure.
> - Criterion `ci-order` [test]: An executable audit of CI results checks engine checks, current-Book acceptance, and rendering in dependency order for the same valid revision. For seeded broken Books, assert independent engine tests pass, Book acceptance fails with the expected diagnosis, and rendering and publication do not run.

> **`A-build-current-evidence`**: **Agents and the rendered Book see the same current evidence**
> Property: A Book build with evidence configured exposes one shared result through the library, agent-facing report, and rendered Book. It identifies the evaluated inputs and scope, structural findings, criterion evidence, and checked or unchecked completion claims. Evidence from different or changed inputs cannot appear as current support. Authored design and milestone status remain distinct from these derived results, and sources remain unchanged.
> Authority: `R-criterion-evidence`; `R-truthful-results`; `D-typed-check-results`
> - Criterion `consistent-views` [test]: Independently specified fixtures containing satisfied, failed, partial, unlinked, and unevaluated criteria and checked and unchecked completion claims produce equivalent identities, states, scope, and limits in the library, versioned artifact, CLI, and rendered Book; each evidence state reflects the checks run.
> - Criterion `traceable-evidence` [test]: From an anchor in the rendered graph, follow a criterion through each required method to its linked checks, applicable model or specification, and the receipt identifying each execution and its outcome. Distinguish two criteria sharing a check, different runs of the same check, and a successful proof target with outstanding guards. Missing results and model-only coverage retain their reported limits.
> - Criterion `current-inputs` [test]: Through the actual build integration, current matching evidence is accepted; missing, malformed, unsupported, or mismatched reports and input changes during evaluation or rendering prevent a successful current-evidence build. Cases include edits to criteria, evidence links, code, configuration, and lockfiles without a Git revision change.
> - Criterion `independent-pipeline` [test]: A fixture pipeline runs verification before rendering, without recursive tests or Book builds, preserves source files, and leaves engine compilation and independent tests usable with invalid Book input. A record-only build without evidence configuration explicitly indicates that verification was not evaluated.

> **`A-materialize-owned-content`**: **Materialization respects explicit content ownership**
> Property: Materialization plans changes within explicit managed-content boundaries, preserves project-authored content including design, authority, guidance, and terminology, and reports conflicting content. Running it against already-conforming managed content produces no changes. These constraints do not select an ownership declaration format or an atomic-application policy.
> Authority: `R-managed-content-boundary`
> - Criterion `ownership-preservation` [test]: Independent mixed-ownership fixtures show that plans and applied changes affect only declared managed content and preserve authored design, authority, guidance, terminology, and unrelated directory entries. Include a standard-table update beside a project table and authored prose in the same file, and missing or ambiguous ownership declarations that permit no overwrite.
> - Criterion `conflict-reporting` [test]: Divergent managed/authored content is identified as a located conflict; inspection and conflict handling preserve project-authored content.
> - Criterion `conforming-noop` [test]: Already-conforming fixtures and a second application of a successful plan leave file contents and directory entries unchanged.

## Components

The engine library owns four groups of operations: checking the Book, evaluating evidence, delivering agent instructions and managed content, and rendering records. The CLI selects those operations and handles arguments, streams, and exit status. Rust integrations call the library directly. The mdBook adapter connects checking and rendering to mdBook's chapter protocol. Shared readers and rules give each entry point a consistent interpretation of the Book.

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false, "nodeSpacing": 16, "rankSpacing": 30, "padding": 12}}}%%
flowchart LR
    callers["CLI and Rust<br/>callers"]
    mdbook["mdBook"]
    subgraph engine["Engine library"]
        checking["Checking<br/>check"]
        verification["Verification<br/>verify · proof"]
        delivery["Content delivery<br/>contract · template<br/>bootstrap"]
        rendering["Rendering<br/>md"]
        model["Configuration · Navigation<br/>Records · Roadmaps"]
        content["Versioned content<br/>Ownership and change plans"]
        checking --> model
        verification --> model
        rendering --> model
        delivery --> content
    end
    callers --> checking & verification & delivery & rendering
    mdbook -->|"md"| rendering
    verification -->|"execute"| runners["Native test and<br/>proof tools"]
    class callers,mdbook,runners guide-context
    class checking,verification,delivery,rendering guide-build
    class model,content guide-design
```

The diagram groups responsibilities within one library. Arrows from operations to shared elements show their principal dependencies. The [Rust Engine](rust-engine.md#internal-boundaries) defines the module and API boundaries. The elements below keep identity, source interpretation, and result meaning consistent across operations.

| Shared element | Responsibility |
| --- | --- |
| [Configuration and navigation](configuration.md) | Resolve phase, paths, section roles, and chapter membership; retain the source locations that explain those choices. |
| [Records and authority](authority-definitions.md) | Read requirements, decisions, anchors, and criteria; establish unique identities and validate authority relationships. |
| [Roadmap model](roadmap-definitions.md) | Read milestones, authored status, tasks, completion criteria, anchor coverage, and completion claims. |
| [Evidence model and runners](verification-evidence.md) | Resolve links to criteria, identify evaluated inputs and scope, execute native checks, and combine their outcomes with required proof guards. Recorded approval or completion cannot substitute for passing evidence. |
| [Versioned content and ownership](project-guidance.md) | Supply the contract, templates, and rendering assets; distinguish engine-owned content from project-owned content when planning changes. |
| [Typed findings and results](rust-engine.md#internal-boundaries) | Preserve locations, scope, failures, and incomplete evaluation for callers to format, assert, or render. Change plans remain distinct from observations and evidence. |

Sharing these elements does not require every operation to read every input. Contract retrieval needs the configured phase and packaged text; bootstrap inspects configuration and its instruction-file destinations. Checking reads the configured Book, while verification additionally reads declared evidence sources and invokes native runners. Rendering consumes chapter text supplied by mdBook and completed evidence when configured. Loading configuration alone does not validate the Book, and rendering does not execute verification.

The [Book state view](book-state.md) combines configuration, navigation, records, and roadmaps into a status report with links to its sources. The same check reports structural findings and identifies any unavailable inventories. Verification results come from a separate operation.

## What a Book describes

| Concept | Responsibility |
| --- | --- |
| Design | The intended system as a whole, as well as it is currently understood |
| Authority | Requirements and decisions that govern the system |
| Anchors | Named properties grounded in at least one authority, with criteria for verification |
| Implementation Roadmaps | AI-proposed work reviewed and agreed with people, including dependencies and completion evidence |
| Evidence and progress | What has been built, which verification mechanisms exist, what they establish, and which agreed work is complete |
| Project guidance | Engine-managed role and starter for project-owned developer workflow, review guidance, and logistics alongside the reusable contract |
| Terminology | Separate tables for Anchor Book's standard terms and the consuming project's own vocabulary |

A design change updates the goal; it does not establish that the change is
implemented. A roadmap defines agreed implementation work; evidence establishes
its completion.

### Working through agents

[Using Anchor Book with an Agent](user-guidance.md) defines the conversational
user flow: express an outcome, understand the current state, resolve design
choices, agree on work, build and verify, and reconcile the Book. Agents offer
contextual next steps and example prompts through guidance in the common contract.

The engineer and agents refine design, anchors, and the implementation roadmap
together. Agents read the current Markdown sources and the engine's working
contract, then implement assigned work and develop its tests and proofs.
Design and code reviews remain part of the project's change workflow. Reading the Book does not require a successful build or rendered HTML.

The contract's “Design before roadmaps” section requires coherent capability design before implementation milestones. Research and design milestones may establish that basis. Implementation milestones need governing design in the Book. Assessing this behavior in agent sessions is separate from checking Book structure or delivering the contract text.

The build loop returns structured findings and current evidence to the agent,
which uses them to correct the implementation or propose a design change with
the engineer. Stable record and criterion identifiers connect findings to source
locations and evidence. Agents consume the library, CLI, or versioned report;
they do not need to scrape the rendered Book or maintain result labels by hand.

The engine enforces structure, reference validity, evidence resolution, current
inputs, and the declared completion rules. Judgments about design intent and
whether evidence covers a whole criterion remain explicit assessments under the
project's reviewer policy. A passing deterministic check establishes only its
declared scope.

A Book can provide authorities for another Book to consume. Consumers need an
explicit identity and revision for those authorities so changes can be reviewed.
Dependency identity, distribution, and conflict handling need further design.

Systems can provide test surfaces describing tests and their anchor associations.
An association is a claim about what a test addresses; it does not show that the
test ran or that its assertions are sufficient. Evidence must preserve execution
scope, relevant inputs, and outcomes. The model must also accommodate formal
verification, including statements, assumptions, bounds, and inconclusive results.

[Verification](verification.md) defines how tests and proofs
establish criteria, including the guards that check a proof establishes its
criterion. The engine's own [authority proof](rust-engine.md#authority-proof) is
an example.

## Operations

The command surface selects library operations with explicit inputs and effects. This table describes their intended responsibilities; [project guidance](../working-on-anchor-book.md#available-tools-and-checks) and the roadmaps identify what is delivered. Agents and CI can inspect typed library results or use the CLI's presentation of those results.

| Command | Library responsibility | Output and effects |
| --- | --- | --- |
| `check` | Evaluate structure within a declared rule scope and derive the Book’s recorded status. | Findings, evaluation limits, and source-linked state; no writes or project-tool execution. |
| `verify` | Resolve criterion links, execute configured tests and proofs, evaluate required guards, and assess completion claims. | Evidence by method, criterion, anchor, and chapter, with input identity and scope; writes only derived verification output. |
| `proof` | Run the strict native proof-target gate used by verification. | Target and function results under verification output; target success alone does not satisfy a criterion's proof guards. |
| `contract` | Select the complete effective AI Working Contract for the configured phase. | Print the common contract and any applicable phase guidance to stdout. Retrieval is read-only. |
| `template` | Supply a versioned starter, such as project guidance, for adaptation by the project. | Text on stdout; no installation or claim of ownership over the project's later edits. |
| `bootstrap` | Plan and apply the engine-owned agent startup section within explicit ownership boundaries. | Located conflicts, a read-only drift check, or explicit instruction-file updates; retrieving the contract remains a separate operation. |
| `md` | Adapt mdBook's input to the shared structural check and record/roadmap renderer; present applicable completed evidence. | Transformed chapter content returned to mdBook, which writes the rendered site; authored sources stay unchanged and no tests or proofs run. |

The record and roadmap readers and renderer are also library interfaces. They operate on supplied chapter text, so another Rust caller can use them without mdBook or process I/O. The `md` command adds the configured structural gate and mdBook protocol around that rendering operation. [Record Rendering](record-rendering.md) defines the presentation and link behavior.

Initialization and adoption are setup workflows. Initialization establishes a new configuration and Book structure; adoption maps an existing project into Book roles, exposes gaps, and applies agreed configuration and managed structure. Both use templates and materialization. Materialization reconciles required structure, versioned content, and selected integration settings within declared ownership boundaries. Bootstrap is the specific instruction-file operation within that broader responsibility. These workflows do not imply additional CLI commands.

Materialization preserves project-authored design and authority. It plans changes within explicit ownership boundaries, detects conflicts, and produces no changes when managed content already conforms. It does not prevent subsequent edits; checks detect drift and CI can gate it.

Build keeps three views distinct: anchor development, verification evidence,
and agreed roadmap completion. Missing, failed, stale, or incomplete evidence
cannot count as successful verification. [Running Verification](verification-evidence.md)
defines the verify operation that evaluates evidence; Build presents its results.
The [build evidence handoff](verification-evidence.md#book-build-evidence) checks
that those results apply to the Book and code being built. Build describes the
pipeline assembled through native project tools, not an additional wrapper
command.

## Contract delivery

The engine owns and versions the reusable AI Working Contract. Project-specific
state, paths, commands, and policies remain in normal Book content and configuration.
Repository bootstrap instructions identify the contract, project guidance, and
Book source. Agents read all three; retrieving the contract alone does not supply
project context.

The engine owns and injects the bootstrap as a [managed section of AGENTS.md](project-integration.md#managed-bootstrap-section), preserving the rest of that project-owned file. Setup and upgrade reconcile this versioned entry point; ordinary contract retrieval does not rewrite it.

[Project Guidance and Terminology](project-guidance.md) defines that local
guidance and the ownership split between standard and project terms. Versioned
core content supplies the standard vocabulary; consumers maintain their own
guidance and terminology alongside it.

The contract includes Rust guidance and Markdown authoring conventions. Prose paragraphs occupy one physical source line, separated by blank lines; structural line breaks in lists, tables, code blocks, and records are preserved. Paragraph wrapping is an authoring convention, not an additional structural-check requirement. Extensions for other programming languages are outside this design.

`anchorbook contract` prints the common contract packaged with the running engine.
Without arguments it reads no project files, so its output is the same for every
project using that engine version and remains available for diagnosis.
`anchorbook contract --config PATH` uses the configuration loader to select the
phase, then returns the common contract plus the Port section when the phase is
`port`. Other phases return the common text. The configuration path follows the
ordinary explicit-path rules; no project is discovered implicitly. Invalid or
unreadable configuration produces an error on stderr, exit 2, and no contract
on stdout. Retrieval neither checks Book structure nor reads chapter contents,
executes project tools, or writes files. Missing Book sources do not prevent
retrieval when configuration otherwise loads.

The engine keeps one contract source, maintained as section files joined at
compile time and selected by phase, without project-specific content or checked-in
generated copies. The library exposes the common text and a phase-selected form;
selection itself performs no I/O. The Book refers to contract sections by name.
An agent integration must
retrieve and read the contract; packaging it alone does not place it in the
agent's working context. This repository's own startup and source location are in
[Working on Anchor Book](../working-on-anchor-book.md#contract-source).

## Tooling boundaries

The [Rust library](rust-engine.md) owns the shared behavior. Its CLI supports
ordinary local commands and GitHub Actions. Rust projects can call the same
library from integration tests. Neither Git nor GitHub is required to evaluate
a local Book. [Project Integration](project-integration.md) defines how other
Rust projects adopt the crate, run the engine, bootstrap agents, and verify
their own code.

The [mdBook preprocessor](https://rust-lang.github.io/mdBook/for_developers/preprocessors.html)
calls shared engine logic on mdBook's input. It runs the read-only structural
check first and renders nothing if that check fails or is incomplete, so ordinary
`mdbook build` and `mdbook serve` apply it without a wrapper command; see the
[native tool integration decision](../authority/decisions.md#D-native-tool-integration).
It does not repair files, run tests, or recursively build the Book. Diagram preprocessors run alongside it.
When evidence is configured, it validates and presents the completed report from
the preceding verification step. Record-only rendering remains usable without
verification configuration and identifies verification as not evaluated.
[Record Rendering](record-rendering.md) defines the shared-model integration.

## Developing the engine with this Book

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false}}}%%
flowchart TB
    rust["Engine Rust sources"] --> cargo["Cargo build and engine tests"]
    cargo --> check["Check this repository's Book"]
    book["Authored Book and configuration"] --> check
    check --> verify["Evaluate tests and proofs"]
    cargo --> verify
    verify --> report["Current shared evidence report"]
    report --> agent["Agent reads results and corrects work"]
    report --> render["Validate report inputs and render with mdBook"]
    book --> render
    render --> pages["Published Book"]
    class rust,book guide-context
    class cargo,check,verify,render guide-build
    class report,pages guide-design
    class agent guide-context
```

The diagram shows the CI order:
compile and test the engine, check this repository's Book, evaluate evidence,
then validate its applicability while rendering and publish the Book. Agents can
read the report before rendering. Engine compilation and independent fixture tests must not require a valid
or rendered Book. Current-Book acceptance is a separate step, so the engine remains
usable to diagnose and repair its own Book when that Book is broken.

The Book workflow calls the reusable Engine workflow from the same revision and
makes its build job depend on successful engine checks and current-Book acceptance.
The Anchor Book preprocessor runs the structural checker before rendering, so
every `mdbook build` refuses a structurally invalid Book; rendered-output
acceptance precedes publication.

Project verification runs independently and supplies completed evidence
to Book build. A structural integration test may run inside a project test suite;
it must not depend on the final results of the suite that contains it.

[Structural checking](structural-checking.md) supplies conformance rules for
initialization and materialization. This Book is the primary acceptance case,
supplemented by independent fixtures and deliberately broken copies.
