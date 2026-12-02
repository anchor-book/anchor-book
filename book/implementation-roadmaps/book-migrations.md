# Book Migrations

**Roadmap identifier:** `book-migrations`

## Goal

After upgrading the engine, an agent can discover what the project's Book needs, apply exact source edits, and locate choices that need project judgment.

## Milestone 1. An agent can see what its Book owes {#book-migrations-1}

**Outcome:** `anchorbook check` tells an agent whether migration work was found. `anchorbook migrate` shows which passages need attention, the exact change or guidance for each, and any inputs it could not inspect.

**Status:** Proposed

**Identifier:** `book-migrations-1`

**Dependencies:** The configured chapter inventory and source locations supplied by the [Book state reader](../design/book-state.md#the-check-response).

**Design basis:** [Finding owed migrations](../design/book-migrations.md#finding-owed-migrations) and the [Book state view](../design/book-state.md#the-check-response).

**Tasks**

- [ ] Find applicable rules from the configured Book and locate their exact edits or project choices.
- [ ] Expose the findings in `migrate` and show a summary in `check` only when action is needed.

### Completion criteria

#### Current and incomplete Books {#book-migrations-1-inspection}

Use a fixture rule with exact replacements in two chapters. The library and CLI identify the same sources, lines, and edits. Fix one by hand and rerun. Only the remaining edit is reported. `migrate` exits 1 when work is owed, 0 on a current Book, and 2 for incomplete input. `check` reports work or incomplete inspection and keeps its structural exit status. Each inspection preserves the tree.

- **Anchor coverage:** [A-migrate-owed-work](../design/book-migrations.md#A-migrate-owed-work) · `current-findings`, `incomplete-input`, `read-only` — Full.
- **Evidence:** Pending.

#### Guidance an agent can act on {#book-migrations-1-guidance}

A fixture requiring a choice reports its source, the specific decision needed, and the condition the engine can recheck. Reinspection keeps the finding while the choice is unresolved and clears it after either valid resolution.

- **Anchor coverage:** [A-migrate-owed-work](../design/book-migrations.md#A-migrate-owed-work) · `guided-findings` — Full.
- **Evidence:** Pending.

### Completion record

Pending.

## Milestone 2. A project can apply a migration and safely retry {#book-migrations-2}

**Outcome:** `migrate --apply` makes the exact edits the engine planned. A fresh run identifies remaining work after an interruption and leaves a completed Book untouched.

**Status:** Proposed

**Identifier:** `book-migrations-2`

**Dependencies:** [Milestone 1](#book-migrations-1) supplies inspection and located edit plans.

**Design basis:** [Applying edits](../design/book-migrations.md#applying-edits), [retiring a migration](../design/book-migrations.md#retiring-a-migration), and [bootstrap file replacement](../design/project-integration.md#managed-bootstrap-section).

**Tasks**

- [ ] Add explicit application to the library and CLI. Validate the plan and its destinations, apply exact edits, and report outstanding project choices.
- [ ] Exercise success, stale inputs, interrupted writes, and retry in independent fixtures.

### Completion criteria

#### Exact edits and remaining decisions {#book-migrations-2-preservation}

The CLI produces the independently expected tree, including file permissions and line endings. Include an unlisted chapter and a code example containing the old spelling. A plan with a separate guided finding applies its exact edits and leaves the guided passage intact and owed. Applying to an already-current Book or repeating a successful run performs zero writes.

- **Anchor coverage:** [A-migrate-preserves-content](../design/book-migrations.md#A-migrate-preserves-content) · `exact-edits`, `guided-content`, `idempotence` — Full.
- **Evidence:** Pending.

#### Conflict and recovery {#book-migrations-2-recovery}

A change before the first replacement, an unsafe destination, or incomplete inspection produces a located error and zero writes. Interrupt a later write and verify that a retry preserves intervening edits and finishes the remaining work. For a fixture that upgrades an existing schema declaration, interrupt the final version update and leave a guided choice open in separate runs. Both retain the old version until a retry can finish.

- **Anchor coverage:** [A-migrate-preserves-content](../design/book-migrations.md#A-migrate-preserves-content) · `changed-input`, `interrupted-apply`, `format-advance` — Full.
- **Evidence:** Pending.

#### Completion and retirement {#book-migrations-2-retirement}

After an upgrade, run `check`, `migrate`, and `migrate --apply` in fresh processes. All omit the completed migration. An edit that violates the target schema gets its ordinary diagnostic. With the fixture rule and its reader removed, an unsupported Book gets exit 2 from `migrate --apply` and zero writes. Follow the upgrade instructions and check that the engine accepts the result.

- **Anchor coverage:** [A-migrate-owed-work](../design/book-migrations.md#A-migrate-owed-work) · `completed-migration`, `retired-format` — Full.
- **Evidence:** Pending.

### Completion record

Pending.
