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


def receive(ws, kind):
    end = time.monotonic() + 5
    while True:
        packet = ws.recv(timeout=max(0, end - time.monotonic()))
        if isinstance(packet, str):
            value = json.loads(packet)
            if value["type"] == kind:
                return value
        else:
            magic, flag, w, h, n = struct.unpack_from("<4sB3xHHI", packet)
            assert magic == b"AVF1" and n == len(packet) - 16
            assert flag in (0, 2) and not (w % 2 or h % 2)
            if flag == 0:
                assert n == w * h * 3 // 2
            if (w, h, flag) == kind:
                body = packet[16:]
                if flag == 2:
                    with Image.open(io.BytesIO(body)) as image:
                        assert image.format == "JPEG" and image.size == (w, h)
                        image.load()
                return body
        if time.monotonic() > end:
            raise TimeoutError(kind)


def run(url):
    with connect(url + "?format=i420", max_size=None, close_timeout=1) as bot:
        assert receive(bot, "hello")["config"]["format"] == "i420"
        first_packet = bot.recv(timeout=5)
        assert first_packet[:5] == b"AVF1\x00"
        assert len(first_packet) == 16 + 648 * 864 * 3 // 2

    with (
        connect(url, max_size=None, close_timeout=1) as a,
        connect(url, max_size=None, close_timeout=1) as b,
    ):
        first = receive(a, "hello")
        assert len(first["params"]) == 19 and first == receive(b, "hello")
        assert first["config"]["format"] == "jpeg"
        assert first["config"]["jpegQuality"] == 85
        receive(a, (648, 864, 2))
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
            {"type": "view", "zoom": 10, "panY": 8},
            {"type": "part", "id": first["parts"][0]["id"], "visible": False},
            {"type": "character", "id": first["characters"][-1]["id"]},
        ]:
            a.send(json.dumps(command))
        second = receive(a, "hello")
        assert second["character"] == first["characters"][-1]["id"]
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
        raw = receive(a, (500, 332, 0))
        a.send('{"type":"config","format":"jpeg","jpegQuality":35,"fps":30,"simd":true,"threads":3}')
        low = receive(a, (500, 332, 2))
        a.send('{"type":"config","jpegQuality":95}')
        # Character hello is ordered after the quality change.
        a.send(json.dumps({"type": "character", "id": second["character"]}))
        assert receive(a, "hello")["config"]["jpegQuality"] == 95
        high = receive(a, (500, 332, 2))
        assert len(low) < len(high) < len(raw)
        a.send('{"type":"config","format":"i420"}')
        assert raw == receive(a, (500, 332, 0))
        receive(b, (648, 864, 2))
        stats = receive(a, "stats")
        assert stats["encodeMs"] > 0
        assert stats["fps"] > 0 and stats["bytesPerFrame"] > 16
        print("AVF1 JPEG quality, raw I420, controls, session isolation and stats OK")


if __name__ == "__main__":
    run(sys.argv[1] if len(sys.argv) > 1 else "ws://localhost:8090/ws")
