# @shigusa/client

English · [日本語](../../docs/i18n/ja/sdk.md) · [简体中文](../../docs/i18n/zh-Hans/sdk.md) · [繁體中文](../../docs/i18n/zh-Hant/sdk.md) · [한국어](../../docs/i18n/ko/sdk.md) · [Español](../../docs/i18n/es/sdk.md) · [Português (Brasil)](../../docs/i18n/pt-BR/sdk.md) · [Français](../../docs/i18n/fr/sdk.md) · [Deutsch](../../docs/i18n/de/sdk.md) · [Italiano](../../docs/i18n/it/sdk.md) · [Русский](../../docs/i18n/ru/sdk.md) · [العربية](../../docs/i18n/ar/sdk.md) · [हिन्दी](../../docs/i18n/hi/sdk.md) · [Bahasa Indonesia](../../docs/i18n/id/sdk.md) · [Bahasa Melayu](../../docs/i18n/ms/sdk.md) · [বাংলা](../../docs/i18n/bn/sdk.md)

This is the TypeScript SDK common to WebSocket delivery and local drawing by WebAssembly (WASM). This is an ESM package for Node.js 22 or later and Module Worker compatible browsers. Includes type definition and WASM, no additional npm dependencies at runtime.

## Embed in Application

Run [Download the latest version from GitHub Releases](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) and place `shigusa-client.tgz` in the same location as `package.json` in the application. No expansion or Rust installation is required.

```sh
npm install ./shigusa-client.tgz
```

### Build a package from source

Prepare Rust and Node.js 22 or higher, and run in the Shigusa repository.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copy the generated `shigusa-client-0.3.1.tgz` to your application project and install it on the application side. Publication to the npm registry is not required.

```sh
npm install ./shigusa-client-0.3.1.tgz
```

If you are developing on the same machine, you can run `npm ci && npm run build` on the SDK side and use it as `npm install /path/to/shigusa/sdk/typescript` on the application side. Rebuild the SDK after changing the source.

<a id="wasm"></a>

## Draw locally in WASM

Copy the attached `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` to the `assets/ito/` of the application. The tgz of the SDK does not contain character material.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", fps: 30,
});
avatar.onFrame(frame => console.log(frame.frameId, frame.payload.byteLength));
await avatar.connect();
avatar.setMode("demo");
// Call avatar.close() when done.
```

- The relative path of Node.js is the working directory standard for the process. You can also specify `file:` URLs and HTTP(S) URLs.
- The browser resolves the URL of the material based on the page to be distributed. For static distribution, place `dist/` as it is and import it from `./dist/index.js`. Please also provide `worker.js` and `shigusa.wasm`. You can specify WASM in another location as `wasmUrl`. Be careful with the public scope, as the browser will retrieve the PNG.
- `assets` specifies the directory where `avatar.json` is stored. The directory name at the end is the ID. If multiple, specify `assets: { ito: "./assets/ito", other: "./assets/other" }` and select `character` or `setCharacter()`. All materials are loaded on connection, so adjust `timeoutMs` if large.
- `url` of WebSocket is omitted. Each client starts one dedicated worker and exits at `close()`. WASM is fixed to `threads: 1` and `simd: false`. `processCpuPercent` is `null`. JPEG uses the jpeg-encoder of Rust, and the native version uses libjpeg-turbo, so the compression results are different.

## Video and controls

If you use WebSocket, start the server. `backend: "websocket"` can be omitted.

```ts
import { ShigusaClient, type VideoFrame } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648,
  height: 864,
  fps: 30,
  reconnect: true,
});

avatar.onError(console.error);
avatar.onDisconnect(error => console.warn(error.message));
avatar.onStats(stats => console.log(stats.fps, stats.dropped, avatar.droppedFrames));

const unsubscribe = avatar.onFrame((frame: VideoFrame) => {
  if (frame.format !== "i420") return;
  // Pass the frame to your app. Return the Promise for async work.
  console.log(frame.frameId, frame.timestampUs, frame.width, frame.height, frame.payload.length);
});

const hello = await avatar.connect();
console.log(hello.character, hello.expressions);
avatar.setMode("manual");
avatar.setExpression("smile");
avatar.setParam("headYaw", 1);    // Turn 45° to screen right when supported and enabled.
avatar.setParam("bodyYaw", 0.5);  // Turn the torso 22.5° to screen right.
avatar.setMouthShape("a");

// Call this when leaving the room.
function stop() {
  unsubscribe();
  avatar.close();
}
```

### Face and upper body orientation

In manual mode, you can specify `headYaw` and `bodyYaw` independently. Both are `-1` on the left of the screen, `0` on the front and `1` on the right. Each value is based on the face. For example, to return the body to the right and only the face to the front, call `avatar.setParam("headYaw", 0)`. Automatic blink, expression, mouth shape, and lip sync by `mouthOpen` can be used during rotation.

`hello.hasPaintedViews` indicates whether the material for 45° left and right is available. In the corresponding character, `hello.view.painted` is initially `true`, and the maximum angle is 45° left or right. In case of non-compliance, `painted: true` is sent but `false` remains, and the upper limit of the face is 21°. The upper limit of faces can be changed for each character. You can get the upper limit in degrees with `hello.params.find(p => p.id === "headYaw")?.maxDegrees`. Old servers omitted this field. In the tracking and demo mode, the direction is automatically controlled.

`avatar.setView({ painted: false })` allows you to switch all characters to conventional drawing. The upper limit of the face is 21° left and right (the value if the character's setting is smaller than this). The body represents the orientation by width and position, `maxDegrees` of `bodyYaw` is omitted. `onHello` can receive the maximum after switching. Returns to standard drawing in `painted: true`. When specifying `preset`, omission of `painted` will return to the initial values for each character. To continue drawing as usual, specify it as `avatar.setView({ preset: "face", painted: false })`.

When `painted` is on and `hello.hasPaintedViews === true` is on, `full` , `portrait` , and `face` can use front-facing and 45° left-right original drawings. In the old `layers-v1` format, the base of the face and the trunk are separately interlaced. In WASM, you should also distribute `parts/turn_face_left.png` , `parts/turn_face_right.png` , `parts/turn_torso_left.png` and `parts/turn_torso_right.png`.

The `keyed-v1` of the newly generated figure, selected with 45° left and right, uses `parts/turn_head.png`, `parts/turn_torso_left.png`, and `parts/turn_torso_right.png`, which capture the left and right oblique faces. In WASM, distribute all three and keep `headTurn` in `avatar.json`.

The included 「いと」 uses its own drawing. The original drawing is used both when walking on the spot and when moving forward. When the whole body is shown or zoom out to the waist, use a 45-degree left and right full-body drawing, and draw the skirt's hem, knee, and shoe's side in accordance with the body orientation. When moving forward, the direction of movement is in the direction of the camera. When changing the display state of a part, the front part is deformed and drawn while maintaining the upper limit of the angle. If you use WASM, you should distribute `preview.png` , `parts/turn_left.png` and `parts/turn_right.png` in addition to `ito-v2`, `parts/turn_full_left.png` and `parts/turn_full_right.png`.

### Frame ownership and time

- `frame.payload` is `Uint8Array` excluding the AVF1 header. All listeners refer to the same data. Treat it as read-only. `payload.buffer` also contains headers.
- Use API where a front-end offset of 0 is required, or `frame.copyPayload()` for transferring ownership. In I420, Y, U, and V are lined without gaps, and the length is `width * height * 3 / 2`. This is a single image that can be decoded by JPEG on its own.
- `frameId` and `timestampUs` are both `bigint`. The number starts with 1 for each connection, and is missing due to abandonment or configuration changes. Time is the incremental clock (µs) of the server or worker drawing start. When reconnecting, reset the difference criteria.
- The conversion of WebRTC to video frames, track management, synchronization with audio, and interpolation processing are implemented on the application side that imports the SDK. The video size is obtained from each frame.
- If you received the message in your previous WebSocket, you can import only `parseAvf1(packet)`. The arguments are `ArrayBuffer` or `Uint8Array` (including the buffer of Node.js). Send exceptions for invalid headers and sizes.

## Connections and Notifications

| API | Action |
| --- | --- |
| `new ShigusaClient(options?)` | The default URL is `ws://127.0.0.1:8090/ws`. The order of priority for the format is `format`, URL query, server default JPEG. Specify ID and video settings at the top level arbitrarily for `character`. |
| `await connect()` | Wait for hello from the selected character and the first image matching the specified format and size, and return `Hello`. If necessary, subscriber can also subscribe to the top video before connection. |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | Partial update. We wait for a frame that matches the format and size after the change. The application is not guaranteed because fps, quality, etc. cannot be verified in AVF1. |
| `await setCharacter(id)` | Wait for hello and video after selection, return `Hello`. Returns the current hello without re-selecting if the same ID is used. |
| `connected` / `hello` | Information about the last target character received, whether or not it is ready to connect. hello does not represent the current value of all operations. |
| `onHello` / `onStats` / `onWalk` | Information about the selected character, aggregation every about 1 second, and notification of walking status. The hello message is also sent when the character list is updated. |
| `onFrame` | Calls frame by frame. During the processing of a Promise returned by a listener, only the latest one is held for that listener. |
| `droppedFrames` | The number of copies replaced while waiting for processing. Initialization per connection by the total of all subscriptions. The number of server or worker side destructions is `stats.dropped`. |
| `onError` / `onDisconnect` | It notifies errors such as parsing and subscription processing, and unintended disconnection. Failure of connection and configuration changes will be treated as a denial of promise even by the caller. |
| `close()` | The process and retry during the retention are interrupted and cut off. The same instance can be used for manual reconnection. |

Each `on…(listener)` returns a unsubscribe function. The subscription will continue after reconnecting. Does not interrupt the application-side processing of already running applications.

Wait for connections, configuration changes, and character selections one by one. The default value for `timeoutMs` is 5,000 ms each. Close unconfirmed connections when timeout. The video settings range is an even number of width and height 64 to 2048, fps is 1 to 120, threads is 1 to 32, maxError is 0 to 4, jpegQuality is 1 to 100, and simd is true or false.

`reconnect: true` will try again after the initial successful connection, with an unexpected disconnection doubling the wait time from 250 ms to a maximum of 5 seconds. The default is off. Return an error to the application when the initial connection fails. When reconnecting, the character and video settings are respecified, and the last action sent is restored. Does not restore reruns of forward movements, walking positions, or animation times.

## Operations

Use after connection is completed. Invalid IDs and out-of-range numbers will be exceptioned before sending. The server does not return a success response for each operation.

| Method | Specification examples and uses |
| --- | --- |
| `setMode("manual")` | `pointer` (default), `manual`, `demo`. Manual is used when the bot specifies face orientation, etc. |
| `setPointer(0.3, -0.2)` | x and y are −1 to 1 respectively. Right and top are correct. |
| `setView({ preset: "portrait" })` | `full` (full body), `portrait` (portrait), `face` (face). The `portrait` is used when connecting and when switching characters. Re-selecting will reset the fine-tuning. |
| `setView({ zoom: 1.2, panY: -0.4 })` | Adjusts the angle of the selected image to the standard. Zoom is 0.2 to 4, panX and panY are −2 to 2. |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | Partial update of the automatic operation. Manual is also valid. |
| `setExpression("smile")` | Choose from `hello.expressions`. |
| `setMouthShape("rest")` | Choose from `hello.mouthShapes`. In terms of mouth shape and expression, the setting of the mouth specified later is given priority. |
| `setParam("mouthOpen", 0.5)` | Use the ID and range of `hello.params`. If the mouth angle is maintained, only the opening is changed. |
| `setPart("hair_back", false)` | The ID of `hello.parts` and the displayed true or false value. |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | If `hello.canWalkInPlace` or `hello.canWalk` is true, walk, stop, and reset can be used. `hello.canWalk` is required for manual operation of forward and foot. The velocity of 0.5 to 1.8, softness of 0 to 1. |
| `reset()` | Initialization of manual values, preset transition and walking. The settings of view, mode, part display, and automatic action are maintained. |

## Development and testing

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

The real server test selects the existing characters of the connected host in sequence within its own session. No generation API used.

`test:parity` is a different output size with three different angles, and byte compares I420 with manual pose. `bench` measures WASM, and if you specify `SHIGUSA_URL`, the native version is also measured. Please register the included 「いと」 with the original ID on the server. Run `uv run ../../tools/verification/wasm.py` after `uv run --with playwright playwright install chromium` to verify the browser.

<a id="measurements"></a>

### Measurement case

Linux x64, Core i9-14900KF, Node.js 24.22.1, included 「いと」, full body, demo, 648 × 864, 30 fps, drawing 1 thread, JPEG quality 85. This is an average of about 3 seconds, excluding the interval immediately after startup. Processing time is the sum of transformation, drawing, and encoding, not including transfer or application-side processing.

| Runtime | I420 | JPEG |
| --- | ---: | ---: |
| Native (WebSocket) | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

On Chromium 158 on the same machine, WASM's I420 was 9.14 ms (30.2 fps) and JPEG's 12.55 ms (30.0 fps) at about one second after warm-up. The values vary with CPU, browser, material, and number of simultaneous executions.
