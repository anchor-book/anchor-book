# Book State

`anchorbook check --config PATH` summarizes the status recorded in the selected Book. Engineers and agents can see the project's phase, which design records are accepted, and which roadmap milestones are open. Each milestone links back to its source and governing material. The engine reads the current configuration and Book on every invocation. Projects maintain these facts in one place.

## Anchor

> **`A-book-state-provenance`** (draft): **Reported status faithfully describes its Book sources**
> Property: The state view describes the configured Book's observed contents, preserving the meaning and source of each reported fact. It distinguishes authored statuses and links from evaluated guarantees, incomplete input from empty inventories, and a bounded presentation from the full observed scope. It derives its facts from current inputs without a separately maintained state source; it cannot claim implementation, readiness, or verification from document presence or recorded status alone.
> Authority: `R-guided-workflow`; `R-truthful-results`; `D-derived-book-state`
> - Criterion `source-derivation` [test]: Independent fixtures use different layouts, invocation directories, and project phases, including projects outside Git. Assert that phase, role paths, chapter order, milestone identifiers, outcomes, statuses, and record locations match the supplied sources. Edit, add, move, and remove source facts between invocations at the same engine version; the next view reflects those inputs without consulting or updating a saved state file. Record and roadmap readers consume the same captured chapter text.
> - Criterion `state-meaning` [test]: Seed independently specified draft and accepted records, each milestone status, prose dependencies, explicit links, and historical passing-test claims. Assert that statuses retain their record or milestone meaning; prose supplies no inferred dependency or readiness result; authority and coverage edges retain their declared direction and type; and a recorded pass or Complete milestone never produces a satisfied verification result. Each displayed fact or excerpt identifies its source.
> - Criterion `incomplete-input` [test]: Missing, unreadable, malformed, duplicate, and unsupported inputs produce located diagnostics and identify unavailable components. Valid components can remain visible with their own scope; unavailable record or milestone inventories never become zero counts or a complete view. Renderer-only structural defects do not erase independently readable Book facts. The structural outcome and state availability remain distinct in library and CLI output, including the existing structural exit statuses.
> - Criterion `bounded-view` [test]: Large fixtures exceed the default row, excerpt, and link limits. Assert deterministic navigation order, accurate totals and omitted counts, intact identifiers and source targets, and explicit excerpts. Completed work remains counted and reachable without copying its historical evidence into the status report. Expanding through the cited source locations recovers the omitted definitions; output neither silently presents the selected rows as the entire inventory nor copies all chapter prose.

The existing [observation-only anchor](structural-checking.md#A-check-observation-only) governs this extension of `check`: source inspection leaves files and directory entries unchanged and runs no project tools, renderers, tests, verifiers, or network requests.

## Sources and derived facts

`SUMMARY.md` remains the chapter map. Its hierarchy and titles describe where material lives; configuration assigns the section roles. The view combines that navigation with the Book's existing records and milestone fields. It does not require another map or a second authoring format.

| Observation | Source and interpretation |
| --- | --- |
| Phase, source directory, and section roles | The explicit `anchorbook.toml`, including each mapping's chapter or part scope; no inference from unfinished work, headings, or directory names. |
| Chapter titles, paths, and order | The supported `SUMMARY.md` navigation, including its distinction between local chapters, targetless drafts, and external entries. External entries are not fetched. |
| Milestone identity, outcome, and recorded status | The owning roadmap's existing fields. Proposed, Ready, In progress, Blocked, and Complete remain authored milestone states. |
| Design basis and dependencies | The authored field text and its explicit links. Prose is preserved as a statement or excerpt; words such as “Milestone 1” do not establish a resolved dependency edge. |
| Record identity, kind, and acceptance | The existing anchor, requirement, and decision definitions. Draft or accepted describes design acceptance. |
| Authority and planned coverage | The record reader's authority references and the roadmap reader's anchor-criterion coverage. Planned coverage supplies no executed evidence. |
| Structural findings and input problems | The structural report and located diagnostics from the existing readers, with the scope that could be evaluated. |

Use the shared configuration, navigation, record, and roadmap readers. The new responsibility is collecting their observations and presenting a smaller view. Do not introduce a competing parser or a persistent relationship store. A dependency graph or broader [proposal relationship model](rfds.md#shared-relationship-model) needs its own explicit relationships and validation; this view does not activate RFD support or depend on implementing it.

## Collection and lifetime

```mermaid
%%{init: {"flowchart": {"useMaxWidth": false, "nodeSpacing": 12, "padding": 10}}}%%
flowchart TD
    sources["Configuration and Book sources"] --> collect["Capture current inputs"]
    collect --> structure["Check structure"]
    collect --> readers["Read records<br/>and roadmaps"]
    structure --> view["Compact facts and source links"]
    readers --> view
    view --> cli["CLI report"]
    view --> api["Rust callers"]
    class sources,collect guide-context
    class structure,readers guide-build
    class view guide-design
    class cli,api guide-choice
```

Each invocation loads the selected configuration and navigation, resolves local chapter paths within the configured source, and captures their contents for the shared readers. Derive records, milestones, source locations, and excerpts from those same captured strings. The typed view exists in memory for that invocation; formatting it performs no further discovery or file reads. Rust callers receive the same observations and availability information as CLI callers.

Keep the checked configuration, navigation, and state collection aligned. If an input changes detectably during collection, report the affected state as incomplete and require a fresh invocation. This describes the inputs observed during a local read, not an atomic filesystem revision or a promise that files remain unchanged afterward. No Git command, cached report, rendered Book, verification configuration, or existing generated output is needed to collect the view.

Source references include the chapter path and a line or stable record/milestone fragment where available. CLI paths use the same configuration-directory base as structural diagnostics, independent of the invocation directory. Escape control characters and distinguish quoted source content from the engine's own labels. A title or an excerpt does not replace the definition it points to.

## The check response

The existing `anchorbook check --config PATH` response includes the state view alongside its structural report. The structural rules, their `structural/v1` scope, and their exit statuses remain unchanged. The view is an observation with separate availability, rather than a new assertion that the project is ready or complete. The structural library API and mdBook's structural gate retain their existing meaning. Rust integrations use `checking::check_with_state` to receive a `BookCheck` containing the structural report and independently available `BookState`; `checking::check` retains its structural-only result and read scope. `adapters::check::format_observation` formats the combined observations without further discovery.

The initial text view contains:

1. The selected phase, source and navigation paths, and configured role entry points.
2. State availability and the components observed: navigation, records, and roadmaps. Show record counts by kind and acceptance, and milestone counts by recorded status, only for fully observed inventories.
3. Up to eight open milestone rows in Book navigation order, each with its identifier, recorded status, an outcome excerpt of at most 160 characters, and its source location. Show up to three explicit governing links per row when present. These are navigation choices, not an engine-selected priority order.
4. Counts of additional open and completed milestones and links to up to eight owning roadmap chapters in each group. If more chapter links exist, report their omitted count and point to `SUMMARY.md` for the full map. Mark excerpts and omitted rows or links explicitly. Do not list every task, criterion, or historical result in the summary.
5. Located state-input problems and the statement that verification was not run by this operation. Structural findings retain their existing detail and are not dropped to satisfy the state view's presentation limits.

The library returns the full observed inventory. The CLI prints a bounded selection in navigation order and points to the owning chapters for the rest.

## Failures and interpretation

Report state availability as complete, partial, or unavailable, with availability for each component. A fully read Book with no anchors or milestones has an empty inventory; a failed reader has an unavailable inventory. Do not substitute previous results, guess missing values, or count a successfully parsed subset as the whole Book. A reader that cannot return a validated inventory leaves that component unavailable, while independently observed configuration and navigation can still help locate the problem.

A renderer-path mismatch can produce a structural failure even when the Book sources are readable. Conversely, structural conformance does not establish valid records or roadmap content. For example, the response may report “structure passed; state partial because records could not be read,” with the record diagnostics. Exit 0 continues to mean the structural scope passed; callers must inspect state availability before treating its inventory as complete. Invalid invocation and structural failure/incompleteness retain their existing exit behavior.

The view labels milestone status as recorded. It does not decide whether a Ready milestone has adequate governing design, infer agreement from links, assign work, or promote a milestone because its tasks are checked. Similarly, an accepted anchor is not a satisfied anchor. `check` runs no verification and reports no computed satisfaction; historical evidence remains in the roadmaps, and [verification](verification-evidence.md) establishes results for its evaluated inputs when requested.
