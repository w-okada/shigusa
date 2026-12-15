# @shigusa/client

[English](../../../sdk/typescript/README.md) · [日本語](../ja/sdk.md) · [简体中文](../zh-Hans/sdk.md) · 繁體中文 · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

TypeScript SDK是WebSocket和WebAssembly（WASM）本地繪圖的共同標準。 ESM 軟體包,適用於 Node.js 22 或更高版本和模組工作者瀏覽器。 它包含了型別定義和WASM，在執行時沒有額外的npm依賴。

## 嵌入應用程式

[從 GitHub Releases 下載最新版本](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) 和 `shigusa-client.tgz` 在應用程式的 `package.json` 所在位置執行。 不需要安裝Rust。

```sh
npm install ./shigusa-client.tgz
```

### 從原始碼中打包

Rust 和 Node.js 22 或更高版本，在 Shigusa 儲存庫中執行。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

將生成的 `shigusa-client-0.3.0.tgz` 複製到應用程式專案中,並在應用程式端安裝。 不需要向npm登錄檔公開。

```sh
npm install ./shigusa-client-0.3.0.tgz
```

如果在同一臺機器上開發，則可以在SDK端執行`npm ci && npm run build`，並在應用端作為`npm install /path/to/shigusa/sdk/typescript`。 更改原始碼後,請重新構建 SDK。

<a id="wasm"></a>

## 用WASM本地繪製

將附帶的 `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` 複製到應用程式的 `assets/ito/`。 SDK的tgz檔案不包含角色資源。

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

- Node.js的相對路徑是程序的工作目錄標準。 您還可以指定 `file:` URL 和 HTTP(S) URL。
- 瀏覽器會根據要分發的頁面來解析資源URL。 若要靜態釋出，則將`dist/`放置在原位，並從`./dist/index.js`匯入。 請同時提供`worker.js`和`shigusa.wasm`。 `wasmUrl`可以指定WASM的另一個位置。 由於瀏覽器會獲取PNG，請注意公開範圍。
- `assets` 指定 `avatar.json` 的目錄。 目錄名稱的末尾是ID。 如果是多個,請指定 `assets: { ito: "./assets/ito", other: "./assets/other" }`,並選擇 `character` 或 `setCharacter()`。 由於所有的元素都會在連線時被載入，所以如果是大型元素，就要調整`timeoutMs`。
- WebSocket的`url`被省略。 每個客戶端啟動一個專用的Worker，並在`close()`結束。 WASM是`threads: 1`和`simd: false`的固定值。 `processCpuPercent`是`null`。 JPEG使用Rust的jpeg-encoder，而原生版本使用libjpeg-turbo，因此壓縮效果不同。

## 影像和操作

若使用WebSocket，則啟動伺服器。 `backend: "websocket"`可以省略。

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

在手動模式下，`headYaw`和`bodyYaw`可以單獨指定。 兩者都在螢幕左邊的`-1`，正面的`0`，右邊的`1`。 所有的數值都以正面為基準。 例如，如果要將身體轉向右側，但只將臉部轉向正面，則呼叫`avatar.setParam("headYaw", 0)`。 旋轉時也可以使用自動眨眼、表情、口型、`mouthOpen`的唇音同步。

`hello.hasPaintedViews`表示是否有45°左右的材料。 在`hello.view.painted`的初始狀態下，`true`的最大角度為左右45°。 若不符合，`painted: true`仍然是`false`，面的上限為21°。 每個角色的臉部都可以改變。 `hello.params.find(p => p.id === "headYaw")?.maxDegrees`的上限可以用度表示。 在舊的伺服器上,此欄位將被省略。 由於是自動駕駛，因此會有自動控制的功能。

`avatar.setView({ painted: false })`可以將所有角色切換到傳統的畫面。 面部的上限是左右21°（如果角色的設定小於此值）。 物體以橫向和位置表示方向，`bodyYaw`中的`maxDegrees`被省略。 `onHello` 接收切換後的上限。 `painted: true` 返回標準繪圖。 由於在指定 `preset` 時省略 `painted` 會返回每個字元的初始值，因此如果要繼續繪製，請指定為 `avatar.setView({ preset: "face", painted: false })`。

當`painted`開啟並且`hello.hasPaintedViews === true`開啟時，`full`、`portrait`和`face`可以使用正面和左右45°的原始影象。 在`layers-v1`的舊版本中，臉部的基礎和身體是分開的。 在WASM中，請同時提供`parts/turn_face_left.png`、`parts/turn_face_right.png`、`parts/turn_torso_left.png`和`parts/turn_torso_right.png`。

`keyed-v1`的角度是左右45°，`parts/turn_head.png`、`parts/turn_torso_left.png`和`parts/turn_torso_right.png`的角度是左右45°。 WASM 應該提供這三張，`avatar.json` 應該保留 `headTurn`。

「いと」使用專門的繪圖。 在漫畫和動畫中也有出現。 當全身顯示或縮放到腰部時，使用左右45°的全身原畫，根據身體方向繪製裙子、膝蓋和鞋子的側面。 前進時的移動方向是相機的方向。 當您更改零件的顯示狀態時,正面的零件將被變形,並且在角度上限內繪製。 WASM 用它來 `preview.png` 與 `parts/turn_left.png`, `parts/turn_right.png` 除此之外， `ito-v2` 現在 `parts/turn_full_left.png` 與 `parts/turn_full_right.png` 請也。

### 幀所有權和時間

- `frame.payload`是`Uint8Array`，除了AVF1頭。 所有的聽眾都會看到相同的資料。 請將其作為只讀檔案處理。 `payload.buffer`也包含了頭部。
- 使用API，如果需要首字母偏移0，或使用`frame.copyPayload()`，如果要轉讓所有權。 I420中Y、U、V排列無縫，長度為`width * height * 3 / 2`。 JPEG 是可以單獨解碼的單一影象。
- `frameId`和`timestampUs`都是`bigint`。 每個連線的編號從1開始，由於破壞或設定變更而導致缺失。 時間是伺服器或Worker開始繪製時的單調增加時鐘（µs）。 重新連線時，請重新設定差異標準。
- WebRTC的影像幀轉換、軌道管理、音訊同步和插入處理都由匯入SDK的應用程式實現。 影像大小從每個幀中獲取。
- 如果您在以前的WebSocket中接收過，則只能匯入`parseAvf1(packet)`。 引數為`ArrayBuffer`或`Uint8Array`（包括Node.js的緩衝區）。 對於不正確的頭部和大小傳送例外。

## 連線和通知

| API | 動作 |
| --- | --- |
| `new ShigusaClient(options?)` | 預設URL為`ws://127.0.0.1:8090/ws`。 格式的優先順序是`format`、URL查詢和伺服器預設的JPEG。 `character` 任意指定 ID、影像設定為頂級。 |
| `await connect()` | 等待選擇的角色的hello和符合指定格式和尺寸的第一個影像，並返回`Hello`。 若有需要，亦可在連線前購買先頭影像。 |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | 部分更新。 改變後的形狀與尺寸。 由於AVF1無法確認fps、質量等，因此無法保證應用完畢。 |
| `await setCharacter(id)` | 選擇後等待hello和影像，並返回`Hello`。 若是同一ID，則不再選擇，返回當前的hello。 |
| `connected` / `hello` | 接收到最後一條訊息時，會顯示最後一條訊息的結果。 Hello不表示所有操作的當前值。 |
| `onHello` / `onStats` / `onWalk` | 選擇中角色的資訊，約每秒集計，步行狀態通知。 更新卡牌列表時，也會收到「hello」。 |
| `onFrame` | 各有名號。 為了回應雷諾茲的提議，雷諾茲在最後一集中再次出現。 |
| `droppedFrames` | 等待處理時替換的數量。 所有的訂閱合計在每個連線初始化。 伺服器或Worker端的破壞數為`stats.dropped`。 |
| `onError` / `onDisconnect` | 解析、訂閱處理等錯誤和意外斷開通知。 修改或刪除的檔案會被儲存，而修改或刪除的檔案將不會被儲存。 |
| `close()` | 停止和重新試驗保留中的處理並切斷。 手動重新連線可以使用相同的例項。 |

每個`on…(listener)`返回一個取消訂閱函式。 訂閱將在重新連線後繼續。 目前已停止執行的應用程式。

選擇一張卡片，並按照所需的順序進行移動。 `timeoutMs`的預設值為每5000 ms。 當時間過期時關閉未確定的連線。 影像設定範圍為寬度和高度64-2048的偶數，fps為1-120，threads為1-32，maxError為0-4，jpegQuality為1-100，simd為真假值。

`reconnect: true` 在初始連線成功後會重新嘗試，並在意外斷開連線時將等待時間從250 ms增加一倍至最多5秒。 預設情況下關閉。 當初始連線失敗時，會返回錯誤。 重新連線時，將重新指定角色和影像設定，並恢復最後一次傳送的操作。 沒有回復前進、步行途中位置或動畫時間。

## 操作

完成後使用。 無效的 ID 或範圍外的數值將在傳送之前產生異常。 伺服器不會返回任何成功響應。

| 方法 | 指定例子和使用 |
| --- | --- |
| `setMode("manual")` | `pointer`（既定）、`manual`、`demo`。 若是手動的話，會按照手動的方式來指定。 |
| `setPointer(0.3, -0.2)` | x和y分別為−1和1。 右上右下。 |
| `setView({ preset: "portrait" })` | `full`（全身）、`portrait`（肖像）、`face`（面部）。 連線和角色切換時，`portrait`。 重新選擇將重置微調。 |
| `setView({ zoom: 1.2, panY: -0.4 })` | 將選擇的角度調整到標準。 縮放範圍為0.2-4，panX和panY範圍為−2-2。 |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | 部分自動更新。 手動操作。 |
| `setExpression("smile")` | `hello.expressions`的選擇。 |
| `setMouthShape("rest")` | `hello.mouthShapes`的選擇。 口形和表情是以後指定的口部設定為優先。 |
| `setParam("mouthOpen", 0.5)` | 使用`hello.params`的ID和範圍。 只要改變開關的位置，就會變成開關的位置。 |
| `setPart("hair_back", false)` | `hello.parts`的ID和顯示的真假值。 |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | 如果`hello.canWalkInPlace`或`hello.canWalk`為真，則可以使用walk、stop和reset。 手動操作 forward 和 foot 需要 `hello.canWalk`。 速度0.5-1.8，柔軟度0-1。 |
| `reset()` | 手動值、預設遷移和步行初始化。 視覺、模式、部件顯示、自動動作設定保留。 |

## 開發和測試

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

實際伺服器測試在其會話中順序選擇連線的現有角色。 API 沒有使用生成。

`test:parity`是三個不同角度的輸出大小，並將位元組比較手動姿勢的I420。 `bench`測量WASM，`SHIGUSA_URL`測量原生版本。 請使用原始 ID 在伺服器上註冊附帶的 「いと」。 為了驗證瀏覽器，在`uv run --with playwright playwright install chromium`之後執行`uv run ../../tools/verification/wasm.py`。

<a id="measurements"></a>

### 測量例

Linux x64，Core i9-14900KF，Node.js 24.22.1，附帶的「いと」，全身，演示，648 × 864，30 fps，繪製1執行緒，JPEG質量85。 平均每秒3次，不包括起動後的部分。 處理時間是指變形、繪製和編碼的總和，不包括傳輸和應用程式處理。

| 執行環境 | I420 | JPEG |
| --- | ---: | ---: |
| 原住民 WebSocket ） | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

在同一臺Chromium 158機器上，在預熱後約1秒，WASM的I420為9.14ms（30.2fps），JPEG為12.55ms（30.0fps）。 數值隨CPU、瀏覽器、素材和同步執行次數而變化。
