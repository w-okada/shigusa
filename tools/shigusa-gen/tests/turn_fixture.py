"""Synthetic face with a known jaw, eye pair and mouth for offline tests."""

import numpy as np
from PIL import Image, ImageDraw


def front_parts(work):
    for key, rects in {
        "face": [(120, 24, 48, 60)],
        "eye_white": [(128, 46, 9, 5), (151, 46, 9, 5)],
        "iris": [(131, 46, 3, 5), (154, 46, 3, 5)],
        "mouth_closed": [(139, 68, 10, 2)],
        "torso": [(100, 92, 88, 176), (105, 260, 32, 232), (151, 260, 32, 232)],
        "arms": [(74, 92, 23, 165), (191, 92, 23, 165)],
    }.items():
        image = np.zeros((512, 288, 4), np.uint8)
        for x, y, w, h in rects:
            image[y : y + h, x : x + w] = [206, 142, 95, 255]
        if key in ("iris", "mouth_closed", "eye_white"):
            image[image[:, :, 3] > 0, :3] = 255 if key == "eye_white" else 20
        Image.fromarray(image).save(work / "parts" / f"{key}.png")


def head_sheet():
    left = Image.new("RGBA", (384, 512))
    draw = ImageDraw.Draw(left)
    draw.polygon(
        [(48, 76), (335, 76), (335, 320), (170, 435), (134, 435), (48, 320)],
        fill=(206, 142, 95, 255),
    )
    for center, width in [(91, 34), (201, 52)]:
        draw.rectangle(
            (center - width // 2, 208, center + width // 2, 237), fill="white"
        )
        draw.rectangle(
            (center - width // 6, 208, center + width // 6, 237), fill="#141414"
        )
    draw.rectangle((120, 340, 166, 351), fill="#141414")
    sheet = Image.new("RGBA", (768, 512))
    sheet.paste(left)
    sheet.paste(left.transpose(Image.Transpose.FLIP_LEFT_RIGHT), (384, 0))
    return sheet
