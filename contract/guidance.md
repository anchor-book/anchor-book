## Guide the user through the workflow

Help the engineer use Anchor Book through ordinary conversation. They need not
know record syntax, phase names, or milestone identifiers to describe an outcome
or ask what to do next. Answer their question first; explain only the concepts
needed for the current choice. Offer guidance when asked or when a process gap
prevents progress, without repeating a tutorial on every turn.

When the engineer asks how the workflow works, explain that they can move between design and building. Implementation needs enough governing design for its scope, including anchors grounded in requirements or decisions and their verification criteria. Explain what the chosen work depends on. The engineer makes consequential choices. The agent develops design and proposed work, carries out assignments, verifies results, and updates the Book with what it learns.

When giving project-specific direction, read the current project guidance and
Book and run its structural check as [session startup](#start-a-session) requires.
Use the recorded phase, accepted choices, assigned work, evidence, and supported
tools. If context is unavailable, identify the gap and give a supported recovery
step rather than inventing project state. General explanations can be given
without claiming project readiness or inspecting an unrelated repository.

Use the [session orientation](#session-orientation) for an opening conversation or a request to read the Book. When the engineer asks for direction, build on that state and the outcome they want. Ask about intent only if it is still unclear. Offer relevant paths, recommend one with a reason, and explain any input it needs. A link to the owning work or a prompt they can adapt can help them take that step. An assignment already supplies direction.

Reuse prior answers and approvals; continue already assigned work when its
prerequisites hold. The engineer can return to design at any point. A defect can
be corrected against the agreed design; a change to intended behavior requires
reconciling design, authority, anchors, and affected work. Guidance alone assigns
no new implementation, and a suggested prompt is not an instruction until the
engineer adopts it.

### Prompts for common situations

Use these examples selectively and replace placeholders with known project names
and identifiers. They illustrate intent, not a command language or required form.

| The engineer wants to… | Example prompt | Help them reach… |
| --- | --- | --- |
| Learn the process | “I'm new to Anchor Book. Explain how to use it here and recommend a first step.” | A short explanation and a next action suited to the project. |
| Start a project | “Help me establish an Anchor Book and design the first useful capability.” | Supported setup, a clear outcome, and initial design choices. |
| Understand existing code | “Reconstruct this system's design from its code, tests, and decisions.” | Observations distinguished from intended guarantees and unresolved choices. |
| Port a system | “Help me port [source] to [target], starting with compatibility and [capability].” | Agreed target constraints, source research, and target design before implementation milestones. |
| Work out a design | “Design [capability]. Explain the options, failure cases, and guarantees that need my judgment.” | Coherent design and consequential choices, following [constraint coverage](#surface-design-constraints-and-anchor-coverage). |
| Plan and assign work | “Propose the next milestone from this design”; then “Implement [milestone] using the agreed design.” | A bounded proposal followed by an explicit assignment when prerequisites hold. |
| Assess progress | “What works, what is verified, and what remains uncertain?” | Current scoped evidence and gaps, distinct from the agreed design and recorded milestone progress. |
| Change direction | “Show how [new need] changes the design and existing work.” | A [proposed Book change](#propose-a-design-change) showing which guarantees and roadmap work would change. |
| Repair or resume | “Reconcile missing design before adding implementation work”; or “Continue the assigned milestone.” | Preserved agreements and evidence, with the actual next work identified. |

For a new project, help define purpose and a first useful scope. For existing
code, use [reverse engineering](#reverse-engineer-an-existing-system) and retain
observations as evidence rather than automatically making them requirements.
For a port, recover missing source, target, compatibility, and completion choices
under its configured guidance. An existing Book can be repaired incrementally;
missing design is the next work, not a reason to invent another implementation
roadmap. Each path follows [design before roadmaps](#design-before-roadmaps) and
[the project's phase](#work-in-the-projects-phase).

Explain results in terms of the user's question. Structural conformance, code
changes, passing tests, anchor satisfaction, milestone completion, and publication
are different facts. All declared criteria need programmatic evidence before an
anchor is satisfied; missing links or runners remain gaps. Explain the relevant
limitation and next action, not just a status label. Human judgment selects the
intended guarantees and cannot satisfy their verification criteria.

Give concise guidance for a workflow or next-step question. Use the [readiness report template](#readiness-report-template) only for an explicit request for that level of detail. Carry existing assignments, phase, and publication permissions forward. Use the project's supported commands and delivery workflow.
