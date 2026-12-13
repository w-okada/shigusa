"""One server-owned generation job. Only sanitized progress is sent to the viewer."""

import json
import os
import sys
from pathlib import Path

from PIL import Image, ImageOps

from .check import EDITS, check
from .convert import convert
from .generate import Generator, parser


def progress(work, stage, **details):
    tmp = work / "progress.tmp"
    tmp.write_text(json.dumps(dict(stage=stage, **details), ensure_ascii=False))
    tmp.replace(work / "progress.json")


def normalize(source, target):
    # Decode before any paid request. Never forward filenames, metadata or EXIF.
    with Image.open(source, formats=["PNG", "JPEG", "WEBP"]) as image:
        if (
            image.width * image.height > 24_000_000
            or max(image.size) > 8192
            or getattr(image, "is_animated", False)
        ):
            raise ValueError("unsupported dimensions or animation")
        image = ImageOps.exif_transpose(image).convert("RGBA")
        image.thumbnail((2048, 2048), Image.Resampling.LANCZOS)
        if not image.getbbox():
            raise ValueError("empty image")
        image.info.clear()
        image.save(target, format="PNG")


class StudioGenerator(Generator):
    def __init__(self, args):
        super().__init__(args)
        outputs = {"master": self.work / "master.png"}
        if args.design:
            outputs["design"] = self.work / "input.png"
        for key in self.layers:
            outputs[key] = self.work / "parts" / f"{key}.png"
        for key in EDITS:
            outputs["variant_" + key] = self.work / "variants" / f"{key}.png"
        self.total = len(outputs)
        self.completed = {
            k for k, path in outputs.items() if not args.force and path.is_file()
        }
        self.active = {}

    def report(self, key):
        if key in ("design", "master"):
            stage = key
        elif key.startswith("variant_") or self.layers[key]["source"] != "master":
            stage = "variants"
        else:
            stage = "parts"
        progress(
            self.work,
            stage,
            completed=len(self.completed),
            total=self.total,
            active=self.active,
            max_attempts=self.a.retries + 1,
        )

    def on_attempt(self, key, number):
        with self.lock:
            self.active[key] = number
            self.report(key)

    def make(self, key, *args, **kwargs):
        ok = super().make(key, *args, **kwargs)
        with self.lock:
            self.active.pop(key, None)
            if ok:
                self.completed.add(key)
            self.report(key)
        return ok


def run(work, output):
    request = json.loads((work / "request.json").read_text())
    preset = request["preset"]
    args = parser().parse_args(["--out", str(work), "--preset", preset])
    args.steps = "master,parts,variants"
    if preset == "creature":
        args.aspect_ratio = "3:4"
    if request["mode"] == "upload":
        target = work / "input.png"
        source = work / "upload"
        if not target.exists():
            try:
                normalize(source, work / "input.tmp")
                (work / "input.tmp").replace(target)
            except (OSError, ValueError, Image.DecompressionBombError, SyntaxError):
                progress(work, "invalid")
                return False
            finally:
                source.unlink(missing_ok=True)
        args.input = target
    else:
        args.design = request["prompt"]
    if not (os.getenv("GEMINI_API_KEY") or os.getenv("GOOGLE_API_KEY")):
        progress(work, "no_key")
        return False
    generator = StudioGenerator(args)
    try:
        generator.run()
    finally:
        generator.finish()
    progress(work, "check")
    report = check(work, preset)
    if report["missing_required"]:
        progress(work, "incomplete", missing=report["missing_required"])
        return False
    progress(work, "convert")
    convert(work, output, preset=preset, name=request["name"])
    return True


if __name__ == "__main__":
    sys.exit(0 if run(Path(sys.argv[1]), Path(sys.argv[2])) else 1)
