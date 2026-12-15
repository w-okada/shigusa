"use strict";

function rawRenderer(canvas) {
  const gl = canvas.getContext("webgl", { alpha: false, antialias: false });
  if (!gl) return null;
  const program = gl.createProgram();
  function shader(type, code) {
    const s = gl.createShader(type);
    gl.shaderSource(s, code);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS))
      throw Error(gl.getShaderInfoLog(s));
    gl.attachShader(program, s);
  }
  shader(
    gl.VERTEX_SHADER,
    `attribute vec2 p;
varying vec2 uv;
void main(){gl_Position=vec4(p,0.,1.);uv=vec2(0.5)+p*vec2(0.5,-0.5);}`,
  );
  shader(
    gl.FRAGMENT_SHADER,
    `precision highp float;
varying vec2 uv;
uniform sampler2D Y,U,V;
void main(){
 float y=1.164*(texture2D(Y,uv).r-16./255.);
 float u=texture2D(U,uv).r-0.5,v=texture2D(V,uv).r-0.5;
 gl_FragColor=vec4(y+1.596*v,y-0.392*u-0.813*v,y+2.017*u,1.);
}`,
  );
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS))
    throw Error(gl.getProgramInfoLog(program));
  gl.useProgram(program);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(
    gl.ARRAY_BUFFER,
    new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]),
    gl.STATIC_DRAW,
  );
  const loc = gl.getAttribLocation(program, "p");
  gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  for (const [i, key] of Array.from("YUV").entries()) {
    gl.activeTexture(gl.TEXTURE0 + i);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    for (const param of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER])
      gl.texParameteri(gl.TEXTURE_2D, param, gl.LINEAR);
    for (const param of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T])
      gl.texParameteri(gl.TEXTURE_2D, param, gl.CLAMP_TO_EDGE);
    gl.uniform1i(gl.getUniformLocation(program, key), i);
  }
  let textureWidth = 0, textureHeight = 0;
  return (data, w, h) => {
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
      gl.viewport(0, 0, w, h);
    }
    let offset = 0;
    for (let i = 0; i < 3; i++) {
      const x = i ? w / 2 : w,
        y = i ? h / 2 : h;
      gl.activeTexture(gl.TEXTURE0 + i);
      if (textureWidth !== w || textureHeight !== h)
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.LUMINANCE, x, y, 0,
          gl.LUMINANCE, gl.UNSIGNED_BYTE, null);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, x, y, gl.LUMINANCE,
        gl.UNSIGNED_BYTE, data.subarray(offset, offset + x * y));
      offset += x * y;
    }
    textureWidth = w;
    textureHeight = h;
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  };
}

function parseFrame(buffer) {
  if (buffer.byteLength < 32) return null;
  const header = new DataView(buffer);
  const format = header.getUint8(4),
    headerSize = header.getUint8(5),
    flags = header.getUint16(6, true),
    w = header.getUint16(8, true),
    h = header.getUint16(10, true),
    n = header.getUint32(12, true);
  if (
    header.getUint32(0) !== 0x41564631 || headerSize < 32 || flags !== 0 ||
    format > 1 || !w || !h || (w | h) & 1 ||
    !n || n !== buffer.byteLength - headerSize ||
    (format === 0 && n !== w * h * 1.5)
  ) return null;
  return {
    id: header.getBigUint64(16, true),
    time: header.getBigUint64(24, true),
    jpeg: format === 1, w, h,
    payload: new Uint8Array(buffer, headerSize, n),
  };
}

// Each WebSocket has independent frame IDs, decode work, canvases and statistics.
function createPlayer(tile) {
  const canvas = tile.querySelector(".jpeg");
  const rawCanvas = tile.querySelector(".raw");
  const stream = tile.querySelector(".stream");
  const context = canvas.getContext("2d", { alpha: false });
  let drawRaw, values = null;
  let epoch = 0, decoding = false, received = 0;
  let displayed = 0,
    decodeMs = 0,
    last = performance.now();
  // A JPEG decode can span refresh cycles. Keep just the newest waiting
  // frame and invalidate an in-flight decode when the session changes.
  let pending = null, animation = null;
  let frameId = 0n, timestampUs = 0n, intervalMs = null;
  function flushFrames() {
    epoch++;
    pending = null;
    if (animation !== null) cancelAnimationFrame(animation);
    animation = null;
  }
  function present() {
    animation = null;
    if (decoding) {
      animation = requestAnimationFrame(present);
      return;
    }
    const frame = pending;
    pending = null;
    display(frame);
  }
  function enqueue(buffer) {
    received += buffer.byteLength;
    const frame = parseFrame(buffer);
    if (!frame || frame.id <= frameId || frame.time < timestampUs ||
        frame.jpeg !== ($("format").value === "jpeg") ||
        frame.w !== +$("size").value || frame.h !== (frame.w * 4) / 3) return;
    if (frameId) {
      intervalMs = Number(frame.time - timestampUs) / Number(frame.id - frameId) / 1000;
    }
    frameId = frame.id;
    timestampUs = frame.time;
    pending = frame;
    if (animation === null) animation = requestAnimationFrame(present);
  }
  async function display({ jpeg, w, h, payload }) {
    if (jpeg) {
      const start = performance.now(), current = epoch;
      decoding = true;
      let bitmap;
      try {
        bitmap = await createImageBitmap(new Blob([payload], { type: "image/jpeg" }));
        if (epoch !== current || bitmap.width !== w || bitmap.height !== h) return;
        decodeMs += performance.now() - start;
        if (canvas.width !== w || canvas.height !== h) {
          canvas.width = w;
          canvas.height = h;
        }
        context.drawImage(bitmap, 0, 0);
      } catch (err) {
        console.warn(t("decodeFailed"), err);
        return;
      } finally {
        bitmap?.close();
        decoding = false;
      }
    } else {
      drawRaw(payload, w, h);
    }
    canvas.hidden = !jpeg;
    rawCanvas.hidden = jpeg;
    displayed++;
    const info = w + " × " + h + "  /  " + (jpeg ? "JPEG" : "I420 RAW");
    if (stream.textContent !== info) stream.textContent = info;
  }
  function stats(s) {
    const now = performance.now(),
      ms = (x) => x.toFixed(2) + " ms";
    values = {
      stream: s.fps.toFixed(1) + " fps",
      display: ((displayed * 1000) / (now - last)).toFixed(1) + " fps",
      CPU:
        s.processCpuPercent == null
          ? "—"
          : s.processCpuPercent.toFixed(1) + " %",
      dropped: String(s.dropped),
      deform: ms(s.deformMs),
      raster: ms(s.rasterMs),
      encode: ms(s.encodeMs),
      decode: s.format === "jpeg" ? ms(decodeMs / Math.max(1, displayed)) : "—",
      frameSize: (s.bytesPerFrame / 1024).toFixed(1) + " KiB",
      bandwidth: ((received * 8) / (now - last) / 1000).toFixed(1) + " Mbps",
      frameId: frameId ? String(frameId) : "—",
      interval: intervalMs === null ? "—" : ms(intervalMs),
    };
    last = now;
    displayed = decodeMs = received = 0;
  }
  function reset() {
    flushFrames();
    frameId = timestampUs = 0n;
    intervalMs = values = null;
    last = performance.now();
    displayed = decodeMs = received = 0;
    stream.textContent = t("waiting");
    context.clearRect(0, 0, canvas.width, canvas.height);
    rawCanvas.hidden = true;
    canvas.hidden = false;
  }
  return {
    canvas, rawCanvas, stream, enqueue, stats, reset, flushFrames,
    get values() { return values; },
    get displayed() { return displayed; },
    get frameId() { return frameId; },
    get timestampUs() { return timestampUs; },
    get intervalMs() { return intervalMs; },
    enableRaw() { return drawRaw ??= rawRenderer(rawCanvas); },
    dispose() {
      flushFrames();
      if (drawRaw) rawCanvas.getContext("webgl").getExtension("WEBGL_lose_context")?.loseContext();
    },
  };
}
