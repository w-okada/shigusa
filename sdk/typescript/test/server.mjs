import assert from "node:assert/strict";
import test from "node:test";
import { ShigusaClient } from "@shigusa/client";

const url = process.env.SHIGUSA_URL ?? "ws://127.0.0.1:8090/ws";

test("live Shigusa session, controls, format switch and reconnect", { timeout: 15000 }, async t => {
  const client = new ShigusaClient({ url, format: "i420", width: 320, height: 400 });
  t.after(() => client.close());
  const errors = [];
  client.onError(error => errors.push(error));
  client.onDisconnect(error => errors.push(error));
  let frame;
  client.onFrame(value => { frame = value; });
  const hello = await client.connect();
  assert.equal(hello.config.format, "i420");
  assert.equal(frame.format, "i420");
  assert.equal(frame.payload.length, 320 * 400 * 3 / 2);
  const first = frame;
  client.setMode("manual");
  client.setPointer(0.4, -0.2);
  client.setExpression("smile");
  client.setMouthShape("a");
  client.setParam("headYaw", 0.25);
  client.setMotion({ breath: false });
  client.setView({ zoom: 1.3 });
  client.setPart(hello.parts[0].id, false);
  client.reset();

  await client.configure({ format: "jpeg", jpegQuality: 70, width: 240, height: 320, fps: 24 });
  assert.equal(frame.format, "jpeg");
  assert.ok(frame.frameId > first.frameId && frame.timestampUs > first.timestampUs);
  assert.equal(frame.width, 240);
  assert.equal(frame.height, 320);
  assert.deepEqual([...frame.payload.subarray(0, 2)], [255, 216]);
  const stats = await new Promise(resolve => {
    const off = client.onStats(s => {
      if (s.format === "jpeg" && s.jpegQuality === 70) { off(); resolve(s); }
    });
  });
  assert.ok(stats.bytesPerFrame > 32 && stats.fps > 0);
  await client.configure({ format: "i420" });
  assert.equal(frame.payload.length, 240 * 320 * 3 / 2);

  for (const { id } of hello.characters) {
    const selected = await client.setCharacter(id);
    assert.equal(selected.character, id);
    if (!selected.canWalk) {
      assert.throws(() => client.walk({ action: "forward" }), /cannot walk/);
    }
    if (selected.canWalk || selected.canWalkInPlace) {
      const action = new Promise(resolve => {
        const off = client.onWalk(event => {
          if (event.action === "walk") { off(); resolve(event); }
        });
      });
      client.walk({ action: "walk" });
      assert.equal((await action).character, id);
      client.walk({ action: "stop" });
    } else {
      assert.throws(() => client.walk({ action: "walk" }), /cannot walk/);
    }
  }
  const lastCharacter = client.hello.character;
  client.close();
  assert.equal(client.connected, false);
  assert.equal((await client.connect()).character, lastCharacter);
  assert.equal(frame.format, "i420");
  assert.equal(frame.width, 240);
  client.close();
  assert.deepEqual(errors, []);
});
