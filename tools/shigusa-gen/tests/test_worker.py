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
from turn_fixture import front_parts, head_sheet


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
            patch(
                "shigusa_gen.worker.check", return_value={"missing_required": ["face"]}
            ),
            patch("shigusa_gen.worker.convert") as convert,
        ):
            self.assertFalse(run(self.work, self.out))
            args = generate.call_args.args[0].a
            self.assertEqual(args.input, self.work / "input.png")
            self.assertEqual(args.aspect_ratio, "9:16")
            self.assertEqual(args.image_size, "2K")
            self.assertIsNone(args.design)
            self.assertEqual(
                self.status(), {"stage": "incomplete", "missing": ["face"]}
            )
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
            convert.assert_called_once_with(
                self.work, self.out, preset="creature", name="テスト", painted=False
            )

    def test_thumbnails_crop_accepted_parts_and_reuse_on_resume(self):
        args = parser().parse_args(["--out", str(self.work), "--design", "test"])
        parts = self.work / "parts"
        parts.mkdir()
        image = Image.new("RGBA", (800, 600))
        image.paste((125, 60, 10, 255), (200, 200, 600, 400))
        image.putpixel((0, 0), (255, 0, 0, 1))
        image.save(parts / "hair_front.png")
        image.save(self.work / "master.png")
        generator = StudioGenerator(args)
        with patch.object(generator, "request") as paid:
            for key, path in [
                ("master", self.work / "master.png"),
                ("hair_front", parts / "hair_front.png"),
            ]:
                self.assertTrue(generator.make(key, path, "cached"))
            previews = self.work / "thumbnails"
            self.assertEqual(list(previews.iterdir()), [previews / "hair_front.png"])
            with Image.open(previews / "hair_front.png") as thumb:
                self.assertEqual(thumb.size, (192, 96))
            with patch.object(Image, "open") as read:
                self.assertTrue(
                    generator.make("hair_front", parts / "hair_front.png", "cached")
                )
                read.assert_not_called()
            paid.assert_not_called()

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
        self.assertFalse((self.work / "thumbnails").exists())

    def test_unusable_head_stops_before_torso(self):
        self.request("prompt", prompt="test", painted=True)
        (self.work / "parts").mkdir()
        (self.work / "attempts").mkdir()
        front_parts(self.work)
        with (
            patch.dict(os.environ, GEMINI_API_KEY="test"),
            patch.object(StudioGenerator, "run"),
            patch.object(
                StudioGenerator, "request", return_value=Image.new("RGBA", (768, 512))
            ) as paid,
            patch("shigusa_gen.worker.check", return_value={"missing_required": []}),
            patch("shigusa_gen.worker.convert") as convert,
        ):
            self.assertFalse(run(self.work, self.out))
            self.assertEqual(self.status()["missing"], ["turn_head"])
            self.assertEqual(paid.call_count, 3)
            self.assertTrue(
                all(
                    call.args[1].stem == "head_reference"
                    for call in paid.call_args_list
                )
            )
            convert.assert_not_called()

    def test_painted_turns_resume_only_missing_layers(self):
        self.request("prompt", prompt="test", painted=True)
        (self.work / "parts").mkdir()
        (self.work / "attempts").mkdir()
        front_parts(self.work)
        directions = []

        def paint(prompt, source, **options):
            self.assertEqual(self.status()["stage"], "turns")
            self.assertEqual(self.status()["total"], 23)
            if source.stem == "head_reference":
                self.assertEqual(options, {"aspect_ratio": "3:2"})
                directions.append("head")
                return head_sheet()
            self.assertEqual(source.stem, "torso")
            self.assertFalse(options)
            direction = "left" if "SCREEN LEFT" in prompt else "right"
            directions.append(direction)
            with Image.open(source) as image:
                out = Image.new("RGBA", image.size)
                if direction != "right" or len(directions) > 5:
                    out.paste("blue", (102, 92, 179, 492))
            return out

        with (
            patch.dict(os.environ, GEMINI_API_KEY="test"),
            patch.object(StudioGenerator, "run"),
            patch.object(StudioGenerator, "request", side_effect=paint),
            patch("shigusa_gen.worker.check", return_value={"missing_required": []}),
        ):
            self.assertFalse(run(self.work, self.out))
            self.assertEqual(self.status()["missing"], ["turn_torso_right"])
            self.assertFalse((self.out / "avatar.json").exists())
            # Simulate an interrupted write. The accepted attempt is still valid.
            (self.work / "parts/turn_head.png").write_bytes(b"incomplete")
            self.assertTrue(run(self.work, self.out))
            self.assertEqual(directions[:2], ["head", "left"])
            self.assertEqual(directions[2:], ["right"] * 4)
            result = json.loads((self.out / "avatar.json").read_text())
            self.assertEqual(result["portraitRig"], "keyed-v1")
            self.assertTrue(result["headTurn"]["points"])
            self.assertEqual(self.status()["stage"], "calibrate")
            self.assertEqual(
                len(list((self.work / "thumbnails").glob("turn_*.png"))), 3
            )
