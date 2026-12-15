"""Exercise repairs on an isolated job without sending any network requests."""

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from PIL import Image
from shigusa_gen.generate import Generator
from shigusa_gen.repair import run
from turn_fixture import front_parts, head_sheet


class Repair(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.work = Path(tmp.name)
        self.out = self.work / "output"
        self.parts = self.work / "parts"
        self.parts.mkdir()
        front_parts(self.work)
        (self.work / "request.json").write_text(
            json.dumps({"preset": "human", "name": "trial"})
        )
        head_sheet().save(self.parts / "turn_head.png")
        for name in ("left", "right"):
            torso = Image.new("RGBA", (288, 512))
            torso.paste("blue", (102, 92, 179, 492))
            torso.save(self.parts / f"turn_torso_{name}.png")

    def trial(self, operation, key=""):
        (self.work / "repair.json").write_text(
            json.dumps(
                {"painted": True, "trial": {"operation": operation, "part": key}}
            )
        )
        return run(self.work, self.out)

    def test_refit_and_garment_are_entirely_local(self):
        with (
            patch.dict(os.environ, clear=True),
            patch.object(Generator, "request") as paid,
        ):
            self.assertTrue(self.trial("refit"))
            manifest = (self.out / "avatar.json").read_bytes()
            self.assertEqual(json.loads(manifest)["portraitRig"], "keyed-v1")
            self.assertTrue(self.trial("garment"))
            self.assertEqual(manifest, (self.out / "avatar.json").read_bytes())
            paid.assert_not_called()

    def test_only_requested_head_is_regenerated(self):
        path = self.parts / "turn_torso_left.png"
        original = path.read_bytes()
        with (
            patch.dict(os.environ, GEMINI_API_KEY="mock"),
            patch.object(Generator, "request", return_value=head_sheet()) as paid,
        ):
            self.assertTrue(self.trial("regenerate", "turn_head"))
            paid.assert_called_once()
            self.assertEqual(paid.call_args.args[1], self.work / "head_reference.png")
            self.assertEqual(path.read_bytes(), original)
            self.assertTrue((self.out / "parts/turn_head.png").exists())

    def test_rejection_does_not_retry_or_publish(self):
        variant = self.work / "variants/eyes_closed.png"
        variant.parent.mkdir()
        Image.new("RGBA", (288, 512), "white").save(variant)
        with (
            patch.dict(os.environ, GEMINI_API_KEY="mock"),
            patch.object(
                Generator, "request", return_value=Image.new("RGBA", (288, 512))
            ) as paid,
        ):
            self.assertFalse(self.trial("regenerate", "eye_closed"))
            paid.assert_called_once()
            self.assertEqual(paid.call_args.args[1], variant)
            self.assertEqual(
                json.loads((self.work / "progress.json").read_text())["stage"],
                "rejected",
            )
            self.assertFalse(self.out.exists())
