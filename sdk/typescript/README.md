# @shigusa/client

Shigusa サーバーの WebSocket クライアントです。Node.js 22 以上の標準 WebSocket を使う ESM パッケージで、TypeScript の型定義を同梱します。実行時に追加の npm 依存はありません。サーバーは別プロセスで起動します。

## アプリに組み込む

Shigusa のリポジトリで実行します。

```sh
cd sdk/typescript
npm ci
npm pack
```

生成された `shigusa-client-0.1.0.tgz` をアプリのプロジェクトにコピーし、アプリ側でインストールします。npm レジストリへの公開は不要です。

```sh
npm install ./shigusa-client-0.1.0.tgz
```

同じマシンで開発する場合は、SDK 側で `npm ci && npm run build` を実行し、アプリ側で `npm install /path/to/shigusa/sdk/typescript` としても使えます。ソースを変更したら SDK を再ビルドしてください。

## 映像と操作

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
  // この位置でアプリの映像処理へ渡す。非同期ならその Promise を返す。
  console.log(frame.frameId, frame.timestampUs, frame.width, frame.height, frame.payload.length);
});

const hello = await avatar.connect();
console.log(hello.character, hello.expressions);
avatar.setMode("manual");
avatar.setExpression("smile");
avatar.setParam("headYaw", 0.3);
avatar.setMouthShape("a");

// 実際のアプリではルーム退出時などに呼ぶ。
function stop() {
  unsubscribe();
  avatar.close();
}
```

### フレームの所有権と時刻

- `frame.payload` は AVF1 ヘッダーを除いた `Uint8Array` です。全リスナーが同じデータを参照します。読み取り専用として扱ってください。`payload.buffer` にはヘッダーも入ります。
- 先頭オフセット 0 が必要な API や所有権を渡す相手には `frame.copyPayload()` を使います。I420 では Y、U、V が隙間なく並び、長さは `width * height * 3 / 2`。JPEG では単独でデコードできる 1 枚の画像です。
- `frameId` と `timestampUs` はどちらも `bigint`。番号は接続ごとに 1 から始まり、破棄や設定変更により欠番が生じます。時刻はサーバーの描画開始時の単調増加時計（µs）です。再接続時には差分の基準を取り直してください。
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
| `droppedFrames` | 処理待ち中に置き換えた枚数。全購読の合計で接続ごとに初期化。サーバー側の破棄数は `stats.dropped`。 |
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
| `setView({ zoom: 1.2, panY: -0.4 })` | zoom は 0.2〜4、panX、panY は −2〜2。 |
| `setMotion({ autoBlink: true, breath: false, sway: true })` | 自動動作を部分更新。manual でも有効。 |
| `setExpression("smile")` | `hello.expressions` から選択。 |
| `setMouthShape("rest")` | `hello.mouthShapes` から選択。口形と表情では後に指定した口の設定が優先される。 |
| `setParam("mouthOpen", 0.5)` | `hello.params` の ID と範囲を使う。口角を維持する場合は開きだけを変更。 |
| `setPart("hair_back", false)` | `hello.parts` の ID と表示の真偽値。 |
| `walk({ action: "walk", speed: 1, softness: 0.5 })` | `hello.canWalk` が真のときに使用。動作は walk、forward、stop、reset。速度 0.5〜1.8、柔らかさ 0〜1。 |
| `reset()` | 手動値・プリセット遷移と歩行を初期化。ビュー、モード、パーツ表示、自動動作の設定は維持。 |

## 開発とテスト

```sh
npm ci
npm test
# 別のターミナルで Shigusa を起動してから実行
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm run test:server
```

実サーバーテストは、接続先の既存キャラクターを自分のセッション内で順に選択します。生成 API は使いません。
