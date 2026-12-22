# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · [简体中文](../zh-Hans/README.md) · 繁體中文 · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**給你的AI特工一個臉。**

Shigusa 是一個輕量級影片伺服器,可從單個插圖中動畫 2D 頭像。 您的語音助理可以在說話時移動嘴唇,並在聆聽時改變表情。

**一個伺服器可以只使用 CPU 流多個會話。** 每個WebSocket連線控制自己的頭像。 不同使用者可以同時對同一角色或不同角色進行交談。

您的應用透過 WebSocket 接收渲染影片。 使用**JPEG**瀏覽器顯示或**I420**WebRTC影片輸入。

[下載](#download) · [啟動伺服器](#start) · [使用者指南](guide.md) · [建立角色](#create) · [TypeScript SDK](#developers)

![Shigusa 檢視器顯示四個字元以及表情和頭部運動的控制](../../viewer.png)

## 你能建造什麼?

| 使用案例 | 如何工作 |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI 接待員或語言輔導員 | 匹配頭像的嘴與語音,並透過WebRTC 向呼叫者傳送音訊和影片。 |
| 網站指南 | 在瀏覽器中顯示傳入的 JPEG 幀。 Shigusa 處理伺服器上的資產和渲染。 |
| AI特工之間的對話 | 每個字元開啟一個WebSocket。 動畫演講者的嘴巴,並將聽眾轉向演講者。 |

## 流媒體如何工作

從插圖或文字提示中建立字元一次。 在流式傳輸過程中,Rust 渲染器在 CPU 上執行,而不需要 GPU 或生成式 AI 呼叫。

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** 壓縮幀以減少頻寬。 這是瀏覽器檢視器中的預設值。
- **I420** 傳送未壓縮影片。 無需JPEG解碼或顏色轉換,直接將幀傳輸到相容的WebRTC影片源。 為了獲得最佳效果,請在同一臺計算機上執行 bot 和 Shigusa,以便將高頻寬流量保持在本地。

機器人將影片與音訊同步,並透過 WebRTC 客戶端(例如 LiveKit SDK )將兩者流式傳輸給呼叫者。

### 四個同時會話的 CPU 使用

在 Core i9-14900KF 上,所有四個連線都支援 **關於30的fps在648 × 864** 與 「いと」 的演示。 該表顯示了所有四個連線的平均伺服器 CPU 使用情況。

| 格式 | 啟用45°轉向 | 禁用(21°限制) | 減少CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 1.10邏輯CPU | 0.84邏輯CPU | 24% |
| I420 | 1.09邏輯CPU | 0.96邏輯CPU | 12% |

啟用 45° 轉向以實現更廣泛的移動。 對於大多數面向前端的對話,請禁用它們以減少 CPU 使用量。 [測試條件和單次測試結果](development.md#benchmarks)

<a id="download"></a>

## 下載

開始使用任何 13 捆綁字元。 無需開發工具或 API 金鑰。

下載適用於您電腦的最新版本。 對於私有儲存庫,請登入具有訪問許可權的 GitHub 帳戶。

| 計算機 | 下載 |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac(M系列) | [適用於 Mac 的 Apple Silicon][macos-arm64] |
| Mac （ Intel ） | [Mac的Intel版本][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux(ARM 64位元) | [Linux ARM64][linux-arm64] |

您可以透過在螢幕左上角的蘋果選單中選擇"關於此Mac " , 檢查您的Mac型別。

[GitHub版本](https://github.com/w-okada/shigusa/releases) 還提供早期版本和 `SHA256SUMS` 檔案以驗證下載。

<a id="start"></a>

## 啟動伺服器

使用 [Docker](../../docker.md) 時，請在儲存庫根目錄執行 `docker compose up --build`，然後開啟步驟 3 的網址。

1. 解壓縮存檔(Windows 上的 `.zip`,Mac 和 Linux 上的 `.tar.gz` ) 。 找到包含`assets`和`shigusa`(Windows上的`shigusa.exe`)的資料夾。
2. 在該位置開啟終端,並執行以下命令之一。
3. 保持終端開啟。 在您的瀏覽器中訪問[http://127.0.0.1:8090/](http://127.0.0.1:8090/)。 你應該看到「いと」 。

**Windows ( PowerShell )**

在檔案資源管理器位址列中鍵入 `powershell` 並按 Enter。

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac和Linux**

在終端中,鍵入 `cd` 後面加上空格。 將解壓資料夾拖動到終端並按 Enter。

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

要退出,請在終端中按 **Ctrl+C 複製到資料夾**。 下次,從步驟 2 開始。

## 嘗試控制

選擇 **演示** 以檢視對話中的角色。 選擇 **跟蹤指標** 以切換回滑鼠控制。 使用頂部的語言選單來更改介面。

| 目標 | 行動 |
| -------------------------- | --------------------------------------------------------------------------------- |
| 更改表示式 | 選擇一個表示式或點選字元,以獲得持續約三秒鐘的隨機表示式。 |
| 放大 | 選擇框架下的面孔或使用滑鼠輪盤。 |
| 移動影象 | 用滑鼠右鍵拖動。 選取"縱向"以重置檢視。 |
| 步行 | 選擇"全身 " , 然後選擇"站立行走"或"前進行走 " ( 6步驟 ) 。 |
| 顯示多個字元 | 選擇新增檢視 ,然後在每個磁貼頂部選擇一個名稱。 |

[角色預覽和控制](guide.md) · [儲存和載入字元](guide.md#transfer) · [故障排除](guide.md#troubleshooting)

<a id="create"></a>

## 建立角色

[設定生成工具](guide.md#setup) ,選擇建立並提供影象或文字。 **生成將影象和文字傳送到 Google,併產生 Gemini API 費用。**

使用[檢查和維修](guide.md#inspect)檢查閃爍和轉向。 儲存修復後的副本,同時保留原始檔案。

<a id="developers"></a>

## 針對開發人員

從Node.js或使用TypeScript SDK 瀏覽器控制頭像。 此示例連線到執行中的 Shigusa 伺服器並接收微笑的頭像的 I420 幀。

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

您也可以使用相同的 SDK,在不執行伺服器的情況下,使用 WebAssembly ( WASM ) 本地渲染。

- [從原始碼構建](development.md#build) · [打包一個發行版](development.md#packaging)
- [下載 TypeScript SDK 的軟體][typescript] ( `shigusa-client.tgz` ) · [SDK指南](sdk.md)
- [WebSocket和WASM](development.md#typescript) · [影片幀格式](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
