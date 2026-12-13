export type VideoFormat = "i420" | "jpeg";

export interface VideoFrame {
  readonly format: VideoFormat;
  readonly width: number;
  readonly height: number;
  readonly frameId: bigint;
  /** Render start on the server's monotonic clock, in microseconds. */
  readonly timestampUs: bigint;
  /** Shared view without the AVF1 header. Treat as read-only. */
  readonly payload: Uint8Array;
  /** Contiguous, independently owned bytes with byteOffset === 0. */
  copyPayload(): Uint8Array;
}

function copyPayload(this: VideoFrame) {
  return new Uint8Array(this.payload);
}

/** Decode a complete WebSocket binary message. The legacy 16-byte header is unsupported. */
export function parseAvf1(input: ArrayBuffer | Uint8Array): VideoFrame {
  const packet = input instanceof Uint8Array ? input : new Uint8Array(input);
  const v = new DataView(packet.buffer, packet.byteOffset, packet.byteLength);
  if (v.byteLength < 32 || v.getUint32(0) !== 0x41564631) {
    throw new Error("Invalid AVF1 header");
  }
  const format = v.getUint8(4);
  const offset = v.getUint8(5);
  const flags = v.getUint16(6, true);
  const width = v.getUint16(8, true);
  const height = v.getUint16(10, true);
  const size = v.getUint32(12, true);
  if (format > 1 || flags !== 0 || offset < 32 || !size || offset + size !== v.byteLength) {
    throw new Error("Unsupported or truncated AVF1 frame");
  }
  if (width < 64 || width > 2048 || width % 2 || height < 64 || height > 2048 || height % 2 ||
      (format === 0 && size !== width * height * 3 / 2)) {
    throw new Error("Invalid AVF1 dimensions or I420 size");
  }
  return {
    format: format === 0 ? "i420" : "jpeg",
    width, height,
    frameId: v.getBigUint64(16, true),
    timestampUs: v.getBigUint64(24, true),
    payload: packet.subarray(offset),
    copyPayload,
  };
}
