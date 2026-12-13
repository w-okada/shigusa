import { ShigusaClient } from "@shigusa/client";

const character = "generated-32fbbce5a422e01ff530b4c51b9edde5";
const assets = new URL("../../../server/assets/" + character, import.meta.url).href;
const backends = [{ backend: "wasm", assets }];
if (process.env.SHIGUSA_URL) backends.unshift({ backend: "websocket", url: process.env.SHIGUSA_URL });
const rows = [];
for (const opts of backends) {
  for (const format of ["i420", "jpeg"]) {
    const client = new ShigusaClient({ ...opts, character, format, width: 648, height: 864, fps: 30, threads: 1 });
    try {
      await client.connect();
      client.setMode("demo");
      const samples = [];
      await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error("Stats timed out")), 10000);
        client.onStats(stats => {
          samples.push(stats);
          if (samples.length === 4) { clearTimeout(timer); resolve(); }
        });
      });
      samples.shift(); // Exclude startup, JIT and the initial server configuration.
      const mean = key => samples.reduce((sum, s) => sum + s[key], 0) / samples.length;
      const ms = ["deformMs", "rasterMs", "encodeMs"].map(mean);
      rows.push({ backend: opts.backend, format, fps: mean("fps").toFixed(1),
        deformMs: ms[0].toFixed(2), rasterMs: ms[1].toFixed(2), encodeMs: ms[2].toFixed(2),
        totalMs: ms.reduce((a, b) => a + b).toFixed(2), bytes: Math.round(mean("bytesPerFrame")),
        dropped: samples.reduce((sum, s) => sum + s.dropped, 0) });
    } finally { client.close(); }
  }
}
console.table(rows);
