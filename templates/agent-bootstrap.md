## Anchor Book session startup

At the start of a project session, retrieve the working contract for {{config}} from the directory containing `AGENTS.md`. If your shell tool limits output or its limit is unknown, run this block in a single call. It captures the first invocation and prints the file path on success.

{{fence}}sh
anchorbook_contract=$(mktemp "${TMPDIR:-/tmp}/anchorbook-contract.XXXXXXXX") || exit 1
if (
    {{command}}
) >"$anchorbook_contract"; then
    printf '%s\n' "$anchorbook_contract"
else
    anchorbook_status=$?
    rm -f "$anchorbook_contract"
    exit "$anchorbook_status"
fi
{{fence}}

Read the file in full, in sections if needed, then remove it. Other shells can use their own temporary-file support. If your tool retains complete output, you can run the project command inside the parentheses directly and read its output in full. If retrieval fails, report the error before proceeding with work that depends on it.

{{guidance}} The Book index is {{summary}}.
