# Shigusa

Shigusa は、一枚絵や文章から 2D アバターを作り、ブラウザで動かせる配信システムです。Rust の描画エンジンをサーバーで動かして WebSocket で配信する方法と、ブラウザや Node.js の Worker 内で WebAssembly（WASM）として動かす方法があります。ブラウザの初期設定は JPEG（品質 85）です。映像処理用に非圧縮の I420 RAW も選べます。

| ディレクトリ | 内容 |
| --- | --- |
| [core/](core/) | 共通ライブラリ `shigusa-core`。素材、アニメーション、描画、操作、I420 と AVF1 |
| [wasm/](wasm/) | SDK の Worker で動かす `shigusa-wasm`。JPEG は Rust で圧縮 |
| [server/](server/) | Rust の実行ファイル `shigusa`、ビューア、キャラクター素材、描画テスト |
| [sdk/typescript/](sdk/typescript/) | TypeScript SDK `@shigusa/client`。アプリから映像受信とアバターの操作が可能 |
| [tools/shigusa-gen/](tools/shigusa-gen/) | Python パッケージ `shigusa_gen`。素材の生成、検査、変換 |
| [tools/verification/](tools/verification/) | 配信とブラウザの動作確認 |
| [docs/sdk.html](docs/sdk.html) | TypeScript SDK ガイド。導入手順、実行サンプル、API リファレンス |
| `work/` | 生成中のデータとログ。実行時に作成し、Git 管理から除外 |

## まず動かす

Rust 1.96 で確認しました。ビルドには libjpeg-turbo のコンパイル用に CMake と C コンパイラーが必要です。x86 / x86-64 ではビルド前に NASM をインストールすると JPEG の SIMD 最適化が有効になります。同梱のキャラクターを動かすだけなら Python と API キーは不要です。

```sh
cd server
cargo run --release --locked -- serve
```

[http://localhost:8090/](http://localhost:8090/) を開きます。最初はポインターに追従します。「デモ」で会話の動き、「手動」でパラメーターによる操作を試せます。呼吸を手動で変えるには「呼吸」をオフにします。

「顔と体の向き」を操作すると手動モードに切り替わります。「左向き」「正面」「右向き」で顔と上半身を一緒に回し、2 本のスライダーでそれぞれの角度を調整できます。左右の素材がある人物は最大 45°、正面素材のみの場合は顔を最大 21° まで動かせます。回転中もまばたき、表情、口形を使えます。複数人で顔の最大角度が異なる場合は、各自の上限に対する割合を表示します。

初回接続時と、1人表示でキャラクターを切り替えたときの画角は **ポートレイト** です。「画角」で **全身・ポートレイト・顔** を切り替えられます。配信解像度は変わりません。「画角の微調整とパラメーター」で倍率と位置を調整でき、同じ画角を選び直すと調整をリセットできます。

**左右45°の描画を使う** は対応キャラクターだけ初期状態でオンです。素材がない場合はオフでグレーアウトします。複数人の表示では選択中のキャラクターの対応状況を示し、操作は対応する全員に反映されます。オフにすると、全キャラクターで正面素材を使った従来の描画に切り替わります。顔は手動で左右最大 21°、ポインター追従では最大約 17.9° です。体は横幅と位置を変えて向きを表現し、スライダーには変形の強さを −100〜100% で表示します。画角を切り替えてもチェックの状態は維持されます。

オフのとき、前髪がこめかみに重なり、左右の横髪が顎まで届くキャラクターでは、髪と耳の奥行きを合わせて境目の段差を抑えます。短髪と猫耳は対象外です。顔の奥行き係数は補正対象で標準 0.45、「いと」で 0.43 です。`avatar.json` の `tuning.classicYawHeight`（0〜1）でオフ時だけ調整できます。値を小さくすると、顔を振ったときの目や鼻の横移動が小さくなります。省略時は明示された `tuning.yawHeight` が標準値より優先されます。

「いと」ではオンのとき、全身・ポートレイト・顔のどの画角でも正面と左右の原画を補間します。その場歩行と前進中も原画を使います。全身表示やズームアウトで腰まで映るときは、左右45°の全身原画を使い、体の向きに合わせてスカートのひだや膝、靴の側面まで描画します。前進時の移動先はカメラの方向です。パーツの表示状態を変更すると、角度の上限を保ったまま正面のパーツを変形して描画します。

「いと」の描画は専用の対応点と `avatar.json` の `"portraitRig": "ito-v2"` を使います。元の `preview.png` と `parts/turn_left.png`、`parts/turn_right.png`、`parts/turn_full_left.png`、`parts/turn_full_right.png` を一緒に配布してください。旧形式の `ito-v1` も従来の描画で読み込めます。キャラクターの ZIP にも含まれます。対応キャラクターでビューアを起動すると、スレッド数はサーバーの論理コア数に応じて最大 4 に設定されます。

頭の上に左右の耳が独立したパーツとしてある人物は、読み込み時に耳の位置と大きさから自動判定します。対応するキャラクターでは「猫耳」の左右のスライダーで耳を伏せたり立てたりできます。笑顔や驚きで耳が立ち、悲しみや怒りで伏せ、ウィンクでは片耳だけ下がります。「揺れ」をオフにすると頭の動きに伴う耳の揺れと時々起きる耳のピクつきが止まります。髪に描き込まれた耳は動かせません。

サーバーには次の13体を同梱しています。初期表示は「いと」です。「キャラクター」から切り替えられます。

| キャラクター（プレビュー） | ディレクトリ名・キャラクター ID |
| --- | --- |
| [いと](server/assets/generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5/preview.png) | `generated-5cedfc8e12ba3a6af7464a3a1c4f4cc5` |
| [たろう](server/assets/generated-6d36be2adea96a535540fdea0addd696/preview.png) | `generated-6d36be2adea96a535540fdea0addd696` |
| [こと](server/assets/generated-8c655b4b616ca31983bf7d0c5443fa26/preview.png) | `generated-8c655b4b616ca31983bf7d0c5443fa26` |
| [ジン](server/assets/generated-44d7429358c55794764c442b7c56cd37/preview.png) | `generated-44d7429358c55794764c442b7c56cd37` |
| [はる](server/assets/generated-17be3b954b50f36ad1a198a20680e7a1/preview.png) | `generated-17be3b954b50f36ad1a198a20680e7a1` |
| [とわ](server/assets/generated-97671de03e9408916c41be3103369c9a/preview.png) | `generated-97671de03e9408916c41be3103369c9a` |
| [あい](server/assets/generated-ca37b73be730e5b8a231a684c68e6013/preview.png) | `generated-ca37b73be730e5b8a231a684c68e6013` |
| [かつ](server/assets/generated-f6209d46bce6a9ab8260322de4aaaf9c/preview.png) | `generated-f6209d46bce6a9ab8260322de4aaaf9c` |
| [ろく](server/assets/generated-7c8503dc9f0c833af4ead0ddbd481cfe/preview.png) | `generated-7c8503dc9f0c833af4ead0ddbd481cfe` |
| [てん](server/assets/generated-6025b19ec0ea79089234d1925f9d366f/preview.png) | `generated-6025b19ec0ea79089234d1925f9d366f` |
| [りき](server/assets/generated-dece78369b246b11fad03a511aab6443/preview.png) | `generated-dece78369b246b11fad03a511aab6443` |
| [ふみ](server/assets/generated-462cbe1076b70d96e3c6abeb35ce5645/preview.png) | `generated-462cbe1076b70d96e3c6abeb35ce5645` |
| [かい](server/assets/generated-792e629f2e67dd18f5c0cab674e661b2/preview.png) | `generated-792e629f2e67dd18f5c0cab674e661b2` |

「歩行デモと脚の操作」で「その場歩行」「前進（6歩）」と脚のスライダーを試せます。上半身の素材では「歩行デモ（上半身）」で腕振りと体の上下動を再生できます。追従、デモ、手動のどのモードでも利用できます。

- 全身の歩行には左右の脚パーツ、または胴体の画像に左右の脚が分かれて描かれた全身素材を使います。後者は `fixedFromY` のある素材で足元の透明な隙間から脚の位置を推定します。ロングドレスなどで判別できない場合は脚の操作を表示しません。
- 全身の歩行に対応している場合、停止中は画面左と画面右の脚を別々に調整できます。「前後」は右に動かすと足を手前に出し、「膝」は右に動かすと膝を曲げて足を上げます。
- 「その場歩行」は停止するまで続きます。「前進（6歩）」を押すと、少し引いた画角から手前まで歩き、自動で止まります。再度押すと最初から再生します。速さは 0.5〜1.8 倍です。
- 歩き方は「標準」と「しなやか」の間をスライダーで調節できます。両端のボタンで切り替えることもできます。画面の初期値は「しなやか」です。足を中心に寄せ、腕振りと上体の揺れを抑えます。前後の歩幅は次の「前進」から変わり、それ以外は歩行中にも調節できます。
- 「停止」は現在の奥行きで歩行を止め、手動で設定した脚の姿勢に戻します。「立ち位置を戻す」は脚の設定も初期化し、手前の立ち姿に戻します。

### 複数のキャラクターを同時に表示する

右上の「＋ 表示を追加」を押すと、人数と画面の幅に合わせて表示がタイル状に分かれます。各タイルの上部でキャラクターを選べます。「×」はそのタイルの接続と表示だけを終了します。最後の1人は残ります。

- 緑の枠が選択中のタイルです。右側のキャラクター選択とダウンロード、下部の配信情報はこのタイルが対象です。
- 右側の画角・表情・歩行・配信設定などは全員に反映されます。猫耳や脚などの操作は対応するキャラクターだけに届きます。
- タイルごとに独立した WebSocket で映像を受信します。人数を増やして動作が重くなったら、解像度やフレームレートを下げてください。

### 画像をマウスで操作する

1人表示でも複数表示でも、マウスを置いた画像だけを操作できます。

| 操作 | 動作 |
| --- | --- |
| ホイール | ポインターの位置を中心に拡大・縮小します。 |
| 右ボタンを押しながらドラッグ | 画像の位置を移動します。 |
| 左クリック | ランダムな表情に変わり、約3秒後に右側で選んだ表情（初期値は「通常」）に戻ります。 |

全員の倍率と位置をそろえるには、右側で「全身」「ポートレイト」「顔」のいずれかを選び直します。

### キャラクターのダウンロードとアップロード

1. ビューアでキャラクターを選び、選択欄の下の「ダウンロード」を押します。設定（`avatar.json`）、参照するパーツ画像（`parts/*.png`）、プレビュー（存在する場合は `preview.png`）をまとめた ZIP を保存します。生成時の入力や作業ログは含みません。
2. 移行先のビューアで「アップロード」を押し、保存した ZIP を展開せずに選択します。1 ファイルにつき 1 体、ZIP と展開後の合計サイズはそれぞれ 64 MiB までです。
3. 登録が完了すると、操作した画面が新しいキャラクターに切り替わります。同名の場合は「こと (2)」のように番号が付きます。他の利用者も一覧から選択できます。素材はサーバーの素材ディレクトリ（`--assets`）の `imported-…/` に保存され、再起動後も使えます。

この操作には Python や生成 API キーは不要で、画像生成の料金はかかりません。LAN 経由では、どちらの操作にもサーバーの `work/generation/access-code.txt` にある生成用コードが必要です。このコードは有料の生成にも使えるため、信頼できる利用者だけに共有してください。

HTTP からも `GET /api/characters/<id>` で ZIP を取得し、`POST /api/characters` で ZIP 本体を送信できます。送信時の `Content-Type` は `application/zip` です。成功時は HTTP 201 と新しい `id`、`name` を含む JSON が返ります。LAN 経由ではどちらも `X-Avatar-Code` ヘッダーに生成用コードを指定します。

### ビルド済みサーバーを使う

[GitHub Actions](.github/workflows/build.yml) は push、プルリクエスト、手動実行で以下の成果物を作ります。各 OS でネイティブビルドとテストを実行します。

| 対象 | 成果物 |
| --- | --- |
| Linux | `shigusa-linux-x64`、`shigusa-linux-arm64` |
| Windows | `shigusa-windows-x64` |
| macOS | `shigusa-macos-arm64`、`shigusa-macos-x64` |
| TypeScript SDK（WASM 同梱） | `shigusa-typescript` |

Actions の実行画面から対象の成果物を取得します。サーバーは中の tar.gz または zip も展開し、`assets/` がある場所で `./shigusa serve --host 127.0.0.1 --project-root .` を実行します。Windows では `.\shigusa.exe serve --host 127.0.0.1 --project-root .` を使います。配布版の13体は `assets/` に入っています。キャラクターの新規生成にはリポジトリの [生成ツール](tools/shigusa-gen/) が別途必要です。

### TypeScript アプリから使う

Node.js 22 以上またはブラウザのアプリから [TypeScript SDK](sdk/typescript/README.md) をインポートできます。サンプルや各メソッドの使い方は [TypeScript SDK ガイド](docs/sdk.html) をブラウザで開いてください。SDK をソースから作るときは Rust と Node.js 22 以上を用意し、リポジトリのルートで以下を実行します。

```sh
rustup target add wasm32-unknown-unknown
cd sdk/typescript
npm ci
npm pack
```

生成した `shigusa-client-0.3.0.tgz` をアプリにコピーし、アプリ側で `npm install ./shigusa-client-0.3.0.tgz` を実行します。サーバーを起動した状態で、ESM から以下のように使用します。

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
// アプリの終了時に avatar.close() を呼ぶ。
```

`backend` の既定値は `"websocket"` です。手元で描画するには上のコンストラクターを次のように変更します。素材ディレクトリ（`avatar.json` と `parts/`）をアプリにコピーしてください。

```ts
const avatar = new ShigusaClient({
  backend: "wasm", assets: "./assets/ito", format: "i420", width: 648, height: 864, fps: 30,
});
```

WASM では Shigusa サーバーを起動せずに、同じ映像・操作 API を利用できます。[素材の指定と計測手順](sdk/typescript/README.md#wasm-でローカル描画する) も参照してください。LiveKit への変換・配信や音声同期はアプリ側で実装します。映像だけを先頭オフセット 0 で渡す場合は `frame.copyPayload()` を使います。[AVF1 のフレーム構造](#avf1-のフレーム構造) も参照してください。

### 配信形式と JPEG 品質

「配信設定」の「転送形式」で、接続ごとに JPEG と I420 RAW を切り替えられます。JPEG は品質を 1〜100 で調整できます。値を下げると通常は転送量が減ります。映像下の「フレーム容量」と「受信帯域」で効果を確認できます。JPEG は Canvas 2D、I420 RAW は WebGL で表示します。

外部クライアントは `ws://localhost:8090/ws` に接続します。最初のバイナリメッセージから I420 RAW を受け取るには、ボット側で `ws://localhost:8090/ws?format=i420` を指定します。接続時の `hello.config` に `format` と `jpegQuality` が入ります。接続後も以下のいずれかをテキストメッセージとして送信して切り替えられます。

```json
{"type":"config","format":"jpeg","jpegQuality":85}
```

```json
{"type":"config","format":"i420"}
```

WebSocket と WASM の初期画角は `portrait` です。`snapshot` コマンドでも `--preset` を省略するとポートレイトになります。WebSocket での画角は `{"type":"view","preset":"face"}` で指定します。`full`（全身）、`portrait`（ポートレイト）、`face`（顔）に対応しています。[SDK での画角の指定と微調整](docs/sdk.html#framing)も参照してください。

#### AVF1 のフレーム構造

各 WebSocket バイナリメッセージは [Shigusa 独自の AVF1 ヘッダー](core/src/frame.rs)と 1 枚の映像です。数値はすべて符号なし、複数バイトの値はリトルエンディアンです。**旧 16 バイト版とは互換性がありません。** ビューアはサーバー更新後に再読み込みしてください。外部クライアントは旧 `compression` 設定から `format` に切り替えてください。

| バイト位置 | フィールド | 内容 |
| --- | --- | --- |
| 0〜3 | Magic | ASCII `AVF1` |
| 4 | Format | `0` は I420 RAW、`1` は JPEG |
| 5 | HeaderSize | ヘッダーのバイト数。現在は `32` |
| 6〜7 | Flags | 予約領域。現在は `0` |
| 8〜9 | Width | 幅（ピクセル） |
| 10〜11 | Height | 高さ（ピクセル） |
| 12〜15 | DataSize | ヘッダーを除く映像データのバイト数 |
| 16〜23 | FrameId | 接続ごとに 1 から始まるフレーム番号 |
| 24〜31 | TimestampUs | 描画開始時の単調増加時計の値（マイクロ秒） |

受信側は `HeaderSize >= 32` と `HeaderSize + DataSize == メッセージ長` を確認し、`HeaderSize` の位置から映像を読みます。形式や解像度の変更直後は、すでに送信中のフレームが届く場合があります。毎回ヘッダーを確認してください。I420 は Y・U・V 平面の順に隙間なく並び、幅 × 高さ × 3/2 バイトです。JPEG は単独でデコードできる画像です。

- `FrameId` は送信待ちに入る前に採番します。形式、解像度、キャラクターを変更しても連番は継続します。破棄されたフレームは欠番になり、再接続すると 1 に戻ります。
- `TimestampUs` は Unix 系では `CLOCK_MONOTONIC`、それ以外ではプロセス内の共通の起点から計測します。日時を表す Unix 時刻とは異なります。別の時計を使う端末との時刻比較には基準合わせが必要です。JavaScript では両方の 64 ビット値を `DataView.getBigUint64(offset, true)` で読み取れます。
- サーバーは送信待ちの映像を最大 2 枚保持し、満杯なら最も古い 1 枚を破棄します。キャラクター情報（`hello`）を更新するときは古い送信待ち映像を取り除きます。制御通知と統計は映像とは別に保持します。ブラウザは描画待ちの最新 1 枚を残します。
- 統計の `dropped` は集計期間中にサーバーが破棄した枚数、`encodeMs` はヘッダーを含むフレーム作成の平均時間です。ビューアの「描画間隔」は直近 2 枚の受信フレームの時刻差を番号差で割った値です。

### 別の端末から開く

既定では全 IPv4 インターフェースで待ち受けます。8090 番を別のサービスが使用中の場合は、`server/` で次のように起動します。

```sh
cargo run --release --locked -- serve --host 0.0.0.0 --port 8091
```

同じ LAN の端末から、起動ログに表示された LAN 側の URL（例 `http://192.168.0.3:8091/`）を開きます。IP アドレスが複数ある場合、ログには既定経路のアドレスを表示します。WebSocket も同じホストとポートを使います。各接続は独立した映像と設定を持ちます。

待ち受けを限定するには `--host` に LAN 側の IP アドレス、またはローカル専用の `127.0.0.1` を指定します。映像配信に認証・暗号化がないため、信頼できるネットワーク内で使用してください。LAN 外からは、既存の VPN や SSH 接続を利用できます。SSH でサーバーに接続可能な場合、手元の端末で `ssh -N -L 18091:127.0.0.1:8091 ユーザー名@接続先` を実行し、接続中に `http://127.0.0.1:18091/` を開きます。

### Linux のユーザーサービスとして起動する

`server/` で以下を実行すると、systemd の一時サービス `shigusa.service` として起動します。ポート 8091 が空いている状態で実行してください。

```sh
cargo build --release --locked
systemd-run --user --unit=shigusa --description=Shigusa --working-directory="$PWD" \
  "$PWD/target/release/shigusa" serve --host 0.0.0.0 --port 8091
systemctl --user status shigusa.service
```

停止は `systemctl --user stop shigusa.service` です。一時サービスに自動起動の設定はありません。プロジェクトを移動する場合は移動前に停止し、移動先で上の手順を再実行します。

### 静止画と計測

`server/` で実行します。`--character` を省略すると一覧の先頭を使います。別のキャラクターを使うときは `--character` に `assets/` 直下のディレクトリ名を指定できます。

```sh
cargo run --release -- snapshot --preset portrait --width 648 --height 864 --out portrait.png
cargo run --release -- snapshot --width 648 --out pose.png headYaw=1 bodyYaw=0.5 mouthOpen=0.5
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format jpeg --jpeg-quality 85
cargo run --release -- bench --width 648 --threads 1 --frames 300 --format i420
cargo run --release -- bench --width 864 --threads 1 --fps 30 --max-error 0
cargo run --release --example fixture
```

`headYaw`（顔）と `bodyYaw`（上半身）は、画面左が `-1`、正面が `0`、画面右が `1` です。左右45°の描画が有効な場合、上の例で顔は右 45°、体は右 22.5° を向きます。`avatar.json` の `tuning.yawDegrees` で顔の最大角度を 0〜45° に設定できます。正面素材のみの場合、顔の上限はこの設定と 21° のうち小さい方です。

最後のコマンドは図形で描いた全役割のテスト用キャラクターを `assets/test/` に生成します。追加後はサーバーを再起動します。各サブコマンドのオプションは `--help` で確認できます。

## キャラクターを作る

ここからはプロジェクトのルートで実行します。Python 3.11 以上と uv が必要です。

### ビューアから作成する（有料）

サーバーの起動時にプロジェクトの `tools/shigusa-gen` を検出します。通常の起動コマンドをそのまま使えます。独自の作業ディレクトリから起動するときは `shigusa serve --project-root /path/to/shigusa --assets /path/to/shigusa/server/assets` で指定します。生成には Python 3.11 以上、uv、サーバー側の `GEMINI_API_KEY` または `GOOGLE_API_KEY` が必要です。プロジェクト直下の `.env` は生成のたびに読み込みます。

1. 「キャラクター」の横の「＋ 作成」を開き、キャラクター名と種類を指定します。新規の人物は 2K・9:16、生き物は 2K・3:4 の全身構図で生成します。人物で左右45°の描画を使うには「左右45°の描画用素材も生成する」をオンにします。初期状態はオフです。
2. 「一枚絵から」で画像を選択またはドロップするか、「プロンプトから」で画風や容姿などを入力します。静止画は PNG、JPEG、WebP（10 MiB、長辺 8192 px、2400 万画素まで）で、文章は 2000 文字までです。画像は向きを補正し、メタデータを取り除いて長辺 2048 px 以下の PNG に変換します。
3. サーバー上で `http://127.0.0.1:8091/` などのループバック URL を開いた場合、コードは不要です。LAN アドレスからの作成・再開には、サーバーで自動作成される `work/generation/access-code.txt` の生成用コードを入力します。API キーはブラウザに入力しません。HTTP では通信内容が暗号化されないため、信頼できる LAN や SSH 転送で利用してください。
4. 外部送信と課金を確認して「生成を開始」を押します。一枚絵でも母版の作成とパーツ抽出に Gemini API を利用します。入力や素材は Google に送信され、再試行も課金対象です。人物の画像生成は再試行なしで一枚絵から 19 回、プロンプトから 20 回です。左右45°を選ぶと各 3 回増え、それぞれ 22 回と 23 回になります。利用量は作業ディレクトリの `usage.json` に記録されます。
5. 生成中も配信は続きます。「抽出済みのパーツ」には、検査を通った髪や目などの縮小画像と名前が新しい順に並びます。抽出後に左右を分けるパーツもあるため、画像の点数と完成時の描画用パーツ数は異なることがあります。ダイアログを閉じても処理は止まりません。同じブラウザと URL なら、再読み込み後も完了した工程数、処理中のパーツ名、試行回数を確認できます。完成後に「キャラクターを表示」を押すと切り替わります。他の接続の表示は維持されます。
6. 失敗時に「続きから再開」を押すと、保存済みの素材を引き継ぎます。不足しているパーツは過去の候補をローカルで再検査し、合格した画像を再利用します。再検査は無料です。利用できる候補がなく、新たに画像を生成する場合は API 料金がかかります。

左右45°を選ぶと、正面の必須素材が揃った後に、髪・目・口まで含む左右の斜め顔を 1 枚の画像にまとめて生成し、胴体を左右各 1 枚生成します。生成 API では開始時にクエリに `painted=true` を追加します（`preset=human` のみ、既定は `false`）。

左右45°を選んで新規生成した人物には「てん」「ろく」「こと」「ジン」と同じ `"portraitRig": "keyed-v1"` を使います。正面パーツと斜め顔から目・鼻・口・顎・髪などの対応点を自動で求め、`avatar.json` の `headTurn` に保存します。計算と変形の検査はサーバー内で行い、追加の API 呼び出しはありません。顔の向きや対応点の検査に失敗した場合は、胴体の生成に進む前に斜め顔を再試行します。生成後は左右を向く途中の輪郭やまばたきも確認してください。

移行には `parts/turn_head.png` と左右の `parts/turn_torso_left.png`、`parts/turn_torso_right.png` を含む ZIP を使ってください。既存の `layers-v1` もそのまま読み込めます。「こと」「ジン」の猫耳は、斜めを向いたときも `earL` と `earR` で個別に動かせます。

生成はサーバー 1 プロセスにつき同時に 1 件です。素材、入力、ログ、検査結果は `work/generation/generated-…/` に残ります。完成したキャラクターは既定で `server/assets/generated-…/` に登録され、同じサーバーの全利用者が選べます。生成用コード、元画像や入力文は公開しないでください。

### GUIで動きを確認し、修復版を作る

生成完了画面か、右側のキャラクター欄で **品質確認・修復** を開きます。複数人を表示している場合は、選択中のキャラクターだけが対象です。確認用の描画は配信と別に行うので、再生や角度変更は配信中の映像に反映されません。LAN 経由では生成用コードが必要です。

1. 「通常」「まばたき」「開口」「笑顔」「全身」「歩行」から動きを選びます。再生ボタンで左右を往復し、スライダーか角度ボタンで一時停止できます。左右45°対応なら正面と左右各 6 段階、合計 13 方向を確認できます。歩行に対応していない場合は「歩行」を省きます。
2. 自動検査で警告が出たら、その項目を押して該当する動きと角度を表示します。輪郭の分離、首の透け、眉とまぶたの重なり、目と口の動き、胸元の絵柄のずれ、歩行の可否を調べます。警告は確認の目安です。髪の重なりや中間角度での表情も目視してください。
3. 修復方法を選び、修復案を作ります。「現在」と「修復案」を同じ動き、同じ角度で比較できます。修復中に閉じた場合は、同じブラウザーと URL で対象キャラクターの品質確認を開き直してください。
4. 「別キャラクターとして保存」を押すと、元のキャラクターを残したまま修復版が一覧に追加されます。サーバーの再起動は不要です。やり直す場合は「修復案を破棄」を選んでください。

| 修復方法 | 用途 |
|---|---|
| 位置を微調整 | 首・閉じた目・開いた口・眉の上下位置を顔幅に対する割合で動かします。 |
| 斜め顔の位置を調整 | `keyed-v1` の左右の顔をそれぞれ横に動かし、共通の高さも調整できます。単位は 768 × 920 の基準画像上のピクセルです。 |
| 衣服の二重描画を補正 | 襟やボタンが重なって見えるときに、服の線を正面に合わせ、斜め素材の陰影を取り込みます。 |
| 保存済み素材から再構築 | 保存済みの原画とパーツを再変換します。左右の斜め顔がある場合は対応点も再計算します。 |
| 素材を1点だけ再生成（有料） | 選んだパーツの抽出元や参照画像を Google に送信します。課金への同意後、Gemini API を最大 1 回呼び出します。自動再試行は行わず、検査不合格でも料金がかかる場合があります。 |

自動検査と無料の補正はローカルで実行します。衣服補正と再構築、再生成には生成ツールが必要です。再構築と再生成には、対応する生成履歴と元の素材も必要で、手動の位置調整はリセットされます。ZIP で取り込んだキャラクターには生成履歴が含まれません。利用可能な操作だけを表示します。破棄した有料の修復案の利用量は `work/generation/repair-usage/` に残ります。

### 保存済みのレイヤーを使う（課金なし）

```sh
uv run --project tools/shigusa-gen check work/akari
uv run --project tools/shigusa-gen convert work/akari --to work/akari-preview --name あかり --collar tools/shigusa-gen/profiles/akari.json --sleeve-seams 308 652
```

`--collar` は「あかり」の襟の形に合わせて首と服を重ねるための設定です。`--sleeve-seams 308 652` は胴体に描かれた左右の袖を切り分け、腕のレイヤーと二重に表示されるのを防ぎます。これらの値は別の素材には流用せず、必要な場合のみ [9 章](docs/009_conversion.md) に従って指定します。

この例は `work/akari/` が手元にある場合に使えます。調整済みの配信素材を保護するため、変換結果を `work/akari-preview/` に出力します。`work/akari/` はローカルの作業データです。母版・全試行・レイヤー・利用量を含むため保管してください。配信時は変換済みの素材だけを使います。検査結果は `report.json`、重ね直しと差分は `preview/` に出ます。変換は出力先の同名ファイルを更新します。

### 新規生成（有料）

人物の既定は `--preset human --image-size 2K --aspect-ratio 9:16` です。全身を正面から描いた一枚絵を推奨します。上半身のみの入力では見えない服や靴をモデルが補います。9:16 の人物は生成されたレイヤーの画素寸法を保って変換し、初期表示はポートレイトになります。全身を表示するときは、ビューアの「全身」または SDK の `setView({ preset: "full" })` を使います。配信解像度は別に設定できます。

従来の人物の上半身を生成する場合は `--aspect-ratio 1:1` を指定します。保存済みの正方形の母版を再利用するときは従来の比率を自動選択し、従来どおり 960 × 1280 に変換します。構図を変更するときは既存のパーツが混ざらないよう、新しい作業ディレクトリを使ってください。

Gemini API のキーを環境変数 `GEMINI_API_KEY` または `GOOGLE_API_KEY` に設定します。ルートの `.env` に設定した場合は次のように読み込みます。環境変数に直接設定した場合は `--env-file .env` を外します。画像や指示文はGoogleのAPIに送られます。[料金表](https://ai.google.dev/gemini-api/docs/pricing) と [画像生成API](https://ai.google.dev/gemini-api/docs/image-generation) を事前に確認してください。再試行も課金対象です。

```sh
uv run --project tools/shigusa-gen --env-file .env generate illustration.png --out work/person
uv run --project tools/shigusa-gen convert work/person --to server/assets/person --name サンプル

uv run --project tools/shigusa-gen --env-file .env generate --preset creature --aspect-ratio 3:4 --out work/bear --design "a sleepy round bear, original mascot, full body"
uv run --project tools/shigusa-gen convert work/bear --preset creature --to server/assets/bear

# 再抽出する対象を限定
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps parts,check --only hair_front --force
```

9:16 の人物で正面の生成作業ディレクトリが残っていれば、次のコマンドで左右45°の素材だけを追加生成できます。新規生成とまとめて行う場合は `generate` に `--steps master,parts,variants,turns,check` を指定します。変換時にも `--painted` が必要です。

```sh
uv run --project tools/shigusa-gen --env-file .env generate --out work/person --steps turns
uv run --project tools/shigusa-gen convert work/person --painted --to server/assets/person-45 --name サンプル45
```

途中で止まったら同じコマンドを再実行します。既存の画像は省略し、不足パーツは抽出元より古い画像を除いて `attempts/` の候補を再検査します。別の絵を作るときは別の作業ディレクトリを指定してください。`--force` は候補の再検査を省略して選択した工程の既存出力も作り直します。`--only` は抽出レイヤーを絞るので、母版を保持するには `--steps` も併用します。

## 配布版を作る

リポジトリ直下の [release.json](release.json) で製品バージョンとサーバーに同梱するキャラクターを管理します。

- `version` を更新したら、下記の `--sync` で Rust、TypeScript SDK、Python 生成ツールのバージョン、ロックファイル、インストール例を同期します。AVF1 と素材形式のバージョンは別に管理します。
- `characters` には `server/assets/` 直下のディレクトリ名を表示順に指定します。配布対象の `avatar.json`、`preview.png`、参照先のパーツ PNG を Git に追加してください。設定に含まれないローカル素材は一覧の末尾に表示され、配布物には入りません。
- サーバーをビルドし直すと新しい順序が反映されます。TypeScript SDK の tgz は WASM を含み、素材は別途指定します。

Linux x64 での作成例です。

```sh
python3 tools/release.py --sync
python3 tools/release.py
cargo build --release --locked -p shigusa
python3 tools/package_server.py linux-x64
```

アーカイブ名は `shigusa-v<version>-<platform>.tar.gz`（Windows は `.zip`）です。バージョンは `shigusa --version`、ビューアのヘッダー、SDK の `hello.version` で確認できます。

## 検証する

```sh
cargo test --release --locked
rustup target add wasm32-unknown-unknown
(cd sdk/typescript && npm ci && npm test)
uv run --project tools/shigusa-gen python -m unittest discover -s tools/shigusa-gen/tests
```

次はローカルのサーバーを起動した状態で実行します。自動テストはすべて生成APIを呼びません。

```sh
uv run tools/verification/stream.py ws://127.0.0.1:8090/ws
SHIGUSA_URL=ws://127.0.0.1:8090/ws npm --prefix sdk/typescript run test:server
uvx --from playwright playwright install chromium
uv run tools/verification/browser.py --url http://127.0.0.1:8090/
```

既存のChromiumを使う場合は実行ファイルのパスを `CHROMIUM` に設定できます。操作時の画像は `work/browser/` に出力されます。基準画像の更新は、意図した変更を目視確認してから `server/` で `UPDATE_SHIGUSA_GOLDEN=1 cargo test --release --test golden` を実行します。

[検証結果と設計上の判断](docs/013_results.md) に数値・調整内容・残る制約を記録しています。
