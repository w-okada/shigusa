# Shigusa on Docker

[日本語](#ja)

Run these commands from the root of a Shigusa source checkout with Docker Compose v2 or later. The first build needs an internet connection. The default image includes the viewer and all 13 bundled characters. Streaming runs on the CPU without an API key.

```sh
docker compose up --build -d
```

Open [http://127.0.0.1:8090/](http://127.0.0.1:8090/). For the SDK, connect to `ws://127.0.0.1:8090/ws`. Compose publishes the port on this computer only. To use another host port, set `SHIGUSA_PORT=8091` in the repository's `.env` and run the command again.

Use `docker compose logs -f` to view the logs and `docker compose down` to stop. Named volumes store the characters in `/app/assets` and job history and the access code in `/app/work`. Docker initializes the assets volume from the image on first use. Rebuilding keeps the existing characters. **Adding `-v` to `down` deletes these volumes.**

### Character transfers and generation

Docker connections can require an access code even on the same computer. For ZIP transfers, inspection or generation, get the code from the running container and enter it in the viewer when prompted. Keep it private.

```sh
docker compose exec shigusa cat /app/work/generation/access-code.txt
```

To enable the Python tools for creation and repair, set `GEMINI_API_KEY` or `GOOGLE_API_KEY` in your shell or the repository's `.env` and run the following command. Compose passes the key to the generation container at runtime. **Generation sends images and text to Google and incurs Gemini API charges.** Use the first command with `--build` to switch back to the streaming image.

```sh
docker compose -f compose.yaml -f compose.generation.yaml up --build -d
```

### Docker CLI

To run the streaming image without Compose, use the commands below. The named volumes here are separate from Compose's volumes.

```sh
docker build -t shigusa .
docker run --init --rm -p 127.0.0.1:8090:8090 -v shigusa-assets:/app/assets -v shigusa-work:/app/work shigusa
```

<a id="ja"></a>

## Docker で起動する

Docker Compose v2 以降を使い、ソースコードのルートディレクトリで実行します。初回ビルドにはインターネット接続が必要です。通常版では API キーなしで、同梱の13体を CPU で配信できます。

```sh
docker compose up --build -d
```

ブラウザで [http://127.0.0.1:8090/](http://127.0.0.1:8090/) を開きます。SDK の接続先は `ws://127.0.0.1:8090/ws` です。既定ではこの PC からのみ接続できます。ポートを変える場合は、リポジトリ直下の `.env` に `SHIGUSA_PORT=8091` などと記載し、上のコマンドを再実行します。

ログの確認には `docker compose logs -f`、停止には `docker compose down` を使います。キャラクターは `/app/assets`、生成履歴と生成用コードは `/app/work` の名前付きボリュームに保存されます。同梱素材は初回にコピーされ、再ビルド時も保存済みの素材が優先されます。**停止時に `-v` を付けると、ボリュームごと削除されます。**

### キャラクターの転送と生成

Docker 経由では同じ PC からの操作でも生成用コードを求められることがあります。ZIP の転送、検査、生成の際に入力欄が出たら、次のコマンドで確認したコードを入力してください。コードは非公開にしてください。

```sh
docker compose exec shigusa cat /app/work/generation/access-code.txt
```

キャラクターの作成や修復に Python ツールを使う場合は、環境変数またはリポジトリ直下の `.env` に `GEMINI_API_KEY` か `GOOGLE_API_KEY` を設定し、次のコマンドで起動します。キーは生成機能付きコンテナの起動時に渡されます。**生成時には画像やテキストが Google に送信され、Gemini API の利用料が発生します。** 通常版に戻すときは、最初の起動コマンドを `--build` 付きで再実行します。

```sh
docker compose -f compose.yaml -f compose.generation.yaml up --build -d
```

Compose を使わない場合は、上の [Docker CLI](#docker-cli) のコマンドで通常版を起動できます。この例では Compose とは別のボリュームを使います。
