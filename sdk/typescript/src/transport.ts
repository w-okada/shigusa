import type { VideoConfig } from "./protocol.js";

export interface Transport {
  send(text: string): void;
  close(): void;
}

export interface Receiver {
  message(data: unknown): void;
  disconnect(error: Error): void;
}

export function openSocket(url: URL, receiver: Receiver): Transport {
  const socket = new WebSocket(url.href);
  socket.binaryType = "arraybuffer";
  socket.onmessage = event => receiver.message(event.data);
  socket.onerror = () => receiver.disconnect(new Error("WebSocket error"));
  socket.onclose = event => receiver.disconnect(new Error("WebSocket closed (" + event.code + ")"));
  return {
    send(text) {
      if (socket.readyState !== 1) throw new Error("Socket is not open");
      socket.send(text);
    },
    close() {
      socket.onclose = socket.onerror = socket.onmessage = null;
      socket.close();
    },
  };
}

export interface LocalOptions {
  assets: string | Record<string, string>;
  wasmUrl?: string;
}

export interface Init {
  assets: [string, string][];
  wasmUrl: string;
  config: Partial<VideoConfig>;
}

export function checkLocal(config: Partial<VideoConfig>) {
  if (config.simd || (config.threads !== undefined && config.threads !== 1)) {
    throw new RangeError("WASM requires threads: 1 and simd: false");
  }
}

export function openWorker(options: LocalOptions, config: Partial<VideoConfig>, receiver: Receiver): Transport {
  let closed = false;
  let worker: Worker | import("node:worker_threads").Worker | undefined;
  function failed(reason: unknown) {
    if (!closed) receiver.disconnect(reason instanceof Error ? reason : new Error(String(reason)));
  }
  function receive(data: string | ArrayBuffer | { error: string }) {
    if (closed) return;
    if (typeof data === "object" && "error" in data) return failed(data.error);
    receiver.message(data);
    if (data instanceof ArrayBuffer && !closed) worker?.postMessage(null);
  }
  async function start() {
    const node = typeof process !== "undefined" && !!process.versions?.node;
    const pathToFileURL = node ? (await import("node:url")).pathToFileURL : undefined;
    function resolve(path: string) {
      if (pathToFileURL) return /^(https?|file):/i.test(path) ? new URL(path) : pathToFileURL(path);
      return new URL(path, globalThis.document?.baseURI ?? globalThis.location.href);
    }
    const entries = typeof options.assets === "string" ? [["", options.assets] as const] : Object.entries(options.assets);
    const assets: Init["assets"] = entries.map(([key, path]) => {
      if (typeof path !== "string" || !path.length) throw new TypeError("Expected an asset directory");
      const dir = resolve(path);
      if (!dir.pathname.endsWith("/")) dir.pathname += "/";
      const id = typeof options.assets === "string" ? decodeURIComponent(dir.pathname.split("/").at(-2)!) : key;
      if (!id || id.includes("\0")) throw new TypeError("Invalid asset id");
      return [id, dir.href];
    });
    if (!assets.length) throw new TypeError("No assets specified");
    const wasmUrl = options.wasmUrl ? resolve(options.wasmUrl) : new URL("./shigusa.wasm", import.meta.url);
    const init: Init = { assets, wasmUrl: wasmUrl.href, config };
    if (node) {
      const { Worker: NodeWorker } = await import("node:worker_threads");
      if (closed) return;
      worker = new NodeWorker(new URL("./worker.js", import.meta.url), {
        execArgv: [], // Worker loads precompiled ESM, independent of the host CLI.
      });
      worker.on("message", receive);
      worker.on("error", failed);
      worker.on("exit", code => failed("Renderer exited (" + code + ")"));
    } else {
      worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
      worker.onmessage = event => receive(event.data);
      worker.onerror = event => failed(event.message || "Renderer failed");
    }
    worker.postMessage(init);
  }
  void start().catch(failed);
  return {
    send(text) { worker!.postMessage(text); },
    close() { closed = true; void worker?.terminate(); },
  };
}
