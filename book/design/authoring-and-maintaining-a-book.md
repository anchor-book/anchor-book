# Maintaining the Design {#authoring-and-maintaining-a-book}

Authors write the intended system in design chapters and place each anchor in the chapter that owns its property. Choose a stable name using [Anchor IDs](anchor-ids.md). The [record line grammar](anchor-definitions.md) defines how to write the property, its authority citations, and its verification criteria and methods.

Record a required outcome as a requirement and a governing choice as a decision. A decision can cite the requirements behind it. [Requirement and Decision Records](authority-definitions.md) gives the fields for both record kinds. The [Anchor Graph](anchor-graph.md) shows how to trace a changed requirement or decision back to the anchors that rely on it.

Keep a record's identifier when moving or retitling it. When a design change alters a property, review its authority and verification criteria together, then update the [affected milestones and their evidence](roadmap-definitions.md#keeping-roadmaps-current).

Propose changes in a pull request against the chapters that own the design. Include the affected anchors and milestones so reviewers can follow a change from the design through its verification. Git history preserves earlier designs.
