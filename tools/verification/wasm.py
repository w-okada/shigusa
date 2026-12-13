# /// script
# requires-python = ">=3.11"
# dependencies = ["playwright"]
# ///
"""Exercise the SDK's browser worker using only the built SDK and bundled avatar."""

import os
import shutil
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Thread

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[2]
AVATAR = ROOT / "server/assets/generated-32fbbce5a422e01ff530b4c51b9edde5"


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def verify(directory):
    handler = partial(Handler, directory=directory)
    with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server, sync_playwright() as pw:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM"))
            page = browser.new_page()
            page.goto(f"http://127.0.0.1:{server.server_port}/")
            result = page.evaluate("""async () => {
              const { ShigusaClient } = await import("./sdk/index.js");
              const client = new ShigusaClient({
                backend: "wasm", assets: "./assets/ade", width: 648, height: 864
              });
              let frame;
              client.onFrame(f => { frame = f; });
              try {
                const hello = await client.connect();
                const bitmap = await createImageBitmap(new Blob([frame.payload], {type:"image/jpeg"}));
                if (bitmap.width !== 648 || bitmap.height !== 864) throw Error("JPEG size");
                bitmap.close();
                client.setMode("demo");
                const metrics = [];
                for (const format of ["jpeg", "i420"]) {
                  if (format !== frame.format) await client.configure({ format });
                  if (format === "i420" && frame.payload.length !== 648 * 864 * 1.5) throw Error("I420 size");
                  const sample = await new Promise((resolve, reject) => {
                    const timer = setTimeout(() => reject(Error("Stats timeout")), 6000);
                    let warm = false;
                    const off = client.onStats(s => {
                      if (s.format !== format) return;
                      if (!warm) { warm = true; return; }
                      clearTimeout(timer);
                      off();
                      resolve(s);
                    });
                  });
                  metrics.push([format, sample.fps.toFixed(1),
                    (sample.deformMs + sample.rasterMs + sample.encodeMs).toFixed(2)]);
                }
                return [hello.character, metrics];
              } finally { client.close(); }
            }""")
            assert result[0] == "ade"
            print(browser.version, result)
            browser.close()
        finally:
            server.shutdown()
            thread.join()


if __name__ == "__main__":
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "index.html").write_text("<!doctype html><title>Shigusa WASM</title>")
        shutil.copytree(ROOT / "sdk/typescript/dist", root / "sdk")
        shutil.copytree(AVATAR, root / "assets/ade")
        verify(root)
