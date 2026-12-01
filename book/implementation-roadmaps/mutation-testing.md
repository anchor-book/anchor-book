# Mutation Testing

**Roadmap identifier:** `mutation-testing`

## Goal

Before merging implementation into `main`, agents can run mutation tests,
investigate findings, improve tests or implementation, and repeat verification.
GitHub independently runs the checks on the pull request; required checks protect
the merge. Tool setup alone does not establish that the engine's tests are adequate.

Merge protection is shared with the
[Formal Verification roadmap](formal-verification.md#formal-verification-2): the
**Protect main** ruleset requires both roadmaps' checks before merging. This roadmap applies the
testing and correction policy (`anchorbook contract`, “Test before opening a pull request”)
to the existing Rust crate. Project choices and commands are documented in
`CONTRIBUTING.md` at the repository root and the [Rust Engine design](../design/rust-engine.md#mutation-testing).
Mutation outcomes assess tests, not design acceptance or anchor verification.

## Milestone 1. Agents can run mutation tests and act on findings locally {#mutation-testing-1}

**Outcome:** Repeatable local mutation testing and documented correction steps, with a pull-request workflow ready for remote validation.

**Status:** Complete — local setup and correction demonstration

**Identifier:** `mutation-testing-1`

**Dependencies:** The independent test suite from Record Rendering milestones 1 and 2.

**Design basis:** Working-contract testing policy and Rust Engine testing guidance.

**Tasks**

- [x] Pin cargo-mutants, configure temporary source copies and timeouts, and document full and scoped commands.
- [x] Add pull-request and manual CI execution, preserving failed outcomes and evidence.
- [x] Demonstrate a scoped local campaign, investigate survivors, strengthen the affected tests, and rerun.
- [x] Document agent iteration, equivalent-mutation review, inconclusive results, and the separate merge-rule requirement.

### Completion criteria

#### Local run {#mutation-testing-1-local-run}

Ordinary tests pass; the pinned tool reads the shared configuration and tests a stated nonempty scope in temporary copies, preserving source files.

#### Correction loop {#mutation-testing-1-correction-loop}

Record original survivors, their meaning, the corrections, and a repeat run. Tests check specified behavior; exclusions are not used to hide gaps.

#### Workflow definition {#mutation-testing-1-workflow}

PR and manual workflows use the same configuration after ordinary tests, fail on missed mutations or timeouts, and retain evidence. Source review establishes configuration only; milestone 2 owns remote proof and enforcement.

### Anchor coverage

None — testing infrastructure and agent workflow. The demonstration exercises existing behavior but does not verify an entire anchor.

### Evidence {#mutation-testing-1-evidence}

*Local demonstration and limits*

**Revision and scope:** Working tree based on `d66184b`, tested 2026-10-21 with cargo-mutants 27.1.0 and Rust 1.90.0 on macOS. Command: `target/mutation-tools/bin/cargo-mutants mutants --jobs 2 --build-timeout 120 --file src/rendering/links.rs`, using the checkout-local tool installation documented in CONTRIBUTING. This selects 20 of the 226 mutations listed for the crate, not a full campaign.

**Local run and correction loop:** Ordinary tests and the unmutated baseline passed. The first mutation run took 65 seconds: 18 caught, 2 missed, no timeouts or unviable mutations. One survivor weakened route validation; existing invalid URLs also failed another condition, masking the missing assertion. Added isolated scheme and control-character cases. The other changed relative-path arithmetic; a substring assertion accepted an extra parent-directory segment. Changed the assertions to require the complete link destination.

**Result:** After the test changes, ordinary tests passed and the same 20 mutations were all caught in 62 seconds, with no missed, timed-out, or unviable mutations. Reviewed logs confirm the two former survivors now fail the intended protocol and navigation tests. No exclusions were added; engine source and dependencies are unchanged.

**Supporting records:** `tests/rendering.rs`, shared mutation configuration, and documented reproduction commands. Raw local logs remain ignored. Formatting, Clippy, current-Book acceptance, and Book build/rendered-link checks pass; rendering tests and Clippy also pass on Rust 1.85.0. Workflow YAML parses and was reviewed for triggers, failure propagation, and artifact retention.

**Limitations and integration:** Verified locally before the setup commit on main. This demonstration covered only link-rendering mutations; milestone 2 records the subsequent full campaign. No remote mutation workflow result or branch-rule enforcement is claimed by this demonstration.

### Completion record

Complete locally on 2026-10-21. Scoped findings led to stronger tests and a passing repeat run. Full campaign and merge enforcement remain in milestone 2.

## Milestone 2. Mutation testing protects implementation merges {#mutation-testing-2}

**Outcome:** The complete engine campaign has reviewed results, and GitHub requires passing tests before merging into main.

**Status:** Complete

**Identifier:** `mutation-testing-2`

**Dependencies:** Mutation Testing milestone 1; publication of the workflow and access to repository merge rules.

**Design basis:** Working-contract testing policy and Rust Engine testing guidance.

**Tasks**

- [x] Run the initial unfiltered engine campaign and record its scope, results, and limits.
- [x] Manually run the workflow on the published prototype checkpoint; verify failure reporting and retained evidence.
- [x] Review survivors and unviable mutations. Correct test gaps or defects, justify any equivalent mutations, and repeat affected checks and the full campaign.
- [x] Exercise the workflow on a PR and record its revision, results, artifacts, and runtime. Tune or split the 45-minute budget if needed without dropping coverage.
- [x] Mutate only changed lines on PRs, run the full campaign on every merge to `main` with four workers, and record a GitHub run of each.
- [x] Configure the main branch rule to require Mutation tests and ordinary engine checks, with results current for the revision being merged. Verify that a failed check prevents merging under the intended contributor policy.
- [x] Demonstrate an agent reading a remote failure, correcting it locally, and obtaining passing checks on an updated PR through authorized pushes.

### Completion criteria

#### Engine campaign {#mutation-testing-2-engine-campaign}

Full results have no unexplained survivors or inconclusive required runs. Any equivalent mutation or exclusion has a specific reviewed rationale. Record scope, counts, versions, revision, and limits.

#### Remote correction loop {#mutation-testing-2-remote-loop}

Actual PR results demonstrate local correction and remote revalidation for the updated revision, with accessible evidence and a workable runtime budget.

#### Merge enforcement {#mutation-testing-2-merge-rule}

Record the applied rule, required check names, stale-result behavior, and observed prevention of merging with failed checks. A workflow YAML file or local success alone is insufficient.

### Anchor coverage

None — test readiness and repository integration; no automatic claim of anchor verification.

### Merge enforcement and correction evidence {#mutation-testing-2-enforcement-evidence}

**Rule:** On 2026-11-10 the **Protect main** repository ruleset (`26919808`) became active on the default branch. It requires a pull request with no approving review, and these checks from GitHub Actions for a revision up to date with `main`: **Engine checks / Rust 1.88.0**, **Engine checks / Rust stable**, **Build mdBook**, **Authority proof**, and **Mutation tests**, with **Installed engine** added after #28 merged. It blocks force-pushes and deletion and had no bypass list. On 2026-11-30 the engineer added the repository Admin role as a bypass actor in pull-request mode only: administrators can merge a pull request despite failing required checks, while direct pushes, force-pushes, and deletion stay blocked. The enforcement evidence below predates that change.

**Stale results:** GitHub reported #28 `BEHIND` after #29 merged, and #30 `BEHIND` after #28 merged, until each branch was updated onto `main`.

**Failed checks:** Throwaway [#30](https://github.com/anchor-book/anchor-book/pull/30) carried two deliberate defects: a flipped contract on `matches_target_kind`, and an untested public helper. For head `27f7b29`, current with `main`, [Authority proof](https://github.com/anchor-book/anchor-book/actions/runs/42766697362) and [Mutation tests](https://github.com/anchor-book/anchor-book/actions/runs/42766697301) failed while the other required checks passed, and GitHub reported the pull request `BLOCKED`. The agent did not attempt the merge, because its own safety policy refused a merge without review; the blocked state is GitHub's refusal.

**Correction loop:** The agent read the failed runs' logs. The [first proof run](https://github.com/anchor-book/anchor-book/actions/runs/42766303320) reported "postcondition not satisfied" at `src/records/authority.rs:233` and `:317`, and the [first mutation run](https://github.com/anchor-book/anchor-book/actions/runs/42766303678) reported both mutations of `demonstration_offset` at `src/lib.rs:37` as `MISSED`. It corrected both locally and pushed `1e576c1`, for which [Authority proof](https://github.com/anchor-book/anchor-book/actions/runs/42767217679) and [Mutation tests](https://github.com/anchor-book/anchor-book/actions/runs/42767217506) passed. The pull request was then closed unmerged and its branch deleted. Limit: the correction made the branch's source identical to `main`, so the mutation check passed by finding no changed code to mutate rather than by catching mutations.

### Evidence {#mutation-testing-2-evidence}

On PR #60 at `1f75baa`, the [changed-line campaign](https://github.com/anchor-book/anchor-book/actions/runs/46214654006) tested 400 mutations. It caught 283, missed 39, and found 78 unviable, with no timeouts. Regression fixtures now cover exact Book status counts and display limits, section ordering and error causes, and bootstrap marker validation, whole-line migration, staging failures, and file preservation. Two redundant conditions were removed. mdBook emits part titles only in the numbered group, and a complete end marker occupies its own line. The [pull request](https://github.com/anchor-book/anchor-book/pull/60) tracks the repeat campaign on the corrected revision.

On merge `14ff694`, shard 2 timed out after two tests had already reported failures for the `>` to `<` mutation in `checking::sections::select`. Earlier test binaries had consumed 27 of the 30 seconds. A single-worker repeat with cargo-mutants 27.1.0 caught that mutation in a one-second test phase. With the CI minimum raised to 60 seconds, a local run caught all three mutations of that comparison. [Original shard log](https://github.com/anchor-book/anchor-book/actions/runs/46498773892/job/142130986822)

*Initial campaign and remote assessment*

**Baseline:** The full campaign at `46f47c8` attempted 226 mutations: 154 caught, 28 missed, 44 unviable, no timeouts. Local Rust 1.90.0 and the [GitHub run](https://github.com/anchor-book/anchor-book/actions/runs/39662175193) on Rust 1.99.1 produced the same survivors with cargo-mutants 27.1.0.

**Local correction evidence:** Tests in `tests/errors.rs` and `tests/records.rs` now check error chains and presentation, diagnostic codes/messages/locations, duplicate-target locations, nonempty inventories, and Markdown boundaries and extensions. The HTML heading assertion is in `7ab9616`. No production engine behavior changed. The full unfiltered rerun on the working tree based on `1fa9b3e` completed on 2026-10-21: 230 attempted, 183 caught, 44 unviable, three equivalent survivors, no timeouts. All 25 non-equivalent survivors from the baseline now fail relevant tests; their failure logs were reviewed. Command: `target/mutation-tools/bin/cargo-mutants mutants --jobs 2 --build-timeout 120 --output target/mutation-findings`, cargo-mutants 27.1.0, Rust 1.90.0, approximately 16 minutes. Exit 2 reflects the three equivalent cases. The subsequent exclusion listing selects 227 mutations; that configured campaign was not rerun. Ordinary tests and Clippy pass on Rust 1.85 and 1.90; formatting, absent/invalid-Book independence, and current/rendered-Book acceptance pass.

**Equivalent mutations:** The three OR-to-XOR changes at `src/records/markdown.rs:24–26` produce the same option mask: the locked parser's four flags occupy distinct bits. Exact exclusions and their review conditions are recorded in `.cargo/mutants.toml`. Listing checks confirm exactly three exclusions and retain all flag-removal mutations. The previous unviable cases were reviewed: generated replacements call unavailable constructors or require missing trait implementations; they are not counted as detected faults.

**Integration and limits:** The [PR #2 mutation run](https://github.com/anchor-book/anchor-book/actions/runs/39735753188) for head `687a4bf` passed with 228 attempted, 184 caught, 44 unviable, no survivors or timeouts, using cargo-mutants 27.1.0 and the reviewed exclusions. That work merged as `03fb981`. The tool does not discover bodies inside `verus!`; those functions have separate proof evidence. At that revision, merge protection and the remote failure/correction demonstration
were still open, and no ruleset applied to main on 2026-10-24. The later failure,
correction, and enforcement evidence below resolves those historical gaps; the
earlier passing mutation run alone did not establish them.

**Runtime and scope:** The full campaign grew to 667 mutations and took 35 minutes on two workers for [PR #27](https://github.com/anchor-book/anchor-book/actions/runs/42757352983) (536 caught, 131 unviable, none missed), near the 45-minute budget. PRs now mutate only their changed lines with `--in-diff`, and merges to `main` run the full campaign with four workers and a 60-minute budget; changes to mutation settings, manifests, or the toolchain still run the full campaign on the PR. Locally, PR #28's diff selects 18 mutations, tested in 16 seconds (8 caught, 10 unviable). A changed-line run cannot detect a test gap that a change exposes elsewhere; the full campaign on `main` finds it after merge. On GitHub, #28's changed-line [Mutation tests run](https://github.com/anchor-book/anchor-book/actions/runs/42766005463) took 3m36s. The first full campaign on `main`, [for `aa3120b`](https://github.com/anchor-book/anchor-book/actions/runs/42764948386), tested 667 mutations in 27 minutes on four workers: 536 caught, 131 unviable, none missed or timed out. The full campaign for PR #33, after `syn` was added, reached about 780 mutations and its job hit the 60-minute budget as it finished (632 caught, 149 unviable, none missed), so the check failed on time alone; campaigns now run as four shards with the required check passing only when every shard does. The sharded run's results are recorded with PR #33.

### Completion record

Complete on 2026-11-10. The full campaign has no unexplained survivors, pull requests run changed-line mutations and `main` runs the full campaign, the ruleset blocks merges on failed or stale required checks, and a remote failure was corrected through an updated pull request.

Keep the engine's independent tests usable with an invalid Book. Mutation testing
does not invoke mdBook, structural checking, or the ignored current-Book test.
The roadmap retains unresolved findings until addressed; passing a scoped run
does not complete milestone 2 or authorize merging.


## Milestone 3. Unchanged verification inputs skip expensive campaigns {#mutation-testing-3}

**Outcome:** Documentation and descriptive package edits avoid unnecessary mutation and native proof campaigns before and after merge, while changed verification inputs retain their required scope.

**Status:** In progress

**Identifier:** `mutation-testing-3`

**Dependencies:** The existing required Mutation tests check and its successful scope-detection prerequisite remain in place.

**Design basis:** [Mutation testing](../design/rust-engine.md#mutation-testing) and [CI proof selection](../design/rust-engine.md#ci-proof-selection).

**Tasks**

- [x] Compare parsed Cargo manifests, ignoring only permitted descriptive package fields and retaining full scope for unknown, missing, or unparseable build inputs.
- [x] Exercise scope selection with independent Git fixtures, including metadata alongside source or dependency changes, nested manifests, malformed input, and scope-script changes.
- [x] Demonstrate that the release PR's description-only manifest change skips shards and passes the required check after adopting the fixed workflow; a cancelled earlier campaign is not a pass.
- [x] Apply event-aware comparisons to main pushes and proof selection, including multi-commit pushes, selected release heads, absent baselines, record-bearing chapters, and invalid comparisons.
- [x] Limit PR mutation to changed source, contract, and test lines, leaving full campaigns to main pushes and manual runs.
- [ ] Confirm the revised required checks on GitHub; demonstrate a subsequent documentation-only main push skipping campaigns.

### Completion criteria

#### Accurate scope {#mutation-testing-3-scope}

Fixture comparisons skip documentation and descriptive metadata only, select changed-line mutation scope for source, contract, or test changes on PRs, even alongside build inputs or mutation machinery, and select full scope on main for any of those inputs. A multi-commit push includes earlier code edits. Invalid Git comparisons fail detection. Metadata-looking keys outside the package table cannot hide a build change.

- **Anchor coverage:** None — repository CI selection, with engine obligations unchanged.
- **Evidence:** The original candidate based on `7f16ec0` passed nine Git-fixture tests on Python 3.12.16 and workflow lint. The follow-up based on `6e2ba57` passes 19 Git-fixture tests and workflow lint, including actual CLI output, multi-commit pushes, selected release-head comparisons, and symlinked chapters. Applied directly to PR #57's merged `6e2ba57` against previous main `2bbeebc`, both classifiers return `code=false` and `scope=none`. Based on `99ec1cf`, 20 Git-fixture tests pass with changed-line-only PR scope, using Python 3.9 with pip's vendored TOML reader standing in for `tomllib`; the new settings-change cases fail against the previous selection.

#### Required check {#mutation-testing-3-required-check}

On a metadata-only PR or main push, the mutation scope job succeeds, campaign shards are skipped, and the required Mutation tests job succeeds by recognizing that no campaign is required. An operational failure or a cancelled required campaign never supplies a passing result. Manual runs and initial pushes without a baseline retain full scope.

- **Anchor coverage:** None — repository merge enforcement.
- **Evidence:** PR #57 at `b861d2a` passed [mutation run 45735053537](https://github.com/anchor-book/anchor-book/actions/runs/45735053537): scope succeeded, shards were skipped, and the required check succeeded. Its original campaign was cancelled and supplies no verification evidence. The subsequent merge exposed the unconditional main campaign; the follow-up removes that behavior. Remote validation of the follow-up remains pending.

#### Proof selection {#mutation-testing-3-proof-selection}

Known prose and descriptive metadata skip native proof on PRs and main pushes. Source, build settings, configuration, navigation, machinery, unclassified inputs, and changes to chapters containing records still require the full campaign. A valid skip produces no proof evidence; invalid comparisons fail selection.

- **Anchor coverage:** None — CI scheduling; anchor verification obligations are unchanged.
- **Evidence:** The same Git-fixture suite covers proof selection, record deletion and fencing, manual dispatch, missing baselines, and failed CLI comparisons. Native proof execution is unchanged; remote workflow validation remains pending.

### Completion record

In progress. PR #58 established the PR metadata skip and PR #57 demonstrated it. The follow-up extends selection to main pushes and native proof; because it changes selection machinery, its own CI requires full campaigns. A later documentation-only push is still needed to demonstrate the main skip remotely.
