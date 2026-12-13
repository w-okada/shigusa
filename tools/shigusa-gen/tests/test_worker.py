"""Exercise the web worker without any external requests."""

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from PIL import Image

from shigusa_gen.generate import parser
from shigusa_gen.worker import StudioGenerator, normalize, run


class GenerationWorker(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.work = Path(tmp.name)
        self.out = self.work / "output"
        self.source = self.work / "upload"

    def request(self, mode="upload", preset="human", **kwargs):
        data = dict(mode=mode, preset=preset, name="テスト", **kwargs)
        (self.work / "request.json").write_text(json.dumps(data))

    def status(self):
        return json.loads((self.work / "progress.json").read_text())

    def test_upload_rejects_bad_input_before_api(self):
        self.request()
        self.source.write_bytes(b"bad image")
        with patch.object(StudioGenerator, "request") as paid:
            self.assertFalse(run(self.work, self.out))
            self.assertEqual(self.status()["stage"], "invalid")
            self.assertFalse(self.source.exists())
            paid.assert_not_called()

    def test_formats_metadata_and_dimensions(self):
        for fmt in ("JPEG", "PNG", "WEBP"):
            exif = Image.Exif()
            exif[274] = 6
            exif[270] = "test metadata"
            Image.new("RGB", (64, 128)).save(self.source, fmt, exif=exif)
            target = self.work / "clean.png"
            normalize(self.source, target)
            with Image.open(target) as image:
                self.assertEqual(image.size, (128, 64))
                self.assertFalse(image.getexif())
        Image.new("RGB", (8193, 1)).save(self.source, "PNG")
        with self.assertRaises(ValueError):
            normalize(self.source, target)

    def test_saved_upload_resumes_without_design(self):
        self.request()
        Image.new("RGB", (128, 128)).save(self.source, "PNG")
        with patch.dict(os.environ, {}, clear=True):
            self.assertFalse(run(self.work, self.out))
            self.assertEqual(self.status()["stage"], "no_key")
        self.assertFalse(self.source.exists())
        with (
            patch.dict(os.environ, GEMINI_API_KEY="test"),
            patch.object(StudioGenerator, "run", autospec=True) as generate,
            patch("shigusa_gen.worker.check", return_value={"missing_required": ["face"]}),
            patch("shigusa_gen.worker.convert") as convert,
        ):
            self.assertFalse(run(self.work, self.out))
            args = generate.call_args.args[0].a
            self.assertEqual(args.input, self.work / "input.png")
            self.assertEqual(args.aspect_ratio, "9:16")
            self.assertEqual(args.image_size, "2K")
            self.assertIsNone(args.design)
            self.assertEqual(self.status(), {"stage": "incomplete", "missing": ["face"]})
            convert.assert_not_called()

    def test_prompt_and_preset_reach_converter(self):
        self.request("prompt", "creature", prompt="赤い帽子をかぶったクマ")
        with (
            patch.dict(os.environ, GEMINI_API_KEY="test"),
            patch.object(StudioGenerator, "run", autospec=True) as generate,
            patch("shigusa_gen.worker.check", return_value={"missing_required": []}),
            patch("shigusa_gen.worker.convert") as convert,
        ):
            self.assertTrue(run(self.work, self.out))
            args = generate.call_args.args[0].a
            self.assertIsNone(args.input)
            self.assertEqual(args.design, "赤い帽子をかぶったクマ")
            self.assertEqual(args.aspect_ratio, "3:4")
            convert.assert_called_once_with(self.work, self.out, preset="creature", name="テスト")

    def test_progress_counts_cached_outputs_and_tracks_retries(self):
        args = parser().parse_args(["--out", str(self.work), "--design", "private"])
        for folder in ("attempts", "parts", "variants"):
            (self.work / folder).mkdir()
        for name in ("input", "master", "parts/iris", "variants/eyes_closed"):
            Image.new("RGBA", (64, 64)).save(self.work / f"{name}.png")
        generator = StudioGenerator(args)
        generator.on_attempt("eye_white", 0)
        generator.make("iris", self.work / "parts/iris.png", "cached")
        self.assertEqual(self.status()["completed"], 4)
        self.assertEqual(self.status()["total"], 20)
        reports = []

        def fail(prompt, source):
            reports.append(self.status())
            raise ValueError("no image")

        with patch.object(generator, "request", side_effect=fail):
            self.assertFalse(
                generator.make("brows", self.work / "parts/brows.png", "test")
            )
        self.assertEqual(len(reports), 3)
        for number, report in enumerate(reports, 1):
            self.assertEqual(report["active"], {"eye_white": 0, "brows": number})
            self.assertEqual(report["max_attempts"], 3)
            self.assertNotIn("private", json.dumps(report))
        self.assertEqual(self.status()["completed"], 4)
        self.assertEqual(self.status()["active"], {"eye_white": 0})
