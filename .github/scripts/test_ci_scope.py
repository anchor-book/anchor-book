"""Exercise the event boundary and conservative proof selection with Git history."""

import os
from pathlib import Path
import subprocess
import sys

from ci_scope import campaign_scope
from test_mutation_scope import GitFixture, MANIFEST


SCRIPT = Path(__file__).with_name("ci_scope.py").resolve()
PATCH_SCRIPT = SCRIPT.with_name("mutation_scope.py")


class CampaignScopeTests(GitFixture):
    def scope(self, kind, event, before):
        return campaign_scope(self.repo, kind, event, before)[0]

    def run_scope(self, kind, event, before="", manual_base="", head="HEAD"):
        return subprocess.run([sys.executable, "-B", str(SCRIPT), kind],
                              cwd=self.repo, capture_output=True, text=True,
                              env={**os.environ, "GITHUB_EVENT_NAME": event, "PUSH_BEFORE": before,
                                   "MUTATION_BASE": manual_base, "MUTATION_HEAD": head})

    def test_release_description_skips_before_and_after_merge(self):
        base = self.commit({"Cargo.toml": MANIFEST, "README.md": "before"})
        self.git("checkout", "-qb", "release")
        self.commit({"Cargo.toml": MANIFEST.replace('"old"', '"new"'), "README.md": "after"})
        self.git("checkout", "--detach", base)
        self.git("merge", "--no-ff", "-m", "merge release", "release")
        for kind in ("mutation", "proof"):
            for event in ("pull_request", "push"):
                with self.subTest(kind=kind, event=event):
                    self.assertEqual(self.scope(kind, event, base), "none")

    def test_shard_patch_includes_code_in_earlier_commits(self):
        base = self.commit({"src/lib.rs": "before\n", "src/untouched.rs": "same\n"})
        self.commit({"src/lib.rs": "after\n"})
        head = self.commit({"CHANGELOG.md": "release notes"})
        result = self.run_scope("mutation", "push", base)
        self.assertEqual(result.returncode, 0, result.stderr)
        outputs = dict(line.split("=", 1) for line in result.stdout.splitlines())
        self.assertEqual(outputs, {"code": "true", "scope": "diff", "base": base, "head": head})
        patch = subprocess.check_output([sys.executable, "-B", str(PATCH_SCRIPT),
                                         outputs["base"], outputs["head"], "--patch"], cwd=self.repo)
        self.assertIn(b"-before\n+after\n", patch)
        self.assertNotIn(b"untouched.rs", patch)
        self.assertNotIn(b"CHANGELOG.md", patch)
        self.assertEqual(self.scope("proof", "push", base), "full")

    def test_pr_merge_uses_target_parent(self):
        base = self.commit({"src/lib.rs": "before"})
        self.git("checkout", "-qb", "feature")
        self.commit({"src/lib.rs": "after"})
        self.commit({"README.md": "notes"})
        self.git("checkout", "--detach", base)
        target = self.commit({"src/other.rs": "target branch addition"})
        self.git("merge", "--no-ff", "-m", "test merge", "feature")
        self.assertEqual(campaign_scope(self.repo, "mutation", "pull_request", ""),
                         ("diff", target))
        self.assertEqual(self.scope("proof", "pull_request", ""), "full")

    def test_selected_release_head_compares_to_previous_main(self):
        base = self.commit({"src/lib.rs": "before"})
        self.git("checkout", "-qb", "release")
        release_head = self.commit({"CHANGELOG.md": "notes"})
        self.git("checkout", "--detach", base)
        previous_main = self.commit({"src/lib.rs": "after"})
        # The caller can validate a release PR head distinct from the merge SHA.
        result = self.run_scope("mutation", "push", previous_main, head=release_head)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"code=true\nscope=diff\nbase={previous_main}\nhead={release_head}\n")
        self.assertEqual(campaign_scope(self.repo, "proof", "push", previous_main, release_head)[0], "full")

    def test_version_only_release_skips_mutation(self):
        base = self.commit({"Cargo.toml": MANIFEST, "Cargo.lock": "0.1.0", "src/lib.rs": "same"})
        self.commit({"Cargo.toml": MANIFEST.replace("0.1.0", "0.1.1"), "Cargo.lock": "0.1.1",
                     "CHANGELOG.md": "release notes"})
        for event in ("pull_request", "push", "workflow_dispatch"):
            with self.subTest(event=event):
                self.assertEqual(self.scope("mutation", event, base), "none")
                self.assertEqual(self.scope("proof", event, base), "full")

    def test_proof_retains_full_scope_without_baseline(self):
        self.commit({"README.md": "only prose"})
        for event, before in [("workflow_dispatch", ""), ("workflow_call", ""),
                              ("push", ""), ("push", "0" * 40)]:
            with self.subTest(event=event, before=before):
                self.assertEqual(self.scope("proof", event, before), "full")

    def test_manual_mutation_uses_first_parent_or_requested_baseline(self):
        base = self.commit({"src/lib.rs": "before"})
        change = self.commit({"src/lib.rs": "after"})
        self.assertEqual(campaign_scope(self.repo, "mutation", "workflow_dispatch", ""), ("diff", base))
        head = self.commit({"README.md": "docs"})
        self.assertEqual(campaign_scope(self.repo, "mutation", "workflow_dispatch", ""), ("none", change))
        result = self.run_scope("mutation", "workflow_dispatch", manual_base=base)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"code=true\nscope=diff\nbase={base}\nhead={head}\n")

    def test_mutation_without_a_usable_comparison_fails(self):
        self.commit({"src/lib.rs": "first commit"})
        for event, before, manual in [("push", "", ""), ("push", "0" * 40, ""),
                                     ("workflow_dispatch", "", ""), ("workflow_dispatch", "", "main"),
                                     ("workflow_call", "", "")]:
            with self.subTest(event=event, before=before, manual=manual):
                result = self.run_scope("mutation", event, before, manual)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")

    def test_prose_skips_but_record_chapters_still_require_proof(self):
        path = "book/design/example.md"
        base = self.commit({path: "# Explanation\n\nOrdinary prose.\n"})
        self.commit({path: "# Explanation\n\nRevised prose.\n"})
        self.assertEqual(self.scope("proof", "push", base), "none")
        for before, after in [
            ("# Example\n", "> **`A-example`**: **Example**\n"),
            ("> **`A-example`**: **Example**\n", "# Removed\n"),
            ("> Record\n", "```markdown\n> Record\n```\n"),
            ("> Record\n\nOld prose\n", "> Record\n\nNew prose\n"),
            ("# Old\n", "    > Indented quote\n"),
        ]:
            with self.subTest(before=before, after=after):
                base = self.commit({path: before})
                self.commit({path: after})
                self.assertEqual(self.scope("proof", "push", base), "full")
        base = self.commit({path: "> Record\n"})
        self.commit({path: None})
        self.assertEqual(self.scope("proof", "push", base), "full")

    def test_configuration_and_unclassified_inputs_require_proof(self):
        for path in ["anchorbook.toml", "book.toml", "book/SUMMARY.md",
                     "verification/helper.rs", "scripts/proof.sh", "new-input.txt",
                     ".github/workflows/proof.yml", ".github/workflows/release-plz.yml",
                     ".github/scripts/ci_scope.py", ".github/scripts/test_ci_scope.py",
                     "contract/writing.md", "tests/proof_runner.rs"]:
            with self.subTest(path=path):
                base = self.commit({path: "before"})
                self.commit({path: "after"})
                self.assertEqual(self.scope("proof", "push", base), "full")

    def test_replacing_prose_with_a_symlink_requires_proof(self):
        path = "book/chapter.md"
        base = self.commit({path: "Ordinary prose"})
        (self.repo / path).unlink()
        (self.repo / path).symlink_to("authority.md")
        self.commit({})
        self.assertEqual(self.scope("proof", "push", base), "full")

    def test_build_changes_still_require_proof(self):
        base = self.commit({"Cargo.toml": MANIFEST})
        self.commit({"Cargo.toml": MANIFEST.replace('serde = "1"', 'serde = "2"'),
                     "README.md": "new docs"})
        self.assertEqual(self.scope("proof", "pull_request", base), "full")
        self.assertEqual(self.scope("mutation", "push", base), "none")
        self.assertEqual(self.scope("mutation", "pull_request", base), "none")

    def test_settings_select_only_accompanying_rust_lines(self):
        for settings in ["Cargo.lock", ".cargo/mutants.toml", ".github/workflows/mutation.yml",
                         ".github/scripts/ci_scope.py", "rust-toolchain.toml", "contract/writing.md"]:
            with self.subTest(settings=settings):
                base = self.commit({settings: "before", "src/lib.rs": "before"})
                self.commit({settings: "after"})
                self.assertEqual(self.scope("mutation", "pull_request", base), "none")
                self.assertEqual(self.scope("mutation", "push", base), "none")
                base = self.commit({settings: "again"})
                self.commit({settings: "changed", "src/lib.rs": "changed"})
                self.assertEqual(self.scope("mutation", "pull_request", base), "diff")
                self.assertEqual(self.scope("mutation", "push", base), "diff")

    def test_changed_rust_lines_outside_src_are_in_scope(self):
        base = self.commit({"README.md": "initial"})
        for path in ["build.rs", "verification/helper.rs", "examples/example.rs", "tests/test.rs"]:
            with self.subTest(path=path):
                head = self.commit({path: "fn example() {}\n"})
                self.assertEqual(self.scope("mutation", "push", base), "diff")
                base = head

    def test_actual_workflow_entrypoint_and_failed_comparisons(self):
        base = self.commit({"README.md": "before"})
        self.commit({"README.md": "after"})
        for kind in ("mutation", "proof"):
            for before in (base, "f" * 40, "not-a-sha"):
                with self.subTest(kind=kind, before=before):
                    result = self.run_scope(kind, "push", before)
                    if before == base:
                        self.assertEqual(result.returncode, 0, result.stderr)
                        self.assertEqual(result.stdout, "code=false\nscope=none\n")
                    else:
                        self.assertNotEqual(result.returncode, 0)
                        self.assertEqual(result.stdout, "")
