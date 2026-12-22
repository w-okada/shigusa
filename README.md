# Shigusa

English · [日本語](docs/i18n/ja/README.md) · [简体中文](docs/i18n/zh-Hans/README.md) · [繁體中文](docs/i18n/zh-Hant/README.md) · [한국어](docs/i18n/ko/README.md) · [Español](docs/i18n/es/README.md) · [Português (Brasil)](docs/i18n/pt-BR/README.md) · [Français](docs/i18n/fr/README.md) · [Deutsch](docs/i18n/de/README.md) · [Italiano](docs/i18n/it/README.md) · [Русский](docs/i18n/ru/README.md) · [العربية](docs/i18n/ar/README.md) · [हिन्दी](docs/i18n/hi/README.md) · [Bahasa Indonesia](docs/i18n/id/README.md) · [Bahasa Melayu](docs/i18n/ms/README.md) · [বাংলা](docs/i18n/bn/README.md)

**Give your AI agent a face.**

Shigusa is a lightweight video server that animates a 2D avatar from a single illustration. Your voice assistant can move its lips as it speaks and change expression as it listens.

**One server can stream multiple sessions using only the CPU.** Each WebSocket connection controls its own avatar. Different users can talk to the same character or to different characters at the same time.

Your app receives rendered video over WebSocket. Use **JPEG** for browser display or **I420** for WebRTC video input.

[Download](#download) · [Start the server](#start) · [User guide](docs/guide.md) · [Create a character](#create) · [TypeScript SDK](#developers)

![The Shigusa viewer showing four characters and the controls for expressions and head movements](docs/viewer.png)

## What can you build?

| Use case | How it works |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI receptionist or language tutor | Match the avatar’s mouth to speech and send audio and video to the caller over WebRTC. |
| Website guide | Display incoming JPEG frames in the browser. Shigusa handles the assets and rendering on the server. |
| A conversation between AI agents | Open one WebSocket per character. Animate the speaker’s mouth and turn the listener toward the speaker. |

## How streaming works

Create the character once from an illustration or a text prompt. During streaming, the Rust renderer runs on the CPU without a GPU or generative AI calls.

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** compresses frames to reduce bandwidth. This is the default in the browser viewer.
- **I420** sends uncompressed video. Pass the frames directly to a compatible WebRTC video source without JPEG decoding or color conversion. For best results, run the bot and Shigusa on the same machine to keep the high bandwidth traffic local.

The bot synchronizes the video with audio and streams both to the caller through a WebRTC client such as the LiveKit SDK.

### CPU usage with four simultaneous sessions

On a Core i9-14900KF, all four connections sustained **about 30 fps at 648 × 864** with the demo for 「いと」. The table shows average server CPU usage across all four connections.

| Format | 45° turns enabled | Disabled (21° limit) | CPU reduction |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 1.10 logical CPUs | 0.84 logical CPUs | 24% |
| I420 | 1.09 logical CPUs | 0.96 logical CPUs | 12% |

Enable 45° turns for wider movements. For mostly front-facing conversations, disable them to reduce CPU usage. [Test conditions and single-session results](docs/development.md#benchmarks)

<a id="download"></a>

## Download

Start with any of the 13 bundled characters. No development tools or API key are required.

Download the latest build for your computer. For a private repository, sign in to a GitHub account with access.

| Computer | Download |
| ---------------------- | -------------------------------------- |
| Windows (Intel, AMD) | [Windows x64][windows-x64] |
| Mac (M Series) | [Apple Silicon for Mac][macos-arm64] |
| Mac（Intel） | [Intel version for Mac][macos-x64] |
| Linux (Intel, AMD) | [Linux x64][linux-x64] |
| Linux (ARM 64 bit) | [Linux ARM64][linux-arm64] |

You can check your Mac type by selecting "About This Mac" from the Apple menu on the top left of the screen.

[GitHub Releases](https://github.com/w-okada/shigusa/releases) also provides earlier versions and the `SHA256SUMS` file to verify downloads.

<a id="start"></a>

## Start the server

To run with [Docker](docs/docker.md), use `docker compose up --build` from the repository root and open the viewer in step 3.

1. Extract the archive (`.zip` on Windows, `.tar.gz` on Mac and Linux). Find the folder containing both `assets` and `shigusa` (`shigusa.exe` on Windows).
2. Open a terminal in that location and run one of the following commands.
3. Keep the terminal open. Visit [http://127.0.0.1:8090/](http://127.0.0.1:8090/) in your browser. You should see 「いと」.

**Windows (PowerShell)**

Type `powershell` in the File Explorer address bar and press Enter.

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac and Linux**

In Terminal, type `cd` followed by a space. Drag the extracted folder into the terminal and press Enter.

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

To exit, press **Ctrl + C** in the terminal. Next time, start with step 2.

## Try the controls

Choose **Demo** to see the character in conversation. Select **Follow pointer** to switch back to mouse control. Use the language menu at the top to change the interface.

| Goal | Action |
| -------------------------- | --------------------------------------------------------------------------------- |
| Change expression | Pick an expression or click the character for a random expression lasting about three seconds. |
| Zoom in | Select Face under Framing or use the mouse wheel. |
| Move the image | Drag with the right mouse button. Choose Portrait to reset the view. |
| Walk | Select Full body, then Walk in place or Walk forward (6 steps). |
| Show several characters | Select Add view and choose a name at the top of each tile. |

[Character previews and controls](docs/guide.md) · [Save and load characters](docs/guide.md#transfer) · [Troubleshooting](docs/guide.md#troubleshooting)

<a id="create"></a>

## Create a character

[Set up the generation tools](docs/guide.md#setup), select Create and provide an image or text. **Generation sends images and text to Google and incurs Gemini API charges.**

Use [Inspect and repair](docs/guide.md#inspect) to check blinks and turns. Save a repaired copy while keeping the original.

<a id="developers"></a>

## For developers

Control an avatar from Node.js or the browser using the TypeScript SDK. This example connects to a running Shigusa server and receives I420 frames of a smiling avatar.

```ts
import { ShigusaClient } from "@shigusa/client";

const avatar = new ShigusaClient({
  url: "ws://127.0.0.1:8090/ws",
  format: "i420",
  width: 648, height: 864, fps: 30,
});

avatar.onFrame(frame => {
  // frame.payload contains one I420 frame.
  console.log(frame.width, frame.height, frame.payload.byteLength);
});

await avatar.connect();
avatar.setMode("manual");
avatar.setExpression("smile");
// Call avatar.close() when the call ends.
```

You can also render locally with WebAssembly (WASM) using the same SDK without running a server.

- [Build from source](docs/development.md#build) · [Package a release](docs/development.md#packaging)
- [Download the TypeScript SDK][typescript] (`shigusa-client.tgz`) · [SDK guide](sdk/typescript/README.md)
- [WebSocket and WASM](docs/development.md#typescript) · [Video frame format](docs/development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
