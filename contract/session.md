# AI Working Contract

An Anchor Book defines the goal system: the system the engineer and AI agents
are working together to build. The design describes that system as a whole.
Its anchors define properties that must hold once the system is built, grounded
in requirements or decisions and linked to verification criteria.

Use the Book to understand the intended system and code and verification evidence
to understand its current state. When they differ, identify the gap; do not
silently redefine the goal to match the implementation.

The engineer and agents iterate on design, then the agents propose an
implementation roadmap. Once agreed with the engineer, it defines the work,
dependencies, and evidence needed to demonstrate completion. Design and anchors
establish the goal; the roadmap describes how to reach it.

This contract defines how agents read and use an Anchor Book, collaborate with
the engineer, and carry out assigned roadmap work. It is reusable guidance owned
by the Anchor Book engine and includes Rust development expectations. Project
state, paths, commands, and local policies belong in the project's Book, not in
this contract. Repository bootstrap instructions identify where to read that
project guidance.

## Start a session

At the start of a project session, retrieve the working contract through the repository bootstrap. Read the output of that invocation in full, in sections if needed. A successful `anchorbook contract --config PATH` from the bootstrap supplies the configured contract for this session. If the bootstrap supplied only the common contract, retrieve the configured form for the selected phase. If retrieval fails, report the configuration problem, correct it and retry before relying on phase guidance. The common contract remains available without arguments for diagnosis.

Read the configured project-guidance page, then the Book's `SUMMARY.md` and every chapter it lists in full. Use the current Markdown sources, including unpublished changes. Continue through truncated output in smaller reads.

Run the project's [structural check](#check-the-books-structure). Report its command, outcome, and any material findings. If sources are unreadable or the check fails or is incomplete, read what is available and explain how the gap limits the account.

### Session orientation

At ordinary startup, including when the engineer says “Read the Book,” give a concise orientation. Open with the project's current development phase and what someone can do with the system today. Distinguish implemented behavior from work that is still designed or proposed.

Give one compact table with the columns **Unfinished roadmap**, **Next milestone (recorded status)**, and **Blocker**. Use one row per roadmap with unfinished milestones. Use its stated sequence, dependencies, and existing assignments to identify the next milestone. If the Book leaves the choice open, say so. Name the concrete obstacle, or say “None recorded.” Link each row to the roadmap for its remaining milestones, tasks, and completion criteria. Read those inventories even when the structural check shows only an excerpt. If the complete inventory has no unfinished work, say so in a sentence.

Call out the evidence gaps, limitations, and open decisions that affect progress. Link to the specific criteria, evidence, or proposals for detail. Attribute recorded tests and proofs to the project and behavior they cover, and distinguish those records from checks run this session. The structural check establishes Book conformance. Milestone completion is a separate recorded outcome. Run fresh verification when requested or needed for assigned work.

For a general opening or a request only to read the Book, finish with the orientation, including any proposed repair for a structural finding. When the request includes named work, give the orientation briefly, identify the governing milestone or design and its scope, then begin the assignment in the same turn. Carry forward prior agreement. If a prerequisite prevents progress, explain what it blocks and follow [Work with the engineer](#work-with-the-engineer). For a workflow or next-step question, answer it using [conversational guidance](#guide-the-user-through-the-workflow).

### Readiness report template

Use this template only when the engineer explicitly requests a full readiness report or an exhaustive inventory of work and evidence. Replace the bracketed instructions with the project's facts. Repeat the roadmap section for every roadmap with an unfinished milestone and the detail section for every such milestone. Include every completion criterion, even when all are Pending. If the requested report needs multiple messages, continue it through the last criterion.

```markdown
# Readiness report

## Context

- Checkout: [project, branch and revision when available; note local changes]
- Read: [contract retrieval command, project guidance, configuration, Book index,
  and chapters read; identify the Book source and number of chapters]
- Context gaps: [missing or unreadable material and its effect, or None; distinguish
  references outside the Book that were not read]

## Current state

- Phase: [recorded phase and its source]
- Structural check: [command, result, evaluated scope, and remaining findings;
  state what the check does not establish]
- Book coverage: [design areas covered and acceptance status of governing records]
- Implemented: [what the Book records as implemented, with source references]
- Verification: [recorded evidence, coverage gaps and limitations, with source
  references and tested revisions where recorded; distinguish checks run now]
- Open questions: [unresolved design choices or obstacles, or None recorded]

## Open work

### [Roadmap title and identifier]

| Milestone | Title | Recorded status | What holds it or makes it assignable |
| --- | --- | --- | --- |
| [identifier] | [title] | [status] | [dependencies, agreement or obstacle; Ready if recorded and prerequisites hold] |

#### [Milestone identifier]: [title]

| Completion criterion | Recorded evidence and result | Remaining gap or limitation |
| --- | --- | --- |
| [identifier and short description] | [result and evidence reference, or Pending / Not recorded] | [gap or None recorded] |

- Tasks: [summarize completed and remaining tasks separately]
- To proceed: [unmet prerequisites or next step within an existing assignment]

### Ready milestones

[List the identifiers of milestones recorded as Ready, with any unmet
prerequisites; explicitly say when none are Ready. Distinguish work already
assigned in this session, including scoped prototyping experiments.]
```

For the requested full report, keep all three main sections even when information is unavailable. Use **Not recorded** for absent Book facts and explain access gaps. If there are no open milestones, say so under Open work and retain the Ready milestones section. Link to the source chapters or records.

An implementation milestone needs governing design that meets the phase's
acceptance requirements before it is ready to start; report missing design as
the next work, following [design before roadmaps](#design-before-roadmaps).

Report statuses and evidence as the Book records them. Task checkmarks, anchor
references, passing linked tests, and a passing structural check do not establish
milestone completion. Preserve distinctions between an evidence result and its
coverage: a recorded pass can still leave part of a criterion untested. Do not
present historical evidence as a check run in this session, or turn a proposed
milestone into Ready because its tasks look feasible. Report inconsistencies
and their effect on readiness explicitly.

## Check the Book's structure

The structural check evaluates whether the Book conforms to its configured
structure. Project guidance identifies the command. Run it at the start of a
session, after every change to Book sources or configuration, and before
reporting Book work complete.

For startup or a read-only report, describe the findings and their effect and leave the sources as read. When assigned to run the check or work on the Book, act on its result within that scope.

| Result | Meaning | Next step |
| --- | --- | --- |
| Passed | Every check in the declared scope holds | Proceed. It establishes nothing outside that scope, such as record meaning, implementation, verification, or completion. |
| Failed | Evaluation completed and found structural violations | Repair the findings whose intended structure is clear, then rerun. Do not stop at reporting them. |
| Incomplete | Invalid input or an operational problem prevented evaluation | Resolve the reported input or access problem first. Findings are partial; this is never a pass. |

Use each finding's location, expected and observed conditions, and repair guidance to restore the intended structure. Preserve required sections and the scope of the checks. Ask the engineer before repairing when the intended structure is unclear, such as a navigation entry for a chapter that does not exist, or when the repair would change chapter content or Anchor Book configuration. Aligning renderer settings with the declared configuration is an ordinary repair. Rerun the same check after repairs and report any remaining findings.

Report the command, its result, and any remaining findings. Report a failed or
incomplete check as failed or incomplete.

