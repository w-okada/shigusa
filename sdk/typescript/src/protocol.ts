import type { VideoFormat } from "./frame.js";

export interface VideoConfig {
  format: VideoFormat;
  width: number;
  height: number;
  fps: number;
  threads: number;
  simd: boolean;
  maxError: number;
  jpegQuality: number;
}

export type ViewPreset = "full" | "portrait" | "face";
export interface View {
  preset?: ViewPreset;
  /** Defaults to hasPaintedViews. Unsupported characters always use classic turns (up to ±21°). */
  painted?: boolean;
  zoom: number;
  panX: number;
  panY: number;
}
export function isViewPreset(value: unknown): value is ViewPreset {
  return value === "full" || value === "portrait" || value === "face";
}
export interface Motion { autoBlink: boolean; breath: boolean; sway: boolean }
export type Mode = "pointer" | "manual" | "demo";
export interface Walk {
  action?: "walk" | "stop" | "forward" | "reset";
  speed?: number;
  softness?: number;
}

export interface Hello {
  type: "hello";
  /** Version of the connected native or WASM renderer. */
  version?: string;
  character: string;
  characters: readonly { id: string; name: string }[];
  canvas: readonly [number, number];
  hasPaintedViews?: boolean;
  parts: readonly { id: string; visible: boolean }[];
  params: readonly { id: string; min: number; max: number; default: number; maxDegrees?: number }[];
  /** Resting ear positions by expression, screen left then right. */
  earPoses?: Readonly<Record<string, readonly [number, number]>>;
  expressions: readonly string[];
  mouthShapes: readonly string[];
  /** Six-step approach and manual leg controls. */
  canWalk: boolean;
  /** Includes portraits that can play the upper-body walk cycle. */
  canWalkInPlace?: boolean;
  cores: number;
  config: VideoConfig;
  view: View;
}

export interface WalkEvent {
  type: "walk";
  character: string;
  action: "stop" | "walk" | "forward";
}

export interface Stats {
  type: "stats";
  width: number;
  height: number;
  format: VideoFormat;
  jpegQuality: number;
  fps: number;
  dropped: number;
  bytesPerFrame: number;
  deformMs: number;
  rasterMs: number;
  encodeMs: number;
  processCpuPercent: number | null;
}

export function range(name: string, n: unknown, min: number, max: number): asserts n is number {
  if (typeof n !== "number" || !Number.isFinite(n) || n < min || n > max) {
    throw new RangeError(name + " must be in [" + min + ", " + max + "]");
  }
}

export function checkConfig(config: Partial<VideoConfig>) {
  for (const [key, value] of Object.entries(config)) {
    switch (key) {
      case "format":
        if (value !== "jpeg" && value !== "i420") throw new RangeError("Invalid format");
        break;
      case "simd":
        if (typeof value !== "boolean") throw new TypeError("Invalid simd");
        break;
      case "maxError":
        range(key, value, 0, 4);
        break;
      case "width": case "height":
        range(key, value, 64, 2048);
        if (value % 2 !== 0) throw new RangeError(key + " must be even");
        break;
      case "fps": case "threads": case "jpegQuality":
        range(key, value, 1, { fps: 120, threads: 32, jpegQuality: 100 }[key]);
        if (!Number.isInteger(value)) throw new RangeError(key + " must be an integer");
        break;
      default:
        throw new TypeError("Unknown config field " + key);
    }
  }
}

function object(value: unknown): value is Record<string, unknown> {
  return !!value && typeof value === "object" && !Array.isArray(value);
}

function strings(value: unknown) {
  return Array.isArray(value) && value.every(x => typeof x === "string");
}

function numbers(value: Record<string, unknown>, ...keys: string[]) {
  return keys.every(k => Number.isFinite(value[k]));
}

/** Ignore future notification kinds. Reject malformed known messages before updating state. */
export function parseEvent(text: string): Hello | WalkEvent | Stats | undefined {
  const msg: unknown = JSON.parse(text);
  if (!object(msg) || typeof msg.type !== "string") throw new Error("Invalid notification");
  switch (msg.type) {
    case "hello":
      if (typeof msg.character === "string" && typeof msg.canWalk === "boolean" &&
          (msg.version === undefined || typeof msg.version === "string") &&
          (msg.canWalkInPlace === undefined || typeof msg.canWalkInPlace === "boolean") &&
          Array.isArray(msg.characters) && msg.characters.every(c =>
            object(c) && typeof c.id === "string" && typeof c.name === "string") &&
          msg.characters.some(c => c.id === msg.character) &&
          Array.isArray(msg.parts) && msg.parts.every(p =>
            object(p) && typeof p.id === "string" && typeof p.visible === "boolean") &&
          Array.isArray(msg.params) && msg.params.every(p =>
            object(p) && typeof p.id === "string" && numbers(p, "min", "max", "default") &&
            (p.maxDegrees === undefined || numbers(p, "maxDegrees"))) &&
          (msg.earPoses === undefined || (object(msg.earPoses) && !Array.isArray(msg.earPoses) &&
            Object.values(msg.earPoses).every(pair => Array.isArray(pair) && pair.length === 2 &&
              pair.every(v => Number.isFinite(v) && Math.abs(v) <= 1)))) &&
          Array.isArray(msg.canvas) && msg.canvas.length === 2 && msg.canvas.every(Number.isFinite) &&
          strings(msg.expressions) && strings(msg.mouthShapes) && Number.isFinite(msg.cores) &&
          object(msg.view) && numbers(msg.view, "zoom", "panX", "panY") &&
          (msg.hasPaintedViews === undefined || typeof msg.hasPaintedViews === "boolean") &&
          (msg.view.painted === undefined || typeof msg.view.painted === "boolean") &&
          (msg.view.preset === undefined || isViewPreset(msg.view.preset)) &&
          object(msg.config) && numbers(msg.config, "width", "height", "fps", "threads", "maxError", "jpegQuality") &&
          typeof msg.config.simd === "boolean" && (msg.config.format === "jpeg" || msg.config.format === "i420")) {
        return msg as unknown as Hello;
      }
      break;
    case "stats":
      if (numbers(msg, "width", "height", "fps", "jpegQuality", "dropped", "bytesPerFrame",
                  "deformMs", "rasterMs", "encodeMs") &&
          (msg.format === "jpeg" || msg.format === "i420") &&
          (msg.processCpuPercent === null || Number.isFinite(msg.processCpuPercent))) {
        return msg as unknown as Stats;
      }
      break;
    case "walk":
      if (typeof msg.character === "string" &&
          (msg.action === "walk" || msg.action === "stop" || msg.action === "forward")) {
        return { type: "walk", character: msg.character, action: msg.action };
      }
      break;
    default:
      return undefined;
  }
  throw new Error("Invalid " + msg.type + " notification");
}
