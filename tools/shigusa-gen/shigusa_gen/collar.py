"""Optional fitting of a neck between the front and back of a shirt collar."""

import numpy as np
from scipy.ndimage import map_coordinates


def fit_collar(neck, torso, profile):
    """Split a filled-in shirt opening using guides in placed canvas coordinates."""
    rows, left, right = np.asarray(profile["opening"], dtype=float).T
    dst, src = np.asarray(profile["neckY"], dtype=float).T
    x0, x1 = profile["neckBounds"]
    height, width = neck.shape[:2]
    if (
        len(rows) < 2
        or len(dst) < 2
        or not np.isfinite([*rows, *left, *right, *dst, *src]).all()
        or not 0 <= rows[0] < rows[-1] < height
        or not 0 <= src[0] < src[-1] < height
        or np.any(left < 0)
        or np.any(right > width)
        or np.any(np.diff(rows) <= 0)
        or np.any(left > right)
        or np.any(np.diff(dst) <= 0)
        or np.any(np.diff(src) <= 0)
        or not isinstance(x0, int)
        or not isinstance(x1, int)
        or not 0 <= x0 < x1 <= width
        or not 0 <= dst[0] < dst[-1] <= height
    ):
        raise ValueError("Invalid collar guides")

    # Remap just the neck, keeping the chest detail aligned with the shirt.
    y = np.arange(int(dst[0]), int(dst[-1]))
    x = np.arange(x0, x1)
    coords = np.broadcast_arrays(np.interp(y, dst, src)[:, None], x[None, :])
    fitted = np.zeros_like(neck)
    for channel in range(4):
        fitted[y, x0:x1, channel] = map_coordinates(
            neck[:, :, channel], coords, order=1
        )

    # Keep a copy behind the neck so its side edges can move inside the opening.
    back = np.zeros_like(torso)
    start, stop = int(rows[0]), int(rows[-1]) + 1
    y = np.arange(start, stop)
    x = np.arange(torso.shape[1]) + 0.5
    coverage = np.minimum(
        x - np.interp(y, rows, left)[:, None], np.interp(y, rows, right)[:, None] - x
    )
    inside = np.clip(0.5 + coverage, 0, 1)
    section = torso[start:stop]
    back[start:stop] = section
    back[start:stop, :, 3][inside == 0] = 0
    section[:, :, 3] = np.rint(section[:, :, 3] * (1 - inside))
    if not np.any(fitted[:, :, 3] >= 24) or not np.any(back[:, :, 3] >= 24):
        raise ValueError("Collar guides do not intersect the neck and torso")
    return fitted, back
