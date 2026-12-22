# Shigusa

[English](../../../README.md) · [日本語](../ja/README.md) · 简体中文 · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**给你的AI特工一个脸。**

Shigusa 是一个轻量级视频服务器,可从单个插图中动画 2D 头像。 您的语音助理可以在说话时移动嘴唇,并在聆听时改变表情。

**一个服务器可以只使用 CPU 流多个会话。** 每个WebSocket连接控制自己的头像。 不同用户可以同时对同一角色或不同角色进行交谈。

您的应用通过 WebSocket 接收渲染视频。 使用**JPEG**浏览器显示或**I420**WebRTC视频输入。

[下载](#download) · [启动服务器](#start) · [用户指南](guide.md) · [创建角色](#create) · [TypeScript SDK](#developers)

![Shigusa 查看器显示四个字符以及表情和头部运动的控制](../../viewer.png)

## 你能建造什么?

| 使用案例 | 如何工作 |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI 接待员或语言辅导员 | 匹配头像的嘴与语音,并通过WebRTC 向呼叫者发送音频和视频。 |
| 网站指南 | 在浏览器中显示传入的 JPEG 帧。 Shigusa 处理服务器上的资产和渲染。 |
| AI特工之间的对话 | 每个字符打开一个WebSocket。 动画演讲者的嘴巴,并将听众转向演讲者。 |

## 流媒体如何工作

从插图或文本提示中创建字符一次。 在流式传输过程中,Rust 渲染器在 CPU 上运行,而不需要 GPU 或生成式 AI 调用。

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** 压缩帧以减少带宽。 这是浏览器查看器中的默认值。
- **I420** 发送未压缩视频。 无需JPEG解码或颜色转换,直接将帧传输到兼容的WebRTC视频源。 为了获得最佳效果,请在同一台计算机上运行 bot 和 Shigusa,以便将高带宽流量保持在本地。

机器人将视频与音频同步,并通过 WebRTC 客户端(例如 LiveKit SDK )将两者流式传输给呼叫者。

### 四个同时会话的 CPU 使用

在 Core i9-14900KF 上,所有四个连接都支持 **关于30的fps在648 × 864** 与 「いと」 的演示。 该表显示了所有四个连接的平均服务器 CPU 使用情况。

| 格式 | 启用45°转向 | 禁用(21°限制) | 减少CPU |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 1.10逻辑CPU | 0.84逻辑CPU | 24% |
| I420 | 1.09逻辑CPU | 0.96逻辑CPU | 12% |

启用 45° 转向以实现更广泛的移动。 对于大多数面向前端的对话,请禁用它们以减少 CPU 使用量。 [测试条件和单次测试结果](development.md#benchmarks)

<a id="download"></a>

## 下载

开始使用任何 13 捆绑字符。 无需开发工具或 API 密钥。

下载适用于您电脑的最新版本。 对于私有储存库,请登录具有访问权限的 GitHub 帐户。

| 计算机 | 下载 |
| ---------------------- | -------------------------------------- |
| Windows ( Intel , AMD ) | [Windows x64][windows-x64] |
| Mac(M系列) | [适用于 Mac 的 Apple Silicon][macos-arm64] |
| Mac （ Intel ） | [Mac的Intel版本][macos-x64] |
| Linux ( Intel , AMD ) | [Linux x64][linux-x64] |
| Linux(ARM 64位元) | [Linux ARM64][linux-arm64] |

您可以通过在屏幕左上角的苹果菜单中选择"关于此Mac " , 检查您的Mac类型。

[GitHub版本](https://github.com/w-okada/shigusa/releases) 还提供早期版本和 `SHA256SUMS` 文件以验证下载。

<a id="start"></a>

## 启动服务器

使用 [Docker](../../docker.md) 时，在仓库根目录运行 `docker compose up --build`，然后打开第 3 步中的网址。

1. 解压缩存档(Windows 上的 `.zip`,Mac 和 Linux 上的 `.tar.gz` ) 。 找到包含`assets`和`shigusa`(Windows上的`shigusa.exe`)的文件夹。
2. 在该位置打开终端,并运行以下命令之一。
3. 保持终端打开。 在您的浏览器中访问[http://127.0.0.1:8090/](http://127.0.0.1:8090/)。 你应该看到「いと」 。

**Windows ( PowerShell )**

在文件资源管理器地址栏中键入 `powershell` 并按 Enter。

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac和Linux**

在终端中,键入 `cd` 后面加上空格。 将解压文件夹拖动到终端并按 Enter。

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

要退出,请在终端中按 **Ctrl+C 复制到文件夹**。 下次,从步骤 2 开始。

## 尝试控制

选择 **演示** 以查看对话中的角色。 选择 **跟踪指针** 以切换回鼠标控制。 使用顶部的语言菜单来更改界面。

| 目标 | 行动 |
| -------------------------- | --------------------------------------------------------------------------------- |
| 更改表达式 | 选择一个表达式或点击字符,以获得持续约三秒钟的随机表达式。 |
| 放大 | 选择框架下的面孔或使用鼠标轮盘。 |
| 移动图像 | 用鼠标右键拖动。 选取"纵向"以重置视图。 |
| 步行 | 选择"全身 " , 然后选择"站立行走"或"前进行走 " ( 6步骤 ) 。 |
| 显示多个字符 | 选择添加视图 ,然后在每个磁贴顶部选择一个名称。 |

[角色预览和控制](guide.md) · [保存和加载字符](guide.md#transfer) · [故障排除](guide.md#troubleshooting)

<a id="create"></a>

## 创建角色

[设置生成工具](guide.md#setup) ,选择创建并提供图像或文本。 **生成将图像和文本发送到 Google,并产生 Gemini API 费用。**

使用[检查和维修](guide.md#inspect)检查闪烁和转向。 保存修复后的副本,同时保留原始文件。

<a id="developers"></a>

## 针对开发人员

从Node.js或使用TypeScript SDK 浏览器控制头像。 此示例连接到运行中的 Shigusa 服务器并接收微笑的头像的 I420 帧。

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

您也可以使用相同的 SDK,在不运行服务器的情况下,使用 WebAssembly ( WASM ) 本地渲染。

- [从源代码构建](development.md#build) · [打包一个发行版](development.md#packaging)
- [下载 TypeScript SDK 的软件][typescript] ( `shigusa-client.tgz` ) · [SDK指南](sdk.md)
- [WebSocket和WASM](development.md#typescript) · [视频帧格式](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
