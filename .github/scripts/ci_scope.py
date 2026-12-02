"""Choose required campaigns for PRs, main pushes, and manual runs."""

import os
from pathlib import Path
import re
import sys

from mutation_scope import changed_paths, git, mutation_patch, mutation_scope, proof_input_scope


PROSE_FILES = {"README.md", "CHANGELOG.md", "CONTRIBUTING.md", "AGENTS.md", "LICENSE"}


def proof_required(repo, base, head):
    if proof_input_scope(repo, base, head) != "none":
        return True
    for path in changed_paths(repo, base, head):
        if Path(path).name == "Cargo.toml" or path in PROSE_FILES:
            continue  # Manifest semantics were checked above.
        if path.startswith("book/") and path.endswith(".md") and path != "book/SUMMARY.md":
            # Deliberately overapproximate record-bearing chapters instead of
            # duplicating the engine's Markdown/record parser. Read both sides:
            # removing a record or hiding it in a fence must still require proof.
            for revision in (base, head):
                entry = git(repo, "ls-tree", revision, "--", path)
                if entry:
                    if not entry.startswith((b"100644 blob ", b"100755 blob ")):
                        return True  # A symlink is not the chapter's contents.
                    raw = git(repo, "show", f"{revision}:{path}").decode("utf-8")
                    if any(line.lstrip().startswith(">") for line in raw.splitlines()):
                        return True
            continue
        # Config, navigation, verification machinery, and unclassified inputs
        # remain significant. Only known prose and descriptive metadata skip.
        return True
    return False


def baseline_sha(value):
    if not re.fullmatch(r"[0-9a-fA-F]{40}", value) or value == "0" * 40:
        raise ValueError("comparison requires a baseline commit SHA")
    return value


def commit_sha(repo, revision):
    return git(repo, "rev-parse", "--verify", "--end-of-options",
               f"{revision}^{{commit}}").decode().strip()


def campaign_scope(repo, kind, event, before, head="HEAD", manual_base=""):
    if kind not in {"mutation", "proof"}:
        raise ValueError(f"unknown campaign: {kind}")
    if event == "pull_request":
        base = f"{head}^1"  # GitHub's tested merge commit, compared to target.
    elif event == "push":
        if kind == "proof" and (not before or before == "0" * 40):
            return "full", None
        base = baseline_sha(before)  # Includes every commit in a multi-commit push.
    elif kind == "proof":
        return "full", None
    elif event == "workflow_dispatch":
        base = baseline_sha(manual_base) if manual_base else f"{head}^1"
    else:
        raise ValueError(f"no mutation comparison defined for event {event!r}")
    if kind == "proof":
        return ("full" if proof_required(repo, base, head) else "none"), None
    # Every shard compares the selected validation revision with this exact commit.
    base = commit_sha(repo, base)
    return mutation_scope(mutation_patch(repo, base, head)), base


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: ci_scope.py mutation|proof")
    repo = Path.cwd()
    kind = sys.argv[1]
    head = "HEAD"
    if kind == "mutation":
        head = commit_sha(repo, os.environ.get("MUTATION_HEAD") or head)
    scope, base = campaign_scope(
        repo, kind, os.environ.get("GITHUB_EVENT_NAME", ""), os.environ.get("PUSH_BEFORE", ""),
        head=head, manual_base=os.environ.get("MUTATION_BASE", ""),
    )
    print(f"code={'false' if scope == 'none' else 'true'}")
    print(f"scope={scope}")
    if scope == "diff":
        print(f"base={base}")
        print(f"head={head}")
    print(f"::notice::{kind.capitalize()} scope: {scope}; "
          f"{'campaign skipped (no new verification evidence)' if scope == 'none' else 'campaign required'}.",
          file=sys.stderr)
