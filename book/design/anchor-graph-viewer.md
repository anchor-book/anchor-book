# Anchor Graph Viewer

A reader looking at an anchor may want to know why it exists. A reader changing a requirement needs to know which anchors depend on it. The viewer answers both questions from the same [Anchor Graph](anchor-graph.md). [Explore this Book’s graph](../explore/anchor-graph.md) and select a record to see its citations and the records that cite it.

## Anchors

> **`A-render-navigable-anchor-graph`**: **Readers can trace the Book's authority in either direction**
> Property: In a Book with a viewer, every validated record is reachable, including a record with no citations. Each displayed connection identifies its authored source and target. Readers can follow either end, distinguish a direct citation from a path through a decision, and open the corresponding definition in its chapter.
> Authority: `R-readable-records`; `D-shared-record-rendering`
> - Criterion `graph-fidelity` [test]: Compare displayed IDs and directed endpoint pairs with an independently specified fixture containing a direct citation, two paths to one requirement, two anchors sharing authority, an isolated record, and a cross-anchor proof exclusion. Expanding a path retains the intervening decision and displays each record once. Invalid inventory fails rendering.
> - Criterion `record-navigation` [test]: Starting in the overview and from a nested chapter, find a record by title or ID, follow a citation in each direction, expand a two-step path, and open the correct definition. From an anchor, follow a named verification criterion to its statement and required methods. Reload a selection, use browser Back and Forward, and exercise an unknown selection and a Book served under a path prefix.
> - Criterion `text-navigation` [test]: Traverse the same fixture using keyboard-operated text links with scripting disabled. Check each relationship's direction and definition target in a narrow layout and in the combined print view, including a record with no referrers.

## The whole Book

The overview groups records into **Anchors**, **Decisions**, and **Requirements**, in that order from left to right. Each mark represents one record. Arrows point from the record making a citation to the authority it names. An anchor that cites a requirement directly has an arrow across the middle column. Column headings give the number of distinct records of each kind. A record with no connections still has a place in its column.

A searchable list accompanies the map. It shows the record's title, ID, and owning chapter. Typing part of a title or ID narrows the list and highlights the matches on the map. The full map and its totals stay visible as context. Pointer and keyboard selection open the same record. An empty Book and a search with no matches each have their own message. Clearing the search restores the list.

## Following a record

| Reader action | What the viewer shows |
| --- | --- |
| Select a record or follow **View in graph** from its chapter | The selected record's title, kind, ID, and chapter. The map shows all its direct incoming and outgoing citations. The lists **Cites** and **Cited by** name the records at the other ends. |
| Select a neighbor in the map or either list | That neighbor becomes the focus. Arrows retain their authored direction, even when the reader follows a backlink. |
| Choose **Trace through decisions** on an anchor or requirement | For an anchor, add the requirements cited by its decisions. For a requirement, add the anchors citing its decisions. Keep the intervening decisions, every distinct citation on those paths, and one node per record ID. The text names each path with “via” and the decision's title. |
| Choose **Open in chapter** | Open the record's existing permalink so the reader can read its property, choice, or requirement in context. Browser Back returns to the selected record. |
| Choose a link under **Verification criteria** on an anchor | Open that criterion in its defining chapter. The reader sees its statement, required methods and, for a proof, its scope. Back returns to the anchor in the viewer. |
| Choose **Whole Book** | Restore the overview. Browser Back and Forward revisit selections. A copied viewer link opens with the same record in focus. |

Outgoing records follow the author's citation order. Incoming records use the inventory's stable ID order. When either list is empty, the viewer says which direction is empty. Chapter membership, proof exclusions, verification results, and shared authority create no additional edges.

### A requirement with two paths to the same anchor

Start with [Preserve the project during checking](../authority/requirements.md#R-observation-only). Its **Cited by** list includes [Checking preserves the Book for deliberate repair](structural-checking.md#A-check-observation-only) and the decision [Checking and repair are separate operations](../authority/decisions.md#D-separate-check-and-repair). Choose **Trace through decisions**. The same anchor also cites that decision, so it stays on the map once, with both paths visible. A second anchor, [Findings give agents enough information to repair the format](check-diagnostics.md#A-check-actionable-diagnostics), reaches this requirement only through the decision.

```mermaid
flowchart LR
    preserve["Checking preserves<br/>the Book"]:::record-anchor -->|Authority| observe["Preserve the project<br/>during checking"]:::record-requirement
    preserve -->|Authority| separate["Separate checking<br/>from repair"]:::record-decision
    findings["Actionable<br/>diagnostics"]:::record-anchor -->|Authority| separate
    separate -->|Requirements| observe
```

The diagram follows one decision from this requirement. In the viewer, selecting either anchor reveals its own citations. **Open in chapter** takes the reader to the full wording.

## From a criterion to its evidence

For example, select [the authority-validation anchor](../explore/anchor-graph.md#ab-graph-A-records-valid-authority) and open [`formal-authority`](rust-engine.md#ab-criterion-A-records-valid-authority--formal-authority). The criterion names the property of the production validator, the assumptions of its proof, and the exclusions covered by tests.

In an evidence-enabled build, each required method opens the checks linked to that exact anchor and criterion. A test leads to the test function and its individual execution result. A proof leads to its formal claim, the model or specification it uses, the production functions it covers, and the verifier result for each linked function. Readers can inspect assumptions and exclusions and follow an excluded case to its covering criterion. If a verifier checked a separate model, the view identifies that boundary and any evidence connecting the model to production behavior.

Each check links to its **run receipt**, the result identifying the check, evaluated inputs or revision, runner and version, executed scope, and outcome. The reader can follow the receipt to its supporting report when published and return to the originating criterion. For a proof, a successful target run, a verified function, and outstanding witness or sensitivity checks each have their own meaning. The criterion shows the state supplied by [verification](verification-evidence.md#book-build-evidence). It can stay unsatisfied after the target passes. Without a current result, the reader sees the outstanding obligation and its reason. These links are local to the selected criterion and leave the authority map's citation counts intact.

## Rendering and links

A Book author provides an ordinary chapter in `SUMMARY.md` and names its source path in the mdBook configuration. The renderer appends the viewer after the chapter's introductory prose. The chapter title and location belong to the author.

```toml
[preprocessor.anchorbook]
anchor-graph-page = "explore/anchor-graph.md"
```

With the setting present, the adapter resolves it against the Book's source directory. It requires one local chapter with an output route and reports an invalid selection during the build. With the setting omitted, record cards use their existing chapter links. The viewer's records and citations come from the same validated `RecordInventory` as the cards. The renderer iterates `records()`, reads each record's `references()`, and uses `backlinks(id)` for direct referrers. It resolves chapter destinations from mdBook's output routes. One build supplies the map, text lists, and permalinks.

Share the chapter URL from the table of contents. mdBook also copies its first chapter to the root `index.html`. If that first chapter is nested, the root copy serves its chapter-relative links at a different depth. This Book opens with a root-level Introduction and links to the graph from there.

Viewer selections use fragments such as `#ab-graph-R-observation-only`. The definition keeps its canonical `#R-observation-only` in the authority chapter. This distinction lets both targets coexist in the combined print view. If a saved selection refers to a removed ID, the viewer names the missing ID and offers the overview and search.

The build emits a linked text index and both adjacency lists as ordinary HTML. With scripting disabled, following a decision's link and then one of its neighbors traverses the same two-step path. Scripting adds the interactive map and search. A narrow screen stacks the lists below the selected title. Every map action has a text link or native control with visible keyboard focus. Record kind and arrow direction are written out as well as drawn. The map uses the active [Book theme](book-themes.md). Robot Rainbow uses its existing anchor, decision, and requirement colors. Print uses the text index and lists, with links to the definitions in the printed Book.
