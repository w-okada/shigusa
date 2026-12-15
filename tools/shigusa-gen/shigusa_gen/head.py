"""Fit a two-view head painting to the keyed-v1 portrait, entirely offline."""

import io
from dataclasses import dataclass

import numpy as np
from PIL import Image
from scipy.ndimage import uniform_filter
from scipy.signal import correlate
from scipy.spatial import Delaunay

# Only the layers rendered by portrait/keyed.rs::front. The original rear
# hair, articulated ears and neck stay attached to the animated body.
LAYERS = (
    "ears",
    "face",
    "nose",
    "eye_white",
    "iris",
    "eye_line",
    "mouth_closed",
    "brows",
    "hair_side",
    "hair_front",
)
W, H = 768, 1024


class InvalidHead(ValueError):
    """A new painting is needed. Never publish a partial rig."""


def rect(image):
    return (
        Image.fromarray(image[..., 3]).point(lambda a: 255 if a >= 24 else 0).getbbox()
    )


def mid(bounds):
    x, y, r, b = bounds
    return np.array([(x + r) / 2, (y + b) / 2])


def halves(image, cx):
    split = int(np.ceil(cx))
    left, right = rect(image[:, :split]), rect(image[:, split:])
    if not left or not right:
        raise InvalidHead("missing paired feature")
    x, y, r, b = right
    return left, (x + split, y, r + split, b)


def compose(layers, keys):
    image = Image.new("RGBA", layers["face"].shape[:2][::-1])
    for key in keys:
        if key in layers:
            image.alpha_composite(Image.fromarray(layers[key]))
    return image


def gray(image):
    # Transparent areas have no useful RGB data.
    matte = Image.new("RGB", image.size, "#f6e4d6")
    matte.paste(image, mask=image.getchannel("A"))
    return np.asarray(matte.convert("L"), dtype=np.float32)


class Front:
    def __init__(self, layers, cx, eye, chin, width, top):
        # Match View::portrait().projection at the renderer's 768x920 reference.
        y0 = np.clip(top, eye - 1.4 * width, eye - 0.75 * width) - 0.16 * width
        y1 = chin + 2.15 * width
        scale = min(920 / (y1 - y0), W / (2.45 * width))
        offset = np.array([384.0, 460.0]) - scale * np.array([cx, (y0 + y1) / 2])
        if not eye < chin or "mouth_closed" not in layers:
            raise InvalidHead("missing frontal mouth or chin")
        self.width = width * scale
        self.chin = chin * scale + offset[1]
        self.eye = eye * scale + offset[1]
        self.centers = []
        self.radii = []
        self.templates = []
        # Use the unobscured eyes for matching, including their ink and iris.
        bare = compose(
            layers, ("face", "nose", "eye_white", "iris", "eye_line", "mouth_closed")
        )
        eyes = halves(layers["eye_white"], cx)
        lines = halves(layers["eye_line"], cx) if "eye_line" in layers else eyes
        for white, line in zip(eyes, lines):
            l, t, r, b = white
            x, y, u, v = line
            self.add(bare, (min(l, x), min(t, y), max(r, u), max(b, v)), scale, offset)
        self.add(bare, rect(layers["mouth_closed"]), scale, offset)
        if "nose" in layers:
            self.add(bare, rect(layers["nose"]), scale, offset)
        keys = list(LAYERS)
        if "ears" in layers:
            try:
                ears = halves(layers["ears"], cx)
            except InvalidHead:
                ears = []
            if ears and all(
                b < eye - 0.02 * width and b - t > 0.2 * width for _, t, _, b in ears
            ):
                keys.remove("ears")
        front = compose(layers, keys)
        self.exposed_ears = False
        if "ears" in keys and "ears" in layers:
            # Look for ear pixels not covered by the face or side hair.
            cover = compose(layers, keys[1:])
            visible = (layers["ears"][:, :, 3] >= 128) & (
                np.asarray(cover)[:, :, 3] < 128
            )
            self.exposed_ears = bool(visible.sum() > 0.005 * width**2)
        l, t, r, b = rect(np.asarray(front))
        self.crown = t * scale + offset[1]
        self.image = front.crop((l, t, r, b))
        self.silhouette = np.asarray(self.image)[:, :, 3] >= 64
        self.origin = np.array([l, t]) * scale + offset
        self.scale = scale
        self.face = layers["face"][:, :, 3] >= 64
        self.offset = offset

    def add(self, image, bounds, scale, offset):
        l, t, r, b = bounds
        self.centers.append(mid(bounds) * scale + offset)
        self.radii.append(np.array([r - l, b - t]) * scale / 2)
        pad = max(2, round(5 / scale))
        self.templates.append(image.crop((l - pad, t - pad, r + pad, b + pad)))

    def save_reference(self, path):
        # An unchanged source must not invalidate cached attempts on resume.
        out = io.BytesIO()
        self.image.save(out, format="PNG")
        data = out.getvalue()
        if not path.exists() or path.read_bytes() != data:
            path.write_bytes(data)


@dataclass
class Panel:
    image: Image.Image
    chin: np.ndarray
    scale: float


def panel(image, front):
    box = rect(np.asarray(image))
    if not box:
        raise InvalidHead("missing view")
    image = image.crop(box)
    w, h = image.size
    if min(w, h) < 96 or not 0.38 < w / h < 1.55:
        raise InvalidHead("head size")
    mask = np.asarray(image)[:, :, 3] >= 100
    # A cutout has air under the jaw, even when two long locks frame it.
    bottom = np.where(mask.any(axis=0), h - np.argmax(mask[::-1], axis=0), 0)
    middle = bottom[round(w * 0.40) : round(w * 0.60)]
    level = np.median(middle)
    xs = np.arange(w)
    candidates = (abs(xs - w / 2) < w * 0.235) & (abs(bottom - level) < w * 0.094)
    if not candidates.any() or level < h * 0.40 or level < w * 0.65:
        raise InvalidHead("missing chin")
    y = max(bottom[candidates])
    x = np.median(xs[candidates & (bottom >= y - max(1, w * 0.005))])
    # A straight, full-width baseline is a cropped bust, not a jaw.
    if mask[int(0.99 * y)].mean() > 0.94:
        raise InvalidHead("head includes shoulders")
    if (
        abs(x - w / 2) > w * 0.22
        or (mask[round(0.2 * y) : round(0.8 * y), w // 2]).mean() < 0.9
    ):
        raise InvalidHead("fragmented head")
    scale = (front.chin - front.crown) / y
    if not 0.90 < w * scale / front.width < 2.3:
        raise InvalidHead("head proportions")
    return Panel(image, np.array([x, float(y)]), scale)


def match(pixels, template, expected, radius, widths, scale):
    """Normalized local correlation, with a soft prior for foreshortening."""
    x, y = np.rint(expected).astype(int)
    rx, ry = np.maximum(np.rint(radius).astype(int), 2)
    best = (-np.inf, None, None)
    for width in widths:
        w, h = [
            max(5, round(length / 2) * 2 + 1)
            for length in (template.width * scale * width, template.height * scale)
        ]
        l, t = max(0, x - rx - w // 2), max(0, y - ry - h // 2)
        patch = pixels[t : y + ry + h // 2 + 1, l : x + rx + w // 2 + 1].astype(float)
        if patch.shape[0] < h or patch.shape[1] < w:
            continue
        ref = gray(template.resize((w, h), Image.Resampling.LANCZOS)).astype(float)
        ref -= ref.mean()
        norm = np.linalg.norm(ref)
        if norm < 1:
            continue
        moments = uniform_filter(patch**2, (h, w)) - uniform_filter(patch, (h, w)) ** 2
        var = moments[h // 2 : -(h // 2), w // 2 : -(w // 2)]
        scores = correlate(patch, ref, mode="valid", method="fft") / (
            norm * np.sqrt(w * h * np.maximum(var, 4))
        )
        j, i = np.indices(scores.shape)
        dx, dy = i + l + w // 2 - x, j + t + h // 2 - y
        scores -= 0.09 * ((dx / rx) ** 2 + (dy / ry) ** 2)
        index = np.unravel_index(np.argmax(scores), scores.shape)
        score = scores[index]
        if score > best[0]:
            best = score, np.array([x + dx[index], y + dy[index]]), width
    if best[1] is None:
        raise InvalidHead("no identifiable facial features")
    return best


def locate(view, front, direction):
    """Find the eye pair, mouth and nose independently in each half."""
    # Search in portrait units, independent of the Gemini output resolution.
    k = view.scale
    gray_view = gray(view.image.resize(tuple(round(i * k) for i in view.image.size)))
    chin = view.chin * k
    f = front.width
    centers, radii = [], []
    for i, (point, template) in enumerate(zip(front.centers, front.templates)):
        eye = i < 2
        far = eye and (i == 1) == (direction == 1)
        guess = chin + [0.8 * (point[0] - 384), point[1] - front.chin]
        if eye:
            guess[0] += direction * (0.035 if far else 0.015) * f
            widths = (0.50, 0.64, 0.78) if far else (0.82, 0.96, 1.1)
            radius = np.array([0.16, 0.145]) * f
        else:
            guess[0] += direction * (0.03 if i == 2 else 0.10) * f
            widths = (0.64, 0.78, 0.91)
            radius = np.array([0.135, 0.095]) * f
            guess[1] += (
                np.mean(centers, axis=0)[1] - (chin[1] + front.eye - front.chin)
            ) * 0.5
        score, center, width = match(
            gray_view, template, guess, radius, widths, front.scale
        )
        if score < (0.19 if eye else 0.12):
            if eye or i == 2:
                raise InvalidHead("eye match" if eye else "mouth match")
            # Some styles only use a tiny dot to indicate the nose.
            center, width = guess, 0.78
        if i == 2:
            # Fit the ends of the closed lip line, not just its strongest corner.
            x, y = np.rint(center).astype(int)
            rx, ry = np.rint(front.radii[i] + [0.048 * f, 0.018 * f]).astype(int)
            patch = gray_view[max(0, y - ry) : y + ry, max(0, x - rx) : x + rx]
            if not patch.size:
                raise InvalidHead("mouth out of range")
            ink = np.median(patch) - patch
            # Exclude the jaw and the shadow just outside the skin.
            visible = np.asarray(
                view.image.getchannel("A").resize(gray_view.shape[::-1])
            )
            skin_l, skin_r = span(visible > 128, y, chin[0])
            columns = np.arange(patch.shape[1]) + max(0, x - rx)
            stroke = ink.max(axis=0) > max(24.0, 0.28 * ink.max())
            xs = np.flatnonzero(
                stroke & (columns > skin_l + 0.043 * f) & (columns < skin_r - 0.043 * f)
            )
            if (
                xs.size
                and 0.55 * front.radii[i][0] < np.ptp(xs) < 2.15 * front.radii[i][0]
            ):
                center = np.array([max(0, x - rx) + (xs[0] + xs[-1] + 1) / 2, y])
                width = np.clip((np.ptp(xs) + 1) / (2 * front.radii[i][0]), 0.57, 0.88)
            width = min(
                width,
                (min(center[0] - skin_l, skin_r - center[0]) - 0.04 * f)
                / front.radii[i][0],
            )
            if width < 0.39:
                raise InvalidHead("mouth outside jaw")
        if eye:
            width = np.clip(width, 0.59, 0.71) if far else np.clip(width, 0.90, 1.04)
        centers.append(center)
        radii.append(front.radii[i] * [width, 1.0])
    l, r, m = centers[:3]
    if not (
        0.22 * f < r[0] - l[0] < 0.6 * f
        and abs(l[1] - r[1]) < 0.081 * f
        and l[0] < m[0] < r[0]
        and max(l[1], r[1]) < m[1] < chin[1]
    ):
        raise InvalidHead("inconsistent facial features")
    if direction * ((l[0] + r[0]) / 2 - gray_view.shape[1] / 2) < 0.045 * f:
        raise InvalidHead("wrong facing direction")
    return np.array(centers), np.array(radii)


def panels(sheet, front):
    h, w = sheet.shape[:2]
    if not w or not h or not 1.4 < w / h < 1.61 or np.mean(sheet[:, :, 3] < 24) < 0.1:
        raise InvalidHead("expected a transparent 3:2 head sheet")
    if (sheet[:, w // 2, 3] >= 100).mean() > 0.02:
        raise InvalidHead("overlapping heads")
    views = [
        panel(Image.fromarray(side), front) for side in np.array_split(sheet, 2, axis=1)
    ]
    if not 0.76 < views[0].scale / views[1].scale < 1.32:
        raise InvalidHead("inconsistent head sizes")
    return views


def span(mask, y, center=None):
    row = mask[round(np.clip(y, 0, len(mask) - 1))]
    if center is None:
        xs = np.flatnonzero(row)
        if xs.size:
            return np.array([xs[0], xs[-1] + 1])
    else:
        x = round(center)
        if 0 <= x < len(row) and row[x]:
            l = np.flatnonzero(~row[:x])
            r = np.flatnonzero(~row[x:])
            return np.array(
                [l[-1] + 1 if l.size else 0, x + r[0] if r.size else len(row)]
            )
    raise InvalidHead("missing head outline")


def lock(sign, alpha, row, middle):
    xs = np.flatnonzero(alpha[min(round(row), len(alpha) - 1)])
    xs = xs[(xs - middle) * sign > 0]
    return np.median(xs) if xs.size else np.nan


def landmarks(front, view, direction, origin, scale):
    """Pairs in portrait and sheet pixels. Both views use identical front keys."""
    points = []
    primary = []

    def add(a, b, arc=0.0, *, required=False):
        primary.append(required)
        points.append([*a, *(origin + b / scale), arc])

    features, radii = locate(view, front, direction)
    k = view.scale
    f = front.width
    chin = view.chin * k
    mask = np.asarray(view.image)[:, :, 3] >= 64
    # Align the head, not the nose, with the rotating neck. Use the eye
    # midpoint and jaw to tolerate different margins and asymmetric hair.
    axis = 0.5 * (
        chin[0] - direction * 0.16 * f + features[:2, 0].mean() - direction * 0.195 * f
    )
    center = origin[0] + axis / scale
    add([384.0, front.chin], chin, 0.78, required=True)
    for i, (src, dst, r, dr) in enumerate(
        zip(front.centers, features, front.radii, radii)
    ):
        if i == 3 and r[0] > 0.065 * f and r[1] > 0.075 * f:
            # The front highlight sits on the ridge. Correlation of a broad
            # shaded nose follows the nostrils, behind that ridge in profile.
            dst = dst + [direction * 0.048 * f, 0]
        add(src, dst, 1.0, required=True)
        for sign in [-1, 1]:
            if i < 3:
                add(src + [sign * r[0], 0], dst + [sign * dr[0], 0], 0.93)
            if i < 2:
                add(src + [0, sign * r[1]], dst + [0, sign * dr[1]], 0.94)
                add(
                    src + [sign * r[0] * 0.52, -r[1] * 0.68],
                    dst + [sign * dr[0] * 0.52, -dr[1] * 0.68],
                    0.94,
                )
        if i < 2:
            add(src - [0, r[1] + 0.095 * f], dst - [0, dr[1] + 0.095 * f], 0.85)
        if i == 3:
            # Keep the nose bridge and the tip from sliding across one another.
            add(src - [0, r[1] * 0.80], dst - [direction * 0.06 * f, r[1] * 0.8], 1.0)
            add(src + [0, r[1] * 0.48], dst + [direction * 0.044 * f, r[1] * 0.48], 1.0)
            add(src + [0, r[1]], dst + [0, r[1]], 1.0)
    if len(features) == 3:
        add(
            [384.0, (front.eye + front.centers[2][1]) / 2],
            [
                features[2, 0] + direction * 0.055 * f,
                (features[0, 1] + features[2, 1]) / 2,
            ],
            1.0,
            required=True,
        )

    # Anchor the jaw before the hair. A lock overlapping the cheek must
    # not win over the cheek when two candidate triangles disagree.
    for t in (0.92, 0.82, 0.68, 0.5, 0.30):
        y = front.eye + t * (front.chin - front.eye)
        v = chin[1] - (1.0 - t) * (chin[1] - features[:2, 1].mean())
        a = (
            span(
                front.face,
                (y - front.offset[1]) / front.scale,
                (384 - front.offset[0]) / front.scale,
            )
            * front.scale
            + front.offset[0]
        )
        b = span(mask, v / k, chin[0] / k) * k
        for sign, (x, u) in zip([-1, 1], zip(a, b)):
            # A lock can touch the cheek. Do not drag the jaw to the
            # outside of the hair when no alpha gap separates them.
            ratio = 0.64 if sign == direction else 1.12
            prior = chin[0] + (x - 384) * ratio
            u = np.clip(u, prior - 0.068 * f, prior + 0.068 * f)
            if sign != direction and t < 0.6:
                u = prior - 0.032 * f * sign
            add([x, y], [u, v], 0.65)
            if 0.4 < t < 0.85:
                add([x + sign * 0.075 * f, y], [u + sign * 0.082 * f, v], 0.36)

    for t in (0.06, 0.20, 0.40, 0.62, 0.82):
        y = front.crown + t * (front.eye - front.crown)
        v = t * features[:2, 1].mean()
        a = (
            span(front.silhouette, (y - front.origin[1]) / front.scale) * front.scale
            + front.origin[0]
        )
        b = span(mask, v / k) * k
        for x, u in zip(a, b):
            add([x, y], [u, v])
        if t < 0.76:
            for frac in (0.25, 0.5, 0.75):
                add(
                    [a[0] + frac * (a[1] - a[0]), y],
                    [b[0] + frac * (b[1] - b[0]) + direction * f * 0.20 * t, v],
                    0.4,
                )

    # The far ear folds behind the cheek. Keep its outer border near the
    # silhouette rather than stretching the background all the way to it.
    for t in (1.0, 1.11, 1.20):
        y = front.crown + t * (front.eye - front.crown)
        v = t * features[:2, 1].mean()
        a = (
            span(front.silhouette, (y - front.origin[1]) / front.scale) * front.scale
            + front.origin[0]
        )
        b = span(mask, v / k) * k
        for sign, (x, u) in zip([-1, 1], zip(a, b)):
            if sign == direction:
                u += sign * 0.015 * f
            add([x, y], [u, v])

    # Follow trailing locks down to their tips when present in both images.
    for t in (0.15, 0.46, 0.78, 0.94):
        y = front.chin + t * (
            front.origin[1] + len(front.silhouette) * front.scale - front.chin
        )
        v = chin[1] + t * (view.image.height * k - chin[1])
        for sign in [-1, 1]:
            x = lock(
                sign,
                front.silhouette,
                (y - front.origin[1]) / front.scale,
                (384 - front.origin[0]) / front.scale,
            )
            u = lock(sign, mask, v / k, axis / k)
            if y - front.chin < 4 or v - chin[1] < 4:
                x = np.nan
            add([front.origin[0] + x * front.scale, y], [u * k, v])
    eyes = []
    for i in (0, 1):
        x, y = origin + features[i] / scale
        rx, ry = radii[i] / scale
        rx *= 1.15 if (i == 1) == (direction == 1) else 1.10
        ry *= 1.13
        eyes.append([x - rx, x + rx, y - ry, y + ry])
    return np.array(points), center, eyes, primary


def stable_mesh(rows, centers, scale, top, required):
    """Drop conflicting secondary anchors before the Rust mesh is built."""
    # Match Mark::pose and topology's half-turn Delaunay triangulation.
    # Keep borders and primary centres. Later rows are lower-priority details.
    rows = np.round(rows, 3)
    valid = (
        np.isfinite(rows).all(axis=1)
        & (rows >= 0).all(axis=1)
        & (rows <= [W, 920, W, H, 2 * W, H, 1]).all(axis=1)
        & (rows[:, 4] >= W)
    )
    required = np.asarray(required)
    if not valid[required].all():
        raise InvalidHead("facial landmarks out of range")
    required = required[valid]
    rows = rows[valid]
    ts = np.linspace(0.0, 1.0, 9)[:, None]
    for _ in range(len(rows)):
        bad = set()
        for i in range(2):
            x, y = rows[:, :2].T
            u, v = rows[:, 2 + 2 * i : 4 + 2 * i].T
            angle = ts * np.pi / 4
            dst = (u - centers[i]) * scale
            z = dst * np.sqrt(2) - (x - 386)
            linear = (1 - ts) * (x - 386) + ts * dst
            arc = (x - 386) * np.cos(angle) + z * np.sin(angle)
            pts = np.stack(
                [
                    linear + (arc - linear) * rows[:, 6],
                    (1 - ts) * y + ts * (top + scale * v),
                ],
                axis=-1,
            )
            triangles = Delaunay(pts[4]).simplices
            a, b, c = pts[:, triangles].transpose(2, 0, 1, 3)
            ab, ac = b - a, c - a
            area = ab[:, :, 0] * ac[:, :, 1] - ab[:, :, 1] * ac[:, :, 0]
            for face in triangles[area.min(axis=0) < 2.0]:
                choices = face[~required[face]]
                if not choices.size:
                    raise InvalidHead("folded facial landmarks")
                bad.add(max(choices))
        if not bad:
            return rows.tolist()
        required = np.delete(required, sorted(bad))
        rows = np.delete(rows, sorted(bad), axis=0)
    raise InvalidHead("unstable face mesh")


def fit(front, sheet):
    views = panels(sheet, front)
    scale = max(
        max(p.image.width * p.scale / (W - 32), p.image.height * p.scale / (H - 32))
        for p in views
    )
    top = front.crown - 16 * scale
    if not (0.1 <= scale <= 2 and abs(top) < 920):
        raise InvalidHead("head scale out of range")
    result = Image.new("RGBA", (W * 2, H))
    bounds, centers, points = [], [], []
    for i, view in enumerate(views):
        size = tuple(round(n * view.scale / scale) for n in view.image.size)
        origin = np.array([i * W + (W - size[0]) // 2, 16])
        result.paste(view.image.resize(size, Image.Resampling.LANCZOS), tuple(origin))
        p, center, eyes, primary = landmarks(front, view, 2 * i - 1, origin, scale)
        points.append(p)
        centers.append(center)
        for left, right, t, b in eyes:
            if not (
                left >= i * W
                and right <= (i + 1) * W
                and right - left >= 4
                and t >= 0
                and b <= H
                and b - t >= 4
            ):
                raise InvalidHead("eye bounds out of range")
        bounds.append(eyes)
    bottom = min(
        920,
        max(front.chin + 75, front.origin[1] + front.image.height * front.scale + 32),
    )
    left = max(0, front.origin[0] - 25)
    right = min(W, front.origin[0] + front.image.width * front.scale + 25)
    corners = [
        [x, y, u, v, W + u, v, 0.0]
        for x, u in ((left, 0), (right, W))
        for y, v in ((0, 0), (bottom, H))
    ]
    border = []
    for x, u in ((left, 0), (right, W)):
        for frac in (0.18, 0.36, 0.52, 0.65, 0.76, 0.86):
            border.append([x, bottom * frac, u, H * frac, W + u, H * frac, 0])
    rows = np.vstack(
        [corners, border, np.column_stack([points[0][:, :4], points[1][:, 2:]])]
    )
    marks = stable_mesh(
        rows, centers, scale, top, [True] * (len(corners) + len(border)) + primary
    )
    radii = np.mean(front.radii[:2], axis=0)
    config = {
        "exposedEars": front.exposed_ears,
        "centers": centers,
        "top": top,
        "scale": scale,
        "eyeY": front.eye,
        "eyeX": [p[0] for p in front.centers[:2]],
        "mouthY": front.centers[2][1],
        "eyeRadii": np.clip(radii, 4, 44).tolist(),
        "eyeBounds": bounds,
        "points": marks,
    }
    return config, result
