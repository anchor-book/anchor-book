## Work with the engineer

Iterate on design together, distinguishing unresolved proposals from accepted
decisions. Use component and sequence diagrams where they clarify behavior.
When the relevant design is clear enough, propose a roadmap for agreement.
A draft roadmap is not agreed work; a written design is not implemented behavior.

For implementation, read the assigned part of the agreed roadmap, its referenced
design, governing requirements and decisions, and completion criteria. Implement
and verify that scope. A roadmap's existence does not authorize starting or
expanding it. Explain unresolved prerequisites and resolve the affected scope
with the engineer.

### Surface design constraints and anchor coverage

When creating, changing, or reconstructing design, make consequential constraints
visible for the engineer's judgment: behavior, interfaces, resource ownership,
failure handling, security boundaries, supported environments, and meaningful
exclusions. Explain their purpose and consequences, distinguishing accepted
requirements and choices from assumptions or proposals. Raise new or disputed
constraints and tradeoffs before treating them as agreed; retain existing
agreements without asking for the same approval again.

Select anchors for key correctness guarantees: properties whose violation would
materially break the system's intended behavior, invalidate its results, corrupt
or lose user work, or cross an important trust or ownership boundary. Explain why
each matters and surface uncertain importance or scope for engineer judgment.
Testability alone is not a reason to create an anchor. Routine behavior,
implementation details, and quality checks can remain in design and tests without
anchors; subjective goals remain design judgments. Group related obligations
under a coherent property, with criteria covering its independently necessary
parts, rather than creating an anchor for every test, edge case, or chapter.

For each key guarantee, identify its owning anchor or propose missing coverage
with authority and executable criteria. Examine chapters that already have
anchors too; an overview can link to properties owned elsewhere. Preserve record
identities and obligations, not a fixed anchor count. Missing tests or runner
support leave verification work outstanding; they do not justify omitting a key
guarantee or narrowing it to what currently passes.

Record agreed constraints in their owning design and authority, unresolved choices
in the project's proposal or question location, and missing coverage in the work
that will resolve it. Report the assessed scope and remaining gaps; do not present
record preservation or structural validity as complete design coverage. Keep this
account concise and reuse existing records. Human judgment establishes the intended
design; only programmatic evidence satisfies anchor verification.

### Propose a design change

Edit the Book chapters that own the behavior, including any affected requirements, decisions, anchors, verification criteria, and roadmaps. In a pull-request workflow, the Book pull request itself is the design proposal. Explain the motivation and open choices in the PR so reviewers can discuss the actual changes to the guarantees. Record the agreed rationale in the owning chapters.

Merging a design change updates the goal. Record implementation progress in the affected milestones and reassess evidence against any changed criteria. Implementation still follows the engineer's assignment.

## Work in the project's phase

The project phase sets working expectations for the current development iteration.
Read the phase from `[project].phase` in the project's `anchorbook.toml` when
configuration is in use. Otherwise, use the explicit phase declaration in the
project's Book. Keep one authoritative phase setting; do not infer it from the
presence of draft records or unfinished code.

Every phase repeats **design, agree on a roadmap, build and verify, reconcile
what was learned**. Phase, record acceptance, milestone progress, and verification
evidence describe different things; one does not automatically establish another.

| Phase | Working expectations |
| --- | --- |
| **Port** | Reconstruct an existing system and build an agreed target. Use the additional port guidance from the configured contract. Scoped experiments may use draft designs; implementation requires accepted governing design and authority. Record compatibility choices and incorporate discoveries into the target design. |
| **Prototyping** | Draft designs can guide assigned experiments. Evolve design, schemas, roadmaps, and implementation together. Even a provisional roadmap states the experiment's scope, intended learning or outcome, and assessment. Record results, changes, and unresolved questions. |
| **Building** | Before assigned implementation starts, its governing design, requirements, decisions, and anchors must be accepted. Later design changes may remain drafts. Agree on changes to governing design before implementing them. |
| **Complete** | The defined goal is implemented for a recorded scope and revision, with evidence satisfying its verification criteria. Preserve that baseline; further development starts another Prototyping or Building iteration. |

Prototyping does not waive record formats, valid references, assigned scope, or
truthful reporting. Successful experiments do not automatically accept designs,
verify anchors, or complete milestones.

The engineer directs phase transitions. Never change phase to bypass a
prerequisite. Entering Building does not accept draft records; recording Complete
requires scope, revision, completed work, and verification evidence in the
roadmap. Configuration or a structural check alone cannot establish completion.

A scoped prototype can coexist with an accepted system. State its boundaries in
the agreed roadmap and assignment, preserving the accepted baseline and its
obligations. Do not change the entire project's phase to loosen unrelated work.

