"""Verify release packaging without depending on any locally generated avatars."""

import json
import shutil
import subprocess
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from package_server import copy_characters
from release import FIELDS, ROOT, load_release, sync_version


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.out = self.root / "out"

    def test_bad_release(self):
        for version, ids in [
            ("1.0", ["ito"]),
            ("1.0.0", []),
            ("1.0.0", ["ito", "ito"]),
            ("1.0.0", ["../private"]),
        ]:
            with self.subTest(version=version, ids=ids):
                (self.root / "release.json").write_text(
                    json.dumps({"version": version, "characters": ids})
                )
                with self.assertRaises(ValueError):
                    load_release(self.root)

    def test_version_sync(self):
        for name in [*FIELDS, "README.md", "sdk/typescript/README.md", "docs/sdk.html"]:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, path)
        version = load_release()["version"]
        sync_version(version, root=self.root)
        other = "99.2.1" if version != "99.2.1" else "99.2.2"
        with self.assertRaisesRegex(ValueError, "Version mismatch"):
            sync_version(other, root=self.root)
        sync_version(other, root=self.root, write=True)
        sync_version(other, root=self.root)
        self.assertIn(
            f"shigusa-client-{other}.tgz",
            (self.root / "README.md").read_text(encoding="utf-8"),
        )
        sync_version(version, root=self.root, write=True)
        for name in FIELDS:
            self.assertEqual(
                (ROOT / name).read_text(encoding="utf-8"),
                (self.root / name).read_text(encoding="utf-8"),
            )

    def test_only_requested_and_referenced_files_are_bundled(self):
        def git(*args):
            subprocess.run(["git", *args], cwd=self.root, check=True)

        git("init", "-q")
        for key in ("a", "b", "local"):
            base = self.root / "server/assets" / key
            (base / "parts").mkdir(parents=True)
            (base / "avatar.json").write_text('{"parts":[{"image":"parts/head.png"}]}')
            for name in [
                "preview.png",
                "parts/head.png",
                "parts/old.png",
                "worker.log",
            ]:
                (base / name).touch()
        git("add", "server/assets")
        copy_characters(self.root, self.out, ["a", "b"])
        self.assertEqual(
            {
                p.relative_to(self.out).as_posix()
                for p in self.out.rglob("*")
                if p.is_file()
            },
            {
                f"assets/{key}/{name}"
                for key in ("a", "b")
                for name in ("avatar.json", "preview.png", "parts/head.png")
            },
        )
        git("rm", "-q", "--cached", "server/assets/b/parts/head.png")
        with self.assertRaisesRegex(ValueError, "head.png"):
            copy_characters(self.root, self.out, ["a", "b"])
        with self.assertRaisesRegex(ValueError, "avatar.json"):
            copy_characters(self.root, self.out, ["missing"])
