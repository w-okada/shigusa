# Shigusa

[English](../../../README.md) · 日本語 · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [한국어](../ko/README.md) · [Español](../es/README.md) · [Português (Brasil)](../pt-BR/README.md) · [Français](../fr/README.md) · [Deutsch](../de/README.md) · [Italiano](../it/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [हिन्दी](../hi/README.md) · [Bahasa Indonesia](../id/README.md) · [Bahasa Melayu](../ms/README.md) · [বাংলা](../bn/README.md)

**あなたの AI エージェントに、顔と表情を。**

Shigusa は、**一枚絵から作った 2D アバターをリアルタイムで動かして配信する軽量な映像サーバー**です。音声で会話する AI に、話すときの口の動きや、相手の話を聞くときの表情を加えられます。

**1 台のサーバーから、CPU だけで複数のセッションに同時配信できます。** WebSocket 接続ごとに表情や口の動きを制御できるので、同じキャラクターあるいは異なるキャラクターを使って複数の利用者に別々の応答を返せます。

アプリは描画済みの映像を WebSocket で受け取ります。ブラウザでの表示には **JPEG**、WebRTC の映像入力には **I420** が使えます。

[ダウンロード](#download) · [起動する](#start) · [操作ガイド](guide.md) · [キャラクターを作る](#create) · [TypeScript SDK](#developers)

![Shigusa の操作画面。「いと」「たろう」「こと」「ジン」を並べ、右側で表情や顔の向きを操作できます。](../../viewer.png)

## こんな使い方ができます

| 用途 | 使い方 |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| AI 受付や語学レッスン | 音声ボットの発話に合わせてアバターの口を動かし、WebRTC で通話相手に映像と音声を届けます。 |
| Web サイトの案内役 | ブラウザで受信した JPEG を次々に表示します。サイト側にキャラクターの素材や専用の描画エンジンを組み込む必要はありません。 |
| 複数の AI による対談 | 登場人物ごとに WebSocket を接続します。話し手の口を動かしながら、聞き手の顔を話し手に向けられます。 |

## 映像配信の仕組み

一枚絵や文章から素材を一度作れば、配信中は Rust 製の描画エンジンがアバターを動かします。描画に GPU や生成 AI の呼び出しは不要です。

```mermaid
flowchart LR
    S["Shigusa<br/>CPU renderer"] -->|WebSocket · JPEG| B["Browser"]
    S -->|WebSocket · I420| A["AI bot"]
    A -.->|Expressions and lip sync| S
    A -->|Audio and video| W["WebRTC client"]
    W -->|WebRTC| U["Remote peer"]
```

- **JPEG** は画像を圧縮して送るため、転送量を抑えられます。同梱のブラウザビューアでは標準でこちらを使います。
- **I420** は無圧縮の映像です。I420 に対応する WebRTC の映像入力に、JPEG の展開や色変換をせずに渡せます。転送量が多いため、Shigusa とボットを同じマシンで動かす場合に向いています。

WebRTC クライアントには、たとえば LiveKit の SDK を使えます。AI ボットに組み込む場合は、Shigusa から受け取った映像をボット側で音声と同期させ、通話相手に配信します。

### 4 セッション同時配信時の CPU 負荷

Core i9-14900KF で「いと」のデモを同時配信したところ、どちらの描画設定でも **4 接続すべてで 648 × 864・約 30 fps** を維持しました。表は 4 接続を合わせた Shigusa サーバーの平均 CPU 使用量です。

| 映像形式 | 左右 45° 描画オン | オフ（最大 21°） | オフ時の負荷削減率 |
| -------- | -----------------: | ----------------: | -----------------: |
| JPEG | 論理 CPU 1.10 個分 | 0.84 個分 | 約 24% |
| I420 | 論理 CPU 1.09 個分 | 0.96 個分 | 約 12% |

大きく横を向く動きが必要なときは「左右45°の描画を使う」をオンにします。正面を向いた会話が中心なら、オフにすると CPU 負荷を抑えられます。[1 接続との比較・測定条件](development.md#benchmarks)

<a id="download"></a>

## ダウンロード

「いと」をはじめとする 13 体を同梱しています。開発ツールや API キーを用意せずに、すぐに動かして試せます。

以下のリンクからお使いのパソコンに合う最新版をダウンロードできます。リポジトリが非公開の場合は、閲覧権限のある GitHub アカウントでログインしてください。

| パソコン | ダウンロード |
| ---------------------- | -------------------------------------- |
| Windows（Intel・AMD） | [Windows x64][windows-x64] |
| Mac（M シリーズ） | [Mac 用 Apple シリコン版][macos-arm64] |
| Mac（Intel） | [Mac 用 Intel 版][macos-x64] |
| Linux（Intel・AMD） | [Linux x64][linux-x64] |
| Linux（ARM 64 ビット） | [Linux ARM64][linux-arm64] |

Mac の種類は画面左上の Apple メニューから「この Mac について」で確認できます。

[リリース一覧](https://github.com/w-okada/shigusa/releases) から過去のバージョンや、ダウンロードしたファイルの確認に使える `SHA256SUMS` も取得できます。

<a id="start"></a>

## 起動する

[Docker](../../docker.md#ja) を使う場合は、リポジトリ直下で `docker compose up --build` を実行し、手順 3 の URL を開きます。

1. ダウンロードしたファイル（Windows は `.zip`、Mac・Linux は `.tar.gz`）を展開します。**`assets` フォルダーと `shigusa`（Windows は `shigusa.exe`）が並んでいる場所**を開きます。
2. その場所でターミナルを開き、下のコマンドを 1 つ実行します。
3. ターミナルは開いたまま、ブラウザで **[http://127.0.0.1:8090/](http://127.0.0.1:8090/)** を開きます。「いと」が表示されたら準備完了です。

**Windows（PowerShell）**

エクスプローラーのアドレス欄に `powershell` と入力して Enter を押します。

```powershell
.\shigusa.exe serve --host 127.0.0.1 --project-root .
```

**Mac・Linux**

ターミナルで `cd` と半角スペースを入力し、展開したフォルダーをドラッグして Enter を押します。

```sh
./shigusa serve --host 127.0.0.1 --project-root .
```

終了するときはターミナルで **Ctrl + C** を押します。次回は手順 2 から始めます。

## 動かしてみる

まず右側の **「デモ」** を押してみてください。キャラクターが会話するように動きます。マウスの動きに戻すには **「追従」** を選びます。

| やりたいこと | 操作 |
| -------------------------- | --------------------------------------------------------------------------------- |
| 表情を変える | 「表情」から選びます。キャラクターをクリックすると約 3 秒だけランダムに変わります |
| 顔を大きく見る | 「画角」で「顔」を選ぶか、マウスホイールで拡大します |
| 表示位置を変える | 右ボタンを押しながらドラッグします。「ポートレイト」で元の位置に戻せます |
| 歩かせる | 「全身」を選び、「その場歩行」または「前進（6歩）」を押します |
| ほかのキャラクターと並べる | 「＋ 表示を追加」を押し、各画面の上で名前を選びます |

[13 体のプレビューと詳しい操作方法](guide.md) · [キャラクターの保存と読み込み](guide.md#transfer) · [困ったとき](guide.md#troubleshooting)

<a id="create"></a>

## キャラクターを作る

自分のイラストや文章から作るには、[生成ツールの準備](guide.md#setup) が必要です。準備ができたら「＋ 作成」で画像または文章を指定します。**新規生成では画像や文章が Google に送信され、Gemini API の利用料がかかります。**

完成したら [品質確認・修復](guide.md#inspect) で、まばたきや横を向いたときの見え方を確認できます。元のキャラクターを残して修復版を保存できます。

<a id="developers"></a>

## 開発者向け

TypeScript SDK を使うと、Node.js やブラウザからアバターを操作できます。次の例では、起動中の Shigusa に接続し、笑顔のアバターの映像を I420 で受け取ります。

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

アプリ内で描画したい場合は、同じ SDK から WebAssembly（WASM）を使い、サーバーを起動せずに動かすこともできます。

- [ソースから起動する](development.md#build) · [配布版を作る](development.md#packaging)
- [TypeScript SDK をダウンロード][typescript]（`shigusa-client.tgz`） · [SDK の使い方](sdk.md)
- [WebSocket と WASM](development.md#typescript) · [映像データの仕様](development.md#avf1)

[windows-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-windows-x64.zip
[macos-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-arm64.tar.gz
[macos-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-macos-x64.tar.gz
[linux-x64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-x64.tar.gz
[linux-arm64]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-linux-arm64.tar.gz
[typescript]: https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz
