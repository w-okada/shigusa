"""Deterministic full-canvas layer to cpu-avatar v1 conversion."""

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, maximum_filter, minimum_filter

from . import head, turns
from .check import full_body_canvas, read, separate_brows
from .collar import fit_collar

WIDTH, HEIGHT, PAD, SOLID = 960, 1280, 8, 24
# source, role, grid, depth, optional sway
FACE = [
    ("nose", "nose", (2, 2), 1, None),
    ("eye_white", "eye_white", (8, 4), 0.45, None),
    ("iris", "iris", (6, 6), 0.45, None),
    ("eye_line", "eye_line", (8, 4), 0.5, None),
    ("eye_closed", "eye_closed", (8, 4), 0.5, None),
    ("mouth_open", "mouth_open", (8, 6), 0.55, None),
    ("mouth_closed", "mouth_closed", (8, 4), 0.55, None),
    ("brows", "brow", (8, 2), 0.6, None),
]
ARM = ("arms", "arm", (10, 14), None, None)
HUMAN = [
    ("hair_back", "hair_back", (16, 14), -0.8, ("back", 0.06, "down")),
    ARM,
    ("neck", "neck", (8, 8), None, None),
    ("torso", "torso", (14, 12), None, None),
    ("ears", "ear", (4, 4), -0.15, None),
    ("face", "head", (14, 14), 0, None),
    *FACE,
    ("hair_side", "hair_side", (10, 14), 0.2, ("side", 0.07, "down")),
    ("hair_front", "hair_front", (14, 12), 0.7, ("front", 0.025, "down")),
]
CREATURE = [
    ("body", "torso", (14, 14), None, None),
    ARM,
    ("ears", "ear", (6, 6), 0, ("extra", 0.02, "up")),
    ("head", "head", (14, 14), 0, None),
    *FACE,
]
SPLIT = {
    "arm",
    "ear",
    "eye_white",
    "iris",
    "eye_line",
    "eye_closed",
    "brow",
    "hair_side",
}


def box(img):
    mask = img[:, :, 3] >= SOLID
    y = np.flatnonzero(mask.any(axis=1))
    if not len(y):
        return None
    x = np.flatnonzero(mask.any(axis=0))
    return tuple(map(int, (x[0], y[0], x[-1] + 1, y[-1] + 1)))


def center(b):
    x, y, r, d = b
    return [(x + r) / 2, (y + d) / 2]


def place(img, scale, ox, oy):
    h, w = img.shape[:2]
    size = round(w * scale), round(h * scale)
    rgba = img.astype(np.float32) / 255
    rgba[:, :, :3] *= rgba[:, :, 3:]
    reduced = np.stack(
        [
            np.asarray(Image.fromarray(ch).resize(size, Image.Resampling.LANCZOS))
            for ch in rgba.transpose(2, 0, 1)
        ],
        axis=2,
    ).clip(0, 1)
    alpha = reduced[:, :, 3:]
    rgb = reduced[:, :, :3]
    np.divide(rgb, alpha, out=rgb, where=alpha > 0.0001)
    rgb[alpha[:, :, 0] <= 0.0001] = 0
    result = Image.new("RGBA", (WIDTH, HEIGHT))
    result.paste(
        Image.fromarray(np.rint(reduced.clip(0, 1) * 255).astype("uint8")), (ox, oy)
    )
    return np.array(result)


def cut_chin(face, cx, mouth, eye):
    x0, _, x1, y1 = box(face)
    if y1 - mouth <= mouth - eye:
        return y1
    top = int(mouth + 0.04 * (y1 - mouth))
    c = round(cx)
    if not x0 <= c < x1 or top >= y1:
        raise ValueError("Invalid face landmarks")
    lum = face[:, :, :3] @ np.array([0.299, 0.587, 0.114])
    chin = top + int(lum[top : top + max(1, (y1 - top) // 2), c].argmin())
    line = {c: chin}
    for step, end in [(1, x1), (-1, x0 - 1)]:
        row = chin
        for x in range(c + step, end, step):
            lo, hi = max(top, row - 4), min(y1, row + 3)
            if hi - lo < 2 or np.any(face[lo:hi, x, 3] < SOLID):
                break
            row = lo + int(lum[lo:hi, x].argmin())
            if lum[row, x] > 150:
                break
            line[x] = row
    left, right = min(line), max(line)
    n = min(16, right - left)
    for start, end, step in [(left, x0 - 1, -1), (right, x1, 1)]:
        slope = (line[start] - line[start - step * n]) / (step * n) if n else 0
        for x in range(start + step, end, step):
            line[x] = line[start] + slope * (x - start)
    for x, j in line.items():
        face[:, x, 3] = np.rint(
            face[:, x, 3] * np.clip(j + 2 - np.arange(len(face)), 0, 1)
        )
    return chin


def shoulders(body, arms):
    _, top, _, bottom = box(arms)
    h = bottom - top
    mask = np.maximum(body[:, :, 3], arms[:, :, 3]) >= 128
    fill = minimum_filter(maximum_filter(mask, 67), 67) & ~mask
    fill[:top] = False
    fill[top + round(0.45 * h) :] = False
    upper = arms[top : top + h // 3]
    colors = upper[upper[:, :, 3] >= 250, :3]
    if len(colors):
        body[fill] = [*np.rint(np.median(colors, axis=0)), 255]
    return gaussian_filter(
        minimum_filter(body[:, :, 3] >= 200, 21).astype(np.float32), 4
    )


def anchor(role, side, img, b, human, cx, chin, f):
    x, y, r, d = b
    w, h = r - x, d - y
    if role == "arm":
        cols = np.flatnonzero(
            (img[y : y + max(4, h // (12 if human else 8)), :, 3] >= SOLID).any(axis=0)
        )
        ax = float(cols.mean()) if human else int(cols[-1 if side == "left" else 0])
        return [ax, y + h * (0.08 if human else 0.1)]
    if role == "hair_back":
        return [cx, chin - 0.3 * f]
    if role == "hair_side":
        return [x + w * (0.72 if side == "left" else 0.28), y + h * 0.1]
    if role == "hair_front":
        return [cx, y + h * 0.3]
    if role == "ear" and not human:
        return [(x + r) / 2, y + 0.75 * h]


def split_sleeves(torso, seams, cx):
    """Split a single drawing at two seams, with an underlap for sampling."""
    left, right = seams
    if not PAD < left < cx - PAD < cx + PAD < right < torso.shape[1] - PAD:
        raise ValueError("Sleeve seams must be on either side of the center")
    sleeves = torso.copy()
    sleeves[:, left + PAD : right - PAD] = 0
    if not box(sleeves[:, :left]) or not box(sleeves[:, right:]):
        raise ValueError("Both sleeves must contain artwork")
    torso[:, :left] = 0
    torso[:, right:] = 0
    return sleeves


def head_reference(work):
    """Rebuild the same visible frontal features used by the portrait renderer."""
    layers = {}
    for key in (*head.LAYERS, "hair_back"):
        path = work / "parts" / f"{key}.png"
        if path.is_file() and box(image := read(path)):
            layers[key] = image
    if not {"face", "eye_white", "mouth_closed"} <= layers.keys():
        raise head.InvalidHead("missing frontal face, eyes or mouth")
    separate_brows(layers)
    cx, eye = center(box(layers["eye_white"]))
    mouth = center(box(layers["mouth_closed"]))[1]
    chin = cut_chin(layers["face"], cx, mouth, eye)
    left, _, right, _ = box(layers["face"])
    top = min(box(layer)[1] for layer in layers.values())
    return head.Front(layers, cx, eye, chin, right - left, top)


def convert(
    work,
    to,
    preset="human",
    name=None,
    mouth_open_scale=None,
    jaw_drop=None,
    neck_offset=0,
    collar=None,
    sleeve_seams=None,
    painted=False,
):
    human = preset == "human"
    mapping = HUMAN if human else CREATURE
    layers = {}
    for key, *_ in mapping:
        p = work / "parts" / f"{key}.png"
        if p.exists() and box(img := read(p)):
            layers[key] = img
    required = {"face", "eye_white"} if human else {"head", "body", "iris"}
    if missing := required - layers.keys():
        raise ValueError(f"Missing layers: {sorted(missing)}")
    if len({v.shape for v in layers.values()}) != 1:
        raise ValueError("Layer size mismatch")
    # Clean before scaling and cropping so the closed eye's pivot follows
    # the lid, even when converting directly without a prior check.
    separate_brows(layers)
    height, width = next(iter(layers.values())).shape[:2]
    full_body = human and full_body_canvas(width, height)
    if painted and (not full_body or "torso" not in layers):
        raise ValueError("45-degree layers require a full-body human with a torso")
    if not full_body:
        width, height = WIDTH, HEIGHT
    eyes = box(layers.get("eye_white", layers.get("iris")))
    cx, eye = center(eyes)
    if human:
        face = layers["face"]
        mouth = layers.get("mouth_closed", layers.get("mouth_open"))
        my = (
            center(box(mouth))[1]
            if mouth is not None
            else eyes[3] + 0.3 * (box(face)[3] - eyes[3])
        )
        base = cut_chin(face, cx, my, eye)
        x, _, r, _ = box(face)
        if full_body:
            # Keep the original coordinates and texture detail down to the feet.
            f = r - x
            scale, ox, oy = 1, 0, 0
        else:
            f = 240
            scale = f / (r - x)
            target = 440
    else:
        x, _, r, _ = box(layers["head"])
        left, top, right, bottom = zip(*(box(i) for i in layers.values()))
        base = min(top)
        scale = min(
            280 / (r - x),
            HEIGHT * 0.84 / (max(bottom) - base),
            WIDTH * 0.94 / (2 * max(cx - min(left), max(right) - cx)),
        )
        target = 80
    if not full_body:
        ox, oy = round(width / 2 - cx * scale), round(target - base * scale)
        cx = cx * scale + ox
        for k in list(layers):
            layers[k] = place(
                layers[k], scale, ox, oy + (neck_offset if k == "neck" else 0)
            )
            if not box(layers[k]):
                del layers[k]
    elif neck_offset and "neck" in layers:
        shifted = Image.new("RGBA", (width, height))
        shifted.paste(Image.fromarray(layers["neck"]), (0, neck_offset))
        layers["neck"] = np.array(shifted)
        if not box(layers["neck"]):
            del layers["neck"]
    if required - layers.keys():
        raise ValueError("Required layer outside canvas")
    neck_seam = None
    if collar is not None:
        if not human or not {"neck", "torso"} <= layers.keys() or neck_offset:
            raise ValueError(
                "--collar requires a human neck and torso without --neck-offset"
            )
        profile = json.loads(collar.read_text())
        neck_seam = profile.get("seamY")
        layers["neck"], layers["collar_back"] = fit_collar(
            layers["neck"], layers["torso"], profile
        )
        mapping = list(mapping)
        neck_index = next(i for i, entry in enumerate(mapping) if entry[0] == "neck")
        mapping.insert(neck_index, ("collar_back", "body_extra", (8, 8), None, None))
    if sleeve_seams is not None:
        if not human or "torso" not in layers:
            raise ValueError("--sleeve-seams requires a human torso")
        layers["arms"] = split_sleeves(layers["torso"], sleeve_seams, cx)
    boxes = {k: box(v) for k, v in layers.items()}
    eye = center(boxes.get("eye_white", boxes.get("iris")))[1]
    if human:
        chin = base * scale + oy
        hh = chin - min(
            [boxes[k][1] for k in ("hair_back", "hair_front") if k in boxes]
            or [boxes["face"][1]]
        )
        neck = chin + 0.11 * hh
        if "torso" in layers:
            mask = (
                layers["torso"][:, round(cx - 0.2 * f) : round(cx + 0.2 * f), 3]
                >= SOLID
            )
            if mask.any():
                neck = float(np.median(mask.argmax(axis=0)[mask.any(axis=0)]))
        neck = max(chin + 0.07 * f, min(neck, chin + 0.3 * hh))
        default_mouth = my * scale + oy
    else:
        x, _, r, chin = boxes["head"]
        f = r - x
        neck = chin + 0.05 * f
        default_mouth = chin - 0.15 * f
        if "arms" in layers:
            inside = shoulders(layers["body"], layers["arms"])
    mouth = boxes.get("mouth_closed", boxes.get("mouth_open"))
    marks = {
        "faceWidth": f,
        "headCenter": [cx, eye + 0.10 * f],
        "headPivot": [cx, chin - 0.04 * f],
        "bodyPivot": [cx, neck],
        "chin": [cx, chin],
        "mouth": center(mouth) if mouth else [cx, default_mouth],
    }
    (to / "parts").mkdir(parents=True, exist_ok=True)
    preview = Image.new("RGBA", (width, height))
    parts = []
    ids = set()
    top, bottom = height, 0
    for key, role, (cols, rows), depth, sway in mapping:
        if key not in layers:
            continue
        if full_body and role == "torso":
            rows = 32
        if key == "hair_side" and boxes[key][3] < chin:
            sway = None
        for side in ["left", "right"] if role in SPLIT else [None]:
            img = layers[key].copy()
            if side:
                split = int(np.ceil(cx))
                if side == "left":
                    img[:, split:] = 0
                else:
                    img[:, :split] = 0
            if not (b := box(img)):
                continue
            if role == "arm" and not human:
                t = np.clip(
                    (np.arange(HEIGHT)[:, None] - b[1]) / ((b[3] - b[1]) * 0.45), 0, 1
                )
                img[:, :, 3] = np.rint(
                    img[:, :, 3] * (1 - inside * (1 - t * t * (3 - 2 * t)))
                )
                if not (b := box(img)):
                    continue
            x, y, r, d = b
            top, bottom = min(top, y), max(bottom, d)
            x, y, r, d = (
                max(0, x - PAD),
                max(0, y - PAD),
                min(width, r + PAD),
                min(height, d + PAD),
            )
            pid = "collar_back" if key == "collar_back" else role
            if side:
                pid += "_" + side
            part = {
                "id": pid,
                "image": f"parts/{pid}.png",
                "rect": {"x": x, "y": y, "w": r - x, "h": d - y},
                "mesh": {"cols": cols, "rows": rows},
                "role": role,
            }
            if side:
                part["side"] = side
            if depth is not None:
                part["depth"] = depth
            if sway:
                part["sway"] = {
                    "channel": sway[0],
                    "amount": sway[1],
                    "direction": sway[2],
                }
            if point := anchor(role, side, img, b, human, cx, chin, f):
                part["anchor"] = point
            if role == "neck" and neck_seam is not None:
                if not isinstance(neck_seam, (int, float)) or not y < neck_seam < d:
                    raise ValueError("seamY must be inside the fitted neck")
                part["seamY"] = neck_seam
            if role == "arm" and sleeve_seams is not None:
                part["seamX"] = sleeve_seams[0 if side == "left" else 1]
            if role == "iris" and f"eye_white_{side}" in ids:
                part["clip"] = f"eye_white_{side}"
            ids.add(pid)
            parts.append(part)
            patch = Image.fromarray(img[y:d, x:r])
            patch.save(to / part["image"])
            if painted and key == "torso":
                source = read(work / "parts" / f"{key}.png")
                for side in ("left", "right"):
                    filename = f"turn_{key}_{side}.png"
                    turned = read(work / "parts" / filename)
                    if errors := turns.defects(turned, source):
                        raise ValueError(f"{filename}: {errors}")
                    fitted = turns.register(img[y:d, x:r], turned)
                    fitted.save(to / "parts" / filename)
            if role not in ("eye_closed", "mouth_open"):
                preview.alpha_composite(patch, (x, y))
    avatar = {
        "format": "cpu-avatar",
        "version": 1,
        "name": name or to.name,
        "canvas": {"width": width, "height": height},
        "landmarks": marks,
        "content": {"top": top, "bottom": bottom, "cut": human and not full_body},
        "parts": parts,
    }
    tuning = {
        k: v
        for k, v in [("mouthOpenScale", mouth_open_scale), ("jawDrop", jaw_drop)]
        if v is not None
    }
    if full_body and neck + 3 * f < bottom:
        # Let torso motion taper off below the hip (2.5 face widths from neck).
        tuning["fixedFromY"] = neck + 3 * f
    if painted:
        # Calibrate against the final projection, including any fitted layers.
        front = head.Front(layers, cx, eye, chin, f, top)
        calibration, sheet = head.fit(front, read(work / "parts/turn_head.png"))
        sheet.save(to / "parts/turn_head.png")
        avatar["portraitRig"] = "keyed-v1"
        avatar["headTurn"] = calibration
    if tuning:
        avatar["tuning"] = tuning
    preview.save(to / "preview.png")
    (to / "avatar.json").write_text(
        json.dumps(avatar, indent=2, ensure_ascii=False, allow_nan=False)
    )
    return avatar


def main():
    p = argparse.ArgumentParser()
    p.add_argument("work", type=Path)
    p.add_argument("--to", type=Path, required=True)
    p.add_argument("--preset", choices=["human", "creature"], default="human")
    p.add_argument("--name")
    p.add_argument(
        "--painted",
        action="store_true",
        help="Use the two-view head sheet and both 45-degree torso layers",
    )
    p.add_argument(
        "--sleeve-seams",
        type=int,
        nargs=2,
        metavar=("LEFT", "RIGHT"),
        help="Split duplicate sleeves from the placed torso at these canvas x coordinates",
    )
    p.add_argument("--collar", type=Path, help="Optional collar fitting profile (JSON)")
    p.add_argument(
        "--neck-offset",
        type=int,
        default=0,
        help="Vertical neck correction in canvas pixels",
    )
    p.add_argument("--jaw-drop", type=float)
    p.add_argument("--mouth-open-scale", type=float)
    convert(**vars(p.parse_args()))
