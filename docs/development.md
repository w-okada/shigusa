# Shigusa Development Guide

English · [日本語](i18n/ja/development.md) · [简体中文](i18n/zh-Hans/development.md) · [繁體中文](i18n/zh-Hant/development.md) · [한국어](i18n/ko/development.md) · [Español](i18n/es/development.md) · [Português (Brasil)](i18n/pt-BR/development.md) · [Français](i18n/fr/development.md) · [Deutsch](i18n/de/development.md) · [Italiano](i18n/it/development.md) · [Русский](i18n/ru/development.md) · [العربية](i18n/ar/development.md) · [हिन्दी](i18n/hi/development.md) · [Bahasa Indonesia](i18n/id/development.md) · [Bahasa Melayu](i18n/ms/development.md) · [বাংলা](i18n/bn/development.md)

[Launch and download](../README.md) · [Operating guide](guide.md) · [SDK](#typescript) · [Generation](#create) · [Distribution](#packaging) · [Verification](#tests)

<a id="build"></a>

## Build from source

Run from the project root.

Verified in Rust 1.96. The build requires CMake and the C compiler for compiling libjpeg-turbo. On × 86 / × 86-64, installing NASM before build enables SIMD optimization for JPEG. The Python and API keys are not needed if you only want to move the accompanying character.

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

Open [http://localhost:8090/](http://localhost:8090/). First, follow the pointer. You can try the conversation with "Demo" and the parameters with "Manual". To manually change the breathing, turn off "Breathing".

## Project layout

Shigusa is a distribution system that creates 2D avatars from a picture or text and runs them in a browser. There are two ways to run the Rust drawing engine on a server and distribute it in WebSocket, and one way to run it as WebAssembly (WASM) in a browser or in the Node.js worker. The default browser configuration is JPEG (quality 85). You can also choose uncompressed I420 RAW for video processing.

| Directory | Content |
| --- | --- |
| [core/](../core/) | Common Library `shigusa-core`. Materials, Animation, Drawing, Operations, I420 and AVF1 |
| [wasm/](../wasm/) | `shigusa-wasm` runs on the SDK worker. JPEG is compressed by Rust |
| [server/](../server/) | Rust executable files `shigusa`, viewer, character material, drawing test |
| [sdk/typescript/](../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 The application can receive video and control the avatar. |
| [tools/shigusa-gen/](../tools/shigusa-gen/) | Python package `shigusa_gen`. Material generation, inspection and transformation. |
| [tools/verification/](../tools/verification/) | Verify the streaming and browser operation. |
| [docs/sdk.html](sdk.html?lang=en) | TypeScript SDK Guide. Import procedures, execution samples, API reference |
| `work/` | Generating data and logs. Created at runtime, excluded from Git management |

## Rendering and assets

Operating Face and Body Orientation switches to manual mode. The face and upper body can be rotated together by 'left', 'front', or 'right', and the angle of each can be adjusted by two sliders. The face can be moved up to 45° for a person with left and right material, and up to 21° for a person with frontal material only. You can also use the blink, expression, and mouth shape while rotating. If multiple people have different maximum face angles, display the proportions to their respective upper limits.

The angle of view at the initial connection and when switching characters in single player mode is **Portrait**. You can toggle **Full body, portrait, face** with "Angle". The streaming resolution remains unchanged. You can adjust the magnification and position in "Angle fine-tuning and parameters" and reset the adjustment by selecting the same angle again.

**Use 45° drawing** is initially on only for the corresponding character. If there is no material, it will be off and grayed out. In the multiplayer mode, it shows the match status of the selected character, and the action is reflected to all the corresponding characters. If you turn this off, all characters will switch to conventional drawing using front material. The face is 21° maximum left and right manually, and about 17.9° maximum pointer tracking. The body represents direction by changing its width and position, and the slider displays deformation intensity from -100 to 100%. The checked state remains even when the angle is changed.

When it is off, the front hair overlaps with the side hair and the left and right side hair reaches to the jaw. Short hair and cat ears are excluded. The depth coefficient of the face is 0.45 for standard and 0.43 for 「いと」. `tuning.classicYawHeight` (0-1) of `avatar.json` can only be adjusted when off. Decreasing the value reduces the lateral movement of the eyes and nose when shaking the face. When omitted, the explicit `tuning.yawHeight` is overridden by the default value.

In 「いと」, when on, the front and left and right images are interposed in any angle of the body, portrait, or face. The original drawing is used both when walking on the spot and when moving forward. When the whole body is shown or zoom out to the waist, use a 45-degree left and right full-body drawing, and draw the skirt's hem, knee, and shoe's side in accordance with the body orientation. When moving forward, the direction of movement is in the direction of the camera. When changing the display state of a part, the front part is deformed and drawn while maintaining the upper limit of the angle.

The drawing of 「いと」 uses a dedicated corresponding point and `avatar.json` uses `"portraitRig": "ito-v2"`. Distribute the original `preview.png` and `parts/turn_left.png` , `parts/turn_right.png` , `parts/turn_full_left.png` and `parts/turn_full_right.png` together. The old format `ito-v1` can also be loaded in the conventional drawing. Also included in the character ZIP. When starting the viewer with the corresponding character, the number of threads is set to a maximum of 4, depending on the logical core number of the server.

A person whose left and right ears are independent parts above the head is automatically judged by the position and size of the ears during the reading. The corresponding characters can lower or raise their ears by using the sliders on the left and right sides of "cat's ears." The ears are raised in smile or surprise, lowered in sadness or anger, and only one ear is lowered in wink. If you turn off "Shake," the shaking of the ears and the occasional picking of the ears caused by head movements will stop. The ears drawn in the hair cannot be moved.

### Walking and positioning

- For the whole body walking, left and right leg parts or a whole body material drawn with left and right legs separated in the image of the trunk are used. The latter estimates the position of the foot from the transparent gap in the base of the foot with a material containing `fixedFromY`. If you can't distinguish a long dress or something like that, don't show the leg operation.
- If the walking system supports full-body walking, the left and right legs of the screen can be adjusted separately during a stop. 'Forward and backward' moves to the right, putting the foot forward, and 'knee' moves to the right, bending the knee and raising the foot.
- "Walking on the spot" continues until it stops. If you press 'Forward (6 steps)', the camera will walk from the slightly drawn corner of the screen to the front and stop automatically. Press again to play from the beginning. The speed is 0.5 to 1.8 times.
- The way of walking can be adjusted between "standard" and "smooth" by the slider. You can also switch between them with the buttons at both ends. The initial value of the screen is "Smooth". The feet are drawn to the center, and arm swings and upper body shaking are suppressed. The width of the step forward and backward is changed from the next 'forward', and otherwise can be adjusted during walking.
- 'Stop' stops walking at the current depth and returns to the manually set leg position. "Return to standing position" also initializes the foot settings and returns to the standing position in front.

Position adjustment of the oblique face is available in `keyed-v1`. The value is in pixels on a standard image of 768 X920.

### Bundled character IDs

The server includes the following 13 units. The initial display is 「いと」. This can be switched from "Character".

| Character (Preview) | Directory Name and Character ID |
| --- | --- |
| [いと](../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png) | `generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5` |
| [たろう](../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png) | `generated-6d36be2adea96a535540fdea0addd696` |
| [こと](../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png) | `generated-8c655b4b616ca31983bf7d0c5443fa26` |
| [ジン](../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png) | `generated-44d7429358c55794764c442b7c56cd37` |
| [はる](../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png) | `generated-17be3b954b50f36ad1a198a20680e7a1` |
| [とわ](../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png) | `generated-97671de03e9408916c41be3103369c9a` |
| [あい](../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png) | `generated-ca37b73be730e5b8a231a684c68e6013` |
| [かつ](../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) | `generated-f6209d46bce6a9ab8260322de4aaaf9c` |
| [ろく](../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png) | `generated-7c8503dc9f0c833af4ead0ddbd481cfe` |
| [てん](../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png) | `generated-6025b19ec0ea79089234d1925f9d366f` |
| [りき](../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png) | `generated-dece78369b246b11fad03a511aab6443` |
| [ふみ](../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png) | `generated-462cbe1076b70d96e3c6abeb35ce5645` |
| [かい](../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) | `generated-792e629f2e67dd18f5c0cab674e661b2` |

### Send and Receive Character ZIP

The ZIP contains `avatar.json` , reference part images, and previews. Loaded characters are saved to `imported-…/` in the material directory and are available after reboot.

 You can obtain ZIP with `GET /api/characters/<id>` and send the ZIP body with `POST /api/characters`. The `Content-Type` when sending is `application/zip`. On success, a JSON containing HTTP 201 and new `id` and `name` is returned. For LAN over LAN, both specify the code to be generated in the `X-Avatar-Code` header.

<a id="typescript"></a>

### Using the TypeScript SDK

You can import [TypeScript SDK](../sdk/typescript/README.md) from Node.js 22 or later, or from a browser application. Open [TypeScript SDK Guide](sdk.html?lang=en) in a browser for examples and how to use each method. If you use [Distributed SDK](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz), run `npm install ./shigusa-client.tgz` in the application directory. When creating an SDK from source, prepare Rust and Node.js 22 or higher, and run the following in the root of the repository.

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

Copy the generated `shigusa-client-<version>.tgz` to the application and run `npm install ./shigusa-client-*.tgz` on the application side. When the server is started, you can use ESM as follows.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({ format: "i420", width: 648, height: 864, fps: 30 });
avatar.onFrame(frame => {
  console.log(frame.frameId, frame.timestampUs, frame.payload.byteLength);
});
await avatar.connect();
avatar.setView({ preset: "portrait" });
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the app exits.
```

The default value for `backend` is `"websocket"`. To draw with the hand, change the constructor above as follows: Copy the material directories (`avatar.json` and `parts/`) to the application.

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM allows you to use the same video and operation API without starting the Shigusa server. See also [Material specification and measurement procedure](../sdk/typescript/README.md#wasm). The conversion and delivery to LiveKit and the voice synchronization are implemented on the application side. Use `frame.copyPayload()` if you want to pass only the video with a top offset of 0. See also [AVF1 frame structure](#avf1).

### Stream format and JPEG quality

You can switch between JPEG and I420 RAW for each connection in the "Transfer Format" section of the "Distribution Settings". JPEG can adjust quality from 1 to 100. When the value is lowered, the transfer volume is usually reduced. The effect can be verified by "frame capacity" and "receiving bandwidth" below the video. JPEG displays Canvas 2D, I420 RAW displays WebGL.

The external client connects to `ws://localhost:8090/ws`. To receive I420 RAW from the first binary message, specify `ws://localhost:8090/ws?format=i420` on the bot side. The `hello.config` on the connection will include `format` and `jpegQuality`. After connecting, you can still send any of the following as a text message and switch between them.

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

The initial angle of view for WebSocket and WASM is `portrait`. The `snapshot` command also uses the portrait mode if you omit `--preset`. The angle in WebSocket is specified in `{"type":"view","preset":"face"}`. It is compatible with `full` (full body), `portrait` (portrait), and `face` (face). See also [Specify and fine-tune the angle in the SDK](sdk.html?lang=en#framing).

<a id="avf1"></a>

#### AVF1 frame structure

Each WebSocket binary message is [Shigusa Unique AVF1 Header](../core/src/frame.rs) and one image. All numeric values are unsigned, and multiple byte values are little endian. **Not compatible with old 16-byte versions.** The viewer should be reloaded after the server is updated. External clients should switch from the old `compression` configuration to `format`.

| Byte Position | Field | Content |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` is I420 RAW, `1` is JPEG |
| 5 | HeaderSize | The number of bytes in the header. Now `32`. |
| 6〜7 | Flags | Booking area. Now `0`. |
| 8〜9 | Width | Width in pixels |
| 10〜11 | Height | Height in pixels |
| 12〜15 | DataSize | Number of bytes of video data excluding headers |
| 16〜23 | FrameId | Frame number starting with 1 per connection |
| 24〜31 | TimestampUs | Value of the monotonic incremental clock at drawing start (in microseconds) |

The receiving side checks `HeaderSize >= 32` and `HeaderSize + DataSize == messageLength`, and reads the video from the position of `HeaderSize`. Shortly after changing the format or resolution, you may receive a frame that is already being sent. Check the header every time. I420 is a width x height x 3/2 byte sequence of Y, U, V planes without gaps. JPEG is an image that can be decoded alone.

- `FrameId` is coded before it enters the transmission wait. The sequence continues even if you change the format, resolution, or character. A broken frame is denumered and returns to 1 when reconnected.
- `TimestampUs` is measured from a common starting point in the process, `CLOCK_MONOTONIC` in Unix systems and otherwise. This is different from the Unix time, which represents the date and time. Time comparison with a terminal that uses another clock requires standard matching. JavaScript can read both 64-bit values in `DataView.getBigUint64(offset, true)`.
- The server keeps up to two images waiting to be sent, and discards the oldest one if it is full. When updating the character information (`hello`), remove old waiting images. Control notifications and statistics are kept separate from the video. The browser leaves the latest one waiting to be drawn.
- Statistics `dropped` is the number of frames destroyed by the server during the aggregation period, and `encodeMs` is the average frame creation time including headers. The viewer's drawing interval is the time difference between the two most recent received frames divided by the number difference.

<a id="benchmarks"></a>

### CPU usage with multiple sessions

Shigusa manages avatar movement and drawing settings for each WebSocket connection. Even if the same character is selected, the video will be drawn separately for each connection.

Measured on release builds of Linux x64, Intel Core i9-14900KF, and Shigusa v0.3.0. The CPU usage in the table is the CPU time of all sessions divided by the elapsed time. 1.0 corresponds to a continuous use of one logical CPU.

| Output format | Simultaneous connections | 45° left-right draw on | Off (max 21°) | Off load reduction rate |
| --- | ---: | ---: | ---: | ---: |
| JPEG (quality 85) | 1 | 0.39 points | 0.28 points | About 29%. |
| JPEG (quality 85) | 4 | 1.10 points | 0.84 points | About 24%. |
| I420 | 1 | 0.37 points | 0.26 points | About 30 percent. |
| I420 | 4 | 1.09 points | 0.96 points | About 12 percent. |

Each connection played a demo of 「いと」 in portrait, 648 × 864, 30 fps, drawing 1 thread. Angle is the upper limit of face orientation. During the demonstration, face orientation changes. In the TypeScript SDK, it can be switched off in `avatar.setView({ painted: false })`.

Connected from Node.js to WebSocket on the same machine, waited 3 seconds after all connections were completed, and measured for 15 seconds under each condition. In all conditions, the receiving speed of each connection was about 30 fps, and there was no missing frame number. The reduction rate is calculated from CPU usage before rounding.

This does not include receiver-side processing, audio generation, and WebRTC delivery loads. The actual load varies by CPU, character, movement, resolution, and number of drawing threads.

## Server Configuration

<a id="lan"></a>

### Connect from another device

By default, all IPv4 interfaces are waiting. If the 8090 is being used by another service, start `server/` as follows:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

From a terminal on the same LAN, open the LAN-side URL (e.g. `http://192.168.0.3:8091/`) shown in the boot log. If there are multiple IP addresses, the log shows the default path address. WebSocket also uses the same host and port. Each connection has its own independent image and settings.

To limit which interface the server listens on, set `--host` to its LAN address or to `127.0.0.1` for local access only. Video streaming is not authenticated or encrypted, so use it within a trusted network. From outside the LAN, you can use existing VPN or SSH connections. If you can connect to the server via SSH, run `ssh -N -L 18091:127.0.0.1:8091 user@host` on your terminal and open `http://127.0.0.1:18091/` while connected.

### Start as Linux user service

If you run the following on `server/`, it will start as a temporary service of systemd `shigusa.service`. Please run with port 8091 free.

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

Stop is `systemctl --user stop shigusa.service`. Temporary services are not set to start automatically. If you are moving a project, stop before moving and repeat the above procedure at the destination.

### Snapshots and benchmarks

Run on `server/`. If `--character` is omitted, the top of the list will be used. When using a different character, you can specify the directory name directly below `assets/` in `--character`.

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw` (face) and `bodyYaw` (top of body) are `-1` on the left, `0` on the front and `1` on the right. If 45° left and right drawing is enabled, in the above example the face turns 45° to the right and the body turns 22.5° to the right. You can set the maximum angle of the face from 0 to 45° in `tuning.yawDegrees` of `avatar.json`. For front material only, the upper limit of the face is the smaller of this setting and 21°.

The last command generates a graphically drawn full-role test character for `assets/test/`. The server will be restarted after the addition. The options for each subcommand can be checked in `--help`.

<a id="create"></a>

## Create a character

From now on, it will run in the project's path. Python 3.11 or later and uv are required.

### Create from viewer (paid)

Detect the `tools/shigusa-gen` of the project when the server starts. You can use the normal boot commands as they are. If you want to boot from your own working directory, specify `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`. The generation requires Python 3.11 or later, uv, and server-side `GEMINI_API_KEY` or `GOOGLE_API_KEY`. The `.env` directly below the project is loaded every time it is created.

1. Open the "+ Create" next to "Character" and specify the character name and type. The new characters are generated with 2K, 9:16 full body configuration, and the creatures are generated with 2K, 3:4 full body configuration. To use 45° left and right drawing with a character, enable "Generate also material for 45° left and right drawing". The initial state is off.
2. You can select or drop an image with "From a Picture" or enter your style, appearance, etc. with "From Prompt". Still images can be PNG, JPEG, or WebP (10 MiB, 8192 px long, up to 24 megapixels), and text can be up to 2000 characters. The image will be oriented correctly, remove metadata, and converted to a PNG with a long edge of less than 2048 px.
3. If you open a loopback URL such as `http://127.0.0.1:8091/` on the server, no code is required. To create and restart from a LAN address, enter the code for generating an `work/generation/access-code.txt` that is automatically created by the server. The API key is not entered in the browser. HTTP does not encrypt communication contents, so use it with trusted LAN or SSH transfers.
4. Confirm the external sending and charge, and press "Start generating". Gemini API is used for creating masters and extracting parts from a single drawing. Inputs and materials are sent to Google, and retry is charged. Character image generation is 19 times from one picture, 20 times from a prompt without retry. Choosing 45° left and 45° right each increases three times, to 22 and 23 respectively. Usage is recorded in the `usage.json` of the working directory.
5. The distribution continues during the generation. In "Extracted parts", the miniature image of hair and eyes that passed the examination and the name are listed in a new order. Because some parts are separated left and right after extraction, the number of points in the image and the number of parts for drawing at completion may differ. Closing the dialog does not stop processing. If the browser and URL are the same, you can see the number of processes completed, the part name being processed, and the number of attempts even after reloading. After completion, you can toggle by pressing "Show Characters". The display of other connections will be maintained.
6. If you fail, pressing "Resume from next" will take over the saved material. The missing parts are re-checked locally against past candidates and the successful images are reused. The re-examination is free of charge. There are no available candidates, and if you generate a new image, you will be charged an API fee.

If you choose 45° left and right, after the required elements for the front are completed, the left and right faces will be combined into one image, including hair, eyes, and mouth, and the torso will be generated as one image each. In Generate API, `painted=true` is added to the query at start (`preset=human` only, default is `false`).

New characters use `"portraitRig": "keyed-v1"`, as do 「てん」, 「ろく」, 「こと」 and 「ジン」. Automatically finds the corresponding points of eyes, nose, mouth, jaw, hair from the front part and the sloping face, and saves them in `avatar.json`'s `headTurn`. Calculations and deformation checks are done on the server, and there is no additional API call. If the face orientation and corresponding points are not checked, the tilted face is tried again before proceeding to the body generation. After generation, check the outline and blinking as the character turns in each direction.

For the migration, use a ZIP containing `parts/turn_head.png` and the left and right `parts/turn_torso_left.png` and `parts/turn_torso_right.png`. Existing `layers-v1`s can also be loaded. The cat ears of 「こと」 「ジン」 can be moved individually in `earL` and `earR` even when they are tilted.

The generation is one per server process at a time. Materials, inputs, logs, and inspection results remain in `work/generation/generated-…/`. Completed characters are registered in `server/assets/generated-…/` by default, and can be chosen by all users on the same server. Do not publish the code for generating, the source image or the input text.

[I'll check the movement and fix it.](guide.md#inspect)

### Use saved layers (no charge)

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` is a setting for layering the neck and clothes according to the shape of the collar of 'akari'. `--sleeve-seams 308 652` separates the left and right sleeves drawn on the torso, preventing them from being displayed in double layers with the arms. These values are not transferred to other materials, and are specified only if necessary for the material.

This example is useful if you have `work/akari/` at hand. To protect the adjusted streaming material, output the conversion results to `work/akari-preview/`. `work/akari/` is local work data. Keep this file because it contains the master copy, all trials, layers, and usage. Only converted material will be used for distribution. The test results are shown in `report.json`, and the re-test and differences are shown in `preview/`. The conversion updates the output file with the same name.

### New generation (paid)

The default character is `--preset human --image-size 2K --aspect-ratio 9:16`. I recommend one picture of the whole body drawn from the front. Models supplement clothes and shoes that are invisible in upper body input only. The 9:16 figure is converted to retain the pixel size of the generated layer, and the initial display is portrait. When displaying the whole body, use the viewer's "Whole Body" or the SDK's `setView({ preset: "full" })`. The streaming resolution can be set separately.

If you want to generate the upper body of a conventional character, specify `--aspect-ratio 1:1`. When re-using a saved square master, the traditional aspect ratio is automatically selected and converted to 960 × 1280 as usual. When changing the layout, use a new working directory to avoid mixing existing parts.

Set the key of Gemini API to the environment variable `GEMINI_API_KEY` or `GOOGLE_API_KEY`. If you set it to `.env` of the root, it will be loaded as follows: If you set it directly in the environment variable, remove `--env-file .env`. Images and scripts are sent to the Google API. Please check [Rates](https://ai.google.dev/gemini-api/docs/pricing) and [Image generation API](https://ai.google.dev/gemini-api/docs/image-generation) in advance. Retry is also charged.

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

If the 9:16 character has a front-facing generation directory left, you can add only 45° left and right material with the following command. If you want to combine the new generation with the existing one, specify `--steps master,parts,variants,turns,check` for `generate`. `--painted` is also required for conversion.

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

Repeat the same command if it stops in the process. The `attempts/` candidates are re-checked by ignoring existing images and removing missing parts, except for images older than the extract source. When creating a different image, specify a different working directory. `--force` skips the re-checking of candidates and also re-creates the existing output of the selected process. `--only` reduces the extraction layer, so `--steps` is also used to maintain the master.

<a id="packaging"></a>

## Package a release

The [release.json](../release.json) directly below the repository manages the product version and characters to be included in the server.

- When you update `version`, the `--sync` below synchronizes the versions, lock files, and installation examples of the Rust , TypeScript SDK, and Python generation tools. AVF1 and material format versions are managed separately.
- For `characters`, specify the directory name immediately below `server/assets/` in display order. Please add the distribution `avatar.json` , `preview.png` and reference parts PNG to Git. Local materials not included in the configuration will be displayed at the end of the list and will not be included in the distribution.
- Rebuild the server to reflect the new order. The tgz of the TypeScript SDK contains WASM, and the material is specified separately.

This is an example of a Linux x64 creation.

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

The archive name is `shigusa-v<version>-<platform>.tar.gz` (Windows is `.zip`). The version can be checked in `shigusa --version` , the viewer header, and `hello.version` of the SDK.

### Distribute to GitHub Releases

[GitHub Actions](../.github/workflows/build.yml) builds and tests with pushes to branches, pull requests, and manual execution. Releases are created only when you push an `vX.Y.Z` tag that matches the version of `release.json`.

1. Update the version of `release.json` and run `python3 tools/release.py --sync`. Check the differences, commit the changes and push them to `master`.
2. Run the following command on the commit you want to distribute. The message in the tag will describe the release, so enter the change point.

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. [List of builds](https://github.com/w-okada/shigusa/actions/workflows/build.yml) confirms the success of the `release` job and opens [Latest version](https://github.com/w-okada/shigusa/releases/latest).

When all 5 types of servers and SDK tests are passed, the result of the same build is registered with a fixed filename. The `releases/latest/download/…` of the README refers to the latest version, so you don't need to write it every release. Each release also includes a `SHA256SUMS` that records 6 files of SHA-256.

<a id="tests"></a>

## Run tests

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

Next, run with the local server started. All autotests do not call the generation API.

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

If you are using an existing Chromium, you can set the executable path to `CHROMIUM`. The image of the operation is output to `work/browser/`. Refreshing the base image is performed by `server/` on `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` after visually verifying the intended change.
