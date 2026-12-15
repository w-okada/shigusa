"""One server-owned generation job. Only sanitized progress is sent to the viewer."""

import json
import os
import sys
from pathlib import Path

from PIL import Image, ImageOps

from .check import EDITS, check
from .convert import SOLID, convert
from .generate import Generator, parser
from .head import InvalidHead
from .turns import TURNS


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


def thumbnail(work, key):
    """Publish a small, tightly cropped copy of an accepted layer only."""
    source = work / "parts" / f"{key}.png"
    target = work / "thumbnails" / source.name
    try:
        if target.exists() and target.stat().st_mtime_ns >= source.stat().st_mtime_ns:
            return
        with Image.open(source) as image:
            rgba = image.convert("RGBA")
            bounds = (
                rgba.getchannel("A").point(lambda a: 255 if a >= SOLID else 0).getbbox()
            )
            if not bounds:
                return
            part = rgba.crop(bounds)
        part.thumbnail((192, 144), Image.Resampling.LANCZOS)
        part.info.clear()
        target.parent.mkdir(exist_ok=True)
        tmp = target.with_suffix(".tmp")
        part.save(tmp, format="PNG")
        tmp.replace(target)
    except (OSError, ValueError) as exc:
        # A preview failure must not interrupt generation or trigger a paid retry.
        print(f"Skipping thumbnail for {key}: {exc}", file=sys.stderr)


class StudioGenerator(Generator):
    def __init__(self, args):
        super().__init__(args)
        outputs = {"master": self.work / "master.png"}
        if args.design:
            outputs["design"] = self.work / "input.png"
        layers = list(self.layers)
        if getattr(args, "painted", False):
            if not self.full_body:
                raise ValueError("45-degree layers require a full-body human")
            layers.extend(TURNS)
        for key in layers:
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
        elif key in TURNS:
            stage = "turns"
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
            self.completed.discard(key)
            self.active[key] = number
            self.report(key)

    def make(self, key, *args, **kwargs):
        ok = super().make(key, *args, **kwargs)
        if ok and (key in self.layers or key in TURNS):
            thumbnail(self.work, key)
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
    args.painted = request.get("painted") is True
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
        progress(work, "check")
        missing = check(work, preset)["missing_required"]
        if not missing and args.painted:
            try:
                missing = generator.make_turns()
            except InvalidHead as exc:
                print(f"Invalid frontal reference: {exc}", file=sys.stderr)
                progress(work, "invalid_front")
                return False
        if missing:
            progress(work, "incomplete", missing=missing)
            return False
    finally:
        generator.finish()
    progress(work, "calibrate" if args.painted else "convert")
    convert(work, output, preset=preset, name=request["name"], painted=args.painted)
    return True


if __name__ == "__main__":
    sys.exit(0 if run(Path(sys.argv[1]), Path(sys.argv[2])) else 1)
