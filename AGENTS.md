# Start here

This repository develops the Anchor Book engine and its own Book.

<!-- anchorbook:bootstrap:start v1 -->
<!-- anchorbook:bootstrap:generated engine=0.1.0 fnv1a64=5837dc6a23ed05b3 -->
## Anchor Book session startup

Before project work, run this command from the directory containing `AGENTS.md` and read its output in full.

```sh
cargo run --quiet --locked --bin anchorbook -- contract --config anchorbook.toml
```

The command prints the working contract for `anchorbook.toml`. If retrieval fails, report the error before proceeding with work that depends on it.

Read the project guidance at `book/working-on-anchor-book.md`. The Book index is `book/SUMMARY.md`.
<!-- anchorbook:bootstrap:end -->
