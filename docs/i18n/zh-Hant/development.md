# Shigusa開發指南

[English](../../development.md) · [日本語](../ja/development.md) · [简体中文](../zh-Hans/development.md) · 繁體中文 · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[啟動和下載](README.md) · [操作指南](guide.md) · [SDK](#typescript) · [生成](#create) · [分發](#packaging) · [驗證](#tests)

<a id="build"></a>

## 從原始碼啟動

從專案的路徑中執行。

Rust 1.96 已驗證。 構建需要CMake和C編譯器來編譯libjpeg-turbo。 在 × 86 / × 86-64 上,在構建之前安裝 NASM 將啟用 JPEG SIMD 最佳化。 若只想移動附帶的角色，則不需要Python和API鍵。

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

開啟[http://localhost:8090/](http://localhost:8090/) 首先，它追蹤指標。 使用「手動」或「自動」操作，以便於操作。 若要手動改變呼吸，請關掉「呼吸」。

## 專案結構

Shigusa是一種可在瀏覽器中執行的分發系統，可以從一張圖片或文字建立2D頭像。 Rust的渲染引擎可以在伺服器上執行，並在WebSocket中釋出，也可以在瀏覽器或Node.js Worker中作為WebAssembly（WASM）執行。 瀏覽器的初始設定是JPEG（質量85）。 另外，I420 RAW也可用於非壓縮的影像處理。

| 目錄 | 內容 |
| --- | --- |
| [core/](../../../core/) | 通用庫 `shigusa-core` 。 材料、動畫、繪圖、操作、I420和AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm`在SDK的Worker中執行。 JPEG被Rust壓縮 |
| [server/](../../../server/) | Rust的可執行檔案 `shigusa`、檢視器、人物素材、繪圖測試 |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 從應用程式中接收影片和控制頭像 |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python包裝`shigusa_gen`。 材料生成、檢查和轉換 |
| [tools/verification/](../../../tools/verification/) | 檢查流媒體和瀏覽器 |
| [docs/sdk.html](../../sdk.html?lang=zh-Hant) | TypeScript SDK指南。 引入步驟、執行示例、API參考 |
| `work/` | 生成資料和日誌。 執行時建立並排除在 Git 管理之外 |

## 顯示和材料

使用「臉部和身體方向」操作時，會切換到手動模式。 左右兩邊的「左」、「右」、「右」各有一個角度，可用滑塊來調整。 左右兩側的人物最多可以移動45°，而只有正面的人物的臉部最多可以移動21°。 能夠在旋轉時使用眨眼、表情、口型。 若有多人有不同的最大面部角度，則顯示其各自上限的比例。

初次連線時和單人顯示中切換角色時的畫角為**肖像**。 **全身、肖像、面孔**可以透過“角度”切換。 分配的解析度不變。 「角度微調和引數」可以調整倍率和位置，再次選擇相同的角度時可重置調整。

**用左右45度的畫法**在初始狀態下只對相應的角色開啟。 若不用，則將其切成薄片。 多人模式中，玩家可以選擇一個角色進行操作，而操作會反映在所有角色身上。 若是全部的角色都使用正面素材，則會轉換為傳統的繪畫。 手動模式下，面部最大左右傾角為21°，指標追蹤模式下最大傾角約為17.9°。 物體的寬度和位置會改變以表示方向，滑塊顯示的變形強度為-100%到100%。 即使在切換角度的時候，也會保持勾選狀態。

頭髮的長度與耳朵的大小有關，如果頭髮的長度與耳朵的大小相同，那麼耳朵的長度和耳朵的大小就會相等。 短髮和貓耳是不適用的。 面部的深度係數為標準的0.45，「いと」為0.43。 `avatar.json`的`tuning.classicYawHeight`（0-1）只能在關機時調整。 若是眼睛的位置偏低，則會造成眼睛和鼻子間的距離變小，使得眼睛和鼻子之間的距離變小。 若忽略，則指定的`tuning.yawHeight`會優先於預設值。

「いと」在開啟時，在全身、肖像和臉部的任何角度都會補充正面和左右兩側的原畫。 在漫畫和動畫中也有出現。 當全身顯示或縮放到腰部時，使用左右45°的全身原畫，根據身體方向繪製裙子、膝蓋和鞋子的側面。 前進時的移動方向是相機的方向。 當您更改零件的顯示狀態時,正面的零件將被變形,並且在角度上限內繪製。

「いと」的繪圖使用專用的對應點，`avatar.json`的繪圖使用`"portraitRig": "ito-v2"`。 請將原始的`preview.png`和`parts/turn_left.png`、`parts/turn_right.png`、`parts/turn_full_left.png`和`parts/turn_full_right.png`一起釋出。 `ito-v1`的舊版本也可以用傳統的繪圖方式讀取。 此外，還有ZIP格式的檔案。 當用相應的字元啟動檢視器時,執行緒數量將設定為最多 4 根據伺服器的邏輯核心數量。

左耳和右耳作為獨立的部分在頭上的人物，在讀取時根據耳朵的位置和大小自動判斷。 相應的角色可以透過“貓耳”左右的滑塊來調節耳朵的高低。 耳朵會因微笑或驚訝而上升，因悲傷或憤怒而下降，在眨眼時只會一邊下降。 由於耳朵的位置不對稱，所以耳朵會隨著頭部的移動而移動，有時也會因為耳朵的位置不對稱而產生聲音。 頭髮上畫的耳朵不能移動。

### 行走和定位

- 全身行走使用左右腿的部份，或是將左右腿分開的全身素材用在身體影象上。 後者使用`fixedFromY`的材料，從腳下的透明間隙推斷腳的位置。 若不穿長裙等，則不會顯示腳部操作。
- 由於是全身行走的遊戲，在停止時可以分別調整左腳和右腳。 右手伸出「前後」，左手伸出「膝蓋」，右手伸出「前後」，左手伸出「膝蓋」。
- 直到“停止”為止。 按下「前進（6步）」，就會從畫面角度稍微往前走，並自動停止。 再次按下，從頭開始播放。 速度是0.5到1.8倍。
- 步行方式可以透過滑塊在“標準”和“平穩”之間調整。 兩端的按鈕也可以切換。 初回限定盤收錄了「無限」的原聲帶。 腳部的動作，包括手臂的動作和身體的動作。 前後步幅從下一個“前進”開始變化，除此之外還可以在行走中調整。
- 停止按鈕停止在當前深度的步行，並返回到手動設定的腳部姿勢。 「重新站立」也會將腳的設定初始化，並將它們恢復到手前的站立姿勢。

斜面的位置調整可以在`keyed-v1`中使用。 該值的單位是768×920畫素的標準影象上的畫素。

### 附加角色ID

下面的表格列出了13個伺服器。 初始化為「いと」。 由「卡通人物」切換。

| 角色(預覽) | 目錄名和角色ID |
| --- | --- |
| [いと](../../../server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png) | `generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5` |
| [たろう](../../../server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png) | `generated-6d36be2adea96a535540fdea0addd696` |
| [こと](../../../server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png) | `generated-8c655b4b616ca31983bf7d0c5443fa26` |
| [ジン](../../../server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png) | `generated-44d7429358c55794764c442b7c56cd37` |
| [はる](../../../server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png) | `generated-17be3b954b50f36ad1a198a20680e7a1` |
| [とわ](../../../server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png) | `generated-97671de03e9408916c41be3103369c9a` |
| [あい](../../../server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png) | `generated-ca37b73be730e5b8a231a684c68e6013` |
| [かつ](../../../server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) | `generated-f6209d46bce6a9ab8260322de4aaaf9c` |
| [ろく](../../../server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png) | `generated-7c8503dc9f0c833af4ead0ddbd481cfe` |
| [てん](../../../server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png) | `generated-6025b19ec0ea79089234d1925f9d366f` |
| [りき](../../../server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png) | `generated-dece78369b246b11fad03a511aab6443` |
| [ふみ](../../../server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png) | `generated-462cbe1076b70d96e3c6abeb35ce5645` |
| [かい](../../../server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) | `generated-792e629f2e67dd18f5c0cab674e661b2` |

### 字元ZIP傳送和接收

ZIP包含`avatar.json`、參考部件影象和預覽。 載入的角色會被儲存到`imported-…/`材料目錄中，並在重新啟動後仍可使用。

 您可以在`GET /api/characters/<id>`中獲取ZIP檔案，並在`POST /api/characters`中傳送ZIP檔案。 `Content-Type`是`application/zip`的傳送端。 如果成功，則返回 HTTP 201 和包含新 `id` 和 `name` 的 JSON。 在LAN上，兩者都在`X-Avatar-Code`標題中指定生成程式碼。

<a id="typescript"></a>

### 從TypeScript應用程式使用

您可以從 Node.js 22 或更高版本或瀏覽器應用匯入 [TypeScript SDK](sdk.md)。 若要檢視示例和每個方法的使用說明，請在瀏覽器中開啟[TypeScript SDK 指南](../../sdk.html?lang=zh-Hant)。 如果使用 [已分發的SDK](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz),則在應用程式目錄中執行 `npm install ./shigusa-client.tgz`。 從原始碼中構建 SDK 時,請準備 Rust 和 Node.js 22 或更高版本,並在儲存庫的路徑下執行以下命令。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

將生成的 `shigusa-client-<version>.tgz` 複製到應用程式中,然後在應用程式端執行 `npm install ./shigusa-client-*.tgz`。 伺服器啟動後,ESM 會使用以下方式。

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

`backend`的預設值是`"websocket"`。 要在手中繪製,請將上面的建構函式修改如下: 請將材料目錄(`avatar.json`和`parts/`)複製到應用程式中。

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM可以使用API，而不需要啟動Shigusa伺服器。 參見[材料指定和測量程式](sdk.md#wasm)。 LiveKit的轉換、傳輸和語音同步將在應用程式中實現。 若只要傳送影像，並且首先移位為0，則使用`frame.copyPayload()`。 參見[AVF1框架結構](#avf1)。

### 格式和JPEG質量

在「配送設定」中的「傳輸形式」中，可以在每個連線中切換JPEG和I420 RAW。 JPEG可以調整質量從1到100。 通常情況下，降低這個值會減少傳輸量。 影像下方的「幀容量」和「接收頻寬」可以確認效果。 JPEG 顯示 Canvas 2D,I420 RAW 顯示 WebGL。

外部客戶端連線到`ws://localhost:8090/ws`。 若要從第一個二進位制訊息中接收I420 RAW，在機器人端指定`ws://localhost:8090/ws?format=i420`。 `hello.config`在連線時會包含`format`和`jpegQuality`。 在連線後,您仍然可以透過傳送文字訊息來切換以下任意一項。

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

WebSocket和WASM的初始視角是`portrait`。 `snapshot`命令也可以省略`--preset`，這樣的話它就會是垂直的。 WebSocket的視角在`{"type":"view","preset":"face"}`中指定。 `full`（全身）、`portrait`（肖像）、`face`（面部）。 參見[SDK中的角度指定和微調](../../sdk.html?lang=zh-Hant#framing)。

<a id="avf1"></a>

#### AVF1框架結構

每個WebSocket二進位制訊息包含一個[Shigusa 獨有的AVF1頭](../../../core/src/frame.rs)和一個影象。 所有的數值都是無符號的，多位元組值是小印第安。 16位元版本不相容。 更新後的伺服器會自動重新啟動。 外部客戶端必須從舊的 `compression` 設定切換到 `format`。

| 位元組位 | 菲爾德 | 內容 |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0`是I420 RAW，`1`是JPEG |
| 5 | HeaderSize | 《漢書·卷一百》 現在是`32` |
| 6〜7 | Flags | 預約區域。 現在是`0` |
| 8〜9 | Width | 寬度(畫素) |
| 10〜11 | Height | 高度(畫素) |
| 12〜15 | DataSize | 影像資料位元組數 |
| 16〜23 | FrameId | 每個連線從1開始的幀數 |
| 24〜31 | TimestampUs | 開始繪製時的單調增加時鐘值(微秒) |

接收方檢查`HeaderSize >= 32`和`HeaderSize + DataSize == messageLength`，並從`HeaderSize`的位置讀取影像。 在格式和解析度改變後不久，可能會收到已經傳送的幀。 每次都要檢查頭部。 I420是Y、U、V平面的無縫排列，寬度×高度×3/2位元組。 JPEG是單獨解碼的影象。

- `FrameId`在進入傳送等待狀態之前進行編碼。 即使改變了格式、解析度和字元，序列仍然保持不變。 被丟棄的幀會失去編號，並在重新連線時返回到1。
- `TimestampUs`在Unix系統中是`CLOCK_MONOTONIC`，在其他系統中是程序的共同起點。 與Unix時間不同，它表示日期。 與其他時鐘的時間比較需要使用標準時。 JavaScript 能夠在 `DataView.getBigUint64(offset, true)` 中讀取兩個 64 位值。
- 伺服器最多可以保留兩個等待傳輸的影片，如果滿了，就會丟棄最舊的一個。 當更新角色資訊（`hello`）時，將刪除舊的等待傳輸的影像。 控制通知和統計資料將與影片分開。 瀏覽器會留下最近的一個影象等待繪製。
- 統計中的`dropped`是伺服器在計算期間中丟棄的幀數，`encodeMs`是建立幀（包括頭）的平均時間。 檢視器的“繪圖間隔”是最近兩個接收幀的時間差除以數字差值。

<a id="benchmarks"></a>

### 多會話傳輸負載

Shigusa控制每個WebSocket連線的頭像移動和繪製設定。 即使選擇了相同的角色，每個連線也會獨立繪製影象。

Linux x64、Intel Core i9-14900KF 和 Shigusa v0.3.0 的釋出版本進行測試。 表中的 CPU 使用率是伺服器程序在所有會話中所花費的 CPU 時間除以已過去時間。 1.0相當於繼續使用一個邏輯CPU。

| 輸出格式 | 同步連線數 | 左右 45° 繪圖開啟 | 關閉(最大21°) | 關機減載率 |
| --- | ---: | ---: | ---: | ---: |
| JPEG（質量85） | 1 | 0.39分 | 0.28分 | 大約29% |
| JPEG（質量85） | 4 | 1.10分 | 0.84分 | 大約24% |
| I420 | 1 | 0.37分 | 0.26分 | 大約30% |
| I420 | 4 | 1.09分 | 0.96分 | 大約12% |

每個連線都播放了 「いと」 的演示，以肖像、648 × 864、30 fps、繪圖 1 執行緒。 角度是面向的上限。 在演出中，她的表情會有所改變。 在 TypeScript SDK 中,您可以在 `avatar.setView({ painted: false })` 中將其關閉。

在同一臺機器上的Node.js連線到WebSocket，在所有連線完成後等待3秒，在每種情況下測量15秒。 在所有條件下，每個連線的接收速度大約為30 fps，並且沒有丟失幀號。 減少的比例是根據四捨五入之前的CPU使用量計算的。

不包括接收方處理、音訊生成和WebRTC傳輸的負載。 實際的負載會因CPU、角色、動作、解析度和執行緒數量而有所不同。

## 伺服器設定

<a id="lan"></a>

### 從其他裝置開啟

預設情況下，所有IPv4介面都會接收。 若8090已被其他服務使用,則在`server/`中啟動:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

從同一區域網的終端開啟引導日誌中顯示的區域網URL（例如`http://192.168.0.3:8091/`）。 如果有多個IP地址，日誌將顯示預設路由的地址。 WebSocket也使用相同的主機和埠。 每個連線都有獨立的影片和設定。

為了限制等待，`--host`可以指定LAN端的IP地址或本地專用的`127.0.0.1`。 由於沒有加密或認證的影像流，請在可信的網路中使用。 從區域網之外，可以使用現有的VPN或SSH連線。 如果您可以透過 SSH 連線到伺服器,請在您的終端上執行 `ssh -N -L 18091:127.0.0.1:8091 user@host`,並在連線時開啟 `http://127.0.0.1:18091/`。

### 作為Linux使用者服務啟動

在 `server/` 上執行以下命令將會啟動 systemd 的臨時服務 `shigusa.service`。 請在埠 8091 空閒的情況下執行。

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

停止是`systemctl --user stop shigusa.service`。 暫時服務沒有自動啟動設定。 如果要移動專案,請在移動前停止並在移動目標處重複上述步驟。

### 靜止影象和測量

在 `server/` 中執行。 若省略`--character`，則使用列表的首位。 若要使用其他字元，可以在`--character`中指定`assets/`下方的目錄名。

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw`（面部）和`bodyYaw`（上半身）是螢幕左側的`-1`，正面的`0`，螢幕右側的`1`。 若左右45°的畫法有效，在上面的例子中，臉向右45°，身體向右22.5°。 `avatar.json`的`tuning.yawDegrees`允許你將臉部最大角度設定為0-45°。 若只使用正面材料，面部的上限為此設定與21°之中較小者。

最後一個命令在`assets/test/`中生成全形色測試人物圖形。 重新啟動伺服器。 每個子命令的選項可以在`--help`中檢視。

<a id="create"></a>

## 建立角色

從這裡開始,在專案的路徑中執行。 需要Python 3.11或更高版本和uv。

### 從檢視器建立(付費)

在伺服器啟動時檢測專案的 `tools/shigusa-gen`。 可以使用正常的啟動命令。 若要從自己的工作目錄啟動，請指定`shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`。 生成需要Python 3.11或更高版本、uv、伺服器端`GEMINI_API_KEY`或`GOOGLE_API_KEY`。 專案下方的 `.env` 在每次建立時都會被讀取。

1. 在“角色”旁邊的“+ 建立”開啟，指定角色名稱和型別。 新角色使用2K、9:16，生物使用2K、3:4的全身結構。 若要使用人物左右45°的繪畫，請開啟“也生成左右45°的繪畫素材”。 初始狀態為關閉。
2. 用「從一張圖片」選擇或放下影象，或用「從提示」輸入畫風、外觀等。 靜態影象可以是PNG、JPEG或WebP（10 MiB，長邊8192px，最多2400萬畫素），文字最多2000字。 影象將被轉換為長邊小於2048px的PNG檔案。
3. 如果在伺服器上開啟一個迴路URL，例如`http://127.0.0.1:8091/`，則不需要程式碼。 從LAN地址建立和恢復時，輸入伺服器自動生成的`work/generation/access-code.txt`生成程式碼。 API 鍵不會輸入瀏覽器。 由於HTTP不會加密通訊內容，因此應該使用可信的LAN或SSH傳輸。
4. 按下「開始製作」，並確認外部傳送和收費。 Gemini API 用於建立母版和提取單張圖片的零件。 輸入和資源將被髮送到Google，重試也會收取費用。 人物的影象生成是從一張圖片開始19次，從提示開始20次，不需要重試。 若選擇左右各45°，則每次增加3次，分別為22次和23次。 使用量記錄在工作目錄的`usage.json`中。
5. 生產過程中也會繼續傳輸。 在“已提取的部件”中，透過檢查的頭髮和眼睛縮小影象以及名字按照新的順序排列。 由於有些片段會在抽取後分開左右，因此影象的點數和完成時用來繪畫的片段數目可能不同。 即使關閉對話方塊，處理也不會停止。 如果使用相同的瀏覽器和URL，在重新載入後仍然可以檢視已完成的運算元量、正在處理的元件名稱和嘗試次數。 完成後，按「顯示角色」即可切換。 其他連線的顯示將保留。
6. 若是「重新開始」，則會繼續儲存原來的資料。 缺失的部分在本地重新檢查過去的候選人，並重新使用透過的影象。 再次檢查是免費的。 如果沒有可用的候選人，則需要支付API費用來生成新影象。

若選擇左右45°，則在正面必需元素完成後，將左右斜臉（包括頭髮、眼睛和嘴巴）合併成一張影象，並且生成左右各一張身體。 在生成API時，`painted=true`會在開始時新增到查詢中（僅限`preset=human`，預設為`false`）。

在「てん」、「ろく」、「こと」和「ジン」中，`"portraitRig": "keyed-v1"`的角度為左右45°。 自動從正面和斜面中找出眼睛、鼻子、嘴巴、下巴和頭髮等對應點，並將其儲存到`avatar.json`中的`headTurn`。 計算和變形檢查在伺服器內部進行，沒有額外的API呼叫。 如果在檢查面部方向或對應點時失敗，則在繼續生成軀體之前重新嘗試斜面。 此外，也可以在生成後檢查左右方向的輪廓和閃爍。

請使用ZIP檔案進行遷移,其中包含`parts/turn_head.png`和左邊的`parts/turn_torso_left.png`和`parts/turn_torso_right.png`。 現有的`layers-v1`也可以被讀取。 「こと」 「ジン」的貓耳可以在`earL`和`earR`中單獨移動。

每個伺服器程序每次只能生成一個。 材料、輸入、日誌和檢查結果都保留在`work/generation/generated-…/`中。 完成後的角色會預設登記在`server/assets/generated-…/`上，並且可以由同一伺服器上的所有使用者選擇。 請勿公開生成程式碼、原始影象或輸入文字。

[我們會檢查並修復它](guide.md#inspect)

### 使用已儲存的圖層

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar`是為了配合「阿卡里」的領子形狀而重疊脖子和衣服的設定。 `--sleeve-seams 308 652`將身體上左右的袖子分開，以避免與手臂的圖層重複顯示。 這些值不會被轉移到其他材料上，只在必要時才指定。

這個例子在你有`work/akari/`的情況下可以使用。 為了保護調整後的流媒體資源，將轉換結果輸出到`work/akari-preview/`。 `work/akari/`是本地工作資料。 儲存母版、全試行、層和使用量。 只能使用轉換器進行轉換。 檢查結果顯示在`report.json`，重複和差值顯示在`preview/`。 轉換會更新輸出的同名檔案。

### 新生成(付費)

人物的預設值是`--preset human --image-size 2K --aspect-ratio 9:16`。 建議從正面畫一幅全身的畫。 除了上半身外，衣服和鞋子也會由模特兒補充。 9:16的人物保留了所生成層的畫素尺寸，並且初始顯示為肖像。 當顯示全身時，請使用檢視器中的“全身”或 SDK 中的 `setView({ preset: "full" })`。 分配的解析度可以另外設定。

如果要生成傳統人物的上半身，請指定 `--aspect-ratio 1:1`。 當您重新使用已儲存的方形模板時,將自動選擇傳統比例並轉換為 960 × 1280。 當你改變配置檔案時，請使用新的工作目錄，以避免混淆現有部件。

將 Gemini API 的鍵設定為環境變數 `GEMINI_API_KEY` 或 `GOOGLE_API_KEY`。 若將 `.env` 設定為根目錄，則如下所示。 如果直接設定在環境變數中，請刪除`--env-file .env`。 影象和指令都會被髮送到Google的API。 請事先檢查[收費表](https://ai.google.dev/gemini-api/docs/pricing)和[影象生成API](https://ai.google.dev/gemini-api/docs/image-generation)。 再試行也要收費。

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

如果9:16的人物仍然有一個正面的建立目錄，那麼下面的命令只能新增左右45°的材料。 若要同時生成新的檔案，請將`generate`指定為`--steps master,parts,variants,turns,check`。 在轉換過程中，`--painted`也是必需的。

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

若在中途停止，則重新執行相同的命令。 `attempts/`的候選者將被重新檢查，現有影象將被忽略，缺失的部分將被刪除，除非是比抽取源更早的影象。 當你建立另一張圖片時,請指定另一個工作目錄。 `--force`跳過重新檢查候選程式，並且重新生成選定程式的現有輸出。 由於`--only`縮小了提取層,所以我們同時使用`--steps`來保留母版。

<a id="packaging"></a>

## 建立發行版

在倉庫下方的 [release.json](../../../release.json) 中管理產品版本和伺服器中包含的角色。

- 更新 `version` 後,`--sync` 將同步 Rust、TypeScript SDK 和 Python 生成工具的版本、鎖定檔案和安裝示例。 AVF1和素材格式的版本分別管理。
- `characters` 指定了在 `server/assets/` 之下的目錄名稱，按顯示順序排列。 將目標釋出的 `avatar.json`、`preview.png` 和參考部分 PNG 新增到 Git。 未包含在設定中的本地資源將顯示在列表的末尾，而不會包含在釋出中。
- 重新構建伺服器將反映新的順序。 TypeScript SDK的tgz包含WASM，材料另行指定。

Linux x64的建立示例。

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

檔案名稱 `shigusa-v<version>-<platform>.tar.gz` （ Windows 是 `.zip` ）是。 版本號可以透過`shigusa --version`、檢視器頭部和SDK中的`hello.version`來確定。

### 釋出到GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml)透過推送到分支、提取請求和手動執行來進行構建和測試。 只有當推送了與`release.json`版本相匹配的`vX.Y.Z`標籤時,才會建立釋出。

1. 升級 `release.json` 版本並執行 `python3 tools/release.py --sync`。 檢查差異，提交變更並將其推送到`master`。
2. 下面的命令是用於釋出提交的。 標籤中的訊息是釋出說明,請輸入變更點。

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. 在 [構建列表](https://github.com/w-okada/shigusa/actions/workflows/build.yml) 中確認 `release` 作業成功並開啟 [最新版本](https://github.com/w-okada/shigusa/releases/latest)。

當所有五種伺服器和 SDK 透過測試後，同一構建的結果將以固定檔名註冊。 由於Readme的`releases/latest/download/…`指的是最新版本，因此不需要每次發布都重寫。 每個版本都包含一個`SHA256SUMS`，它記錄了6個SHA-256檔案。

<a id="tests"></a>

## 我們會檢查。

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

下一步是啟動本地伺服器。 所有的自動測試都不會呼叫生成API。

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

如果您使用的是Chromium，則可以將可執行檔案的路徑設定為`CHROMIUM`。 操作過程中的影象會輸出到`work/browser/`。 基準影象的更新在`server/`執行`UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden`後視覺上確認了預期的變化。
