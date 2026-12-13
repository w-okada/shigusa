"""All tests run without API keys or network access."""

import json
import os
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace as Obj
from unittest.mock import Mock, patch

import numpy as np
from PIL import Image

from shigusa_gen.check import check, check_part, check_variant, edit_region, find_shift
from shigusa_gen.convert import convert, cut_chin, shoulders
from shigusa_gen.generate import MODEL, Generator, defects, parser


def layer(*rectangles):
    a = np.zeros((128, 128, 4), np.uint8)
    for x, y, w, h in rectangles:
        a[y : y + h, x : x + w] = [206, 142, 95, 255]
    return a


class Pipeline(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "parts").mkdir()

    def save(self, key, img):
        Image.fromarray(img).save(self.root / "parts" / f"{key}.png")

    def test_shift(self):
        a = layer((12, 12, 100, 100))
        a[:, :, :3] = np.random.default_rng(1).integers(256, size=(128, 128, 3))
        b = np.roll(a, (-2, 4), axis=(0, 1))
        r = check_part(b, a)
        self.assertTrue(r["drifted"])
        self.assertEqual((r["dx"], r["dy"]), (4, -2))
        self.assertEqual(r["best_error"], 0)
        self.assertEqual(find_shift(a, b, np.zeros((128, 128), bool))["dx"], 0)
        self.assertFalse(check_part(a, a)["drifted"])
        self.assertIn("drifted", defects("brows", b, a))
        self.assertIn("neck", defects("face", a, a))

    def test_recheck_white_with_occlusion_before_paid_extraction(self):
        white = layer((20, 50, 24, 12), (84, 50, 24, 12))
        white[white[:, :, 3] > 0, :3] = 255
        iris = layer((23, 50, 18, 12), (87, 50, 18, 12))
        line = layer((20, 50, 24, 2), (84, 50, 24, 2))
        master = np.full_like(white, 245)
        master[:, :, 3] = 255
        master[white[:, :, 3] > 0] = 255
        master[(iris[:, :, 3] | line[:, :, 3]) > 0, :3] = 0
        self.assertIn("drifted", defects("eye_white", white, master, completion=True))
        Image.fromarray(master).save(self.root / "master.png")
        self.save("iris", iris)
        self.save("eye_line", line)
        attempts = self.root / "attempts"
        attempts.mkdir()
        (attempts / "eye_white-1.png").write_bytes(b"broken")
        Image.fromarray(np.roll(white, 14, axis=0)).save(attempts / "eye_white-2.png")
        Image.fromarray(white).save(attempts / "eye_white-3.png")
        args = parser().parse_args(
            ["--out", str(self.root), "--steps", "parts", "--only", "eye_white"]
        )
        g = Generator(args)
        with patch.object(g, "request") as paid:
            g.run()
            paid.assert_not_called()
        result = self.root / "parts/eye_white.png"
        self.assertEqual(
            result.read_bytes(), (attempts / "eye_white-3.png").read_bytes()
        )
        args.force = True
        with patch.object(g, "request", return_value=Image.fromarray(white)) as paid:
            g.run()
            paid.assert_called_once()

    def test_new_source_skips_old_attempt(self):
        image = Image.fromarray(layer((20, 20, 40, 40)))
        image.save(self.root / "master.png")
        path = self.root / "attempts/brows-1.png"
        path.parent.mkdir()
        image.save(path)
        os.utime(path, (1, 1))
        args = parser().parse_args(
            ["--out", str(self.root), "--steps", "parts", "--only", "brows"]
        )
        with patch.object(Generator, "request", return_value=image) as paid:
            Generator(args).run()
            paid.assert_called_once()

    def test_translucent_and_variant(self):
        base = layer((0, 0, 128, 128))
        part = layer((40, 45, 20, 10))
        part[45:55, 40:60] = [0, 0, 0, 150]
        img = np.array(
            Image.alpha_composite(Image.fromarray(base), Image.fromarray(part))
        )
        self.assertEqual(check_part(part, img)["mismatch"], 0)
        area = edit_region("mouth_open", {"mouth_closed": part}, (128, 128))
        r = check_variant(img, base, area)
        self.assertEqual(r["changed_outside"], 0)
        self.assertGreater(r["changed_inside"], 0)
        self.assertEqual(defects("variant_mouth_open", img, base, area=area), [])

    def test_creature(self):
        data = {
            "head": layer((35, 18, 58, 46)),
            "body": layer((28, 60, 72, 60)),
            "iris": layer((46, 34, 6, 8), (76, 34, 6, 8)),
            "arms": layer((22, 62, 12, 29), (94, 62, 12, 29)),
            "ears": layer((36, 9, 16, 18), (76, 9, 16, 18)),
        }
        master = Image.new("RGBA", (128, 128))
        for key, a in data.items():
            self.save(key, a)
            master.alpha_composite(Image.fromarray(a))
        master.save(self.root / "master.png")
        r = check(self.root, "creature")
        self.assertEqual(r["recomposite"]["uncovered"], 0)
        self.assertIn("eye_closed", r["missing_required"])
        avatar = convert(self.root, self.root / "out", "creature")
        parts = {p["id"]: p for p in avatar["parts"]}
        self.assertNotIn("clip", parts["iris_left"])
        self.assertEqual(parts["ear_left"]["sway"]["direction"], "up")
        self.assertFalse(avatar["content"]["cut"])
        self.assertEqual(parts["ear_right"]["depth"], 0)
        # Chapter 9.3 measures the placed silhouette, including Lanczos edges.
        with Image.open(self.root / "out/parts/head.png") as head:
            opaque = np.asarray(head)[:, :, 3] >= 24
            cols = np.flatnonzero(opaque.any(axis=0))
            self.assertEqual(avatar["landmarks"]["faceWidth"], cols[-1] + 1 - cols[0])
        self.assertEqual(len(parts), 8)

    def test_human(self):
        for k, v in {
            "face": [(34, 10, 60, 72)],
            "eye_white": [(42, 38, 12, 6), (74, 38, 12, 6)],
            "iris": [(45, 37, 6, 8), (77, 37, 6, 8)],
            "mouth_closed": [(56, 65, 16, 2)],
            "hair_side": [(34, 23, 6, 40), (88, 23, 6, 40)],
        }.items():
            self.save(k, layer(*v))
        out = self.root / "out"
        avatar = convert(self.root, out, mouth_open_scale=0.7)
        parts = {p["id"]: p for p in avatar["parts"]}
        self.assertEqual(parts["iris_left"]["clip"], "eye_white_left")
        self.assertNotIn("sway", parts["hair_side_left"])
        self.assertTrue(avatar["content"]["cut"])
        self.assertEqual(avatar["landmarks"]["chin"], [480, 440])
        self.assertEqual(avatar["tuning"], {"mouthOpenScale": 0.7})
        self.assertEqual(json.loads((out / "avatar.json").read_text()), avatar)

    def test_full_body_preserves_source_pixels_and_feet(self):
        for key, rects in {
            "face": [(120, 24, 48, 60)],
            "eye_white": [(128, 46, 9, 5), (151, 46, 9, 5)],
            "mouth_closed": [(139, 68, 10, 2)],
            "torso": [(100, 92, 88, 176), (105, 260, 32, 232), (151, 260, 32, 232)],
            "arms": [(74, 92, 23, 165), (191, 92, 23, 165)],
        }.items():
            image = np.zeros((512, 288, 4), np.uint8)
            for x, y, w, h in rects:
                image[y : y + h, x : x + w] = [206, 142, 95, 255]
            self.save(key, image)
        out = self.root / "out"
        avatar = convert(self.root, out)
        self.assertEqual(avatar["canvas"], {"width": 288, "height": 512})
        self.assertEqual(avatar["content"], {"top": 24, "bottom": 492, "cut": False})
        self.assertEqual(avatar["landmarks"]["faceWidth"], 48)
        self.assertEqual(avatar["landmarks"]["chin"], [144, 84])
        self.assertLess(avatar["tuning"]["fixedFromY"], 492)
        with Image.open(out / "preview.png") as preview:
            self.assertEqual(preview.size, (288, 512))
            for point in [(144, 24), (74, 256), (213, 256), (105, 491), (182, 491)]:
                self.assertEqual(preview.getpixel(point), (206, 142, 95, 255))

    def test_full_body_generation(self):
        args = parser().parse_args(
            [
                "--out",
                str(self.root),
                "--design",
                "blue shoes",
                "--steps",
                "master,parts",
                "--only",
                "torso",
            ]
        )
        g = Generator(args)
        self.assertEqual(g.config.image_config.aspect_ratio, "9:16")
        self.assertEqual(g.config.image_config.image_size, "2K")
        self.assertEqual(len(g.layers), 16)
        image = Image.fromarray(layer((18, 6, 36, 116))[:, :72])
        with patch.object(g, "request", return_value=image) as request:
            g.run()
        design, master, torso = [call.args[0] for call in request.call_args_list]
        self.assertIn("blue shoes", design)
        self.assertIn("feet", design)
        self.assertIn("full-body", master)
        self.assertIn("legs", torso)
        self.assertIn("footwear", torso)

    def test_wrong_master_stops_before_paid_extraction(self):
        src = self.root / "input.png"
        image = Image.fromarray(layer((12, 12, 100, 100)))
        image.save(src)
        g = Generator(parser().parse_args(["--out", str(self.root)]))
        with (
            patch.object(g, "request", return_value=image) as request,
            self.assertRaisesRegex(ValueError, "9:16"),
        ):
            g.run()
        request.assert_called_once()
        self.assertFalse((self.root / "master.png").exists())

    def test_resume_square_portrait(self):
        Image.new("RGBA", (128, 128)).save(self.root / "master.png")
        args = parser().parse_args(["--out", str(self.root), "--steps", "parts"])
        self.assertEqual(Generator(args).config.image_config.aspect_ratio, "1:1")

    def test_duplicate_sleeves(self):
        self.save("face", layer((34, 10, 60, 72)))
        self.save("eye_white", layer((42, 38, 12, 6), (74, 38, 12, 6)))
        self.save("mouth_closed", layer((56, 65, 16, 2)))
        self.save("torso", layer((10, 82, 108, 45)))
        # A duplicate arms layer must not be drawn under the same outline.
        self.save("arms", layer((10, 82, 24, 45), (94, 82, 24, 45)))
        out = self.root / "out"
        avatar = convert(self.root, out, sleeve_seams=[350, 610])
        parts = {part["id"]: part for part in avatar["parts"]}
        torso = parts["torso"]["rect"]
        self.assertGreater(torso["x"], 300)
        self.assertLess(torso["x"] + torso["w"], 660)
        for side, seam in [("left", 350), ("right", 610)]:
            self.assertEqual(parts["arm_" + side]["seamX"], seam)
        with Image.open(out / "preview.png") as image:
            self.assertTrue((np.asarray(image)[500, 280:680, 3] == 255).all())
        with self.assertRaises(ValueError):
            convert(self.root, out, sleeve_seams=[610, 350])

    def test_collar_occlusion(self):
        for k, rectangles in {
            "face": [(34, 10, 60, 72)],
            "mouth_closed": [(56, 65, 16, 2)],
            "eye_white": [(42, 38, 12, 6), (74, 38, 12, 6)],
            "neck": [(52, 70, 24, 42)],
            "torso": [(16, 80, 96, 48)],
        }.items():
            img = layer(*rectangles)
            if k == "torso":
                img[:, :, :3] = [148, 150, 165]
            self.save(k, img)
        out = self.root / "out"
        profile = self.root / "collar.json"
        profile.write_text(
            json.dumps(
                {
                    "opening": [[420, 425, 535], [490, 425, 535], [530, 480, 480]],
                    "neckY": [[382, 392], [540, 540]],
                    "seamY": 426,
                    "neckBounds": [420, 540],
                }
            )
        )
        avatar = convert(self.root, out, collar=profile)
        ids = [p["id"] for p in avatar["parts"]]
        self.assertEqual(avatar["parts"][ids.index("neck")]["seamY"], 426)
        self.assertLess(ids.index("collar_back"), ids.index("neck"))
        self.assertLess(ids.index("neck"), ids.index("torso"))
        with Image.open(out / "preview.png") as img:
            self.assertEqual(img.getpixel((480, 460)), (206, 142, 95, 255))
            self.assertEqual(img.getpixel((428, 460)), (148, 150, 165, 255))
            self.assertEqual(img.getpixel((445, 520)), (148, 150, 165, 255))

    def test_chin_and_shoulders(self):
        face = layer((20, 5, 90, 110))
        face[77, 24:106, :3] = 0
        self.assertEqual(cut_chin(face, 64, 60, 30), 77)
        self.assertTrue((face[79:, :, 3] == 0).all())
        body = layer((50, 10, 28, 100))
        arms = layer((32, 10, 14, 100), (82, 10, 14, 100))
        shoulders(body, arms)
        self.assertEqual(body[24, 48, 3], 255)
        self.assertEqual(body[73, 48, 3], 0)

    def test_resume_usage(self):
        src = self.root / "input.png"
        Image.fromarray(layer((20, 20, 88, 88))).save(src)
        args = parser().parse_args(
            ["--out", str(self.root), "--steps", "master", "--aspect-ratio", "1:1"]
        )
        g = Generator(args)
        client = g.client = Mock()
        usage = Obj(
            prompt_token_count=3,
            candidates_token_count=7,
            thoughts_token_count=2,
            candidates_tokens_details=[Obj(modality="IMAGE", token_count=6)],
        )
        client.models.generate_content.side_effect = [
            Obj(
                usage_metadata=usage,
                parts=[Obj(thought=False, inline_data=None, text="empty")],
            ),
            Obj(
                usage_metadata=usage,
                parts=[
                    Obj(thought=True),
                    Obj(thought=False, inline_data=Obj(data=src.read_bytes())),
                ],
            ),
        ]
        g.run()
        g.run()
        g.finish()
        self.assertEqual(client.models.generate_content.call_count, 2)
        counts = json.loads((self.root / "usage.json").read_text())[MODEL]
        self.assertEqual(
            counts, {"requests": 2, "input": 6, "image": 12, "text": 2, "thinking": 4}
        )
        self.assertTrue((self.root / "attempts/master-2.png").exists())

    def test_missing_key(self):
        with patch.dict(os.environ, {}, clear=True):
            args = parser().parse_args(["--out", str(self.root), "--design", "test"])
            with self.assertRaises(PermissionError):
                Generator(args).run()
