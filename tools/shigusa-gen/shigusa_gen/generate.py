"""Resumable Gemini pipeline. All paid calls pass through Generator.request."""

import argparse
import io
import json
import os
import threading
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from google import genai
from google.genai import types
from PIL import Image

from . import head, turns
from .check import (
    CLEAR,
    EDITS,
    FULL_BODY_RATIO,
    PROMPTS,
    SOLID,
    check,
    check_part,
    check_variant,
    edit_region,
    full_body_canvas,
    read,
)
from .convert import head_reference

MODEL = "gemini-nano-banana-3"
PRICES = {MODEL: (1.50, 7.50, 30.0)}


def default_ratio(args):
    if args.preset != "human":
        return "1:1"
    # Resume square portrait jobs in their original layout, including --only.
    master = args.out / "master.png"
    if master.exists():
        with Image.open(master) as image:
            if image.width == image.height:
                return "1:1"
    return FULL_BODY_RATIO


def eye_masks(parts, shape):
    # The prompt fills in the sclera underneath the iris and eyelids. Those
    # pixels have no corresponding white pixels in the flattened master.
    visible = np.ones(shape, bool)
    iris = None
    for key in ("iris", "eye_line"):
        path = parts / f"{key}.png"
        if path.exists():
            alpha = read(path)[:, :, 3]
            if alpha.shape == shape:
                visible &= alpha < CLEAR * 255
                if key == "iris":
                    iris = alpha > SOLID * 255
    return visible, iris


def defects(key, img, ref=None, completion=None, area=None, limit=0.02, eyes=None):
    if key == "turn_head":
        try:
            head.fit(ref, img)
        except head.InvalidHead as exc:
            return [str(exc)]
        return []
    if key in turns.TURNS:
        return turns.defects(img, ref)
    if key == "master":
        return (
            []
            if 0.15 <= np.mean(img[:, :, 3] < 255 * SOLID) <= 0.92
            else ["transparency"]
        )
    if ref is None:
        return []
    if img.shape != ref.shape:
        return ["size"]
    if key.startswith("variant_"):
        if area is None:
            return []
        r = check_variant(img, ref, area)
        return [
            k
            for k, v in [
                ("drifted", r["drifted"]),
                ("changed_outside", r["changed_outside"] > limit),
            ]
            if v
        ]
    visible, iris = eyes if eyes is not None else (True, None)
    r = check_part(img, ref, visible, iris=iris)
    errors = [
        k
        for k, v in [
            ("solid_pixels", r["solid_pixels"] < 40),
            ("drifted", r["drifted"]),
            ("outside", r["outside"] > 0.2),
            ("mismatch", not completion and r["mismatch"] > 0.4),
        ]
        if v
    ]
    # For small eyes there may be too few visible pixels to estimate a shift.
    # The filled sclera must still cover most of the iris.
    if iris is not None and iris.any() and (img[iris, 3] > SOLID * 255).mean() < 0.5:
        errors.append("iris_overlap")
    if key == "face":
        widths = (img[:, :, 3] > 255 * SOLID).sum(axis=1)
        rows = np.flatnonzero(widths)
        if len(rows) >= 8:
            n = max(1, (rows[-1] + 1 - rows[0]) // 12)
            if widths[rows[-1] + 1 - n : rows[-1] + 1].mean() > 0.4 * widths.max():
                errors.append("neck")
    return errors


class Generator:
    def __init__(self, args):
        self.a = args
        self.work = args.out
        self.usage = Counter()
        self.lock = threading.Lock()
        self.client = None
        if args.aspect_ratio is None:
            args.aspect_ratio = default_ratio(args)
        self.full_body = args.preset == "human" and args.aspect_ratio == FULL_BODY_RATIO
        if "turns" in args.steps.split(",") and not self.full_body:
            raise ValueError("45-degree layers require a full-body human")
        self.layers = PROMPTS["layers"][args.preset]
        self.only = set(args.only.split(",")) if args.only else set(self.layers)
        if self.only - self.layers.keys():
            raise ValueError("unknown --only layer")
        self.config = types.GenerateContentConfig(
            response_modalities=["IMAGE"],
            thinking_config=types.ThinkingConfig(thinking_level=args.thinking.upper()),
            image_config=types.ImageConfig(
                background="TRANSPARENT",
                aspect_ratio=args.aspect_ratio,
                image_size=args.image_size,
            ),
        )

    def request(self, prompt, source, *, aspect_ratio=None):
        with self.lock:
            if self.client is None:
                key = os.getenv("GEMINI_API_KEY") or os.getenv("GOOGLE_API_KEY")
                if not key:
                    raise PermissionError("Set GEMINI_API_KEY or GOOGLE_API_KEY")
                self.client = genai.Client(
                    api_key=key,
                    http_options=types.HttpOptions(
                        api_version="v1beta",
                        timeout=600000,
                        retry_options=types.HttpRetryOptions(attempts=1),
                    ),
                )
        contents = [prompt]
        if source:
            contents.insert(
                0,
                types.Part.from_bytes(data=source.read_bytes(), mime_type="image/png"),
            )
        config = self.config
        if aspect_ratio:
            config = config.model_copy(deep=True)
            config.image_config.aspect_ratio = aspect_ratio
        response = self.client.models.generate_content(
            model=self.a.model, contents=contents, config=config
        )
        meta = response.usage_metadata
        images = sum(
            d.token_count or 0
            for d in getattr(meta, "candidates_tokens_details", None) or []
            if d.modality == "IMAGE"
        )
        with self.lock:
            self.usage.update(
                requests=1,
                input=getattr(meta, "prompt_token_count", 0) or 0,
                image=images,
                text=max(0, (getattr(meta, "candidates_token_count", 0) or 0) - images),
                thinking=getattr(meta, "thoughts_token_count", 0) or 0,
            )
        words = []
        for part in response.parts or []:
            if part.thought:
                continue
            if part.inline_data and part.inline_data.data:
                return Image.open(io.BytesIO(part.inline_data.data)).convert("RGBA")
            if part.text:
                words.append(part.text)
        raise ValueError("No image: " + " ".join(words)[:300])

    def finish(self):
        u = self.usage
        if u:
            path = self.work / "usage.json"
            data = json.loads(path.read_text()) if path.exists() else {}
            model = self.a.model
            total = Counter(data.get(model, {}))
            total.update(u)
            data[model] = dict(total)
            tmp = path.with_suffix(".tmp")
            tmp.write_text(json.dumps(data, indent=2))
            tmp.replace(path)
            cost = "費用不明"
            if model in PRICES:
                a, b, c = PRICES[model]
                cost = f"概算 ${(a * u['input'] + b * (u['text'] + u['thinking']) + c * u['image']) / 1e6:.4f}"
            print(model, dict(u), cost)
        if self.client:
            self.client.close()

    def on_attempt(self, key, number):
        """Report a local recheck (zero) or a one-based API attempt."""

    @staticmethod
    def accept(attempt, path):
        temp = path.with_suffix(".tmp")
        temp.write_bytes(attempt.read_bytes())
        temp.replace(path)

    def reuse_part(self, key, path, source, checks):
        # Ignore extractions older than the current master or variant.
        since = source.stat().st_mtime_ns
        candidates = (self.work / "attempts").glob(f"{key}-*.png")
        for candidate in sorted(candidates, key=lambda p: (len(p.name), p.name)):
            if candidate.stat().st_mtime_ns < since:
                continue
            self.on_attempt(key, 0)
            try:
                image = read(candidate)
            except (OSError, ValueError):
                continue
            if not defects(key, image, **checks):
                self.accept(candidate, path)
                print(key, "reused", candidate.name, flush=True)
                return True
        return False

    def make(self, key, path, prompt, source=None, **checks):
        if path.exists() and not self.a.force:
            if key not in turns.TURNS:
                return True
            if path.stat().st_mtime_ns >= source.stat().st_mtime_ns:
                try:
                    if not defects(key, read(path), **checks):
                        return True
                except (OSError, ValueError):
                    pass
            path.unlink()
        if (
            (key in self.layers or key in turns.TURNS)
            and source is not None
            and checks.get("ref") is not None
        ):
            if key == "eye_white":
                checks["eyes"] = eye_masks(path.parent, checks["ref"].shape[:2])
            if not self.a.force and self.reuse_part(key, path, source, checks):
                return True
        for i in range(self.a.retries + 1):
            self.on_attempt(key, i + 1)
            print(key, "attempt", i + 1, flush=True)
            try:
                options = {"aspect_ratio": "3:2"} if key == "turn_head" else {}
                im = self.request(prompt, source, **options)
            except PermissionError:
                raise
            except Exception as e:  # noqa: BLE001 - isolate SDK and image errors per attempt
                message = str(e)
                for name in ("GEMINI_API_KEY", "GOOGLE_API_KEY"):
                    if os.getenv(name):
                        message = message.replace(os.environ[name], "***")
                print(key, message[:500], flush=True)
                continue
            number = i + 1
            while (attempt := self.work / "attempts" / f"{key}-{number}.png").exists():
                number += 1
            im.save(attempt)
            if key == "master" and self.full_body and not full_body_canvas(*im.size):
                # Do not cache the wrong layout or start paid extraction on it.
                raise ValueError(f"Expected a 9:16 full-body master, got {im.size}")
            errors = defects(key, np.asarray(im), **checks)
            if not errors:
                self.accept(attempt, path)
                return True
            print(key, errors, flush=True)
        print(
            key,
            "FAILED",
            "required" if self.layers.get(key, {}).get("required") else "",
            flush=True,
        )
        return False

    def extract(self, source, path):
        keys = [
            k
            for k, v in self.layers.items()
            if v["source"] == source and k in self.only
        ]
        if not keys:
            return
        ref = read(path)

        def job(k):
            layer = self.layers[k]
            prompt = PROMPTS["extract"].format(
                target=layer["target"],
                completion=layer["completion"] or PROMPTS["plain"],
            )
            self.make(
                k,
                self.work / "parts" / f"{k}.png",
                prompt,
                path,
                ref=ref,
                completion=layer["completion"],
            )

        with ThreadPoolExecutor(self.a.jobs) as pool:
            tasks = {k: pool.submit(job, k) for k in keys if k != "eye_white"}
            if "eye_white" in keys:
                for key in ("iris", "eye_line"):
                    if key in tasks:
                        tasks[key].result()
                tasks["eye_white"] = pool.submit(job, "eye_white")
            for task in tasks.values():
                task.result()

    def make_turns(self, only=None):
        folder = self.work / "parts"
        missing = []
        for key, (layer, side) in turns.TURNS.items():
            if only is not None and key != only:
                continue
            if key == "turn_head":
                ref = head_reference(self.work)
                path = self.work / "head_reference.png"
                ref.save_reference(path)
                prompt = PROMPTS["turn_head"]
            else:
                path = folder / f"{layer}.png"
                ref = read(path)
                prompt = PROMPTS["turn"].format(
                    target=self.layers[layer]["target"], side=side.upper()
                )
            if not self.make(key, folder / f"{key}.png", prompt, path, ref=ref):
                missing.append(key)
                # Do not spend on torso paintings if the head cannot be fitted.
                if key == "turn_head":
                    break
        return missing

    def run(self):
        a = self.a
        steps = set(a.steps.split(","))
        if steps - {"design", "master", "parts", "variants", "check", "turns"}:
            raise ValueError("unknown --steps")
        for sub in ["attempts", "parts", "variants"]:
            (self.work / sub).mkdir(parents=True, exist_ok=True)
        src = self.work / "input.png"
        master = self.work / "master.png"
        if a.input and (a.force or not src.exists()):
            Image.fromarray(read(a.input)).save(src)
        make_master = "master" in steps and (a.force or not master.exists())
        if (
            not a.input
            and a.design
            and ("design" in steps or make_master)
            and not self.make(
                "design",
                src,
                PROMPTS["human_design" if self.full_body else "design"].format(
                    description=a.design
                ),
            )
        ):
            raise RuntimeError("design failed")
        if make_master:
            if not src.exists():
                raise ValueError("Input image or --design required")
            key = "portrait" if a.preset == "human" and not self.full_body else a.preset
            if not self.make("master", master, PROMPTS[key], src):
                raise RuntimeError("master failed")
        if not make_master and self.full_body and steps & {"parts", "variants"}:
            with Image.open(master) as image:
                if not full_body_canvas(*image.size):
                    raise ValueError(
                        "Expected a 9:16 full-body master before extracting parts"
                    )
        if "parts" in steps:
            self.extract("master", master)
        if "variants" in steps:
            ref = read(master)
            for name, (keys, _) in EDITS.items():
                if not any(self.layers[k]["source"] == name for k in self.only):
                    continue
                parts = {
                    k: read(p)
                    for k in keys
                    if (p := self.work / "parts" / f"{k}.png").exists()
                }
                area = edit_region(name, parts, ref.shape[:2])
                path = self.work / "variants" / f"{name}.png"
                prompt = PROMPTS["variant"].format(change=PROMPTS["changes"][name])
                if self.make(
                    "variant_" + name,
                    path,
                    prompt,
                    master,
                    ref=ref,
                    area=area,
                    limit=a.max_changed,
                ):
                    self.extract(name, path)
        if "check" in steps or "turns" in steps:
            report = check(self.work, a.preset)
            if "turns" in steps:
                missing = report["missing_required"] or self.make_turns()
                if missing:
                    raise ValueError(f"Missing layers: {missing}")


def parser():
    p = argparse.ArgumentParser()
    p.add_argument("input", nargs="?", type=Path)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--preset", choices=PROMPTS["layers"], default="human")
    p.add_argument("--design")
    p.add_argument("--steps", default="master,parts,variants,check")
    p.add_argument("--only")
    p.add_argument("--force", action="store_true")
    p.add_argument("--retries", type=int, default=2)
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--max-changed", type=float, default=0.02)
    p.add_argument("--model", default=MODEL)
    p.add_argument("--image-size", default="2K")
    p.add_argument(
        "--aspect-ratio",
        help="Human: 9:16 full body by default, 1:1 for legacy portraits. Creature: 1:1.",
    )
    p.add_argument("--thinking", choices=["minimal", "medium", "high"], default="high")
    return p


def main():
    g = Generator(parser().parse_args())
    try:
        g.run()
    finally:
        g.finish()
