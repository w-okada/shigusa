"""Painted three-quarter layers registered to a character's own frontal mesh."""

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

TURNS = {
    "turn_head": ("head", None),
    "turn_torso_left": ("torso", "left"),
    "turn_torso_right": ("torso", "right"),
}


def bounds(image):
    return (
        Image.fromarray(image[:, :, 3]).point(lambda a: 255 if a >= 64 else 0).getbbox()
    )


def defects(image, front):
    if image.shape != front.shape:
        return ["size"]
    a, b = bounds(image), bounds(front)
    if not a or not b:
        return ["empty"]
    w, h = a[2] - a[0], a[3] - a[1]
    if not (0.5 <= w / (b[2] - b[0]) <= 1.4 and 0.85 <= h / (b[3] - b[1]) <= 1.15):
        return ["layer extent"]
    area = np.count_nonzero(image[:, :, 3] >= 128)
    if not 0.45 <= area / max(1, np.count_nonzero(front[:, :, 3] >= 128)) <= 1.5:
        return ["layer coverage"]
    # RGB noise in fully transparent pixels is not a new view.
    if np.array_equal(image[:, :, 3], front[:, :, 3]):
        visible = front[:, :, 3] >= 64
        if np.array_equal(image[visible], front[visible]):
            return ["unchanged"]
    return []


def spans(row, legs):
    xs = np.flatnonzero(row >= 64)
    if not xs.size:
        return []
    # Register each shoe to its own walking mesh when both are visible.
    if legs and xs.size > 1:
        i = np.diff(xs).argmax()
        if xs[i + 1] - xs[i] > 2 and 0.1 < (i + 1) / len(xs) < 0.9:
            return [(xs[0], xs[i]), (xs[i + 1], xs[-1])]
    return [(xs[0], xs[-1])]


def leg_start(alpha):
    """Find the sustained gap between the legs, ignoring collars and skirt slits."""
    h, w = alpha.shape
    # Start above the shoes. When the feet touch, limit the new artwork
    # to the bottom of the layer instead of guessing the length of a dress.
    start = min(h - 1, round(0.82 * h))
    for j in range(start, round(0.35 * h), -1):
        parts = spans(alpha[j], True)
        if len(parts) != 2:
            break
        left, right = parts[0][1], parts[1][0]
        if right - left < 0.015 * w or abs((left + right) / 2 - w / 2) > 0.18 * w:
            break
        start = j
    return start


def fit_garment(front, side, split):
    """Keep one set of seams on the rotating chest, then fade into the legs."""
    h, w = front.shape[:2]
    fade = max(1, round(0.06 * h))
    end = min(h, split + fade)
    base = front[:end, :, :3].astype(np.float32)
    paint = side[:end, :, :3]
    delta = paint - base
    # The mesh already moves the collar, lapels and buttons. Transfer only
    # broad shading from similar fabric, rejecting displaced edges and the
    # open armholes that can appear in the isolated side artwork.
    weight = np.exp(-np.mean(delta**2, axis=2) / 700)
    weight[front[:end, :, 3] < 200] = 0
    sigma = max(1, w / 60)
    shade = gaussian_filter(delta * weight[:, :, None], (sigma, sigma, 0))
    shade /= np.maximum(0.25, gaussian_filter(weight, sigma))[:, :, None]
    t = np.clip((np.arange(end, dtype=np.float32) - split) / fade, 0, 1)
    t = (t * t * (3 - 2 * t))[:, None, None]
    fitted = (base + shade) * (1 - t) + paint * t
    np.copyto(
        paint,
        np.rint(fitted.clip(0, 255)).astype(np.uint8),
        where=front[:end, :, 3:] >= 64,
    )


def register(front, turned):
    """Map the paint to frontal UVs. The renderer supplies the 45° silhouette.

    The original alpha keeps the neck seam and spaces between the legs
    consistent with the fitted mesh.
    """
    x, y, r, d = bounds(front)
    art = Image.fromarray(turned).crop(bounds(turned))
    art = np.asarray(art.resize((r - x, d - y), Image.Resampling.LANCZOS))
    result = front.copy()
    split = leg_start(front[y:d, x:r, 3])
    for j, row in enumerate(art):
        target = result[y + j, x:r]
        legs = j >= split
        dst = spans(target[:, 3], legs)
        src = spans(row[:, 3], legs)
        if not dst or not src:
            continue
        if len(dst) != len(src):
            dst = [(dst[0][0], dst[-1][1])]
            src = [(src[0][0], src[-1][1])]
        for (lo, hi), (u, v) in zip(dst, src):
            indices = np.rint(np.linspace(u, v, hi - lo + 1)).astype(int)
            pixels = row[indices]
            valid = pixels[:, 3] >= 64
            target[lo : hi + 1, :3][valid] = pixels[valid, :3]
    fit_garment(front[y:d, x:r], result[y:d, x:r], split)
    return Image.fromarray(result)
