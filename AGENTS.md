# Start here

This repository develops the Anchor Book engine and its own Book.

<!-- anchorbook:bootstrap:start v1 -->
<!-- anchorbook:bootstrap:generated engine=0.1.0 fnv1a64=bf02e7c32d34686e -->
## Anchor Book session startup

At the start of a project session, retrieve the working contract for `anchorbook.toml` from the directory containing `AGENTS.md`. If your shell tool limits output or its limit is unknown, run this block in a single call. It captures the first invocation and prints the file path on success.

```sh
anchorbook_contract=$(mktemp "${TMPDIR:-/tmp}/anchorbook-contract.XXXXXXXX") || exit 1
if (
    cargo run --quiet --locked --bin anchorbook -- contract --config anchorbook.toml
) >"$anchorbook_contract"; then
    printf '%s\n' "$anchorbook_contract"
else
    anchorbook_status=$?
    rm -f "$anchorbook_contract"
    exit "$anchorbook_status"
fi
```

Read the file in full, in sections if needed, then remove it. Other shells can use their own temporary-file support. If your tool retains complete output, you can run the project command inside the parentheses directly and read its output in full. If retrieval fails, report the error before proceeding with work that depends on it.

Read the project guidance at `book/working-on-anchor-book.md`. The Book index is `book/SUMMARY.md`.
<!-- anchorbook:bootstrap:end -->
