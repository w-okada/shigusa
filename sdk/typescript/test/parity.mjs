import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";
import { ShigusaClient } from "@shigusa/client";

// Run against a local server serving the bundled avatar.
test("native and WASM manual I420 output", { timeout: 15000 }, async t => {
  const character = "generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5";
  const config = { width: 240, height: 320, format: "i420", character };
  const native = new ShigusaClient({ ...config, url: process.env.SHIGUSA_URL });
  const wasm = new ShigusaClient({ ...config, backend: "wasm",
    assets: new URL("../../../server/assets/" + character, import.meta.url).href });
  t.after(() => { native.close(); wasm.close(); });
  const hashes = await Promise.all([native, wasm].map(async client => {
    let frame;
    client.onFrame(f => { frame = f; });
    await client.connect();
    client.setMode("manual");
    client.setMotion({ autoBlink: false, breath: false, sway: false });
    const output = [];
    for (const [width, height, mouth, preset] of [
      [324, 432, 0, "full"], [648, 864, 0.5, "portrait"], [512, 512, 0, "face"],
    ]) {
      client.setView({ preset });
      client.setParam("mouthOpen", mouth);
      // Waiting for the new dimensions excludes any queued auto-motion frames.
      await client.configure({ width, height });
      output.push(createHash("sha256").update(frame.payload).digest("hex"));
    }
    return output;
  }));
  assert.deepEqual(hashes[1], hashes[0]);
});
