#!/usr/bin/env python3
"""Offline tests for immutable container promotion and workflow gates."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
IMAGE = "ghcr.io/dinglebear-ai/rgotify"
DIGEST = "sha256:" + "a" * 64
OTHER_DIGEST = "sha256:" + "b" * 64
COMMIT = "c" * 40

DOCKER_FIXTURE = r"""
import json, os, sys
from pathlib import Path
state_file = Path(os.environ["FIXTURE_STATE"])
state = json.loads(state_file.read_text())
args = sys.argv[1:]
if args[:3] == ["buildx", "imagetools", "inspect"]:
    target = args[3]
    if target in state["errors"]:
        print("registry response unauthorized", file=sys.stderr)
        sys.exit(1)
    if target not in state["tags"]:
        print(f"ERROR: {target}: not found", file=sys.stderr)
        sys.exit(1)
    print(state["tags"][target])
elif args[:3] == ["buildx", "imagetools", "create"]:
    target = args[args.index("--tag") + 1]
    digest = args[-1].split("@")[-1]
    state["tags"][target] = digest
    state["created"].append(target)
    state_file.write_text(json.dumps(state))
else:
    raise SystemExit("unexpected fixture Docker command")
"""

GIT_FIXTURE = r"""
import os
print(os.environ["FIXTURE_TAG_COMMIT"] + "\trefs/tags/" + os.environ["TAG"])
"""

GH_FIXTURE = r"""
import json, os, sys
if "--jq" in sys.argv:
    print(os.environ["FIXTURE_LATEST"])
else:
    print(json.dumps({"tagName": os.environ["TAG"], "isDraft": False,
                      "isPrerelease": "-" in os.environ["TAG"]}))
"""


class PromotionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        for name, source in {
            "docker": DOCKER_FIXTURE, "git": GIT_FIXTURE, "gh": GH_FIXTURE
        }.items():
            file = self.bin / name
            file.write_text(f"#!{sys.executable}\n" + source)
            file.chmod(0o755)

    def promote(self, *, tag="v0.3.0", latest="v0.3.0", tags=None,
                errors=None, source_commit=COMMIT):
        state = self.root / "state.json"
        state.write_text(json.dumps({
            "tags": tags or {}, "errors": errors or [], "created": []
        }))
        env = os.environ.copy()
        env.update({
            "PATH": str(self.bin) + ":" + env["PATH"],
            "IMAGE": IMAGE, "TAG": tag, "VERSION": tag.removeprefix("v"),
            "DIGEST": DIGEST, "SOURCE_SHA": COMMIT,
            "GITHUB_REPOSITORY": "dinglebear-ai/rgotify",
            "GITHUB_STEP_SUMMARY": str(self.root / "summary"),
            "FIXTURE_STATE": str(state), "FIXTURE_LATEST": latest,
            "FIXTURE_TAG_COMMIT": source_commit,
        })
        result = subprocess.run(
            ["bash", str(ROOT / "scripts/promote-container.sh")],
            cwd=self.root, env=env, capture_output=True, text=True, timeout=10
        )
        return result, json.loads(state.read_text())

    def test_stable_current_release_promotes_exact_digest(self):
        result, state = self.promote()
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertEqual(state["tags"], {
            f"{IMAGE}:v0.3.0": DIGEST, f"{IMAGE}:0.3.0": DIGEST,
            f"{IMAGE}:latest": DIGEST,
        })

    def test_recovery_of_old_release_does_not_move_latest(self):
        result, state = self.promote(latest="v0.4.0", tags={f"{IMAGE}:latest": OTHER_DIGEST})
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertEqual(state["tags"][f"{IMAGE}:latest"], OTHER_DIGEST)

    def test_prerelease_does_not_move_latest(self):
        result, state = self.promote(tag="v0.3.0-dev.1", latest="v0.3.0-dev.1")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertNotIn(f"{IMAGE}:latest", state["tags"])

    def test_existing_conflicting_alias_blocks_both_promotions(self):
        result, state = self.promote(tags={f"{IMAGE}:0.3.0": OTHER_DIGEST})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Refusing to replace", result.stdout)
        self.assertEqual(state["created"], [])
        self.assertEqual(state["tags"][f"{IMAGE}:0.3.0"], OTHER_DIGEST)

    def test_matching_existing_aliases_are_not_replaced(self):
        result, state = self.promote(latest="v0.4.0", tags={
            f"{IMAGE}:0.3.0": DIGEST, f"{IMAGE}:v0.3.0": DIGEST
        })
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertEqual(state["created"], [])

    def test_ambiguous_registry_failure_blocks_promotion(self):
        result, state = self.promote(errors=[f"{IMAGE}:0.3.0"])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(state["created"], [])

    def test_changed_git_tag_blocks_promotion(self):
        result, state = self.promote(source_commit="d" * 40)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(state["created"], [])

    def test_release_workflow_scans_and_smokes_before_promotion(self):
        workflow = (ROOT / ".github/workflows/release-docker.yml").read_text()
        self.assertLess(workflow.index("name: Scan exact candidate digest"),
                        workflow.index("name: Verify exact candidate"))
        self.assertLess(workflow.index("name: Verify exact candidate"),
                        workflow.index("name: Promote verified digest"))
        self.assertIn("ignore-unfixed: false", workflow)
        self.assertIn('exit-code: "1"', workflow)
        self.assertIn("scanners: vuln,secret", workflow)
        self.assertNotIn("continue-on-error", workflow)


if __name__ == "__main__":
    unittest.main()
