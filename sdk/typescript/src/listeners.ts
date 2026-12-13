import type { VideoFrame } from "./frame.js";

type Listener<T> = (value: T) => unknown;

export class Signal<T> {
  private readonly listeners = new Set<Listener<T>>();

  constructor(private readonly report: Listener<unknown> = console.error) {}

  subscribe(listener: Listener<T>) {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  }

  emit(value: T) {
    for (const listener of this.listeners) {
      try {
        const result = listener(value);
        if (result) Promise.resolve(result).catch(this.report);
      } catch (error) {
        this.report(error);
      }
    }
  }
}

interface Sink {
  listener: Listener<VideoFrame>;
  busy: boolean;
  pending?: VideoFrame;
}

/** Each async consumer gets its own single-slot queue. Fast consumers never wait for slow ones. */
export class Frames {
  private readonly sinks = new Set<Sink>();
  dropped = 0;

  constructor(private readonly report: Listener<unknown>) {}

  subscribe(listener: Listener<VideoFrame>) {
    const sink: Sink = { listener, busy: false };
    this.sinks.add(sink);
    return () => {
      sink.pending = undefined;
      this.sinks.delete(sink);
    };
  }

  clear() {
    for (const sink of this.sinks) sink.pending = undefined;
  }

  emit(frame: VideoFrame) {
    for (const sink of this.sinks) {
      if (sink.busy) {
        if (sink.pending) this.dropped++;
        sink.pending = frame;
      } else {
        void this.deliver(sink, frame);
      }
    }
  }

  private async deliver(sink: Sink, frame: VideoFrame) {
    sink.busy = true;
    do {
      sink.pending = undefined;
      try {
        const result = sink.listener(frame);
        if (result instanceof Promise || (result && typeof result === "object" && "then" in result)) {
          await result;
        }
      } catch (error) {
        this.report(error);
      }
      if (!sink.pending) break;
      frame = sink.pending;
    } while (true);
    sink.busy = false;
  }
}
