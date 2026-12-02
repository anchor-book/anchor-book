# Requirements

Requirements state required outcomes and constraints, with their source.

## Initial checker requirements

These records express the checker goals. Their sources explain the product need. Authority links and backlinks are derived from the record inventory.

> **`R-configured-structure`**: **Check the project's configured Book structure**
> Statement: The checker must evaluate the Book selected by the caller against its configured layout and required section roles. Projects must be able to choose directory names and page titles without changing the meaning of those roles.
> Source: The product goal of supporting both new Books and existing project layouts, including a configurable source and generated-output directory.


> **`R-repair-feedback`**: **Give agents enough information to repair structure**
> Statement: A developer or agent must be able to use checker output to locate a problem, understand the expected structure, make an appropriate repair within the assigned scope, and recheck. A pass obtained by removing obligations or weakening the intended configuration does not satisfy this requirement.
> Source: Agents bring a Book into its configured format by checking, repairing, and rechecking; they can only repair what the checker's output lets them locate and understand.


> **`R-observation-only`**: **Preserve the project during checking**
> Statement: Checking must leave project content and directory entries unchanged. It must work locally without rendering, downloading dependencies, executing configured tools, or running project tests. The agent's repairs are separate from a check.
> Source: The separation between checking current structure and operations that create or manage it.


> **`R-truthful-results`**: **Report only what was established**
> Statement: Results must distinguish conformance, known structural violations, and inability to evaluate. They must identify the evaluated scope and blocked checks. Missing or incomplete evaluation cannot count as a pass, and structural conformance must not imply implementation, verification, or roadmap completion.
> Source: The Book's separation of intended properties, implementation progress, verification evidence, and completion claims.


> **`R-shared-checker`**: **Provide the same checking behavior to tools and Rust callers**
> Statement: Developers, agents, CI, and Rust integration tests must be able to use the same checking rules and receive equivalent findings for the same inputs. Rust callers must be able to inspect results without parsing terminal text.
> Source: The goal of distributing the engine as a Rust crate with a CLI and a library usable by consuming projects.


> **`R-independent-engine`**: **Keep the engine usable when its own Book is broken**
> Statement: The engine must compile and run independent tests when this repository's Book is invalid or has not been rendered. Its current Book must also be exercised as a real acceptance case, with independently specified failures supplementing it.
> Source: The goal of developing Anchor Book using its own Book without a circular dependency that prevents diagnosing or repairing that Book.


## Managed content requirement

> **`R-managed-content-boundary`**: **Automation preserves project-authored content**
> Statement: Operations that create or reconcile Book content must distinguish managed content from project-authored content, including design, authority, local guidance, and project terminology; preserve the latter, expose conflicts, and leave already-conforming managed content unchanged.
> Source: The materialization design promises bounded ownership, conflict detection, preservation, and idempotence. The engineer's terminology split makes Anchor Book responsible for standard terms and consumers responsible for project terms. Unlike read-only checking, content management intentionally writes files and needs its own reviewable constraint.

## Authority traceability requirement

> **`R-traceable-properties`**: **Every binding system property has a traceable justification**
> Statement: Every binding system property expressed by an anchor must be grounded in at least one requirement or decision. Engineers and agents must be able to follow those references to understand why the property must hold.
> Source: The Anchor Book method makes the reasons for system properties explicit so engineers and agents can review and evolve the design together.

## Rendering prototype requirement

> **`R-readable-records`**: **Read structured records naturally in the Book**
> Statement: Readers must be able to understand anchors, requirements, and decisions as formatted content in their Book chapters and navigate their declared authority relationships. Structured definitions remain the source. Invalid records or relationships must not be hidden by rendering, and presentation must not claim that a property has been implemented or verified.
> Source: The prototyping goal of reviewing the Book's structured design and authority as readable, connected content while refining the model.

## Record syntax requirement

> **`R-searchable-records`**: **Agents can find records and references with one text search**
> Statement: An agent working from Book sources must be able to locate every record of a kind, with its identity and title, and every reference to a given record, with one line-oriented text search and without running a parser.
> Source: Agents read and search Book sources rather than the rendered Book; record structure that needs block-level reading multiplies their reads and wrong matches.

## Roadmap requirement

> **`R-checkable-roadmaps`**: **Agreed work is compact for agents and checked for references**
> Statement: Implementation roadmaps must be readable by agents as compact source and by people as rendered pages, and their milestone and criterion identifiers and anchor-coverage references must be checked, so a roadmap cannot silently reuse an identifier or cite an anchor or criterion that does not exist.
> Source: Roadmaps written as HTML tables spent about a fifth of the Book's source on presentation that agents read in every session, and nothing checked the anchor references they record.

## Verification requirements

> **`R-criterion-evidence`**: **See whether current evidence supports each criterion**
> Statement: Engineers and agents must be able to see the project's progress toward its goal design: for every anchor criterion and each verification method it requires, whether current results support it, which tests or proofs they come from, and where evidence is missing or failed. Agents in the build loop must be able to get this for the anchors they are changing with one command. Missing or outdated evidence must never appear as support. An anchor is satisfied only when every criterion and each of its required methods have current passing evidence. Known uncovered obligations must be declared as criteria so they cannot disappear behind passing checks for other behavior.
> Source: Anchors declare required verification methods, but completion and verification are otherwise recorded by hand in roadmaps, so nothing shows which anchor criteria are actually supported.

> **`R-proofs-establish-criteria`**: **A proof counts only when it establishes its criterion**
> Statement: A proof must count as evidence for a criterion only when it establishes that criterion's stated claim over the production code the system executes, within the criterion's declared domain, boundary, assumptions, and exclusions. A successful verification whose specification is weaker than the claim, holds vacuously, rests on unrecorded assumptions, or describes different code or inputs from the current run must not appear as support for the criterion.
> Source: Verus establishes that code meets its specification, not that the specification expresses the design. Agents that write both the code and its specification can obtain a passing proof that establishes less than the criterion requires.

## Conversational guidance requirement

> **`R-guided-workflow`**: **Engineers can learn and navigate the workflow through their agent**
> Statement: The engine must deliver reusable guidance that lets an agent explain how to use Anchor Book, help the engineer express an intent in ordinary language, and recommend a concrete next step grounded in the project's current design, agreements, work, and evidence. Guidance must distinguish explanation and proposal from assigned work, preserve existing agreements, and identify consequential choices for human judgment.
> Source: Engineers need help understanding the Anchor Book process and what to ask their agent next; a system definition and a list of roadmaps do not supply that user flow on their own.

## Project integration requirements

> **`R-project-adoption`**: **Rust projects adopt Anchor Book through the crate**
> Statement: A Rust project must be able to adopt Anchor Book by depending on the published crate and adding configuration, while keeping its existing commands, Book layout, toolchains, and dependency choices. Adoption must not require the engine's development checkout, wrapper commands, or changes to the versions of unrelated dependencies.
> Source: The goal of distributing the engine as a crate for other Rust projects, including projects with existing mdBook Books, multi-crate workspaces, and pinned toolchains.

> **`R-book-migrations`**: **Projects can tell what their Book needs after an engine upgrade**
> Statement: An engineer or agent must be able to discover which migrations a Book still needs. The engine must apply exact edits, preserve content outside them, and explain changes that need project judgment. A completed migration must stay closed. Projects that miss a supported upgrade must still be able to find the instructions for it.
> Source: A project upgrading the engine can have a mix of older and current forms in the same Book. It needs to keep its design intact and to know when the upgrade work is complete.

> **`R-project-verification`**: **Projects formally verify their own code against their Book**
> Statement: A project must be able to formally verify its own production code with Verus against the proof criteria in its Book, and see which of those criteria its proofs establish, using its own Verus version and verification toolchain.
> Source: The goal of integrating formal verification into the development of projects that use Anchor Book, not only of the engine itself.

> **`R-programmatic-verification`**: **Anchor satisfaction requires programmatic evidence**
> Statement: Only executable checks may establish anchor satisfaction. Human or agent review, approval, or recorded judgments must not satisfy a criterion or gate its verification state, including as a proof guard. Tests must assert behavior rather than merely relay a judgment. Missing executable checks remain verification gaps; design and change reviews remain separate activities.
> Source: The engineer's requirement that anchors be verified only through programmatic means.
