"""Registration, coverage and recomposition checks, independent of the API."""

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation, find_objects, label

PROMPTS = json.loads(Path(__file__).with_name("prompts.json").read_text())
FULL_BODY_RATIO = "9:16"
SOLID, OPAQUE, CLEAR = 0.5, 0.95, 0.05
EDITS = {
    "eyes_closed": (["eye_white", "eye_line", "iris"], 0.02),
    "mouth_open": (["mouth_closed"], 0.04),
}


def full_body_canvas(width, height):
    # Allow rounding to the model's pixel grid. Legacy human sheets are square.
    return abs(width / height - 9 / 16) < 0.01


def read(path):
    with Image.open(path) as im:
        return np.array(im.convert("RGBA"))


def unit_image(a):
    return a.astype(np.float32) / 255 if a.dtype == np.uint8 else a


def mean(a):
    return float(a.mean()) if a.size else 0.0


def find_shift(image, ref, mask):
    image, ref = unit_image(image), unit_image(ref)
    unit = max(max(mask.shape) / 1024, 1)
    y, x = np.nonzero(mask)
    result = {
        "pixels": len(x),
        "unit": unit,
        "dx": 0,
        "dy": 0,
        "error": 0.0,
        "best_error": 0.0,
        "mismatch": 0.0,
    }
    if len(x) < 30:
        return result
    if len(x) > 20000:
        i = np.linspace(0, len(x) - 1, 20000, dtype=int)
        x, y = x[i], y[i]
    r = round(8 * unit)
    padded = np.pad(ref[:, :, :3], ((r, r), (r, r), (0, 0)), mode="edge")
    samples = image[y, x, :3]
    best = float("inf")
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            diff = np.abs(samples - padded[y + r - dy, x + r - dx]).max(axis=1)
            error = mean(np.minimum(diff, 0.2))
            if dx == dy == 0:
                result.update(error=error, mismatch=mean(diff > 0.12))
            if error < best:
                best = error
                result.update(dx=dx, dy=dy, best_error=best)
    return result


def drifted(r):
    return max(abs(r["dx"]), abs(r["dy"])) > r["unit"] and r["error"] - r[
        "best_error"
    ] > 0.15 * max(1e-6, r["error"])


def region(mask, px, py):
    y, x = np.nonzero(mask)
    return np.s_[
        max(0, y.min() - py) : y.max() + 1 + py, max(0, x.min() - px) : x.max() + 1 + px
    ]


def separate_brows(parts):
    """Remove copies of the moving brows from the in-memory eye layers."""
    if "brows" not in parts:
        return {}
    brows = parts["brows"][:, :, 3] >= 24
    removed = {}
    for key in ("eye_line", "eye_closed"):
        if key not in parts:
            continue
        ink = parts[key][:, :, 3] >= 24
        if not (ink & brows).any():
            continue
        area = region(ink, 2, 2)
        eye = ink[area]
        labels, _ = label(eye, np.ones((3, 3), bool))
        copies = np.zeros_like(eye)
        for i, (rows, cols) in enumerate(find_objects(labels), 1):
            component = labels[rows, cols] == i
            # Require a separate eyelid below this stroke in the same eye.
            # A lash touching a low brow must not be erased.
            if not eye[rows.stop :, cols].any() or component.sum() < 8:
                continue
            if mean(brows[area][rows, cols][component]) >= 0.8:
                copies[rows, cols] |= component
        if copies.any():
            # Include the faint antialiased fringe, preserving other strokes.
            fringe = binary_dilation(copies, iterations=2) & ~eye
            parts[key][area][copies | fringe] = 0
            removed[key] = int(copies.sum())
    return removed


def eyes_aligned(white, iris, tolerance):
    """Check both eyes independently when almost all of the sclera is hidden."""
    iy, ix = np.nonzero(iris)
    wy, wx = np.nonzero(white)
    if not len(ix) or not len(wx):
        return False
    mid = (ix.min() + ix.max()) / 2
    if np.any(np.abs(ix - mid) < 1):
        return False  # No clear separation between two irises.
    for left in (True, False):
        i = (ix < mid) == left
        w = (wx < mid) == left
        if not i.any() or not w.any():
            return False
        if white[iy[i], ix[i]].mean() < 0.5:
            return False
        if (
            max(
                abs(ix[i].mean() - wx[w].mean()),
                abs(iy[i].mean() - wy[w].mean()),
            )
            > tolerance
        ):
            return False
    return True


def check_part(image, ref, visible=True, *, iris=None):
    image, ref = unit_image(image), unit_image(ref)
    a = image[:, :, 3]
    solid = a > SOLID
    mask = (a > OPAQUE) & visible
    min_samples = 120
    if mask.sum() < min_samples:
        mask = solid & visible
    r = find_shift(image, ref, mask)
    mismatch = 0.0
    if mask.any():
        box = region(mask, 4, 4)
        around = ref[box][(a[box] < CLEAR) & (ref[box][:, :, 3] > SOLID), :3]
        actual = ref[mask, :3]
        base = np.median(around, axis=0) if len(around) else actual
        expected = image[mask, :3] * a[mask, None] + base * (1 - a[mask, None])
        mismatch = mean(np.abs(expected - actual).max(axis=1) > 0.12)
    r.update(
        solid_pixels=int(solid.sum()),
        outside=mean(ref[solid, 3] < CLEAR),
        mismatch=mismatch,
        drifted=drifted(r),
    )
    # A few exposed pixels can match nearby skin better than the eye. Only
    # override the RGB shift if the eye geometry independently confirms it.
    if (
        iris is not None
        and r["drifted"]
        and r["pixels"] < min_samples
        and r["pixels"] <= 0.1 * r["solid_pixels"]
        and eyes_aligned(solid, iris, r["unit"])
    ):
        r["drifted"] = False
    return r


def edit_region(name, parts, shape):
    keys, pad = EDITS[name]
    area = np.zeros(shape, dtype=bool)
    for key in keys:
        if key in parts:
            mask = unit_image(parts[key][:, :, 3]) > SOLID
            if mask.any():
                area[region(mask, round(shape[1] * pad), round(shape[0] * pad))] = True
    return area if area.any() else None


def check_variant(image, ref, area):
    image, ref = unit_image(image), unit_image(ref)
    outside = (ref[:, :, 3] > SOLID) & ~area
    r = find_shift(image, ref, outside)
    changed = np.abs(image - ref).max(axis=2) > 0.12
    r.update(
        changed_inside=mean(changed[area]),
        changed_outside=mean(changed[outside]),
        drifted=drifted(r),
    )
    return r


def check(work, preset="human"):
    layers = PROMPTS["layers"][preset]
    master = read(work / "master.png")
    h, w = master.shape[:2]
    # Side layers are checked against their own frontal source by the turn stage.
    parts = {
        p.stem: read(p)
        for p in (work / "parts").glob("*.png")
        if not p.stem.startswith("turn_")
    }
    variants = {
        p.stem: read(p) for p in (work / "variants").glob("*.png") if p.stem in EDITS
    }
    for key, img in [*parts.items(), *variants.items()]:
        if img.shape != master.shape:
            raise ValueError(f"{key}: expected {w}x{h}")
    missing = [k for k, l in layers.items() if l["required"] and k not in parts]
    report = {"size": [w, h], "parts": {}, "variants": {}, "missing_required": missing}
    if removed := separate_brows(parts):
        report["duplicate_brow_pixels"] = removed
        print("removed duplicate brows", removed)
    order = [k for k, l in layers.items() if k in parts and l["source"] == "master"]
    visible = np.ones((h, w), bool)
    for key in reversed(order):
        iris = None
        if key == "eye_white" and "iris" in parts:
            iris = parts["iris"][:, :, 3] > SOLID * 255
        report["parts"][key] = check_part(parts[key], master, visible, iris=iris)
        visible &= parts[key][:, :, 3] < CLEAR * 255
    for key, l in layers.items():
        if key in parts and l["source"] in variants:
            report["parts"][key] = check_part(parts[key], variants[l["source"]])
        if key in report["parts"]:
            r = report["parts"][key]
            flags = [
                s
                for s, b in [
                    ("DRIFT", r["drifted"]),
                    ("OUTSIDE", r["outside"] > 0.2),
                    ("DIFFERS", r["pixels"] and r["mismatch"] > 0.4),
                ]
                if b
            ]
            print(
                f"{key:16} ({r['dx']},{r['dy']}) error={r['error']:.4f} mismatch={r['mismatch']:.1%} pixels={r['pixels']}",
                *flags,
            )
    for key, img in variants.items():
        area = edit_region(key, parts, (h, w))
        if area is not None:
            r = check_variant(img, master, area)
            report["variants"][key] = r
            print(
                f"{key}: ({r['dx']},{r['dy']}) changed_outside={r['changed_outside']:.2%}"
            )
    out = work / "preview"
    out.mkdir(exist_ok=True)
    composite = Image.new("RGBA", (w, h))
    front = np.full((h, w), -1, np.int16)
    for i, k in enumerate(order):
        composite.alpha_composite(Image.fromarray(parts[k]))
        front[parts[k][:, :, 3] > SOLID * 255] = i
    composite.save(out / "recomposite.png")
    a, b = unit_image(master), unit_image(np.asarray(composite))
    mask = a[:, :, 3] > SOLID
    report["recomposite"] = {
        "uncovered": mean(front[mask] < 0),
        "mean_error": mean(np.abs(a[mask] - b[mask]).max(axis=1)),
    }
    print(report["recomposite"], "missing_required", missing)

    def white(x):
        return 1 + (x[:, :, :3] - 1) * x[:, :, 3:]

    strength = np.minimum(1, np.abs(white(a) - white(b)).max(axis=2, keepdims=True) * 4)
    gray = (
        0.65
        + 0.35 * (white(a) @ np.array([0.299, 0.587, 0.114], np.float32))[:, :, None]
    )
    diff = gray * (1 - strength) + strength * [1, 0, 0]
    Image.fromarray(np.rint(diff * 255).astype("uint8")).save(out / "diff.png")
    (work / "report.json").write_text(json.dumps(report, indent=2))
    return report


def main():
    p = argparse.ArgumentParser()
    p.add_argument("work", type=Path)
    p.add_argument("--preset", choices=PROMPTS["layers"], default="human")
    check(**vars(p.parse_args()))
