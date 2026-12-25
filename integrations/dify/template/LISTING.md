# Dify Marketplace template · submission kit

The English template is public on the [Dify Marketplace](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07)
since 14 December 2026, as **Read QR Codes and Barcodes from an Image**. The Chinese and the
Japanese ones were submitted on 23 December 2026 and wait for Dify's review: Dify asks for one
template per language, and its Marketplace filters templates by language. The rules are Dify's
[Publish Apps to Marketplace](https://docs.dify.ai/en/cloud/use-dify/publish/publish-to-marketplace)
page. The texts below name no plugin or engine version, so a plugin update needs no change here.

## What can change after publication

- **The app itself**: never in place. The new app is a new template with its own address and its
  own count of uses. The old one is then unpublished by hand.
- **The texts only**: unpublish the template, edit them, submit it for review again. The page is
  offline until Dify approves it.

The public English template installs plugin 0.1.3, the version it was exported with, and its first
setup step names that version. It works, so it stays as it is until a change is worth a new
listing. The English steps below are the ones to use then. The Chinese and Japanese
templates were submitted before their steps named the online scanners, the phone apps and the home
page: use the texts below at their next submission.

## The files

| File | What it is | sha256 |
|---|---|---|
| [qr-and-barcode-reader.yml](qr-and-barcode-reader.yml) | The workflow to import, exactly as committed | `9a799301e564cfbb987267cfcf7681356221290f2ef4d1681de37856abf24448` |
| [qr-and-barcode-reader.zh-Hans.yml](qr-and-barcode-reader.zh-Hans.yml) | The same workflow with its texts in Chinese | `ea9693b889617901c65c4d632fb3f0133200b2697d040c1984cfddf9a6c6dfe6` |
| [qr-and-barcode-reader.ja.yml](qr-and-barcode-reader.ja.yml) | The same workflow with its texts in Japanese | `dfdd79caf2643a7ddbcadf4e878ae43295e4eaacc57d1f4a9e8beb54a04a58c0` |

The Creator Center takes an `.ifpkg` app package of at most 10 MB, exported from Dify. The
[Dify template job](../../../.github/workflows/integration-dify-template.yml) imports this file
into Dify 1.20.0, runs it and exports it (see [How it was checked](TEMPLATE.md#how-it-was-checked)).
Its package is about 2 KB. Its dependency names the plugin package built in CI, not the
Marketplace plugin, so export the app again from a workspace where the plugin came from the
Marketplace (step 5).

## Listing fields

For the three languages:

- **Icon:** the square picture of the public template. Without it, the form shows the app's 🔎
  emoji on `#E0EAFF`, which is set in the workflow file.
- **Setup steps:** the field takes Markdown, links included, up to 2,000 characters. Each language
  links to the pages of the site in that language.
- **Categories:** Operations, Support, IT, as the public template.

### English

- **Name:** `Read QR Codes and Barcodes from an Image`
- **Language:** English
- **Overview:**

  ```text
  Extract QR codes and barcodes from one photo, label or screenshot. Support teams can recover a link, warehouse teams can read a stock reference, and IT teams can copy an asset tag without retyping it. The scanner runs inside Dify's plugin environment, without a language model or an API key.
  ```

- **Setup steps** (6):

  ```text
  1. In Dify, open Plugins, search the Marketplace for "QR Code & Barcode Scanner" and install it.
  2. Click Open in Dify to copy this template into your workspace, then open the app.
  3. Click Test Run and upload one PNG, JPEG, WebP or GIF as Image. Use a photo of any product barcode, or make a test image with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator).
  4. Read texts on the Codes node: one line per code, in the order the scanner found them. count gives their number, and report gives the format and position of each one. To check a value, open the same image in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or scan the print with the phone app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) or for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app).
  5. An image without a code ends in No code found, and a file that is not an image ends in File not readable. Connect your own next steps to these three branches.
  6. Optional: open the Scan QR codes and barcodes node and set Profile to full for artistic or damaged QR codes. The guides to [scan QR codes in Dify](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/dify) and to [scan barcodes in Dify](https://qrcode-ai.com/en-US/barcode-scanner/integrations/dify) show more examples. The plugin is made by [QR Code AI](https://qrcode-ai.com/en-US).
  ```

### Chinese

- **Name:** `图片二维码和条形码识别`
- **Language:** 中文
- **Overview:**

  ```text
  从一张照片、标签或截图中识别所有二维码和条形码，并返回每个码的内容和格式。客服可以找回用户截图里的链接，仓库人员可以读取库存编号，IT 人员可以直接复制资产标签，无需手动输入。扫描在 Dify 插件运行环境中完成，不需要大模型，也不需要 API 密钥。
  ```

- **Setup steps** (6):

  ```text
  1. 在 Dify 中打开“插件”，在 Marketplace 搜索“QR Code & Barcode Scanner”并安装。
  2. 点击“在 Dify 中打开”，把这个模板复制到你的工作空间，然后打开应用。
  3. 点击“测试运行”，在“图片”中上传一张 PNG、JPEG、WebP 或 GIF。可以拍一个商品条形码，也可以用[二维码生成器](https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8)或[条形码生成器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi)做一张测试图片。
  4. 在“识别结果”节点查看 texts，每个码对应一条文本。count 是码的数量，report 包含每个码的格式和位置。想核对结果，可以在[在线二维码扫描器](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi)或[在线条形码扫描器](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi)中打开同一张图片，也可以用手机上的[二维码扫描器 App](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/app)或[条形码扫描器 App](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/app)扫描印刷品。
  5. 没有码的图片会进入“没有找到码”，不是图片的文件会进入“文件无法读取”。你可以在这三个分支后面接上自己的步骤。
  6. 可选：打开“扫描二维码和条形码”节点，把“扫描模式”改为 full，用于艺术二维码或破损的二维码。更多示例见[在 Dify 中识别二维码](https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi/integrations/dify)和[在 Dify 中识别条形码](https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi/integrations/dify)。插件由 [QR Code AI](https://qrcode-ai.com/zh-CN) 制作。
  ```

### Japanese

- **Name:** `画像の QR コード・バーコード読み取り`
- **Language:** 日本語
- **Overview:**

  ```text
  1 枚の写真、ラベル、スクリーンショットから、QR コードとバーコードをすべて読み取り、内容と形式を返します。サポート担当はお客様の画像からリンクを取り出し、倉庫担当は在庫番号を読み取り、IT 担当は資産ラベルを手入力なしで記録できます。読み取りは Dify のプラグイン実行環境の中で行われ、言語モデルも API キーも不要です。
  ```

- **Setup steps** (6):

  ```text
  1. Dify の「プラグイン」を開き、Marketplace で「QR Code & Barcode Scanner」を検索してインストールします。
  2. 「Dify で開く」をクリックしてテンプレートをワークスペースにコピーし、アプリを開きます。
  3. 「テスト実行」をクリックし、「画像」に PNG、JPEG、WebP、GIF のいずれかを 1 枚アップロードします。商品のバーコードの写真でも、[QR コード作成ツール](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)や[バーコード作成ツール](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)で作った画像でも試せます。
  4. 「読み取り結果」ノードの texts に、コードごとのテキストが入ります。count はコードの数、report は各コードの形式と位置です。結果を確かめるには、同じ画像を[オンライン QR コードリーダー](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)や[オンラインバーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で開くか、印刷物をスマートフォンの[QR コード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)や[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)で読み取ります。
  5. コードのない画像は「コードが見つからない」に、画像ではないファイルは「ファイルを読み取れない」に進みます。3 つの分岐の先に自分の処理をつなげてください。
  6. 任意：「QRコードとバーコードを読み取る」ノードを開き、「読み取りモード」を full にすると、デザイン QR コードや傷んだ QR コードに向いています。例は[Dify で QR コードを読み取る](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations/dify)と[Dify でバーコードを読み取る](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations/dify)にあります。プラグインは [QR Code AI](https://qrcode-ai.com/ja-JP) が作っています。
  ```

## Owner steps

1. Open the plugin on the Dify Marketplace and check the version it serves.
2. Sign in to Dify with the account that will publish. In **Plugins**, install the plugin from the
   Marketplace.
3. In **Studio**, choose **Import DSL file** and select the file of the language. Dify warns
   that the file's DSL version (0.3.1) is older than its own; confirm the import.
4. Run the app once with the market picture (`docs/assets/scenes/market.jpg`): the run must end in
   **Codes** with `count` 5 and the texts `https://qrcode-ai.com`, `CRATE-07`, `PAID 14.50`,
   `2400612002405` and `48120612`. Dify asks for one run before submitting. Keep a capture of this
   run for the plugin's page.
5. Either click **Publish**, **Publish Update**, then **Publish to Marketplace**, which opens the
   Creator Center with the app uploaded. Or export the app with **Export secret values** off and
   upload the `.ifpkg` in the [Creator Center](https://creators.dify.ai/).
6. In the Creator Center, choose the personal account or an organization (an organization lets
   the team see usage and feedback), fill in the fields above and submit for review.
7. The template stays **Pending** during review and can be withdrawn to **Draft** to edit it.

The workflow, its texts and these steps were written with AI assistance. Read them before
submitting; the submitter answers for the template.
