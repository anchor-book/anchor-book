# Introduction

anchor-book is an open-source engine for creating, maintaining, and checking
Anchor Books. An Anchor Book is a project's living system definition and working
context. It describes the design, the requirements and decisions that govern it,
and anchors: properties that must hold in the built system. Its implementation
roadmaps organize the agreed work needed to reach that goal.

This is the engine's own Book. It uses mdBook for structure and rendering and
will use the same engine interfaces provided to other projects.

## Using Anchor Book

You can start by asking an agent: “I'm new to Anchor Book. Explain how we should
use it in this project and recommend the next step.” The
[user guide](design/user-guidance.md) explains the working loop and gives prompts
for starting, designing, porting, implementing, checking progress, and resuming.
Your project's agent receives the conversational guidance through the engine's
working contract and applies it to the current Book.

## Reading this Book

[Working on Anchor Book](working-on-anchor-book.md) identifies this repository's
phase, source locations, authoring references, and development instructions.

- [System Overview](design/system-overview.md) introduces the design. The [Anchor Graph](design/anchor-graph.md) shows how to trace an anchor to its requirements and decisions.
- Authority contains the governing [requirements](authority/requirements.md) and [decisions](authority/decisions.md).
- The implementation roadmaps record remaining work and completion evidence. [Verification Evidence](implementation-roadmaps/verification-evidence.md) covers how the engine checks criteria, and [Project Integration](implementation-roadmaps/project-integration.md) covers how projects use the engine. [Roadmap Definitions](design/roadmap-definitions.md) explains the format.
