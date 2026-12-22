"""Verify release packaging without depending on any locally generated avatars."""

import hashlib
import json
import re
import shutil
import subprocess
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from package_server import copy_character_files, copy_characters, copy_guides
from release import FIELDS, ROOT, load_release, stage_assets, sync_version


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
            (self.root / "sdk/typescript/README.md").read_text(encoding="utf-8"),
        )
        sync_version(version, root=self.root, write=True)
        for name in FIELDS:
            self.assertEqual(
                (ROOT / name).read_text(encoding="utf-8"),
                (self.root / name).read_text(encoding="utf-8"),
            )

    def test_release_files_match_latest_links(self):
        version = load_release()["version"]
        tag = f"v{version}"
        source = self.root / "artifacts"
        source.mkdir()
        for platform in ("macos-arm64", "macos-x64", "linux-arm64", "linux-x64"):
            (source / f"shigusa-{tag}-{platform}.tar.gz").write_bytes(platform.encode())
        (source / f"shigusa-{tag}-windows-x64.zip").write_bytes(b"windows")
        (source / "unrelated.txt").write_bytes(b"ignore")
        with self.assertRaisesRegex(ValueError, "Expected tag"):
            stage_assets("v0.0.0-invalid", version, source, self.out)
        with self.assertRaisesRegex(ValueError, "shigusa-client"):
            stage_assets(tag, version, source, self.out)
        (source / f"shigusa-client-{version}.tgz").write_bytes(b"sdk")
        stage_assets(tag, version, source, self.out)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        names = set(re.findall(r"/releases/latest/download/([\w.-]+)", readme))
        self.assertEqual(len(names), 6)
        self.assertEqual({p.name for p in self.out.iterdir()}, names | {"SHA256SUMS"})
        expected = {
            f"{hashlib.sha256((self.out / name).read_bytes()).hexdigest()}  {name}"
            for name in names
        }
        self.assertEqual(
            set((self.out / "SHA256SUMS").read_text().splitlines()), expected
        )

    def test_standalone_guide_links(self):
        self.out.mkdir()
        copy_guides(self.out)
        readme = (self.out / "README.md").read_text(encoding="utf-8")
        guide = (self.out / "docs/guide.md").read_text(encoding="utf-8")
        self.assertIn("](docs/guide.md)", readme)
        self.assertTrue((self.out / "docs/viewer.png").is_file())
        self.assertNotIn("](docs/development.md", readme)
        self.assertIn("/blob/master/docs/docker.md)", readme)
        self.assertNotIn("](development.md", guide)
        for key in load_release()["characters"]:
            self.assertIn(f"](../assets/{key}/preview.png)", guide)

        for locale in (ROOT / "docs/i18n").iterdir():
            localized = self.out / "docs/i18n" / locale.name
            readme = (localized / "README.md").read_text(encoding="utf-8")
            guide = (localized / "guide.md").read_text(encoding="utf-8")
            self.assertIn("](guide.md)", readme)
            self.assertIn("](../../viewer.png)", readme)
            self.assertNotIn("](development.md", guide)
            self.assertNotIn("](sdk.md", readme)
            self.assertIn("/blob/master/docs/docker.md", readme)
            for key in load_release()["characters"]:
                self.assertIn(f"](../../../assets/{key}/preview.png)", guide)

    def test_docker_assets_without_git(self):
        source = self.root / "server/assets"
        for name in ("bundled", "local"):
            base = source / name
            (base / "parts").mkdir(parents=True)
            (base / "avatar.json").write_text('{"parts":[{"image":"parts/head.png"}]}')
            for file in ("preview.png", "parts/head.png", "parts/old.png"):
                (base / file).touch()
        copy_character_files(self.root, self.out, ["bundled"])
        assets = self.out / "assets"
        self.assertTrue((assets / "bundled/parts/head.png").is_file())
        self.assertFalse((assets / "bundled/parts/old.png").exists())
        self.assertFalse((assets / "local").exists())

    def test_only_requested_and_referenced_files_are_bundled(self):
        def git(*args):
            subprocess.run(["git", *args], cwd=self.root, check=True)

        git("init", "-q")
        for key in ("a", "b", "c", "d", "local"):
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
        painted = self.root / "server/assets/a"
        (painted / "avatar.json").write_text(
            '{"portraitRig":"ito-v1","parts":[{"image":"parts/head.png"}]}'
        )
        for side in ("left", "right"):
            (painted / "parts" / f"turn_{side}.png").touch()
        full = self.root / "server/assets/b"
        (full / "avatar.json").write_text(
            '{"portraitRig":"ito-v2","parts":[{"image":"parts/head.png"}]}'
        )
        for name in ("turn_left", "turn_right", "turn_full_left", "turn_full_right"):
            (full / "parts" / f"{name}.png").touch()
        layers = self.root / "server/assets/c"
        (layers / "avatar.json").write_text(
            '{"portraitRig":"layers-v1","parts":[{"image":"parts/head.png"}]}'
        )
        files = {
            f"turn_{key}_{side}.png"
            for key in ("face", "torso")
            for side in ("left", "right")
        }
        for name in files:
            (layers / "parts" / name).touch()
        keyed = self.root / "server/assets/d"
        (keyed / "avatar.json").write_text(
            '{"portraitRig":"keyed-v1","parts":[{"image":"parts/head.png"}]}'
        )
        head_files = {"turn_head.png", "turn_torso_left.png", "turn_torso_right.png"}
        for name in head_files:
            (keyed / "parts" / name).touch()
        git("add", "server/assets")
        copy_characters(self.root, self.out, ["a", "b", "c", "d"])
        self.assertEqual(
            {
                p.relative_to(self.out).as_posix()
                for p in self.out.rglob("*")
                if p.is_file()
            },
            {
                f"assets/{key}/{name}"
                for key in ("a", "b", "c", "d")
                for name in ("avatar.json", "preview.png", "parts/head.png")
            }
            | {
                f"assets/{k}/parts/turn_{side}.png"
                for k in ("a", "b")
                for side in ("left", "right")
            }
            | {f"assets/c/parts/{name}" for name in files}
            | {f"assets/d/parts/{name}" for name in head_files}
            | {
                "assets/b/parts/turn_full_left.png",
                "assets/b/parts/turn_full_right.png",
            },
        )
        git("rm", "-q", "--cached", "server/assets/b/parts/head.png")
        with self.assertRaisesRegex(ValueError, "head.png"):
            copy_characters(self.root, self.out, ["a", "b"])
        with self.assertRaisesRegex(ValueError, "avatar.json"):
            copy_characters(self.root, self.out, ["missing"])
