"""Run a trial on an isolated copy. Only regenerate() can call Gemini."""

import json
import os
import sys
from pathlib import Path

from PIL import Image

from . import turns
from .check import read
from .convert import convert
from .generate import Generator, parser
from .head import InvalidHead
from .worker import progress


def garment(output):
    """Restabilize registered torso textures without needing the original job."""
    parts = output / "parts"
    front = read(parts / "torso.png")
    x, y, r, d = turns.bounds(front)
    split = turns.leg_start(front[y:d, x:r, 3])
    for side in ("left", "right"):
        path = parts / f"turn_torso_{side}.png"
        paint = read(path)
        if paint.shape != front.shape:
            raise ValueError("torso size mismatch")
        turns.fit_garment(front[y:d, x:r], paint[y:d, x:r], split)
        Image.fromarray(paint).save(path)


def regenerate(work, preset, key):
    args = parser().parse_args(
        ["--out", str(work), "--preset", preset, "--force", "--retries", "0"]
    )
    if preset == "creature":
        args.aspect_ratio = "3:4"
    generator = Generator(args)
    if key not in generator.layers and key not in turns.TURNS:
        raise ValueError("unknown repair target")
    (work / "attempts").mkdir(exist_ok=True)
    target = work / "parts" / f"{key}.png"
    target.unlink(missing_ok=True)
    try:
        if key in turns.TURNS:
            generator.make_turns(only=key)
        else:
            generator.only = {key}
            source = generator.layers[key]["source"]
            path = work / (
                "master.png" if source == "master" else f"variants/{source}.png"
            )
            generator.extract(source, path)
        return target.is_file()
    finally:
        generator.finish()


def run(work, output):
    config = json.loads((work / "repair.json").read_text())
    trial = config["trial"]
    operation = trial["operation"]
    if operation == "garment":
        progress(work, "garment")
        garment(output)
        return True
    if operation not in ("regenerate", "refit"):
        raise ValueError("unknown operation")
    request = json.loads((work / "request.json").read_text())
    preset = request["preset"]
    if operation == "regenerate":
        if not (os.getenv("GEMINI_API_KEY") or os.getenv("GOOGLE_API_KEY")):
            progress(work, "no_key")
            return False
        progress(work, "regenerate")
        if not regenerate(work, preset, trial["part"]):
            progress(work, "rejected")
            return False
    progress(work, "calibrate")
    painted = config["painted"]
    try:
        convert(work, output, preset=preset, name=request["name"], painted=painted)
    except InvalidHead:
        progress(work, "invalid_head")
        raise
    return True


if __name__ == "__main__":
    sys.exit(0 if run(Path(sys.argv[1]), Path(sys.argv[2])) else 1)
