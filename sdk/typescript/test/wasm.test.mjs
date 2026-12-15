import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { ShigusaClient } from "@shigusa/client";

const assets = fileURLToPath(new URL("../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/", import.meta.url));

test("WASM worker loads avatars, controls the renderer and switches AVF1 formats", { timeout: 15000 }, async t => {
  const client = new ShigusaClient({ backend: "wasm", assets: { ito: assets, second: assets },
    width: 240, height: 320, format: "i420", character: "second" });
  t.after(() => client.close());
  const errors = [];
  client.onError(e => errors.push(e));
  client.onDisconnect(e => errors.push(e));
  let frame;
  client.onFrame(f => { frame = f; });
  const hello = await client.connect();
  assert.equal(hello.character, "second");
  assert.equal(hello.view.preset, "portrait");
  assert.equal(hello.hasPaintedViews, true);
  assert.equal(hello.view.painted, true);
  assert.equal(hello.config.simd, false);
  assert.equal(hello.canWalk, true);
  assert.equal(hello.canWalkInPlace, true);
  assert.ok(hello.params.some(p => p.id === "legL"));
  for (const id of ["headYaw", "bodyYaw"])
    assert.equal(hello.params.find(p => p.id === id)?.maxDegrees, 45);
  const walking = new Promise(resolve => {
    const off = client.onWalk(event => {
      if (event.action === "walk") { off(); resolve(event); }
    });
  });
  client.walk({ action: "walk" });
  assert.equal((await walking).character, "second");
  client.walk({ action: "stop" });
  assert.equal(hello.cores, 1);
  assert.equal(frame.payload.length, 240 * 320 * 3 / 2);
  const first = frame;
  const copy = first.copyPayload();
  client.setMode("manual");
  client.setMotion({ autoBlink: false, breath: false, sway: false });
  assert.throws(() => client.setView({ preset: "invalid" }), /preset/);
  assert.throws(() => client.setView({ painted: "false" }), /painted/);
  client.setView({ painted: false });
  client.setView({ preset: "portrait" });
  client.setView({ zoom: 1.3 });
  client.setPart(hello.parts[0].id, false);
  client.setExpression("smile");
  client.setMouthShape("a");
  client.setParam("headYaw", 0.3);
  await client.configure({ format: "jpeg", jpegQuality: 70, width: 320, height: 400 });
  assert.equal(frame.format, "jpeg");
  assert.deepEqual([...frame.payload.slice(0, 2)], [255, 216]);
  assert.deepEqual([...frame.payload.slice(-2)], [255, 217]);
  assert.ok(frame.frameId > first.frameId && frame.timestampUs > first.timestampUs);
  assert.deepEqual(first.payload, copy);
  const stats = await new Promise(resolve => client.onStats(resolve));
  assert.ok(stats.fps > 0 && stats.bytesPerFrame > 32);
  assert.equal(stats.processCpuPercent, null);
  assert.equal(stats.jpegQuality, 70);
  assert.equal((await client.setCharacter("ito")).character, "ito");
  await assert.rejects(client.configure({ threads: 2 }), /WASM/);
  await client.configure({ format: "i420" });
  assert.equal(frame.payload.length, 320 * 400 * 3 / 2);
  client.close();
  assert.equal(client.connected, false);
  assert.equal((await client.connect()).character, "ito");
  assert.deepEqual(errors, []);
});

test("WASM rejects invalid settings and bad assets, and can cancel startup", async t => {
  assert.throws(() => new ShigusaClient({ backend: "wasm" }), /assets/);
  assert.throws(() => new ShigusaClient({ backend: "wasm", assets, simd: true }), /WASM/);
  const dir = await mkdtemp(join(tmpdir(), "shigusa-test-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  const client = new ShigusaClient({ backend: "wasm", assets: dir });
  t.after(() => client.close());
  await assert.rejects(client.connect(), /avatar.json/);
  await writeFile(join(dir, "avatar.json"), JSON.stringify({ parts: [{ image: "../bad.png" }] }));
  await assert.rejects(client.connect(), /Invalid image path/);
  const pending = client.connect();
  client.close();
  await assert.rejects(pending, /closed/);
});
