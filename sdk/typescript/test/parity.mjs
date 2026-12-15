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
    for (const [width, height, mouth, preset, head = 0, body = 0, painted = true] of [
      [324, 432, 0, "full"], [648, 864, 0.5, "portrait"], [512, 512, 0, "face"],
      [432, 576, 0.7, "portrait", 1, -1], [480, 640, 0.2, "face", -1, 1],
      [360, 640, 0.3, "full", 1, 1], [378, 672, 0.1, "full", -0.5, -0.5],
      [384, 512, 0.5, "full", 1, -1], [392, 512, 0.6, "full", -1, 0.5],
      [330, 440, 0.4, "portrait", 0.5, -0.25],
      [336, 448, 0.4, "portrait", 0.5, -0.25, false],
      [352, 464, 0.2, "face", -1, 1, false],
      [330, 440, 0.4, "portrait", 0.5, -0.25, true],
    ]) {
      client.setView({ preset, painted });
      client.setParam("headYaw", head);
      client.setParam("bodyYaw", body);
      client.setParam("mouthOpen", mouth);
      // Waiting for the new dimensions excludes any queued auto-motion frames.
      await client.configure({ width, height });
      const limit = id => client.hello.params.find(p => p.id === id)?.maxDegrees;
      assert.equal(client.hello.view.painted, painted);
      assert.equal(limit("headYaw"), painted ? 45 : 21);
      assert.equal(limit("bodyYaw"), painted ? 45 : undefined);
      output.push(createHash("sha256").update(frame.payload).digest("hex"));
    }
    assert.equal(output.at(-1), output.at(-4));
    return output;
  }));
  assert.deepEqual(hashes[1], hashes[0]);
});
