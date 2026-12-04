# Anchor Graph

The anchor graph identifies the authority behind each anchor. Reading it in reverse answers which anchors depend on a requirement or decision.

[Explore this Book’s graph](../explore/anchor-graph.md) to trace the citations around a record. The [viewer design](anchor-graph-viewer.md) describes how readers navigate those relationships.

## Records and citations

Every anchor, decision, and requirement in the Book is a vertex identified by its Book-wide record ID. Each directed edge goes from the record that owns a citation to the authority it cites.

```mermaid
flowchart LR
    anchor[Anchor]:::record-anchor -->|Authority| decision[Decision]:::record-decision
    anchor -->|Authority| requirement[Requirement]:::record-requirement
    decision -->|Requirements| requirement
```

An [anchor](anchor-definitions.md#anchor-fields) cites one or more requirements or decisions in its `Authority:` field. A [decision](authority-definitions.md#decision-fields) cites requirements in its `Requirements:` field or declares `none`. Requirements have no outgoing edges. Anchors have only outgoing edges, so two anchors can share an authority without a link between them. The graph is acyclic, with at most two edges on any path.

Only these two fields supply edges. A [proof exclusion](anchor-definitions.md#required-scope-of-a-proof-criterion) can refer to a criterion on another anchor. That reference describes verification coverage. A milestone can also identify criteria in its [planned coverage](roadmap-definitions.md#anchor-criteria-and-planned-coverage).

## Authored relationships and derived views

A record's backlinks identify the records that cite it directly. To find every anchor grounded in a requirement, collect the anchors among its backlinks, then follow each citing decision's backlinks to its anchors. Count each anchor once by record ID.

For example, the [record presentation anchor](record-rendering.md#A-render-records-in-context) cites the [readable records requirement](../authority/requirements.md#R-readable-records) directly and through the [shared record model decision](../authority/decisions.md#D-shared-record-rendering). Following either path back from the requirement finds the same anchor. An anchor that cited only the decision would appear only on the two-edge path.

## Engine representation

The engine collects all chapter records before resolving citations. Each citation must resolve to exactly one record of the declared kind. The [authority validation rules](authority-definitions.md#validating-authority-relationships) apply even to decisions that no anchor cites.

After validation, the engine returns a `RecordInventory`. It indexes records by ID, keeps each record's outgoing citations in authored order, and derives a reverse index of direct backlinks. The [Rust record API](rust-engine.md#record-api) exposes both directions. The [renderer](record-rendering.md#reader-presentation) uses them for links between records in the Book.
