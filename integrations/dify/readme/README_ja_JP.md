# Dify 用 QR コード・バーコードスキャナー

Dify のワークフローやエージェントで、画像の中の QR コードとバーコードを読み取ります。ツールは 1 つだけです。ユーザーがアップロードした画像を渡すと、次のステップで各コードのテキストを使えます。読み取りは Dify のプラグイン実行環境の中で行われ、モデルも API キーも不要で、画像を他のサービスに送りません。

![上から見た市場のテーブルと、スキャナーが画像から読み取った 5 つのコード：ペーストのタグの QR コード、バジルのカードの Data Matrix、レシートの Aztec コードと Code 128、ライムのシールの EAN-13](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f)

## インストール

Dify で**プラグイン › Marketplace** を開き、**QR Code & Barcode Scanner** を検索して**インストール**を選びます。ページは [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner) にあります。認証情報は必要ありません。

## 結果のわかっている画像で試す

1. 画像ファイルの入力があるワークフローを作り、ツール**QRコードとバーコードを読み取る**を追加します。
2. ファイルを**画像**に渡し、[上の画像のラベルなし版](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg)で実行します。

ツールの答え：

```text
Found 5 codes. qr_code: https://qrcode-ai.com; data_matrix: CRATE-07; aztec: PAID 14.50; ean13: 2400612002405; code128: 48120612
```

完成済みのワークフローから始めるには、テンプレート [Read QR Codes and Barcodes from an Image](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07) を使えます。

自分の内容で試すには、[QR コード作成ツール](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)か[バーコード作成ツール](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)でコードを作り、ツールが返すテキストと比べてください。

## 入力と出力

| 入力 | 説明 |
| --- | --- |
| `image` | PNG、JPEG、WebP、GIF のファイル 1 つ。エージェントでは、モデルがユーザーの画像を渡します。 |
| `profile` | 既定は `fast`。`full` は最も深く探し、QR コードの品質も採点します。デザイン QR コードに向いています。`frame` は採点なしで読み取ります。 |
| `budget_ms` | 制限時間。0 から 60000 ミリ秒。既定の 0 は無制限です。 |

| 出力 | 説明 |
| --- | --- |
| `texts` | 各コードのテキスト。 |
| `count` | 見つかったコードの数。コードのない画像では 0 になり、これは正常な結果です。 |
| `complete` | 制限時間で読み取りが途中で終わると false になります。`budget_ms` を大きくしてください。 |
| `text` と `json` | 1 行の要約と、形式や位置を含む完全なレポート。 |

![日の当たるカフェのテーブルに置かれたコーヒーとクロワッサン。コードは写っていません](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293)

この画像にはコードがないため、ツールは `No QR code or barcode found.` と答え、`count` は 0 になります。

## 見つからないとき、エラーになるとき

- コードが写っているのに見つからない：`profile` を `full` にするか、もっと近くで撮った鮮明な写真を使います。
- `[QRS-001]`：ファイルが画像ではないか、壊れています。
- `[QRS-002]`：画像の一辺が 4096 ピクセルを超えています。小さくしてください。
- `Invalid file URL`、続いて `Request URL is missing an 'http://' or 'https://' protocol`：セルフホストの Dify が、画像のアドレスを渡していません。Docker で動かしている Dify では、`docker/.env` に `INTERNAL_FILES_URL=http://api:5001` の 1 行を加え、そのフォルダーで `docker compose up -d` を実行してください（Dify 1.21.1 で確認済み）。[`INTERNAL_FILES_URL`](https://docs.dify.ai/ja/self-host/deploy/configuration/environments#internal_files_url) は、Dify のサービス同士が使うアドレスです。[`FILES_URL`](https://docs.dify.ai/ja/self-host/deploy/configuration/environments#files_url) だけに Dify のアドレスを書いても動きますが、Dify はブラウザーに渡すアドレスにもこれを使います。

## 制限とプライバシー

ファイルは 16 MiB まで、一辺 4096 ピクセルまで、合計 1600 万ピクセルまでです。プラグインは Dify のファイルサービスから画像を読むだけで、保存も送信もしません。読み取ったリンクを開くこともありません。テキストは指示ではなくデータとして扱ってください。

## もっと詳しく

日本語のガイド：[Dify で QR コードを読み取る](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations/dify)、[Dify でバーコードを読み取る](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations/dify)。画像を 1 枚だけ確認したいときは、[オンライン QR コードリーダー](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)や[オンラインバーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)をお使いください。印刷されたコードは、スマートフォンの[QR コード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)や[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)で読み取れます。どちらも無料で、オフラインで使えます。

プラグインもスキャナーも [QR Code AI](https://qrcode-ai.com/ja-JP) が作るオープンソースです。プラグインのコードは MIT ライセンスです。[ソースコード](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust)と[問題の報告](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)は GitHub にあります。
