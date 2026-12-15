import type { Hello, Stats } from "./protocol.js";
import type { Init } from "./transport.js";

// One isolated renderer per ShigusaClient, in a module worker on either host.
const node = typeof process !== "undefined" && !!process.versions?.node;
const port = node ? (await import("node:worker_threads")).parentPort! : undefined;
function send(message: string | ArrayBuffer | { error: string }) {
  const transfer = message instanceof ArrayBuffer ? [message] : [];
  if (port) port.postMessage(message, transfer);
  else globalThis.postMessage(message, { transfer });
}

interface Renderer {
  memory: WebAssembly.Memory;
  reserve(len: number): number;
  output(): number;
  output_len(): number;
  texture(): number;
  avatar(): number;
  start(): number;
  hello(): number;
  control(): number;
  step(dt: number): number;
  raster(): number;
  encode(timestampUs: bigint): number;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();
let engine: Renderer;

async function read(url: URL): Promise<Uint8Array<ArrayBuffer>> {
  if (node && url.protocol === "file:") {
    return (await import("node:fs/promises")).readFile(url);
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error("HTTP " + response.status + " loading " + url.pathname);
  return new Uint8Array(await response.arrayBuffer());
}

function input(name: string, bytes?: Uint8Array) {
  const prefix = encoder.encode(bytes ? name + "\0" : name);
  const size = prefix.length + (bytes?.length ?? 0);
  // reserve() can grow memory, invalidating previous views.
  const offset = engine.reserve(size);
  const buf = new Uint8Array(engine.memory.buffer, offset, size);
  buf.set(prefix);
  if (bytes) buf.set(bytes, prefix.length);
}

function result(ok: number) {
  const bytes = new Uint8Array(engine.memory.buffer, engine.output(), engine.output_len());
  if (!ok) throw new Error(decoder.decode(bytes));
  return bytes;
}

async function load(id: string, directory: string) {
  const manifest = await read(new URL("avatar.json", directory));
  const avatar = JSON.parse(decoder.decode(manifest));
  const { parts, portraitRig } = avatar;
  if (!Array.isArray(parts)) throw new Error("Invalid avatar.json parts");
  const images = new Set<string>();
  if (portraitRig === "ito-v1" || portraitRig === "ito-v2") {
    images.add("preview.png").add("parts/turn_left.png").add("parts/turn_right.png");
  }
  if (portraitRig === "ito-v2") {
    images.add("parts/turn_full_left.png").add("parts/turn_full_right.png");
  }
  if (portraitRig === "layers-v1" || portraitRig === "keyed-v1") {
    if (portraitRig === "keyed-v1") images.add("parts/turn_head.png");
    for (const layer of portraitRig === "keyed-v1" ? ["torso"] : ["face", "torso"])
      for (const side of ["left", "right"])
        images.add(`parts/turn_${layer}_${side}.png`);
  }
  const turns = new Set(images);
  for (const part of parts) {
    const name = part.image;
    if (typeof name !== "string" || !name || name.includes("..") ||
        /[\\:%?#\x00-\x1f]/.test(name) || !new URL(name, directory).href.startsWith(directory)) {
      throw new Error("Invalid image path");
    }
    images.add(name);
    turns.delete(name);
  }
  await Promise.all(Array.from(images, async name => {
    let bytes;
    try {
      bytes = await read(new URL(name, directory));
    } catch (error) {
      const missing = (error as NodeJS.ErrnoException).code === "ENOENT" ||
        (error instanceof Error && error.message.startsWith("HTTP 404 "));
      if (!turns.has(name) || !missing) throw error;
      delete avatar.portraitRig;
      return;
    }
    input(name, bytes);
    result(engine.texture());
  }));
  input(id, avatar.portraitRig === portraitRig ? manifest : encoder.encode(JSON.stringify(avatar)));
  result(engine.avatar());
}

let snapshot: Hello;
let action = "stop";
let busy = false;
let previous = 0;
let deadline = 0;
let timer: ReturnType<typeof setTimeout>;
let stats = resetStats();

function resetStats() {
  return { start: performance.now(), count: 0, dropped: 0, deform: 0, raster: 0, encode: 0, bytes: 0 };
}

function announce(notify: boolean) {
  const text = decoder.decode(result(engine.hello()));
  snapshot = JSON.parse(text);
  if (notify) send(text);
}

function control(text: string) {
  input(text);
  return result(engine.control())[0] === 1;
}

async function start(init: Init) {
  const { instance } = await WebAssembly.instantiate(await read(new URL(init.wasmUrl)));
  engine = instance.exports as unknown as Renderer;
  for (const [id, directory] of init.assets) await load(id, directory);
  result(engine.start());
  control(JSON.stringify({ ...init.config, type: "config" }));
  announce(true);
  stats = resetStats();
  previous = deadline = stats.start;
  tick();
}

function tick() {
  try {
    const now = performance.now();
    const { width, height, format, fps, jpegQuality } = snapshot.config;
    const nextAction = decoder.decode(result(engine.step((now - previous) / 1000)));
    previous = now;
    if (nextAction !== action) {
      action = nextAction;
      send(JSON.stringify({ type: "walk", action, character: snapshot.character }));
    }
    const deformed = performance.now();
    result(engine.raster());
    const rastered = performance.now();
    const packet = result(engine.encode(BigInt(Math.floor(now * 1000))));
    const end = performance.now();
    stats.deform += deformed - now;
    stats.raster += rastered - deformed;
    stats.encode += end - rastered;
    stats.bytes += packet.byteLength;
    // At most one transferred frame may be waiting on the application thread.
    if (busy) stats.dropped++;
    else {
      send(packet.slice().buffer);
      busy = true;
    }
    const count = ++stats.count;
    const elapsed = end - stats.start;
    if (elapsed >= 1000) {
      const event: Stats = {
        type: "stats", width, height, format, jpegQuality, fps: count * 1000 / elapsed,
        dropped: stats.dropped, bytesPerFrame: stats.bytes / count, processCpuPercent: null,
        deformMs: stats.deform / count, rasterMs: stats.raster / count, encodeMs: stats.encode / count,
      };
      send(JSON.stringify(event));
      stats = resetStats();
    }
    deadline = Math.max(deadline + 1000 / fps, end);
    timer = setTimeout(tick, Math.max(0, deadline - performance.now()));
  } catch (error) { fail(error); }
}

function fail(error: unknown) {
  clearTimeout(timer);
  send({ error: error instanceof Error ? error.message : String(error) });
}

function receive(message: Init | string | null) {
  if (message === null) { busy = false; return; }
  if (typeof message !== "string") { void start(message).catch(fail); return; }
  try {
    const notify = control(message);
    const { type } = JSON.parse(message);
    if (notify || type === "config") announce(notify);
    if (type === "character" || type === "config") {
      if (type === "character") action = "";
      stats = resetStats();
      clearTimeout(timer);
      deadline = performance.now();
      timer = setTimeout(tick, 0);
    }
  } catch (error) { fail(error); }
}

if (port) port.on("message", receive);
else globalThis.onmessage = event => receive(event.data);
