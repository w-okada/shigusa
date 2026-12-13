# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=14", "lz4"]
# ///
"""Round-trip AVF1 and exercise controls against a running server."""

import json
import struct
import sys
import time

import lz4.block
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
            assert magic == b"AVF1" and n == w * h * 3 // 2
            body = packet[16:]
            if flag:
                body = lz4.block.decompress(body, uncompressed_size=n)
            assert len(body) == n
            if (w, h, flag) == kind:
                return body
        if time.monotonic() > end:
            raise TimeoutError(kind)


def run(url):
    with (
        connect(url, max_size=None, close_timeout=1) as a,
        connect(url, max_size=None, close_timeout=1) as b,
    ):
        first = receive(a, "hello")
        assert len(first["params"]) == 19 and first == receive(b, "hello")
        receive(a, (648, 864, 1))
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
                "compression": "none",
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
            "compression": "none",
            "maxError": 0,
            "simd": False,
        }
        raw = receive(a, (500, 332, 0))
        a.send('{"type":"config","compression":"lz4","fps":30,"simd":true,"threads":3}')
        assert raw == receive(a, (500, 332, 1))
        receive(b, (648, 864, 1))
        stats = receive(a, "stats")
        assert stats["fps"] > 0 and stats["bytesPerFrame"] > 16
        print("AVF1, all controls, session isolation and stats OK")


if __name__ == "__main__":
    run(sys.argv[1] if len(sys.argv) > 1 else "ws://localhost:8090/ws")
