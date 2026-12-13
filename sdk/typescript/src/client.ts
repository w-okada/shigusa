import { checkLocal, openSocket, openWorker, type LocalOptions, type Receiver, type Transport } from "./transport.js";
import { ControlState, validate, type Control } from "./controls.js";
import { parseAvf1, type VideoFrame } from "./frame.js";
import { Frames, Signal } from "./listeners.js";
import {
  checkConfig, parseEvent, range, type Hello, type Mode, type Motion, type Stats,
  type VideoConfig, type View, type Walk, type WalkEvent,
} from "./protocol.js";

export interface ClientOptions extends Partial<VideoConfig> {
  backend?: "websocket" | "wasm";
  url?: string;
  /** WASM only. A directory, or a map of character IDs to directories. */
  assets?: string | Record<string, string>;
  /** Optional replacement for the bundled shigusa.wasm. */
  wasmUrl?: string;
  character?: string;
  /** Applies to connect, configure and setCharacter. Default 5000 ms. */
  timeoutMs?: number;
  /** Retry unexpected disconnects after the first successful connection. Default false. */
  reconnect?: boolean;
}

type Pending = {
  timer: ReturnType<typeof setTimeout>;
  resolve: (hello: Hello) => void;
  reject: (error: Error) => void;
};

function asError(error: unknown) {
  return error instanceof Error ? error : new Error(String(error));
}

export class ShigusaClient {
  readonly #url?: URL;
  readonly #local?: LocalOptions;
  readonly #timeout: number;
  readonly #reconnect: boolean;
  readonly #controls = new ControlState();
  readonly #errors = new Signal<Error>();
  readonly #report = (error: unknown) => this.#errors.emit(asError(error));
  readonly #hellos = new Signal<Hello>(this.#report);
  readonly #stats = new Signal<Stats>(this.#report);
  readonly #walks = new Signal<WalkEvent>(this.#report);
  readonly #disconnects = new Signal<Error>(this.#report);
  readonly #frames = new Frames(this.#report);

  #config: Partial<VideoConfig>;
  #character?: string;
  #socket?: Transport;
  #hello?: Hello;
  #pending?: Pending;
  #ready = false;
  #retry?: ReturnType<typeof setTimeout>;
  #retryDelay = 250;
  #retryEnabled = false;

  constructor(options: ClientOptions = {}) {
    const { backend = "websocket", url, assets, wasmUrl, timeoutMs = 5000, reconnect = false,
            character, ...config } = options;
    if (backend === "wasm") {
      if (!assets || (typeof assets !== "string" && typeof assets !== "object") || url !== undefined) {
        throw new TypeError("WASM requires assets and does not use url");
      }
      checkLocal(config);
      this.#local = { assets, wasmUrl };
    } else if (backend === "websocket" && assets === undefined && wasmUrl === undefined) {
      this.#url = new URL(url ?? "ws://127.0.0.1:8090/ws");
      if (!["ws:", "wss:"].includes(this.#url.protocol) || this.#url.hash) {
        throw new TypeError("Expected a ws:// or wss:// URL without a fragment");
      }
      const query = this.#url.searchParams.get("format");
      if (config.format === undefined && query !== null) {
        if (query !== "jpeg" && query !== "i420") throw new RangeError("Invalid format");
        config.format = query;
      }
    } else {
      throw new TypeError("Invalid backend or unexpected WASM options");
    }
    checkConfig(config);
    range("timeoutMs", timeoutMs, 1, 2147483647);
    this.#config = config;
    this.#character = character;
    this.#timeout = timeoutMs;
    this.#reconnect = reconnect;
  }

  get connected() { return this.#ready; }
  /** Last selected character's server snapshot, not an acknowledgement of later controls. */
  get hello() { return this.#hello?.character === this.#character ? this.#hello : undefined; }
  /** Frames replaced while subscribers were busy, summed across subscriptions this session. */
  get droppedFrames() { return this.#frames.dropped; }

  onFrame(listener: (frame: VideoFrame) => unknown) { return this.#frames.subscribe(listener); }
  onHello(listener: (hello: Hello) => unknown) { return this.#hellos.subscribe(listener); }
  onStats(listener: (stats: Stats) => unknown) { return this.#stats.subscribe(listener); }
  onWalk(listener: (event: WalkEvent) => unknown) { return this.#walks.subscribe(listener); }
  onError(listener: (error: Error) => unknown) { return this.#errors.subscribe(listener); }
  onDisconnect(listener: (error: Error) => unknown) { return this.#disconnects.subscribe(listener); }

  /** Resolve after the requested character and the first matching AVF1 frame arrive. */
  async connect(): Promise<Hello> {
    if (this.#ready && this.hello) return this.hello;
    if (this.#socket) throw new Error("Connection already in progress");
    clearTimeout(this.#retry);
    if (this.#config.format) this.#url?.searchParams.set("format", this.#config.format);
    const receiver: Receiver = {
      message: data => {
        if (this.#socket !== socket) return;
        try {
          if (typeof data === "string") this.#notification(data);
          else if (data instanceof ArrayBuffer) this.#frame(data);
          else throw new Error("Expected a text or binary message");
        } catch (error) {
          this.#report(error);
        }
      },
      disconnect: error => {
        if (this.#socket === socket) this.#end(error);
      },
    };
    const socket = this.#local
      ? openWorker(this.#local, this.#config, receiver)
      : openSocket(this.#url!, receiver);
    this.#socket = socket;
    this.#frames.dropped = 0;
    return this.#wait("connect");
  }

  /** Reject any pending operation and stop retries, including on an abnormal close event. */
  close() {
    this.#retryEnabled = false;
    clearTimeout(this.#retry);
    this.#end();
  }

  #end(error?: Error) {
    const socket = this.#socket;
    this.#socket = undefined;
    this.#ready = false;
    this.#hello = undefined;
    this.#frames.clear();
    if (this.#pending) {
      clearTimeout(this.#pending.timer);
      this.#pending.reject(error ?? new Error("Client closed"));
      this.#pending = undefined;
    }
    socket?.close();
    if (error) {
      if (this.#retryEnabled) {
        this.#retry = setTimeout(() => {
          void this.connect().catch(error => {
            if (this.#retryEnabled) this.#report(error);
          });
        }, this.#retryDelay);
        this.#retryDelay = Math.min(5000, this.#retryDelay * 2);
      }
      this.#disconnects.emit(error);
    }
  }

  #wait(operation: string) {
    this.#frames.clear();
    return new Promise<Hello>((resolve, reject) => {
      const timer = setTimeout(() => this.#end(new Error(operation + " timed out")), this.#timeout);
      this.#pending = { timer, resolve, reject };
    });
  }

  #notification(text: string) {
    const msg = parseEvent(text);
    if (!msg) return;
    if (msg.type === "stats") {
      this.#stats.emit(msg);
    } else if (msg.type === "walk") {
      if (msg.character === this.hello?.character) this.#walks.emit(msg);
    } else {
      this.#select(msg);
    }
  }

  #select(msg: Hello) {
    this.#character ??= msg.character;
    if (msg.character !== this.#character) {
      if (!msg.characters.some(c => c.id === this.#character)) {
        this.#end(new RangeError("Unknown character " + this.#character));
      } else if (!this.#hello) {
        // Keep the initial snapshot solely as a guard against repeated selection requests.
        this.#hello = msg;
        this.#send({ type: "character", id: this.#character });
      }
      return;
    }
    if (!this.hello && !this.#ready) {
      if (!this.#local && Object.keys(this.#config).length) this.#send({ ...this.#config, type: "config" });
      for (const control of this.#controls.saved.values()) {
        try {
          validate(control, msg);
        } catch (error) {
          // A server restart may have replaced a character's parts or parameter ranges.
          this.#end(asError(error));
          return;
        }
        this.#send(control);
      }
    }
    this.#hello = msg;
    this.#hellos.emit(msg);
  }

  #frame(data: ArrayBuffer) {
    const hello = this.#hello;
    if (!hello || hello.character !== this.#character) return;
    const frame = parseAvf1(data);
    const cfg = this.#config;
    if (frame.format !== (cfg.format ?? hello.config.format) ||
        frame.width !== (cfg.width ?? hello.config.width) ||
        frame.height !== (cfg.height ?? hello.config.height)) return;
    if (this.#pending) {
      clearTimeout(this.#pending.timer);
      this.#pending.resolve(hello);
      this.#pending = undefined;
      this.#ready = true;
      this.#retryEnabled = this.#reconnect;
      this.#retryDelay = 250;
    }
    this.#frames.emit(frame);
  }

  #send(command: object) {
    if (!this.#socket) throw new Error("Socket is not open");
    this.#socket.send(JSON.stringify(command));
  }

  #current() {
    if (!this.#ready || !this.#hello || this.#hello.character !== this.#character) {
      throw new Error("Await connect() or setCharacter() first");
    }
    return this.#hello;
  }

  /** Wait for matching format and dimensions. AVF1 cannot acknowledge fps or JPEG quality. */
  async configure(config: Partial<VideoConfig>): Promise<void> {
    this.#current();
    if (this.#pending) throw new Error("Another change is pending");
    checkConfig(config);
    if (this.#local) checkLocal(config);
    this.#send({ ...config, type: "config" });
    Object.assign(this.#config, config);
    await this.#wait("configure");
  }

  async setCharacter(id: string): Promise<Hello> {
    const hello = this.#current();
    if (this.#pending) throw new Error("Another change is pending");
    if (!hello.characters.some(c => c.id === id)) throw new RangeError("Unknown character " + id);
    if (id === hello.character) return hello;
    this.#send({ type: "character", id });
    this.#character = id;
    this.#controls.changeCharacter();
    return this.#wait("setCharacter");
  }

  #control(control: Control) {
    validate(control, this.#current());
    this.#send(control);
    this.#controls.remember(control);
  }

  setMode(value: Mode) { this.#control({ type: "mode", value }); }
  setPointer(x: number, y: number) { this.#control({ type: "pointer", x, y }); }
  /** A preset resets the crop. Subsequent zoom and pan are relative to it. */
  setView(view: Partial<View>) { this.#control({ ...view, type: "view" }); }
  setMotion(motion: Partial<Motion>) { this.#control({ ...motion, type: "motion" }); }
  setExpression(id: string) { this.#control({ type: "expression", id }); }
  setMouthShape(id: string) { this.#control({ type: "mouthShape", id }); }
  setParam(id: string, value: number) { this.#control({ type: "param", id, value }); }
  setPart(id: string, visible: boolean) { this.#control({ type: "part", id, visible }); }
  walk(walk: Walk) { this.#control({ ...walk, type: "walk" }); }
  reset() { this.#control({ type: "reset" }); }
}
