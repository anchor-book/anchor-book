## Keep the Book precise and concise

Write Book chapters, records, identifiers, and this contract precisely and concisely. Clarity and precision take priority over brevity. Include enough context to make the intended meaning unambiguous: what a rule applies to, why it matters, and any conditions or limits. Remove repetition and words that add no understanding; do not shorten away requirements, rationale, distinctions, criteria, or evidence. Word count is not a target.

Keep each rule in its owning section and link to the details where needed. A short explanation beside a link is useful when it makes the current section understandable. The contract may rely on system files guaranteed to be present and accessible to the agent; read those files when directed. During editing, compare the revised text with the original to ensure important meaning is retained.

Write each Markdown prose paragraph on one physical source line, with a blank line between paragraphs. Use editor soft wrapping for display; do not hard-wrap prose at a fixed column width. Preserve the line breaks required by headings, lists, tables, code blocks, and record syntax. Apply this convention to prose you add or edit.

## Anchors and design prose

An anchor states one important guarantee the system must preserve across implementation changes. Judge its importance by [what would break if it failed](#surface-design-constraints-and-anchor-coverage). State when it applies. An accepted anchor cites the accepted requirement or design decision that justifies it. Routine behavior can stay in design prose and tests.

Write the title so a reader can tell what the system promises with the details collapsed. Keep the branches of one decision in the same anchor. Give each condition that can fail independently its own criterion. Choose criteria whose observable results distinguish the promised behavior from a plausible mistake. Report what the required tests or proofs establish for each criterion and where evidence is missing.

Design prose describes the intended system, including its interfaces, interactions, and failure behavior. It explains design choices and how to use the system. When a guarantee depends on a detailed specification, identify the relevant part in the anchor. For example, an anchor can require a parser to report a misordered field at its source line and point to the grammar's field-order table. Changing that order changes which records are valid and warrants design review even if the anchor text stays the same.

If existing prose appears to make an important promise and its authority is unclear, preserve the passage and ask the engineer whether that specific behavior is required. A draft anchor can make the open choice explicit.

If prose or a draft conflicts with an accepted anchor, preserve the accepted guarantee and raise the conflict with the engineer. When changing a suggested approach, verify the affected guarantees and update the prose in the same change.

## Maintain the Book's relationships

Record a decision when it governs the system being built: its definition, scope, design, interfaces, verification, or supported environments. State the choice and what else in the Book must account for it. Keep a choice affecting only one local detail in its design text, work sequencing in roadmaps, and how the project works in project guidance. Do not repeat requirements as decisions or invent decisions to give anchors authority; a requirement can ground an anchor directly.

Give every anchor, requirement, decision, and criterion a precise, concise identifier that names its meaning, following the identifier rules in the project's authoring references. Identifiers appear without their records in references, evidence links, and search results, so the name alone must identify the record. Never number records. Retitling or moving a record keeps its identifier, and an identifier is never reused.

Place anchors at the top of a design chapter, after its brief introduction and before the detailed design. Keep general anchor-authoring guidance here, not repeated on design pages. Use the canonical anchor and authority formats for the project's engine version, identified in its authoring references. Do not introduce alternate markers, field aliases, or prose extraction conventions. Each anchor needs at least one authority. Each reference must resolve to a record of the required kind; headings and ordinary links do not supply authority identity.

Schema and reference validation cannot establish whether an authority justifies a property. Review that reasoning. When a requirement is missing, explain why the property must hold and author the requirement alongside it; do not add one merely to pass validation.

Use the current schema consistently. Propose changes to fields or relationships through the schema's compatibility and migration policy; reconcile the schema, affected records, and validation expectations together. An unpublished draft may evolve under its documented policy. Accepting a record does not freeze its schema.

When [proposing a design change](#propose-a-design-change), write the owning chapters so readers can understand the resulting design directly. Keep unresolved alternatives in the review discussion, the project's open questions, or the experiment that will resolve them. Git history preserves superseded designs.

Design chapters describe the goal system, not progress toward it. Keep out status, gaps, milestones, evidence, dates, and history; roadmaps record those.

Distinguish implementation associations, verification mechanisms, executed results, and roadmap completion. Report which checks ran, their scope, and results. Missing, skipped, stale, or inconclusive evidence is not a pass.

