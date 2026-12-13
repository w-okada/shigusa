import assert from "node:assert/strict";
import test from "node:test";
import { setImmediate, setTimeout as delay } from "node:timers/promises";
import { parseAvf1, ShigusaClient } from "@shigusa/client";

function packet(id = 1n, width = 64, header = 32, jpeg = false) {
  const size = jpeg ? 4 : width * 64 * 3 / 2;
  const data = new ArrayBuffer(header + size);
  const v = new DataView(data);
  v.setUint32(0, 0x41564631);
  v.setUint8(4, +jpeg);
  v.setUint8(5, header);
  v.setUint16(8, width, true);
  v.setUint16(10, 64, true);
  v.setUint32(12, size, true);
  v.setBigUint64(16, id, true);
  v.setBigUint64(24, id + 100n, true);
  v.setUint8(header, 125);
  return data;
}

test("AVF1 offset, extended header, bigint and independent payload copy", () => {
  const id = 2n ** 60n + 1n;
  const data = Buffer.from(packet(id, 64, 40));
  const buf = Buffer.concat([Buffer.alloc(9), data, Buffer.alloc(9)]);
  const frame = parseAvf1(buf.subarray(9, -9));
  assert.equal(frame.frameId, id);
  assert.equal(frame.timestampUs, id + 100n);
  assert.equal(frame.payload.byteOffset, buf.byteOffset + 49);
  const copy = frame.copyPayload();
  assert.equal(copy.byteOffset, 0);
  assert.equal(copy.byteLength, 6144);
  buf[49] = 17;
  assert.equal(frame.payload[0], 17);
  assert.equal(copy[0], 125);
  assert.equal(parseAvf1(packet(1n, 64, 32, true)).format, "jpeg");
});

test("AVF1 rejects legacy, unsupported or inconsistent frames", () => {
  assert.throws(() => parseAvf1(packet().slice(0, 16)));
  for (const [offset, value] of [[0,0], [4,2], [5,16], [5,40], [6,1], [8,65], [8,66], [10,0], [12,1]]) {
    const data = new Uint8Array(packet());
    data[offset] = value;
    assert.throws(() => parseAvf1(data), /AVF1/);
  }
});

function hello(character = "a") {
  return {
    type: "hello", character, canWalk: character === "b", cores: 2,
    characters: [{ id: "a", name: "A" }, { id: "b", name: "B" }],
    canvas: [64, 64], parts: [{ id: "hair", visible: true }],
    params: [{ id: "mouthOpen", min: 0, max: 1, default: 0 }],
    expressions: ["smile"], mouthShapes: ["a", "rest"],
    view: { zoom: 1, panX: 0, panY: 0 },
    config: { format: "i420", width: 64, height: 64, threads: 1, maxError: 0.25,
              fps: 30, jpegQuality: 85, simd: true },
  };
}

function setup(t, options = {}) {
  const sockets = [];
  const original = globalThis.WebSocket;
  globalThis.WebSocket = class {
    commands = [];
    readyState = 1;
    constructor(url) { this.url = url; sockets.push(this); }
    receive(msg) { this.onmessage?.({ data: msg instanceof ArrayBuffer ? msg : JSON.stringify(msg) }); }
    send(json) { this.commands.push(JSON.parse(json)); }
    close() { this.readyState = 3; this.onclose?.({ code: 1006 }); }
  };
  const client = new ShigusaClient({ format: "i420", ...options });
  t.after(() => { client.close(); globalThis.WebSocket = original; });
  const connected = client.connect();
  return { client, sockets, socket: sockets[0], connected };
}

test("character handshake, repeated hello and in-flight frames during changes", async t => {
  const { client, socket, connected } = setup(t, {
    url: "ws://localhost/ws?token=abc&format=jpeg", character: "b", width: 80,
  });
  assert.equal(socket.url, "ws://localhost/ws?token=abc&format=i420");
  assert.equal(socket.binaryType, "arraybuffer");
  const ids = [];
  client.onFrame(f => ids.push(f.frameId));
  socket.receive(hello());
  socket.receive(hello());
  socket.receive(packet(1n, 80));
  assert.deepEqual(socket.commands, [{ type: "character", id: "b" }]);
  socket.receive(hello("b"));
  socket.receive(hello("b"));
  socket.receive(packet(2n));
  assert.equal(client.connected, false);
  socket.receive(packet(3n, 80));
  assert.equal((await connected).character, "b");
  assert.equal(socket.commands.length, 2);
  const changed = client.configure({ format: "jpeg" });
  await assert.rejects(client.configure({ width: 100 }), /pending/);
  socket.receive(packet(4n, 80));
  socket.receive(packet(5n, 80, 32, true));
  await changed;
  const switched = client.setCharacter("a");
  socket.receive(packet(6n, 80, 32, true));
  socket.receive(hello());
  socket.receive(packet(7n, 80, 32, true));
  assert.equal((await switched).character, "a");
  assert.deepEqual(ids, [3n, 5n, 7n]);
});

test("bad controls never reach the wire, bad frames and listener failures are isolated", async t => {
  assert.throws(() => new ShigusaClient({ width: 65 }));
  assert.throws(() => new ShigusaClient({ format: "lz4" }));
  const { client, socket, connected } = setup(t);
  const errors = [];
  client.onError(e => errors.push(e.message));
  socket.receive({ type: "hello" });
  socket.receive(hello());
  socket.receive(new ArrayBuffer(1));
  client.onFrame(async () => { throw new Error("consumer"); });
  socket.receive(packet());
  await connected;
  assert.equal(errors.length, 3);
  assert.throws(() => client.setMouthShape("invalid"));
  assert.throws(() => client.setExpression("invalid"));
  assert.throws(() => client.setParam("mouthOpen", NaN));
  assert.throws(() => client.setParam("mouthOpen", -1));
  assert.throws(() => client.setParam("blink", 0));
  assert.throws(() => client.setPart("unknown", false));
  assert.throws(() => client.walk({ action: "walk" }));
  await assert.rejects(client.configure({ fps: 121 }));
  await assert.rejects(client.setCharacter("unknown"));
  assert.equal(socket.commands.length, 1);
});

test("async subscribers retain only the latest frame and can unsubscribe independently", async t => {
  const { client, socket, connected } = setup(t);
  const slow = [], fast = [];
  let release;
  const gate = new Promise(resolve => { release = resolve; });
  const off = client.onFrame(async f => { slow.push(f.frameId); await gate; });
  client.onFrame(f => fast.push(f.frameId));
  socket.receive(hello());
  for (let i = 1n; i <= 5n; i++) {
    socket.receive(packet(i));
    await setImmediate();
  }
  await connected;
  assert.equal(client.droppedFrames, 3);
  release();
  await setImmediate();
  off();
  socket.receive(packet(6n));
  assert.deepEqual(slow, [1n, 5n]);
  assert.deepEqual(fast, [1n, 2n, 3n, 4n, 5n, 6n]);
});

test("reconnect restores ordered controls once, skips forward and cancels retries on close", async t => {
  const { client, socket, sockets, connected } = setup(t, { reconnect: true });
  socket.receive(hello("b"));
  socket.receive(packet(123n));
  await connected;
  client.setMode("manual");
  client.setView({ panY: -0.5 });
  client.setView({ preset: "face" });
  client.setView({ zoom: 2 });
  client.setView({ panX: 1 });
  client.setParam("mouthOpen", 0.8);
  client.setExpression("smile");
  client.setMouthShape("a");
  client.setParam("mouthOpen", 0.5);
  client.walk({ action: "forward", speed: 1.3 });
  socket.close();
  assert.equal(client.connected, false);
  await delay(300);
  const ws = sockets[1];
  ws.receive(hello("b"));
  ws.receive(packet());
  assert.equal(client.connected, true);
  assert.deepEqual(ws.commands, [
    { type: "config", format: "i420" },
    { type: "mode", value: "manual" },
    { type: "view", preset: "face", zoom: 2, panX: 1 },
    { type: "expression", id: "smile" },
    { type: "mouthShape", id: "a" },
    { type: "param", id: "mouthOpen", value: 0.5 },
    { type: "walk", action: "stop", speed: 1.3 },
  ]);
  client.reset();
  client.close();
  const again = client.connect();
  sockets[2].receive(hello("b"));
  sockets[2].receive(packet());
  await again;
  assert.deepEqual(sockets[2].commands.map(c => c.type), ["config", "mode", "view"]);
  sockets[2].close();
  client.close();
  await delay(300);
  assert.equal(sockets.length, 3);
});

test("timeout, unknown character and explicit close reject pending work", async t => {
  const { connected, client, sockets } = setup(t, { timeoutMs: 20, character: "b" });
  await assert.rejects(connected, /timed out/);
  const retry = client.connect();
  sockets[1].receive({ ...hello(), characters: [{ id: "a", name: "A" }] });
  await assert.rejects(retry, /Unknown character/);
  const next = client.connect();
  sockets[2].receive(hello("b"));
  sockets[2].receive(packet());
  await next;
  const change = client.configure({ width: 256 });
  client.close();
  await assert.rejects(change, /closed/);
});
