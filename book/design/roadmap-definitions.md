# Roadmap Definitions

Implementation roadmaps turn a sufficiently clear design into the work that reaches it: the outcomes to build, how the work is divided, dependencies, and how completion will be demonstrated. The AI Working Contract (`anchorbook contract`, “Work with the engineer”) defines how agents propose roadmaps and when work may begin.

The relevant design must be clear enough to define the work and its completion criteria; the entire system design need not be finished.

## Defining the work

Each roadmap has a stable identifier, a short descriptive title, and a goal stating what becomes possible when it is complete. Its milestones group work into outcomes an engineer can take on with their agents. Tasks describe the work; completion criteria describe how to demonstrate that its outcome has been reached. A completion criterion is an observable condition shown by recorded evidence, not someone's approval or confirmation; a milestone is Complete when its evidence shows every criterion holds. An implementation milestone without its governing design is not Ready; report the missing design as the next work. Research and design milestones instead name the question, scope, and assessment they will use.

List milestones directly, without a separate overview table. Each records:

- **Identifier:** unique across the Book's roadmaps.
- **Outcome:** the capability or result enabled.
- **Status:** progress using the states below.
- **Design basis:** governing design, authority, and anchors where defined.
- **Dependencies:** prerequisites and required milestones.
- **Tasks:** bounded work, with checkboxes for progress.
- **Completion criteria:** stable identifiers, observable conditions, and planned
  anchor-criterion coverage.
- **Evidence and completion:** results, gaps, and the completion record.

Write milestones in plain Markdown, without HTML, so agents read only content:

```markdown
## Milestone 1. Outcome stated as a title {#roadmap-id-1}

**Outcome:** The capability or result enabled.

**Status:** Proposed

**Identifier:** `roadmap-id-1`

**Dependencies:** Prerequisites and required milestones, or None.

**Design basis:** [Linked design](chapter.md#section) and authority.

**Tasks**

- [ ] Bounded work, checked when done.

### Completion criteria

#### Criterion title {#roadmap-id-1-criterion-id}

The observable condition that shows the outcome is reached.

- **Anchor coverage:** `anchor-id` · `criterion-id` — Full, Partial with its scope, or None with a reason.
- **Evidence:** Pending, or the recorded result.

### Evidence {#roadmap-id-1-evidence}

Shared tested revision and execution context, if needed by several criteria.
Link supporting reports or reproducible checks; criterion entries own results.

### Completion record

Pending, or disposition, integration state, and remaining blockers.
```

Fields are separate paragraphs, in this order, with outcome and status first. The milestone heading and each criterion heading carry their stable fragment as a heading attribute; these fragments are the link targets. Keep prerequisites in Dependencies and governing links in Design basis; assignment history belongs in the project's contribution workflow. Completed preparation may be recorded separately, but neither preparation nor task checkmarks establish acceptance evidence. Add milestones for distinct outcomes; update existing work in place.

Milestones may be split into smaller outcomes. Keep detailed tasks and evidence in one place and link from the parent. Anchors provide traceability, not work boundaries: several milestones may advance one anchor or vice versa. Put work outside a roadmap's goal in a separate roadmap. Ownership belongs to assignments; owner fields and issue links are optional.

When an [RFD](rfds.md) coordinates the change, link it to the affected work. Several roadmaps can implement one proposal; one milestone can serve several proposals. The roadmap owns task and evidence records, while the RFD preserves the coherent change and derives progress from these links.

The Anchor Book preprocessor reads this format in the chapters of the `implementation-roadmaps` role: it validates milestone and criterion identifiers and anchor-coverage references and renders each criterion as a collapsible section, as [Roadmap rendering](record-rendering.md#roadmap-rendering) describes. A malformed milestone fails the Book build with a located diagnostic.

## Naming and references

Refer to **Engine Bootstrap — Milestone 1**, for example, using roadmap ID `engine-bootstrap` and milestone ID `engine-bootstrap-1`. Record each milestone ID with a matching link target. Preserve IDs and numbers when reordering work or refining titles. Retired IDs are not reused; new work receives an unused number. These identify work, not system properties.

## Anchor criteria and planned coverage

Give each completion criterion an ID unique within its milestone, with fragment `<milestone-id>-<criterion-id>`. Preserve both IDs through title or presentation changes.

Link to the anchor and name its criterion ID; keep the verification requirement in the anchor rather than copying it. One completion criterion may address several anchor criteria, and several entries may address the same anchor criterion.

| Planned coverage | Meaning | Written |
| --- | --- | --- |
| Full | The work addresses the entire referenced criterion, as it currently reads. | `— Full`, with no qualifier; notes go in the evidence |
| Partial | The work addresses a stated portion of the criterion. | `— Partial: <scope>` |
| None | No anchor applies; give a reason, such as design preparation or contributor setup. | `None — <reason>` |

A Full entry with a qualifier, such as "Full for the declared versions", is a Partial entry; write it as one. The roadmap reader rejects a qualified Full, and an entry with no level, as `roadmap.invalid-coverage`. When a criterion grows after its milestone is Complete, change that milestone's Full entry to Partial with the scope it covered.

Planned coverage is not verification by itself. Once a milestone is Complete, its Full entries become [claims](verification-evidence.md#claims-of-completion) that `verify` checks against current evidence; Partial entries claim nothing. Review the scope and evidence of partial entries before claiming combined full coverage. Do not invent anchors to cover preparation tasks. Design links supply context; authority is traced through the anchors' own references.

When anchor criteria change, reassess milestone scope and evidence against the new design. Future engine support will validate identities and derive backlinks without duplicate coverage lists.

## Recording progress

| Status | Meaning |
| --- | --- |
| Proposed | Outcome and work are drafted for review |
| Ready | Scope and criteria are agreed, and prerequisites are satisfied |
| In progress | Assigned work has begun; remaining tasks and gaps are recorded |
| Blocked | A stated obstacle prevents further progress on the chunk |
| Complete | The outcome and all completion criteria have supporting evidence |

Update code, tests, Book progress, and evidence together through the project's contribution workflow. This model does not mandate direct pushes or pull requests. Do not weaken scope or criteria to match completed work.

## Evidence records

Until results exist, record **Pending**, meaning no acceptance evidence has been recorded for that criterion. When a check or review has run, record what it established and its limits under the relevant criterion. The following information must be recoverable; shared context can be stated once and referenced, without repeating a full table for each criterion:

| Field | Meaning |
| --- | --- |
| Completion criterion | Local criterion ID; include the milestone ID in references from elsewhere |
| Revision | Tested code and Book revisions, identifying both if different |
| Check or observation | What ran or was reviewed, including versions and scope |
| Result | Passed, failed, or inconclusive, with the observed result |
| Supporting record | Test report, CI run, review, or reproducible observation |
| Limitations | Missing cases, partial coverage, assistance, or other limits; state none when appropriate |
| Integration context | Branch work or integrated into main |

Record the latest applicable result for each criterion. Link test associations, reports, and project commands; retain assertion detail when it explains coverage. Keep superseded results only when they explain a current limitation or the correction itself, such as a mutation survivor and its fix; otherwise reference retained history. Preserve unique evidence and unresolved failures when condensing. Omit session narration and resolved tool retries that no longer affect reproduction. Status belongs in Status and Completion record; the latter summarizes disposition, integration, and blockers without repeating the evidence. Other chapters link to these records rather than restating them.

Keep failed and inconclusive results visible. Complete requires evidence for the outcome and every completion criterion; task checkmarks, anchor references, and structural passes are insufficient. Linked anchors may span several milestones or need other evidence, so milestone completion does not automatically verify them.

## Keeping roadmaps current

Reconcile roadmaps in the same change as design. Review outcomes, dependencies, tasks, criteria, anchor references, and evidence; add work or an explicit deferral. Prior evidence stays tied to its tested revision. Follow the AI Working Contract (`anchorbook contract`, “Keep roadmaps aligned with the goal design”) for phase-specific responsibilities.
