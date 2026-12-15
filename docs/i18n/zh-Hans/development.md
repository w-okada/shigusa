# Shigusa开发指南

[English](../../development.md) · [日本語](../ja/development.md) · 简体中文 · [繁體中文](../zh-Hant/development.md) · [한국어](../ko/development.md) · [Español](../es/development.md) · [Português (Brasil)](../pt-BR/development.md) · [Français](../fr/development.md) · [Deutsch](../de/development.md) · [Italiano](../it/development.md) · [Русский](../ru/development.md) · [العربية](../ar/development.md) · [हिन्दी](../hi/development.md) · [Bahasa Indonesia](../id/development.md) · [Bahasa Melayu](../ms/development.md) · [বাংলা](../bn/development.md)

[启动和下载](README.md) · [操作指南](guide.md) · [SDK](#typescript) · [生成](#create) · [分发](#packaging) · [验证](#tests)

<a id="build"></a>

## 从源代码启动

从项目的路径中运行。

Rust 1.96 已验证。 构建需要CMake和C编译器来编译libjpeg-turbo。 在 × 86 / × 86-64 上,在构建之前安装 NASM 将启用 JPEG SIMD 优化。 若只想移動附帶的角色，則不需要Python和API鍵。

```sh
cd server
cargo run --release --locked -- serve --host 127.0.0.1
```

打开[http://localhost:8090/](http://localhost:8090/) 首先，它追踪指针。 使用「手動」或「自動」操作，以便於操作。 若要手動改變呼吸，請關掉「呼吸」。

## 项目结构

Shigusa是一种可在浏览器中运行的分发系统，可以从一张图片或文字创建2D头像。 Rust的渲染引擎可以在服务器上运行，并在WebSocket中发布，也可以在浏览器或Node.js Worker中作为WebAssembly（WASM）运行。 浏览器的初始设置是JPEG（质量85）。 另外，I420 RAW也可用於非壓縮的影像處理。

| 目录 | 内容 |
| --- | --- |
| [core/](../../../core/) | 通用库 `shigusa-core` 。 材料、动画、绘图、操作、I420和AVF1 |
| [wasm/](../../../wasm/) | `shigusa-wasm`在SDK的Worker中运行。 JPEG被Rust压缩 |
| [server/](../../../server/) | Rust的可执行文件 `shigusa`、查看器、人物素材、绘图测试 |
| [sdk/typescript/](../../../sdk/typescript/) | TypeScript SDK `@shigusa/client` 。 从应用程序中接收视频和控制头像 |
| [tools/shigusa-gen/](../../../tools/shigusa-gen/) | Python包裝`shigusa_gen`。 材料生成、检查和转换 |
| [tools/verification/](../../../tools/verification/) | 检查流媒体和浏览器 |
| [docs/sdk.html](../../sdk.html?lang=zh-Hans) | TypeScript SDK指南。 引入步骤、运行示例、API参考 |
| `work/` | 生成数据和日志。 运行时创建并排除在 Git 管理之外 |

## 显示和材料

使用「臉部和身體方向」操作時，會切換到手動模式。 左右兩邊的「左」、「右」、「右」各有一個角度，可用滑塊來調整。 左右两侧的人物最多可以移动45°，而只有正面的人物的脸部最多可以移动21°。 能夠在旋轉時使用眨眼、表情、口型。 若有多人有不同的最大面部角度，则显示其各自上限的比例。

初次连接时和单人显示中切换角色时的画角为**肖像**。 **全身、肖像、面孔**可以通过“角度”切换。 分配的分辨率不变。 「角度微調和參數」可以調整倍率和位置，再次選擇相同的角度時可重置調整。

**用左右45度的画法**在初始状态下只对相应的角色开启。 若不用，則將其切成薄片。 多人模式中，玩家可以选择一个角色进行操作，而操作会反映在所有角色身上。 若是全部的角色都使用正面素材，則會轉換為傳統的繪畫。 手動模式下，面部最大左右傾角為21°，指針追蹤模式下最大傾角約為17.9°。 物体的宽度和位置会改变以表示方向，滑块显示的变形强度为-100%到100%。 即使在切换角度的时候，也会保持勾选状态。

頭髮的長度與耳朵的大小有關，如果頭髮的長度與耳朵的大小相同，那麼耳朵的長度和耳朵的大小就會相等。 短髮和貓耳是不適用的。 面部的深度系数为标准的0.45，「いと」为0.43。 `avatar.json`的`tuning.classicYawHeight`（0-1）只能在关机时调整。 若是眼睛的位置偏低，則會造成眼睛和鼻子間的距離變小，使得眼睛和鼻子之間的距離變小。 若忽略，則指定的`tuning.yawHeight`會優先於默認值。

「いと」在开启时，在全身、肖像和脸部的任何角度都会补充正面和左右两侧的原画。 在漫畫和動畫中也有出現。 当全身显示或缩放到腰部时，使用左右45°的全身原画，根据身体方向绘制裙子、膝盖和鞋子的侧面。 前進時的移動方向是相機的方向。 当您更改零件的显示状态时,正面的零件将被变形,并且在角度上限内绘制。

「いと」的绘图使用专用的对应点，`avatar.json`的绘图使用`"portraitRig": "ito-v2"`。 请将原始的`preview.png`和`parts/turn_left.png`、`parts/turn_right.png`、`parts/turn_full_left.png`和`parts/turn_full_right.png`一起发布。 `ito-v1`的旧版本也可以用传统的绘图方式读取。 此外，还有ZIP格式的文件。 当用相应的字符启动查看器时,线程数量将设置为最多 4 根据服务器的逻辑核心数量。

左耳和右耳作为独立的部分在头上的人物，在读取时根据耳朵的位置和大小自动判断。 相应的角色可以通过“猫耳”左右的滑块来调节耳朵的高低。 耳朵會因微笑或驚訝而上升，因悲傷或憤怒而下降，在眨眼時只會一邊下降。 由於耳朵的位置不對稱，所以耳朵會隨著頭部的移動而移動，有時也會因為耳朵的位置不對稱而產生聲音。 頭髮上畫的耳朵不能移動。

### 行走和定位

- 全身行走使用左右腿的部份，或是將左右腿分開的全身素材用在身體圖像上。 后者使用`fixedFromY`的材料，从脚下的透明间隙推断脚的位置。 若不穿長裙等，則不會顯示腳部操作。
- 由於是全身行走的遊戲，在停止時可以分別調整左腳和右腳。 右手伸出「前後」，左手伸出「膝蓋」，右手伸出「前後」，左手伸出「膝蓋」。
- 直到“停止”为止。 按下「前進（6步）」，就會從畫面角度稍微往前走，並自動停止。 再次按下，从头开始播放。 速度是0.5到1.8倍。
- 步行方式可以通过滑块在“标准”和“平稳”之间调整。 兩端的按鈕也可以切換。 初回限定盤收錄了「無限」的原聲帶。 腳部的動作，包括手臂的動作和身體的動作。 前后步幅从下一个“前进”开始变化，除此之外还可以在行走中调整。
- 停止按钮停止在当前深度的步行，并返回到手动设置的脚部姿势。 「重新站立」也會將腳的設定初始化，並將它們恢復到手前的站立姿勢。

斜面的位置调整可以在`keyed-v1`中使用。 该值的单位是768×920像素的标准图像上的像素。

### 附加角色ID

下面的表格列出了13个服务器。 初始化為「いと」。 由「卡通人物」切換。

| 角色(预览) | 目录名和角色ID |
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

### 字符ZIP发送和接收

ZIP包含`avatar.json`、参考部件图像和预览。 加载的角色会被保存到`imported-…/`材料目录中，并在重新启动后仍可使用。

 您可以在`GET /api/characters/<id>`中获取ZIP文件，并在`POST /api/characters`中发送ZIP文件。 `Content-Type`是`application/zip`的发送端。 如果成功，则返回 HTTP 201 和包含新 `id` 和 `name` 的 JSON。 在LAN上，两者都在`X-Avatar-Code`标题中指定生成代码。

<a id="typescript"></a>

### 从TypeScript应用程序使用

您可以从 Node.js 22 或更高版本或浏览器应用导入 [TypeScript SDK](sdk.md)。 若要查看示例和每个方法的使用说明，请在浏览器中打开[TypeScript SDK 指南](../../sdk.html?lang=zh-Hans)。 如果使用 [已分发的SDK](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz),则在应用程序目录中运行 `npm install ./shigusa-client.tgz`。 从源代码中构建 SDK 时,请准备 Rust 和 Node.js 22 或更高版本,并在储存库的路径下运行以下命令。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

将生成的 `shigusa-client-<version>.tgz` 复制到应用程序中,然后在应用程序端运行 `npm install ./shigusa-client-*.tgz`。 服务器启动后,ESM 会使用以下方式。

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

`backend`的默认值是`"websocket"`。 要在手中绘制,请将上面的构造函数修改如下: 请将材料目录(`avatar.json`和`parts/`)复制到应用程序中。

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM可以使用API，而不需要启动Shigusa服务器。 参见[材料指定和测量程序](sdk.md#wasm)。 LiveKit的转换、传输和语音同步将在应用程序中实现。 若只要傳送影像，並且首先移位為0，則使用`frame.copyPayload()`。 参见[AVF1框架结构](#avf1)。

### 格式和JPEG质量

在「配送設定」中的「傳輸形式」中，可以在每個連接中切換JPEG和I420 RAW。 JPEG可以调整质量从1到100。 通常情况下，降低这个值会减少传输量。 影像下方的「帧容量」和「接收带宽」可以确认效果。 JPEG 显示 Canvas 2D,I420 RAW 显示 WebGL。

外部客户端连接到`ws://localhost:8090/ws`。 若要从第一个二进制消息中接收I420 RAW，在机器人端指定`ws://localhost:8090/ws?format=i420`。 `hello.config`在连接时会包含`format`和`jpegQuality`。 在连接后,您仍然可以通过发送文本消息来切换以下任意一项。

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

WebSocket和WASM的初始视角是`portrait`。 `snapshot`命令也可以省略`--preset`，这样的话它就会是垂直的。 WebSocket的视角在`{"type":"view","preset":"face"}`中指定。 `full`（全身）、`portrait`（肖像）、`face`（面部）。 参见[SDK中的角度指定和微调](../../sdk.html?lang=zh-Hans#framing)。

<a id="avf1"></a>

#### AVF1框架结构

每个WebSocket二进制消息包含一个[Shigusa 独有的AVF1头](../../../core/src/frame.rs)和一个图像。 所有的数值都是无符号的，多字节值是小印第安。 16位元版本不兼容。 更新后的服务器会自动重新启动。 外部客户端必须从旧的 `compression` 设置切换到 `format`。

| 字节位 | 菲尔德 | 内容 |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0`是I420 RAW，`1`是JPEG |
| 5 | HeaderSize | 《汉书·卷一百》 现在是`32` |
| 6〜7 | Flags | 預約區域。 现在是`0` |
| 8〜9 | Width | 宽度(像素) |
| 10〜11 | Height | 高度(像素) |
| 12〜15 | DataSize | 影像数据字节数 |
| 16〜23 | FrameId | 每个连接从1开始的帧数 |
| 24〜31 | TimestampUs | 开始绘制时的单调增加时钟值(微秒) |

接收方检查`HeaderSize >= 32`和`HeaderSize + DataSize == messageLength`，并从`HeaderSize`的位置读取影像。 在格式和分辨率改变后不久，可能会收到已经发送的帧。 每次都要检查头部。 I420是Y、U、V平面的无缝排列，宽度×高度×3/2字节。 JPEG是单独解码的图像。

- `FrameId`在进入发送等待状态之前进行编码。 即使改变了格式、分辨率和字符，序列仍然保持不变。 被丢弃的帧会失去编号，并在重新连接时返回到1。
- `TimestampUs`在Unix系统中是`CLOCK_MONOTONIC`，在其他系统中是进程的共同起点。 与Unix时间不同，它表示日期。 與其他時鐘的時間比較需要使用標準時。 JavaScript 能够在 `DataView.getBigUint64(offset, true)` 中读取两个 64 位值。
- 服务器最多可以保留两个等待传输的视频，如果满了，就会丢弃最旧的一个。 当更新角色信息（`hello`）时，将删除旧的等待传输的影像。 控制通知和统计数据将与视频分开。 浏览器会留下最近的一个图像等待绘制。
- 统计中的`dropped`是服务器在计算期间中丢弃的帧数，`encodeMs`是创建帧（包括头）的平均时间。 查看器的“绘图间隔”是最近两个接收帧的时间差除以数字差值。

<a id="benchmarks"></a>

### 多会话传输负载

Shigusa控制每个WebSocket连接的头像移动和绘制设置。 即使选择了相同的角色，每个连接也会独立绘制图像。

Linux x64、Intel Core i9-14900KF 和 Shigusa v0.3.0 的发布版本进行测试。 表中的 CPU 使用率是服务器进程在所有会话中所花费的 CPU 时间除以已过去时间。 1.0相当于继续使用一个逻辑CPU。

| 输出格式 | 同步连接数 | 左右 45° 绘图开启 | 关闭(最大21°) | 关机减载率 |
| --- | ---: | ---: | ---: | ---: |
| JPEG（质量85） | 1 | 0.39分 | 0.28分 | 大约29% |
| JPEG（质量85） | 4 | 1.10分 | 0.84分 | 大约24% |
| I420 | 1 | 0.37分 | 0.26分 | 大约30% |
| I420 | 4 | 1.09分 | 0.96分 | 大约12% |

每个连接都播放了 「いと」 的演示，以肖像、648 × 864、30 fps、绘图 1 线程。 角度是面向的上限。 在演出中，她的表情會有所改變。 在 TypeScript SDK 中,您可以在 `avatar.setView({ painted: false })` 中将其关闭。

在同一台机器上的Node.js连接到WebSocket，在所有连接完成后等待3秒，在每种情况下测量15秒。 在所有条件下，每个连接的接收速度大约为30 fps，并且没有丢失帧号。 减少的比例是根据四舍五入之前的CPU使用量计算的。

不包括接收方处理、音频生成和WebRTC传输的负载。 实际的负载会因CPU、角色、动作、分辨率和线程数量而有所不同。

## 服务器设置

<a id="lan"></a>

### 从其他设备打开

默认情况下，所有IPv4接口都会接收。 若8090已被其他服务使用,则在`server/`中启动:

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

从同一局域网的终端打开引导日志中显示的局域网URL（例如`http://192.168.0.3:8091/`）。 如果有多个IP地址，日志将显示默认路由的地址。 WebSocket也使用相同的主机和端口。 每个连接都有独立的视频和设置。

为了限制等待，`--host`可以指定LAN端的IP地址或本地专用的`127.0.0.1`。 由於沒有加密或認證的影像流，請在可信的網路中使用。 从局域网之外，可以使用现有的VPN或SSH连接。 如果您可以通过 SSH 连接到服务器,请在您的终端上运行 `ssh -N -L 18091:127.0.0.1:8091 user@host`,并在连接时打开 `http://127.0.0.1:18091/`。

### 作为Linux用户服务启动

在 `server/` 上运行以下命令将会启动 systemd 的临时服务 `shigusa.service`。 请在端口 8091 空闲的情况下运行。

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

停止是`systemctl --user stop shigusa.service`。 暂时服务没有自动启动设置。 如果要移动项目,请在移动前停止并在移动目标处重复上述步骤。

### 静止图像和测量

在 `server/` 中运行。 若省略`--character`，则使用列表的首位。 若要使用其他字符，可以在`--character`中指定`assets/`下方的目录名。

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw`（面部）和`bodyYaw`（上半身）是屏幕左侧的`-1`，正面的`0`，屏幕右侧的`1`。 若左右45°的畫法有效，在上面的例子中，臉向右45°，身體向右22.5°。 `avatar.json`的`tuning.yawDegrees`允许你将脸部最大角度设置为0-45°。 若只使用正面材料，面部的上限為此設定與21°之中較小者。

最后一个命令在`assets/test/`中生成全角色测试人物图形。 重新启动服务器。 每个子命令的选项可以在`--help`中查看。

<a id="create"></a>

## 创建角色

从这里开始,在项目的路径中运行。 需要Python 3.11或更高版本和uv。

### 从查看器创建(付费)

在服务器启动时检测项目的 `tools/shigusa-gen`。 可以使用正常的启动命令。 若要从自己的工作目录启动，请指定`shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets`。 生成需要Python 3.11或更高版本、uv、服务器端`GEMINI_API_KEY`或`GOOGLE_API_KEY`。 项目下方的 `.env` 在每次创建时都会被读取。

1. 在“角色”旁边的“+ 创建”打开，指定角色名称和类型。 新角色使用2K、9:16，生物使用2K、3:4的全身结构。 若要使用人物左右45°的绘画，请打开“也生成左右45°的绘画素材”。 初始状态为关闭。
2. 用「從一張圖片」選擇或放下圖像，或用「從提示」輸入畫風、外觀等。 静态图像可以是PNG、JPEG或WebP（10 MiB，长边8192px，最多2400万像素），文本最多2000字。 图像将被转换为长边小于2048px的PNG文件。
3. 如果在服务器上打开一个回路URL，例如`http://127.0.0.1:8091/`，则不需要代码。 从LAN地址创建和恢复时，输入服务器自动生成的`work/generation/access-code.txt`生成代码。 API 键不会输入浏览器。 由於HTTP不會加密通訊內容，因此應該使用可信的LAN或SSH傳輸。
4. 按下「開始製作」，並確認外部發送和收費。 Gemini API 用于创建母版和提取单张图片的零件。 输入和资源将被发送到Google，重试也会收取费用。 人物的图像生成是从一张图片开始19次，从提示开始20次，不需要重试。 若選擇左右各45°，則每次增加3次，分別為22次和23次。 使用量记录在工作目录的`usage.json`中。
5. 生产过程中也会继续传输。 在“已提取的部件”中，通过检查的头发和眼睛缩小图像以及名字按照新的顺序排列。 由於有些片段會在抽取後分開左右，因此圖像的點數和完成時用來繪畫的片段數目可能不同。 即使关闭对话框，处理也不会停止。 如果使用相同的浏览器和URL，在重新加载后仍然可以查看已完成的操作数量、正在处理的组件名称和尝试次数。 完成後，按「顯示角色」即可切換。 其他连接的显示将保留。
6. 若是「重新開始」，則會繼續保存原來的資料。 缺失的部分在本地重新检查过去的候选人，并重新使用通过的图像。 再次检查是免费的。 如果没有可用的候选人，则需要支付API费用来生成新图像。

若選擇左右45°，則在正面必需元素完成後，將左右斜臉（包括頭髮、眼睛和嘴巴）合併成一張圖像，並且生成左右各一張身體。 在生成API时，`painted=true`会在开始时添加到查询中（仅限`preset=human`，默认为`false`）。

在「てん」、「ろく」、「こと」和「ジン」中，`"portraitRig": "keyed-v1"`的角度为左右45°。 自动从正面和斜面中找出眼睛、鼻子、嘴巴、下巴和头发等对应点，并将其保存到`avatar.json`中的`headTurn`。 计算和变形检查在服务器内部进行，没有额外的API调用。 如果在检查面部方向或对应点时失败，则在继续生成躯体之前重新尝试斜面。 此外，也可以在生成后检查左右方向的轮廓和闪烁。

请使用ZIP文件进行迁移,其中包含`parts/turn_head.png`和左边的`parts/turn_torso_left.png`和`parts/turn_torso_right.png`。 现有的`layers-v1`也可以被读取。 「こと」 「ジン」的猫耳可以在`earL`和`earR`中单独移动。

每个服务器进程每次只能生成一个。 材料、输入、日志和检查结果都保留在`work/generation/generated-…/`中。 完成后的角色会默认登记在`server/assets/generated-…/`上，并且可以由同一服务器上的所有用户选择。 请勿公开生成代码、原始图像或输入文本。

[我们会检查并修复它](guide.md#inspect)

### 使用已保存的图层

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar`是為了配合「阿卡里」的領子形狀而重疊脖子和衣服的設定。 `--sleeve-seams 308 652`將身體上左右的袖子分開，以避免與手臂的圖層重複顯示。 这些值不会被转移到其他材料上，只在必要时才指定。

这个例子在你有`work/akari/`的情况下可以使用。 为了保护调整后的流媒体资源，将转换结果输出到`work/akari-preview/`。 `work/akari/`是本地工作数据。 保存母版、全试行、层和使用量。 只能使用轉換器進行轉換。 检查结果显示在`report.json`，重复和差值显示在`preview/`。 转换会更新输出的同名文件。

### 新生成(付费)

人物的默认值是`--preset human --image-size 2K --aspect-ratio 9:16`。 建議從正面畫一幅全身的畫。 除了上半身外，衣服和鞋子也會由模特兒補充。 9:16的人物保留了所生成层的像素尺寸，并且初始显示为肖像。 当显示全身时，请使用查看器中的“全身”或 SDK 中的 `setView({ preset: "full" })`。 分配的分辨率可以另外设置。

如果要生成传统人物的上半身，请指定 `--aspect-ratio 1:1`。 当您重新使用已保存的方形模板时,将自动选择传统比例并转换为 960 × 1280。 当你改变配置文件时，请使用新的工作目录，以避免混淆现有部件。

将 Gemini API 的键设置为环境变量 `GEMINI_API_KEY` 或 `GOOGLE_API_KEY`。 若將 `.env` 設定為根目錄，則如下所示。 如果直接设置在环境变量中，请删除`--env-file .env`。 图像和指令都会被发送到Google的API。 请事先检查[收费表](https://ai.google.dev/gemini-api/docs/pricing)和[图像生成API](https://ai.google.dev/gemini-api/docs/image-generation)。 再試行也要收費。

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# Select which parts to extract again.
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

如果9:16的人物仍然有一个正面的创建目录，那么下面的命令只能添加左右45°的材料。 若要同时生成新的文件，请将`generate`指定为`--steps master,parts,variants,turns,check`。 在转换过程中，`--painted`也是必需的。

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

若在中途停止，则重新执行相同的命令。 `attempts/`的候选者将被重新检查，现有图像将被忽略，缺失的部分将被删除，除非是比抽取源更早的图像。 当你创建另一张图片时,请指定另一个工作目录。 `--force`跳過重新檢查候選程式，並且重新生成選定程式的現有輸出。 由于`--only`缩小了提取层,所以我们同时使用`--steps`来保留母版。

<a id="packaging"></a>

## 创建发行版

在仓库下方的 [release.json](../../../release.json) 中管理产品版本和服务器中包含的角色。

- 更新 `version` 后,`--sync` 将同步 Rust、TypeScript SDK 和 Python 生成工具的版本、锁定文件和安装示例。 AVF1和素材格式的版本分别管理。
- `characters` 指定了在 `server/assets/` 之下的目录名称，按显示顺序排列。 将目标发布的 `avatar.json`、`preview.png` 和参考部分 PNG 添加到 Git。 未包含在设置中的本地资源将显示在列表的末尾，而不会包含在发布中。
- 重新构建服务器将反映新的顺序。 TypeScript SDK的tgz包含WASM，材料另行指定。

Linux x64的创建示例。

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

档案名称 `shigusa-v<version>-<platform>.tar.gz` （ Windows 是 `.zip` ）是。 版本号可以通过`shigusa --version`、查看器头部和SDK中的`hello.version`来确定。

### 发布到GitHub Releases

[GitHub Actions](../../../.github/workflows/build.yml)通过推送到分支、提取请求和手动运行来进行构建和测试。 只有当推送了与`release.json`版本相匹配的`vX.Y.Z`标签时,才会创建发布。

1. 升级 `release.json` 版本并运行 `python3 tools/release.py --sync`。 检查差异，提交变更并将其推送到`master`。
2. 下面的命令是用于发布提交的。 标签中的消息是发布说明,请输入变更点。

```sh
python3 tools/release.py
tag=$(python3 -c 'import json; print("v" + json.load(open("release.json"))["version"])')
git tag -a "$tag"
git push origin "refs/tags/$tag"
```

3. 在 [构建列表](https://github.com/w-okada/shigusa/actions/workflows/build.yml) 中确认 `release` 作业成功并打开 [最新版本](https://github.com/w-okada/shigusa/releases/latest)。

当所有五种服务器和 SDK 通过测试后，同一构建的结果将以固定文件名注册。 由於Readme的`releases/latest/download/…`指的是最新版本，因此不需要每次發布都重寫。 每个版本都包含一个`SHA256SUMS`，它记录了6个SHA-256文件。

<a id="tests"></a>

## 我们会检查。

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

下一步是启动本地服务器。 所有的自动测试都不会调用生成API。

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

如果您使用的是Chromium，则可以将可执行文件的路径设置为`CHROMIUM`。 操作过程中的图像会输出到`work/browser/`。 基准图像的更新在`server/`执行`UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden`后视觉上确认了预期的变化。
