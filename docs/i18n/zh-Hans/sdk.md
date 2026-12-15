# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · 简体中文 · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

TypeScript SDK是WebSocket和WebAssembly（WASM）本地绘图的共同标准。 ESM 软件包,适用于 Node.js 22 或更高版本和模块工作者浏览器。 它包含了类型定义和WASM，在运行时没有额外的npm依赖。

## 嵌入应用程序

[从 GitHub Releases 下载最新版本](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) 和 `shigusa-client.tgz` 在应用程序的 `package.json` 所在位置运行。 不需要安装Rust。

```sh
npm install ./shigusa-client.tgz
```

### 从源代码中打包

Rust 和 Node.js 22 或更高版本，在 Shigusa 储存库中运行。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

将生成的 `shigusa-client-0.3.0.tgz` 复制到应用程序项目中,并在应用程序端安装。 不需要向npm注册表公开。

```sh
npm install ./shigusa-client-0.3.0.tgz
```

如果在同一台机器上开发，则可以在SDK端运行`npm ci && npm run build`，并在应用端作为`npm install /path/to/shigusa/sdk/typescript`。 更改源代码后,请重新构建 SDK。

<a id="wasm"></a>

## 用WASM本地绘制

将附带的 `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` 复制到应用程序的 `assets/ito/`。 SDK的tgz文件不包含角色资源。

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

- Node.js的相對路徑是進程的工作目錄標準。 您还可以指定 `file:` URL 和 HTTP(S) URL。
- 浏览器会根据要分发的页面来解析资源URL。 若要静态发布，则将`dist/`放置在原位，并从`./dist/index.js`导入。 请同时提供`worker.js`和`shigusa.wasm`。 `wasmUrl`可以指定WASM的另一个位置。 由于浏览器会获取PNG，请注意公开范围。
- `assets` 指定 `avatar.json` 的目录。 目录名称的末尾是ID。 如果是多个,请指定 `assets: { ito: "./assets/ito", other: "./assets/other" }`,并选择 `character` 或 `setCharacter()`。 由於所有的元素都會在連接時被加載，所以如果是大型元素，就要調整`timeoutMs`。
- WebSocket的`url`被省略。 每个客户端启动一个专用的Worker，并在`close()`结束。 WASM是`threads: 1`和`simd: false`的固定值。 `processCpuPercent`是`null`。 JPEG使用Rust的jpeg-encoder，而原生版本使用libjpeg-turbo，因此压缩效果不同。

## 影像和操作

若使用WebSocket，则启动服务器。 `backend: "websocket"`可以省略。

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

### 面部和上半身方向

在手动模式下，`headYaw`和`bodyYaw`可以单独指定。 兩者都在螢幕左邊的`-1`，正面的`0`，右邊的`1`。 所有的數值都以正面為基準。 例如，如果要将身体转向右侧，但只将脸部转向正面，则调用`avatar.setParam("headYaw", 0)`。 旋轉時也可以使用自動眨眼、表情、口型、`mouthOpen`的唇音同步。

`hello.hasPaintedViews`表示是否有45°左右的材料。 在`hello.view.painted`的初始状态下，`true`的最大角度为左右45°。 若不符合，`painted: true`仍然是`false`，面的上限為21°。 每個角色的臉部都可以改變。 `hello.params.find(p => p.id === "headYaw")?.maxDegrees`的上限可以用度表示。 在旧的服务器上,此字段将被省略。 由於是自動駕駛，因此會有自動控制的功能。

`avatar.setView({ painted: false })`可以将所有角色切换到传统的画面。 面部的上限是左右21°（如果角色的設定小於此值）。 物体以横向和位置表示方向，`bodyYaw`中的`maxDegrees`被省略。 `onHello` 接收切换后的上限。 `painted: true` 返回标准绘图。 由于在指定 `preset` 时省略 `painted` 会返回每个字符的初始值，因此如果要继续绘制，请指定为 `avatar.setView({ preset: "face", painted: false })`。

当`painted`开启并且`hello.hasPaintedViews === true`打开时，`full`、`portrait`和`face`可以使用正面和左右45°的原始图像。 在`layers-v1`的舊版本中，臉部的基礎和身體是分開的。 在WASM中，请同时提供`parts/turn_face_left.png`、`parts/turn_face_right.png`、`parts/turn_torso_left.png`和`parts/turn_torso_right.png`。

`keyed-v1`的角度是左右45°，`parts/turn_head.png`、`parts/turn_torso_left.png`和`parts/turn_torso_right.png`的角度是左右45°。 WASM 应该提供这三张，`avatar.json` 应该保留 `headTurn`。

「いと」使用专门的绘图。 在漫畫和動畫中也有出現。 当全身显示或缩放到腰部时，使用左右45°的全身原画，根据身体方向绘制裙子、膝盖和鞋子的侧面。 前進時的移動方向是相機的方向。 当您更改零件的显示状态时,正面的零件将被变形,并且在角度上限内绘制。 WASM 用它来 `preview.png` 与 `parts/turn_left.png`, `parts/turn_right.png` 除此之外， `ito-v2` 现在 `parts/turn_full_left.png` 与 `parts/turn_full_right.png` 请也。

### 帧所有权和时间

- `frame.payload`是`Uint8Array`，除了AVF1頭。 所有的聽眾都會看到相同的資料。 请将其作为只读文件处理。 `payload.buffer`也包含了头部。
- 使用API，如果需要首字母偏移0，或使用`frame.copyPayload()`，如果要转让所有权。 I420中Y、U、V排列无缝，长度为`width * height * 3 / 2`。 JPEG 是可以单独解码的单一图像。
- `frameId`和`timestampUs`都是`bigint`。 每个连接的编号从1开始，由于破坏或设置变更而导致缺失。 时间是服务器或Worker开始绘制时的单调增加时钟（µs）。 重新连接时，请重新设置差异标准。
- WebRTC的影像帧转换、轨道管理、音频同步和插入处理都由导入SDK的应用程序实现。 影像大小从每个帧中获取。
- 如果您在以前的WebSocket中接收过，则只能导入`parseAvf1(packet)`。 参数为`ArrayBuffer`或`Uint8Array`（包括Node.js的缓冲区）。 对于不正确的头部和大小发送例外。

## 连接和通知

| API | 动作 |
| --- | --- |
| `new ShigusaClient(options?)` | 默认URL为`ws://127.0.0.1:8090/ws`。 格式的优先顺序是`format`、URL查询和服务器默认的JPEG。 `character` 任意指定 ID、影像设置为顶级。 |
| `await connect()` | 等待选择的角色的hello和符合指定格式和尺寸的第一个影像，并返回`Hello`。 若有需要，亦可在連接前購買先頭影像。 |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | 部分更新。 改變後的形狀與尺寸。 由于AVF1无法确认fps、质量等，因此无法保证应用完毕。 |
| `await setCharacter(id)` | 選擇後等待hello和影像，並返回`Hello`。 若是同一ID，则不再选择，返回当前的hello。 |
| `connected` / `hello` | 接收到最後一條訊息時，會顯示最後一條訊息的結果。 Hello不表示所有操作的当前值。 |
| `onHello` / `onStats` / `onWalk` | 選擇中角色的資訊，約每秒集計，步行狀態通知。 更新卡牌列表時，也會收到「hello」。 |
| `onFrame` | 各有名號。 為了回應雷諾茲的提議，雷諾茲在最後一集中再次出現。 |
| `droppedFrames` | 等待处理时替换的数量。 所有的订阅合计在每个连接初始化。 服务器或Worker端的破坏数为`stats.dropped`。 |
| `onError` / `onDisconnect` | 解析、订阅处理等错误和意外断开通知。 修改或删除的文件会被保存，而修改或删除的文件将不会被保存。 |
| `close()` | 停止和重新试验保留中的处理并切断。 手動重新連接可以使用相同的實例。 |

每个`on…(listener)`返回一个取消订阅函数。 订阅将在重新连接后继续。 目前已停止運行的應用程式。

選擇一張卡片，並按照所需的順序進行移動。 `timeoutMs`的默认值为每5000 ms。 当时间过期时关闭未确定的连接。 影像設定範圍為寬度和高度64-2048的偶數，fps為1-120，threads為1-32，maxError為0-4，jpegQuality為1-100，simd為真假值。

`reconnect: true` 在初始连接成功后会重新尝试，并在意外断开连接时将等待时间从250 ms增加一倍至最多5秒。 默认情况下关闭。 当初始连接失败时，会返回错误。 重新连接时，将重新指定角色和影像设置，并恢复最后一次发送的操作。 沒有回復前進、步行途中位置或動畫時間。

## 操作

完成后使用。 无效的 ID 或范围外的数值将在发送之前产生异常。 服务器不会返回任何成功响应。

| 方法 | 指定例子和使用 |
| --- | --- |
| `setMode("manual")` | `pointer`（既定）、`manual`、`demo`。 若是手動的話，會按照手動的方式來指定。 |
| `setPointer(0.3, -0.2)` | x和y分别为−1和1。 右上右下。 |
| `setView({ preset: "portrait" })` | `full`（全身）、`portrait`（肖像）、`face`（面部）。 連接和角色切換時，`portrait`。 重新选择将重置微调。 |
| `setView({ zoom: 1.2, panY: -0.4 })` | 将选择的角度调整到标准。 缩放范围为0.2-4，panX和panY范围为−2-2。 |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | 部分自動更新。 手動操作。 |
| `setExpression("smile")` | `hello.expressions`的選擇。 |
| `setMouthShape("rest")` | `hello.mouthShapes`的選擇。 口形和表情是以後指定的口部設定為優先。 |
| `setParam("mouthOpen", 0.5)` | 使用`hello.params`的ID和范围。 只要改變開關的位置，就會變成開關的位置。 |
| `setPart("hair_back", false)` | `hello.parts`的ID和显示的真假值。 |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | 如果`hello.canWalkInPlace`或`hello.canWalk`为真，则可以使用walk、stop和reset。 手動操作 forward 和 foot 需要 `hello.canWalk`。 速度0.5-1.8，柔軟度0-1。 |
| `reset()` | 手動值、預設遷移和步行初始化。 視覺、模式、部件顯示、自動動作設定保留。 |

## 开发和测试

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

实际服务器测试在其会话中顺序选择连接的现有角色。 API 没有使用生成。

`test:parity`是三个不同角度的输出大小，并将字节比较手动姿势的I420。 `bench`测量WASM，`SHIGUSA_URL`测量原生版本。 请使用原始 ID 在服务器上注册附带的 「いと」。 为了验证浏览器，在`uv run --with playwright playwright install chromium`之后运行`uv run ../../tools/verification/wasm.py`。

<a id="measurements"></a>

### 测量例

Linux x64，Core i9-14900KF，Node.js 24.22.1，附带的「いと」，全身，演示，648 × 864，30 fps，绘制1线程，JPEG质量85。 平均每秒3次，不包括起动后的部分。 处理时间是指变形、绘制和编码的总和，不包括传输和应用程序处理。

| 运行环境 | I420 | JPEG |
| --- | ---: | ---: |
| 原住民 WebSocket ） | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

在同一台Chromium 158机器上，在预热后约1秒，WASM的I420为9.14ms（30.2fps），JPEG为12.55ms（30.0fps）。 数值随CPU、浏览器、素材和同步运行次数而变化。
