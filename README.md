# Shigusa

一枚絵や文章から 2D キャラクターを作り、ブラウザで動かせます。マウスを動かすとキャラクターがその方向を向きます。

**まずは同梱の「いと」で試せます。** キャラクターを動かすだけなら、開発ツールのインストールも API キーも不要です。

[ダウンロード](#ダウンロード) · [起動する](#起動する) · [操作ガイド](docs/guide.md) · [キャラクターを作る](#キャラクターを作る) · [開発者向け](#開発者向け)

## ダウンロード

GitHub にログインし、お使いのパソコンに合うファイルを選んでください。ダウンロードにはこのリポジトリの閲覧権限が必要です。

| パソコン | ダウンロード | 同梱キャラクター |
| --- | --- | --- |
| Windows（Intel・AMD） | [Windows x64][windows-x64] | 旧版（「いと」のみ） |
| Mac（M シリーズ） | [Mac 用 Apple シリコン版][macos-arm64] | 旧版（「いと」のみ） |
| Mac（Intel） | [Mac 用 Intel 版][macos-x64] | 旧版（「いと」のみ） |
| Linux（Intel・AMD） | [Linux x64][linux-x64] | 13 体 |
| Linux（ARM 64 ビット） | [Linux ARM64][linux-arm64] | 13 体 |

Mac の種類は画面左上の Apple メニューから「この Mac について」で確認できます。

**旧版で試せるのは「いと」の追従・デモ・手動操作・歩行などです。** マウスでの表情変更・ズーム・移動、複数人の表示、品質確認を Windows や Mac で使いたい場合は、[ソースから起動](docs/development.md#ソースから起動する) してください。

リンクには保存期限があります。期限が切れていたら、[ビルド一覧][builds] で新しい実行結果を開き、ページ下部の **Artifacts** からお使いの OS に合う `shigusa-…` を選んでください。

## 起動する

1. ダウンロードした ZIP を展開します。中にある `.zip` または `.tar.gz` も展開し、**`assets` フォルダーと `shigusa`（Windows は `shigusa.exe`）が並んでいる場所**を開きます。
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
| --- | --- |
| 表情を変える | 「表情」から選びます。キャラクターをクリックすると約 3 秒だけランダムに変わります |
| 顔を大きく見る | 「画角」で「顔」を選ぶか、マウスホイールで拡大します |
| 表示位置を変える | 右ボタンを押しながらドラッグします。「ポートレイト」で元の位置に戻せます |
| 歩かせる | 「全身」を選び、「その場歩行」または「前進（6歩）」を押します |
| ほかのキャラクターと並べる | 「＋ 表示を追加」を押し、各画面の上で名前を選びます |

![Shigusa の操作画面。「いと」「たろう」「こと」「ジン」を並べ、右側で表情や顔の向きを操作できます。](docs/viewer.png)

[13 体のプレビューと詳しい操作方法](docs/guide.md) · [キャラクターの保存と読み込み](docs/guide.md#キャラクターのダウンロードとアップロード) · [困ったとき](docs/guide.md#困ったとき)

## キャラクターを作る

自分のイラストや文章から作るには、[生成ツールの準備](docs/guide.md#作成の準備) が必要です。準備ができたら「＋ 作成」で画像または文章を指定します。**新規生成では画像や文章が Google に送信され、Gemini API の利用料がかかります。**

完成したら [品質確認・修復](docs/guide.md#動きを確認して修復する) で、まばたきや横を向いたときの見え方を確認できます。元のキャラクターを残して修復版を保存できます。

## 開発者向け

- [ソースから起動する](docs/development.md#ソースから起動する) · [配布版を作る](docs/development.md#配布版を作る)
- [TypeScript SDK をダウンロード][typescript]（ZIP 内の `shigusa-client-0.3.0.tgz`） · [SDK の使い方](sdk/typescript/README.md)
- [WebSocket と WASM](docs/development.md#typescript-アプリから使う) · [映像データの仕様](docs/development.md#avf1-のフレーム構造)

[builds]: https://github.com/w-okada/shigusa/actions/workflows/build.yml?query=branch%3Amaster
[windows-x64]: https://github.com/w-okada/shigusa/actions/runs/49178644691/artifacts/16702973435
[macos-arm64]: https://github.com/w-okada/shigusa/actions/runs/49178644691/artifacts/16703003088
[macos-x64]: https://github.com/w-okada/shigusa/actions/runs/49178644691/artifacts/16703181713
[linux-x64]: https://github.com/w-okada/shigusa/actions/runs/49524007056/artifacts/16869828163
[linux-arm64]: https://github.com/w-okada/shigusa/actions/runs/49524007056/artifacts/16869897726
[typescript]: https://github.com/w-okada/shigusa/actions/runs/49524007056/artifacts/16870901253
