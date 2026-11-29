# Start here

This repository develops the Anchor Book engine and its own Book.

<!-- anchorbook:bootstrap:start v1 -->
<!-- anchorbook:bootstrap:generated engine=0.1.0 fnv1a64=ec26222ec08edf5a -->
## Anchor Book session startup

At the start of a project session, run this command from the directory containing `AGENTS.md` to retrieve the working contract for `anchorbook.toml`.

```sh
cargo run --quiet --locked --bin anchorbook -- contract --config anchorbook.toml
```

Read the output in full. If retrieval fails, report the error before proceeding with work that depends on the contract.

Read the project guidance at `book/working-on-anchor-book.md`. The Book index is `book/SUMMARY.md`.
<!-- anchorbook:bootstrap:end -->
