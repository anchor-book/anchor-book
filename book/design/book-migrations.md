# Book Migrations

When an engine upgrade requires changes to a Book, the engine identifies the affected passages. It applies edits it can determine exactly and points out choices the project must make. The [Book Migrations roadmap](../implementation-roadmaps/book-migrations.md) tracks delivery.

## Anchors

> **`A-migrate-owed-work`**: **Agents can tell which migrations their Book still needs**
> Property: Inspection reports only [work the configured Book still needs](#finding-owed-migrations). A completed migration stays closed. Each finding identifies its source and the action to take. Inspection leaves the project untouched. A report of no work owed requires a complete inspection.
> Authority: `R-book-migrations`; `D-separate-check-and-repair`
> - Criterion `current-findings` [test]: Inspect a Book that needs an upgrade through the library and CLI. Resolve one finding and inspect again. Both reports identify the remaining sources in order, and `check` reports the corresponding count with its usual structural exit status.
> - Criterion `completed-migration` [test]: After an upgrade, run `check`, `migrate`, and `migrate --apply` in fresh processes. None offers the completed migration. For a Book already on the target schema, a passage that violates it gets the ordinary validation diagnostic.
> - Criterion `incomplete-input` [test]: An unreadable chapter, unsupported input format, or malformed record needed by a rule yields a located incomplete result, distinguishable from a fully inspected Book with zero matches.
> - Criterion `retired-format` [test]: With a retired rule and its reader removed, `migrate --apply` on an unsupported Book reports the format, exits 2, and preserves the tree. Following the [published upgrade instructions](#retiring-a-migration) produces a Book the engine accepts.
> - Criterion `guided-findings` [test]: For a migration requiring a project choice, the finding identifies the passage, explains the choice and gives the condition to recheck. It stays owed until the source meets that condition.
> - Criterion `read-only` [test]: Compare file bytes and directory entries before and after inspection of current, owed, and incomplete Books. Inspection preserves each tree.

> **`A-migrate-preserves-content`**: **Applying a migration changes only the edits the engine can determine**
> Property: Explicit application makes only the planned edits. It preserves project decisions and all surrounding bytes, reports conflicts and partial application, and leaves a migrated Book untouched on retry.
> Authority: `R-book-migrations`; `R-managed-content-boundary`
> - Criterion `exact-edits` [test]: Compare the entire tree after application with an independently specified tree containing only the planned replacements. Include matching text in prose, code examples, and an unlisted chapter that the rule must preserve.
> - Criterion `guided-content` [test]: Apply a plan containing both exact edits and a separate passage requiring judgment. The passage stays byte-for-byte intact and remains in the result with its guidance.
> - Criterion `changed-input` [test]: Change chapter bytes, navigation, configuration, or a destination's resolution after inspection. Application reports the changed input and preserves the conflicting content. A conflict already present before writing leaves every destination untouched.
> - Criterion `interrupted-apply` [test]: Cause a later replacement to fail after the first file was written. The result names the written file and the failure. A fresh run finds and applies only the remaining edits.
> - Criterion `format-advance` [test]: For a change to an existing schema version, an unresolved choice or interrupted write leaves the old declaration in place. A retry advances it only after the Book meets the target.
> - Criterion `idempotence` [test]: Apply to a Book already in the target form and repeat an application that succeeded. Both report no work and write no files.

## Finding owed migrations

Each rule names the source form it recognizes and how to tell that the Book meets the target. Inspect the configured chapters in `SUMMARY.md`. When an upgrade changes an existing schema version, that declaration selects the applicable rule. Once the Book uses the target form, subsequent checks skip the upgrade and validate later edits against the current design.

`anchorbook migrate --config PATH` inspects the Book. The CLI presents the library's typed findings in rule order, then chapter and source order. A finding names the rule, path, line, and record ID when available. For an exact edit it shows the original and replacement text. For a guided edit it gives the reason, the specific decision or change needed, and how to tell when the passage meets the target. If a required input cannot be evaluated, the report names that input and the affected rule.

The ordinary `check` points to `migrate` when work is owed or inspection is incomplete. A fully inspected Book with nothing owed gets no migration message. `check` retains its [structural exit status](book-state.md#failures-and-interpretation).

## Applying edits

`anchorbook migrate --config PATH --apply` inspects the current Book, applies its exact edits, then inspects the result again. Both forms of `migrate` exit 0 when all inputs were inspected and nothing is owed, 1 when the inspection completed and work remains, and 2 when an input, conflict, or write failure prevents completion. A plan with a guided finding can still apply its independent exact edits. An incomplete inspection permits no writes.

Before the first write, validate the plan against the current configuration, navigation, source bytes, and resolved destinations. Confine writes to configured chapters and any planned schema update in the selected configuration. Reject edits that overlap each other or a passage requiring judgment. Recheck each destination before replacing it. Use the [bootstrap operation's file-replacement rules](project-integration.md#managed-bootstrap-section) for alias checks, permission preservation, and atomic replacement of each file. If a later file changes or a write fails, report what was written and where application stopped. A retry plans from the current Book. Concurrent writers must coordinate during replacement.

If the upgrade includes a change to an existing schema declaration in the selected configuration, show that edit in the plan and write it last, after all passages and project choices meet the target.

## Retiring a migration

When support for a source format ends, remove its migration rule and any reader used only by that rule. Leave the direct edit or the command for a release that can perform the upgrade in the release notes. Later engines can use their ordinary unsupported-format diagnostic.
