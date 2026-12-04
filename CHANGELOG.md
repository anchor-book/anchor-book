# Changelog

## [Unreleased]

## [0.1.3](https://github.com/anchor-book/anchor-book/compare/v0.1.2...v0.1.3) - 2026-12-04

### Added

- link graph anchors to criteria and design evidence receipts
- add an interactive Anchor Graph chapter to the Book

### Added

- Books can set `anchor-graph-page` under `[preprocessor.anchorbook]` in `book.toml` to generate an interactive map and a linked text index from their records. Readers can trace citations in either direction and open individual verification criteria from an anchor.

## [0.1.2](https://github.com/anchor-book/anchor-book/compare/v0.1.1...v0.1.2) - 2026-12-03

### Added

- organize the Book design and add a switchable Robot Rainbow theme

### Other

- retire the Symposium adoption roadmap

### Added

- The mdBook preprocessor supports numbered navigation groups with empty link targets. The engine’s Book uses them to organize its design chapters and adds an optional Robot Rainbow theme for pages and diagrams.

## [0.1.1](https://github.com/anchor-book/anchor-book/compare/v0.1.0...v0.1.1) - 2026-12-02

### Added

- `anchorbook check` includes a bounded Book state view derived from current configuration, navigation, records, and roadmaps. The library exposes the same observations through `checking::check_with_state`. Component availability, recorded status, and structural outcomes remain separate; no saved state file or verification run is required.
- Explicit part mappings let Books list chapters under plain navigation headings without section index pages. Checking, rendering, and verification preserve the complete selected roadmap group, while existing string mappings retain their chapter-subtree scope.
- `anchorbook bootstrap` installs or updates an engine-owned section in `AGENTS.md`, preserving project instructions. It supports read-only checking and explicit migration, rejects conflicting edits and unsafe paths, and adds a missing reference to an existing `CLAUDE.md` without creating one. The library exposes a read-only plan and explicit application.

### Changed

- Book records are part of the agreed design. Write headings as ``> **`A-example`**: **Title**``. Upgrade the CLI and library before removing `(draft)` or `(accepted)` from existing record headings. Both spellings still work, including in records cited as authority. The cleanup requires no change to `anchorbook.toml`. Version 1 verification JSON retains `status: "accepted"` for existing consumers. Criterion evidence and milestone progress keep their own states.
- Session startup and “Read the Book” now give a concise orientation after the full Book read and structural check. The full readiness report is available on explicit request.
- A pull request editing the Book is the design proposal. The separate Request for Discussion (RFD) format, templates, and proposed engine support have been retired. The working contract explains how anchors identify important guarantees and the detailed specifications they depend on.
- Mutation CI scopes PR, main, and release runs to changed Rust lines, skips empty campaigns, and gives concurrent tests more time to finish.

### Fixed

- `anchorbook verify` accepts JUnit properties on suites and test cases. Malformed or inconsistent reports and runner errors yield inconclusive evidence. A Book, configuration, test-link, or Rust input that differs from the verification plan before or during nextest also yields inconclusive evidence. `verify` exits `1` when a completed milestone claims the affected criterion in full.
- Roadmap fields retain complete wrapped paragraphs and their source ranges, so outcomes and governing links remain available across source line breaks.

## [0.1.0]

### Added

- Library and CLI for schema-1 Book configuration, structural checks, design records, authority relationships, roadmap rendering, and verification reports.
- Packaged AI Working Contract, conversational workflow guidance, phase guidance, and a project-guidance template. Markdown prose follows one source line per paragraph.
- mdBook 0.5.4 integration and Rust 1.88 minimum.
- Repository-only proof dependencies, excluded from the distributed manifest, lockfile, and public feature set. Default and all-feature builds need no Verus.

This is a prototype release. Optional RFD support, automatic project creation, version mismatch enforcement, a shared public CLI entry point for workspace binaries, and complete proof-criterion guards are not implemented. Native proof-target success alone does not satisfy proof criteria. See the Book's roadmaps for coverage and remaining work.

The first registry release has no previous published API baseline. Future releases use release-plz's standard library API checks; CLI, configuration, record-format, and contract compatibility also need explicit release notes and migration review.
