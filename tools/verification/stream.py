# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=14", "pillow"]
# ///
"""Round-trip AVF1 and exercise controls against a running server."""

import io
import json
import struct
import sys
import time

from PIL import Image
from websockets.sync.client import connect

HEADER = struct.Struct("<4sBBHHHIQQ")


class Receiver:
    """Check the AVF1 envelope on every frame, including skipped frames."""

    def __init__(self, ws):
        self.ws = ws
        self.last_id = 0
        self.last_time = None

    def receive(self, kind):
        end = time.monotonic() + 5
        while time.monotonic() < end:
            packet = self.ws.recv(timeout=max(0, end - time.monotonic()))
            if isinstance(packet, str):
                value = json.loads(packet)
                if value["type"] == kind:
                    return value
                continue
            magic, fmt, offset, flags, w, h, n, frame_id, capture_us = HEADER.unpack_from(packet)
            assert magic == b"AVF1" and offset == HEADER.size == 32 and flags == 0
            assert fmt in (0, 1) and n == len(packet) - offset and n > 0
            assert w > 0 and h > 0 and not (w % 2 or h % 2)
            assert frame_id > self.last_id
            if self.last_time is not None:
                assert capture_us > self.last_time
            self.last_id, self.last_time = frame_id, capture_us
            if fmt == 0:
                assert n == w * h * 3 // 2
            if (w, h, fmt) == kind:
                body = packet[offset:]
                if fmt == 1:
                    with Image.open(io.BytesIO(body)) as image:
                        assert image.format == "JPEG" and image.size == (w, h)
                        image.load()
                return body
        raise TimeoutError(kind)


def run(url):
    with connect(url + "?format=i420", max_size=None, close_timeout=1) as bot:
        bot_rx = Receiver(bot)
        assert bot_rx.receive("hello")["config"]["format"] == "i420"
        bot_rx.receive((648, 864, 0))
        assert bot_rx.last_id == 1
        bot_rx.receive((648, 864, 0))

    with (
        connect(url, max_size=None, close_timeout=1) as a,
        connect(url, max_size=None, close_timeout=1) as b,
    ):
        rx, other = Receiver(a), Receiver(b)
        first = rx.receive("hello")
        assert first["view"]["preset"] == "portrait"
        assert len(first["params"]) == 19 + 4 * first["canWalk"] + 2 * ("earPoses" in first)
        assert first == other.receive("hello")
        assert first["config"]["format"] == "jpeg"
        assert first["config"]["jpegQuality"] == 85
        rx.receive((648, 864, 1))
        assert rx.last_id == 1
        for broken in [
            "{",
            '{"type":"unknown"}',
            '{"type":"param","id":"blink","value":1}',
        ]:
            a.send(broken)
        for command in [
            {
                "type": "config",
                "width": 501,
                "height": 333,
                "fps": 999,
                "threads": 2,
                "format": "i420",
                "maxError": -1,
                "simd": False,
            },
            {"type": "pointer", "x": -3, "y": 4},
            {"type": "mode", "value": "manual"},
            {"type": "expression", "id": "sad"},
            {"type": "mouthShape", "id": "a"},
            {"type": "param", "id": "headYaw", "value": 42},
            {"type": "reset"},
            {"type": "motion", "autoBlink": False, "breath": False, "sway": False},
            {"type": "view", "preset": "full", "zoom": 10, "panY": 8},
            {"type": "part", "id": first["parts"][0]["id"], "visible": False},
            {"type": "character", "id": first["characters"][-1]["id"]},
        ]:
            a.send(json.dumps(command))
        second = rx.receive("hello")
        assert second["character"] == first["characters"][-1]["id"]
        assert second["view"]["preset"] == "portrait"
        assert second["config"] == {
            "width": 500,
            "height": 332,
            "fps": 120,
            "threads": 2,
            "format": "i420",
            "jpegQuality": 85,
            "maxError": 0,
            "simd": False,
        }
        raw = rx.receive((500, 332, 0))
        a.send('{"type":"config","format":"jpeg","jpegQuality":35,"fps":30,"simd":true,"threads":3}')
        low = rx.receive((500, 332, 1))
        a.send('{"type":"config","jpegQuality":95}')
        # Character hello is ordered after the quality change.
        a.send(json.dumps({"type": "character", "id": second["character"]}))
        assert rx.receive("hello")["config"]["jpegQuality"] == 95
        high = rx.receive((500, 332, 1))
        assert len(low) < len(high) < len(raw)
        a.send('{"type":"config","format":"i420"}')
        assert raw == rx.receive((500, 332, 0))
        other.receive((648, 864, 1))
        stats = rx.receive("stats")
        assert stats["encodeMs"] > 0
        assert stats["fps"] > 0 and stats["bytesPerFrame"] > HEADER.size
        print("AVF1 header, frame IDs, timestamps, JPEG quality, raw I420, controls, session isolation and stats OK")


if __name__ == "__main__":
    run(sys.argv[1] if len(sys.argv) > 1 else "ws://localhost:8090/ws")
