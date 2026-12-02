# AnchorBook

Anchor Engineering is a method for building software with AI agents, guided by human judgment. An Anchor Book is its central artifact: a living system definition kept alongside the code, where engineers and agents share the design, the reasoning behind it, and the plan for building it. Anchors state the properties that must hold in the resulting software, and verification criteria define how to check them.

The `anchor-book` engine supports agentic Rust development by checking Book structure, rendering design records, and reporting verification evidence for anchor criteria. Read the [engine’s own Book](https://anchor-book.github.io/anchor-book/) and [contributor setup](CONTRIBUTING.md).

For the approach behind the artifact, see [Principles of Anchor Engineering](https://nappingtoheavymetal.com/post/2026-09-15-principles-of-anchor-engineering/) and [Anchoring Our Mental Model](https://nappingtoheavymetal.com/post/2026-10-10-anchoring-our-mental-model/).

The `anchor-book` package contains the `anchor_book` Rust library and the `anchorbook` command. It requires Rust 1.88 or newer. Ordinary installation and use, including all published features, do not depend on Verus or `vstd`. The engine's own verifier is confined to an unpublished workspace in this repository. Rendering uses mdBook 0.5.4; verification needs the project's configured test or proof tools.

Install version `0.1.1` from crates.io.

```sh
cargo install anchor-book --version "=0.1.1" --locked
anchorbook --version
anchorbook contract
```

For library-based project checks, add the matching version to `Cargo.toml`.

```toml
[dev-dependencies]
anchor-book = "=0.1.1"
```

Upgrade the CLI and library together. With `0.1.1`, write records with plain headings such as ``> **`A-example`**: **Title**``. Existing `(draft)` and `(accepted)` headings still work. After upgrading, remove the markers directly in the Book. Automatic version alignment and project creation remain planned. The [changelog](CHANGELOG.md) describes outstanding proof guards and other prototype limitations.

For development from a selected checkout, install with `cargo install --path . --locked`.

`anchorbook check --config anchorbook.toml` shows the Book’s recorded project status, including the phase, open milestones, and links to their source chapters. It runs no tests or proofs.

To install or update the engine-owned section of an existing project’s `AGENTS.md`, run

```sh
anchorbook bootstrap --config anchorbook.toml --agents AGENTS.md \
  --command 'anchorbook contract --config anchorbook.toml'
```

Supply the command your project uses to print its configured contract. Add `--check` to see whether the section needs updating. The installer preserves text outside its markers and adds an `@AGENTS.md` reference to an existing `CLAUDE.md` when needed. See the [contributor setup](CONTRIBUTING.md#working-on-the-engine) for legacy migration and checkout commands.
