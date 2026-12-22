# @shigusa/client

[English](../../../sdk/typescript/README.md) · 日本語 · [简体中文](../zh-Hans/sdk.md) · [繁體中文](../zh-Hant/sdk.md) · [한국어](../ko/sdk.md) · [Español](../es/sdk.md) · [Português (Brasil)](../pt-BR/sdk.md) · [Français](../fr/sdk.md) · [Deutsch](../de/sdk.md) · [Italiano](../it/sdk.md) · [Русский](../ru/sdk.md) · [العربية](../ar/sdk.md) · [हिन्दी](../hi/sdk.md) · [Bahasa Indonesia](../id/sdk.md) · [Bahasa Melayu](../ms/sdk.md) · [বাংলা](../bn/sdk.md)

WebSocket 配信と WebAssembly（WASM）によるローカル描画に共通の TypeScript SDK です。Node.js 22 以上とモジュール Worker 対応ブラウザで使える ESM パッケージです。型定義と WASM を同梱し、実行時に追加の npm 依存はありません。

## アプリに組み込む

[GitHub Releases から最新版をダウンロード](https://github.com/w-okada/shigusa/releases/latest/download/shigusa-client.tgz) し、`shigusa-client.tgz` をアプリの `package.json` と同じ場所に置いて実行します。展開や Rust のインストールは不要です。

```sh
npm install ./shigusa-client.tgz
```

### ソースからパッケージを作る場合

Rust と Node.js 22 以上を用意し、Shigusa のリポジトリで実行します。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

生成された `shigusa-client-0.3.1.tgz` をアプリのプロジェクトにコピーし、アプリ側でインストールします。npm レジストリへの公開は不要です。

```sh
npm install ./shigusa-client-0.3.1.tgz
```

同じマシンで開発する場合は、SDK 側で `npm ci && npm run build` を実行し、アプリ側で `npm install /path/to/shigusa/sdk/typescript` としても使えます。ソースを変更したら SDK を再ビルドしてください。

<a id="wasm"></a>

## WASM でローカル描画する

同梱の `server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/` をアプリの `assets/ito/` にコピーします。SDK の tgz はキャラクター素材を含みません。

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

- Node.js の相対パスはプロセスの作業ディレクトリ基準です。`file:` URL と HTTP(S) URL も指定できます。
- ブラウザでは配信するページを基準に素材の URL を解決します。静的配信なら `dist/` を一式そのまま配置し、`./dist/index.js` からインポートします。`worker.js` と `shigusa.wasm` も配信してください。別の場所の WASM は `wasmUrl` で指定できます。ブラウザが PNG を取得するため、公開範囲に注意してください。
- `assets` には `avatar.json` が入るディレクトリを指定します。末尾のディレクトリ名が ID になります。複数なら `assets: { ito: "./assets/ito", other: "./assets/other" }` と指定し、`character` または `setCharacter()` で選択します。接続時に全素材を読み込むので、大きい場合は `timeoutMs` を調整します。
- WebSocket の `url` は省きます。各クライアントは専用 Worker を 1 つ起動し、`close()` で終了します。WASM は `threads: 1`、`simd: false` 固定です。`processCpuPercent` は `null` です。JPEG は Rust の jpeg-encoder、ネイティブ版は libjpeg-turbo を使うので圧縮結果は異なります。

## 映像と操作

WebSocket で使う場合はサーバーを起動します。`backend: "websocket"` は省略できます。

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

### 顔と上半身の向き

手動モードでは `headYaw` と `bodyYaw` を独立して指定できます。どちらも画面左が `-1`、正面が `0`、画面右が `1` です。各値は正面を基準にします。たとえば体を右に向けたまま顔だけ正面に戻すには、`avatar.setParam("headYaw", 0)` を呼びます。回転中も自動まばたき、表情、口形、`mouthOpen` によるリップシンクが使えます。

`hello.hasPaintedViews` は左右45°用の素材が揃っているかを示します。対応キャラクターでは `hello.view.painted` が初期状態で `true` になり、最大角度は左右 45° です。非対応の場合は `painted: true` を送っても `false` のままで、顔の上限は最大 21° です。顔の上限はキャラクターごとに変更できます。`hello.params.find(p => p.id === "headYaw")?.maxDegrees` で上限を度数で取得できます。旧サーバーではこのフィールドが省略されます。追従・デモモードでは向きが自動制御されます。

`avatar.setView({ painted: false })` で全キャラクターを従来の描画に切り替えられます。顔の上限は左右 21°（キャラクターの設定がこれより小さければその値）です。体は横幅と位置で向きを表現し、`bodyYaw` の `maxDegrees` は省略されます。`onHello` で切り替え後の上限を受け取れます。`painted: true` で標準描画に戻ります。`preset` を指定するときに `painted` を省くとキャラクターごとの初期値に戻るため、従来の描画を続けるには `avatar.setView({ preset: "face", painted: false })` のように指定してください。

`painted` がオンで `hello.hasPaintedViews === true` のとき、`full`、`portrait`、`face` は正面と左右 45° の原画を使えます。旧形式の `layers-v1` では顔のベースと胴体を個別に補間します。WASM では `parts/turn_face_left.png`、`parts/turn_face_right.png`、`parts/turn_torso_left.png`、`parts/turn_torso_right.png` も配信してください。

左右45°を選んで新規生成した人物の `keyed-v1` は、左右の斜め顔を収めた `parts/turn_head.png` と `parts/turn_torso_left.png`、`parts/turn_torso_right.png` を使います。WASM ではこの3枚も配信し、`avatar.json` の `headTurn` を保持してください。

同梱の「いと」は専用の描画を使います。その場歩行と前進中も原画を使います。全身表示やズームアウトで腰まで映るときは、左右45°の全身原画を使い、体の向きに合わせてスカートのひだや膝、靴の側面まで描画します。前進時の移動先はカメラの方向です。パーツの表示状態を変更すると、角度の上限を保ったまま正面のパーツを変形して描画します。WASM で使う際は `preview.png` と `parts/turn_left.png`、`parts/turn_right.png` に加え、`ito-v2` では `parts/turn_full_left.png` と `parts/turn_full_right.png` も配信してください。

### フレームの所有権と時刻

- `frame.payload` は AVF1 ヘッダーを除いた `Uint8Array` です。全リスナーが同じデータを参照します。読み取り専用として扱ってください。`payload.buffer` にはヘッダーも入ります。
- 先頭オフセット 0 が必要な API や所有権を渡す相手には `frame.copyPayload()` を使います。I420 では Y、U、V が隙間なく並び、長さは `width * height * 3 / 2`。JPEG では単独でデコードできる 1 枚の画像です。
- `frameId` と `timestampUs` はどちらも `bigint`。番号は接続ごとに 1 から始まり、破棄や設定変更により欠番が生じます。時刻はサーバーまたは Worker の描画開始時の単調増加時計（µs）です。再接続時には差分の基準を取り直してください。
- WebRTC の映像フレームへの変換、トラック管理、音声との同期や割り込み処理は、SDK をインポートするアプリ側で実装します。映像サイズは各フレームから取得します。
- 自前の WebSocket で受信した場合は `parseAvf1(packet)` だけをインポートできます。引数は `ArrayBuffer` または `Uint8Array`（Node.js の Buffer を含む）。不正なヘッダーやサイズには例外を送出します。

## 接続と通知

| API | 動作 |
| --- | --- |
| `new ShigusaClient(options?)` | 既定 URL は `ws://127.0.0.1:8090/ws`。形式の優先順は `format`、URL のクエリ、サーバー既定の JPEG。任意で `character` に ID、映像設定をトップレベルに指定。 |
| `await connect()` | 選択したキャラクターの hello と、指定した形式・寸法に一致する最初の映像を待ち、`Hello` を返す。先頭の映像も必要なら接続前に購読する。 |
| `await configure({ format: "jpeg", jpegQuality: 80 })` | 部分更新。変更後の形式・寸法に一致するフレームを待つ。fps、品質などは AVF1 で確認できないため適用完了は保証しない。 |
| `await setCharacter(id)` | 選択後の hello と映像を待ち、`Hello` を返す。同じ ID なら再選択せず現在の hello を返す。 |
| `connected` / `hello` | 接続準備済みかどうかと、最後に受け取った対象キャラクターの情報。hello は全操作の現在値を表さない。 |
| `onHello` / `onStats` / `onWalk` | 選択中キャラクターの情報、約 1 秒ごとの集計、歩行状態を通知。キャラクター一覧の更新でも hello が届く。 |
| `onFrame` | フレームごとに呼ぶ。リスナーが返した Promise の処理中は、そのリスナー用に最新の 1 枚だけを待機させる。 |
| `droppedFrames` | 処理待ち中に置き換えた枚数。全購読の合計で接続ごとに初期化。サーバーまたは Worker 側の破棄数は `stats.dropped`。 |
| `onError` / `onDisconnect` | 解析・購読処理などのエラーと、意図しない切断を通知。接続・設定変更の失敗は呼び出し元でも Promise の拒否を処理する。 |
| `close()` | 保留中の処理と再試行を中止して切断。手動での再接続には同じインスタンスを使える。 |

各 `on…(listener)` は購読解除関数を返します。購読は再接続後も継続します。すでに実行中のアプリ側の処理は中断しません。

接続・設定変更・キャラクター選択は 1 件ずつ await してください。`timeoutMs` の既定値は各 5,000 ms です。タイムアウト時には未確定の接続を閉じます。映像設定の範囲は幅・高さが 64〜2048 の偶数、fps が 1〜120、threads が 1〜32、maxError が 0〜4、jpegQuality が 1〜100、simd は真偽値です。

`reconnect: true` なら初回接続の成功後、予期しない切断で 250 ms から最大 5 秒まで待ち時間を倍増させながら再試行します。既定はオフです。初回の接続失敗時はアプリにエラーを返します。再接続時はキャラクターと映像設定を指定し直し、最後に送った操作を復元します。前進の再実行や歩行の途中位置、アニメーション時刻の復元は行いません。

## 操作

接続完了後に使います。無効な ID や範囲外の数値には送信前に例外が発生します。サーバーは操作ごとの成功応答を返しません。

| メソッド | 指定例・使い方 |
| --- | --- |
| `setMode("manual")` | `pointer`（既定）、`manual`、`demo`。ボットが顔の向きなどを指定するときは manual。 |
| `setPointer(0.3, -0.2)` | x、y は各 −1〜1。右・上が正。 |
| `setView({ preset: "portrait" })` | `full`（全身）、`portrait`（ポートレイト）、`face`（顔）。接続時とキャラクター切り替え時は `portrait` です。選び直すと微調整をリセットします。 |
| `setView({ zoom: 1.2, panY: -0.4 })` | 選択中の画角を基準に調整します。zoom は 0.2〜4、panX、panY は −2〜2。 |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | 自動動作を部分更新。manual でも有効。 |
| `setExpression("smile")` | `hello.expressions` から選択。 |
| `setMouthShape("rest")` | `hello.mouthShapes` から選択。口形と表情では後に指定した口の設定が優先される。 |
| `setParam("mouthOpen", 0.5)` | `hello.params` の ID と範囲を使う。口角を維持する場合は開きだけを変更。 |
| `setPart("hair_back", false)` | `hello.parts` の ID と表示の真偽値。 |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | `hello.canWalkInPlace` または `hello.canWalk` が真なら walk、stop、reset を使用可能。forward と脚の手動操作には `hello.canWalk` が必要。速度 0.5〜1.8、柔らかさ 0〜1。 |
| `reset()` | 手動値・プリセット遷移と歩行を初期化。ビュー、モード、パーツ表示、自動動作の設定は維持。 |

## 開発とテスト

```sh
npm ci
npm test
npm run bench
# Start Shigusa in another terminal first.
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:parity
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run bench
```

実サーバーテストは、接続先の既存キャラクターを自分のセッション内で順に選択します。生成 API は使いません。

`test:parity` は3 つの画角と異なる出力サイズで、手動ポーズの I420 をバイト比較します。`bench` は WASM を計測し、`SHIGUSA_URL` を指定するとネイティブ版も計測します。サーバーには同梱の「いと」を元の ID で登録してください。ブラウザの確認には `uv run --with playwright playwright install chromium` の後、`uv run ../../tools/verification/wasm.py` を実行します。

<a id="measurements"></a>

### 計測例

Linux x64、Core i9-14900KF、Node.js 24.22.1、同梱の「いと」、全身、デモ、648 × 864、30 fps、描画 1 スレッド、JPEG 品質 85。起動直後の区間を除く約 3 秒の平均です。処理時間は変形・描画・エンコードの合計で、転送やアプリ側の処理は含みません。

| 実行環境 | I420 | JPEG |
| --- | ---: | ---: |
| ネイティブ（WebSocket） | 8.41 ms / 30.0 fps | 7.91 ms / 30.1 fps |
| Node.js（WASM） | 10.34 ms / 30.1 fps | 12.40 ms / 30.0 fps |

同じマシンの Chromium 158 では、ウォームアップ後の約 1 秒で WASM の I420 は 9.14 ms（30.2 fps）、JPEG は 12.55 ms（30.0 fps） でした。数値は CPU、ブラウザ、素材、同時実行数で変わります。
