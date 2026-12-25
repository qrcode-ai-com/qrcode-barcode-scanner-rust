---
english: fe4135b542fc
myst:
  html_meta:
    description: Pythonで画像からQRコードを読み取る方法。通信は不要です。文字列のほか、Wi-Fiの名前とパスワード、コードの四隅の位置をピクセルで取り出せます。
---

# Pythonで画像からQRコードを読み取る

PythonでのQRコード読み取りは、PNG、JPEG、WebP、GIFのファイルのバイト列を`scan()`に渡すだけです。ここでは、カフェのWi-Fiカードを使います。

```{image} ../images/photo-wifi-card.webp
:alt: 日の当たるテーブルに立てた、カフェのWi-Fi用QRコードが付いたオレンジ色のカード。隣にはオレンジ色の花、コーヒー、クロワッサン
:class: photo
:width: 1200
:height: 800
```

スキャナーをインストールして、写真をダウンロードします。

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/wifi-card.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("wifi-card.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

## 文字列を項目に分けて取り出す

`payload`には、文字列の意味が入っています。Wi-Fiのコードなら、ネットワーク名、パスワード、セキュリティの種類です。

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

自分のネットワーク用のカードは、[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページでWi-Fiを選ぶと作れます。連絡先のカードも、同じように読み取れます。

```{image} ../images/photo-contact-card.webp
:alt: 緑色の壁に掛かった透明なケースの名札。Nina Fioreという名前と、濃い緑色のQRコードがある
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o contact-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/contact-card.jpg
```

```python
with open("contact-card.jpg", "rb") as image:
    contact = qr.scan(image.read())["detections"][0]["payload"]

print(contact["kind"], "|", contact["name"], "|", contact["tel"], "|", contact["email"])
```

```text
me_card | Fiore,Nina | +33639980077 | None
```

コードに入っていない項目は、この例の`email`のように`None`になります。スマートフォンが連絡先として保存する、もっと長い形式がvCardです。種類は`v_card`で、`payload["raw"]`にカード全体が入ります。

ほかの種類は、`url`、`email`、`sms`、`tel`、`geo`、`me_card`、`v_card`、`v_event`、`crypto`、`gs1`、`gs1_digital_link`です。ただの文字列は`text`になります。知らない種類が返ってきたら、文字列として扱ってください。

## コードの位置を調べる

```{image} images/corners-light.webp
:alt: ライブのポスターのQRコードを枠で囲み、左上から時計回りに四隅へ番号を付けた図。横にそれぞれの角の座標がピクセルで並ぶ
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: ライブのポスターのQRコードを枠で囲み、左上から時計回りに四隅へ番号を付けた図。横にそれぞれの角の座標がピクセルで並ぶ
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

印刷されたコードひとつひとつが`occurrences`の項目になり、位置は元の画像のピクセルで表されます。次の写真には、同じQRコードが付いた名札と箱があり、箱にはCode 128のバーコードもあります。

```{image} ../images/photo-badge-and-box.webp
:alt: 薄紫のテーブルに置かれた、紫色のイベントの名札とオレンジ色のウェルカムボックス。どちらにも同じQRコードがあり、箱にはCode 128のバーコードもある
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o badge-and-box.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/badge-and-box.jpg
```

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrcode-ai.com/qr-code-scanner 2 quad
code128 482700 1 segment
```

QRコードの位置は`quad`で、四隅が時計回りに並びます。バーコードの位置は`segment`で、読み取った線の両端の2点です。

## QRコードだけを読み取る

必要な種類を指定すると、ほかの種類の読み取りは行いません。

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
QRコードには、危険なサイトへのリンクも含めて、どんな文字列でも入れられます。スキャナーがリンクを開くことはありません。プログラムで開く前に、アドレスを人に見せるか、確認してください。
:::

## QRコードが見つからないとき

コードのない画像では、例外は起きず、`report["detections"]`が空のリストになります。最初の項目を取り出す前に確かめてください。

```python
def first_text(data):
    codes = qr.scan(data, formats=["qr_code"])["detections"]
    return codes[0]["content"]["text"] if codes else None

with open("wifi-card.jpg", "rb") as image:
    print(first_text(image.read()))
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

画像にコードが写っているのに見つからないときは、3つのことを確かめます。コードのまわりの余白が画像に入っていること。渡す大きさで、コードがはっきり見えること。そして、読み取りが最後まで終わっていること。`report["trace"]["budget_exhausted"]`が`True`なら、`budget_ms=0`でもう一度読み取ってください。[QRコードやバーコードが読み取れない理由](https://qrcode-ai-com.github.io/ja/qr-%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8C%E3%81%AA%E3%81%84/)では、原因を写真で説明しています。

## テスト用のコードを作る

[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで、わかっているアドレス、電話番号、ファイル、予定などのコードを作り、入力した文字列と読み取った文字列を比べてみましょう。オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)を使うと、同じファイルを別の方法でも確かめられます。

すでに印刷されたコードは、スマートフォンで読み取れます。[QRコードを読み取るアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)は、開く前にアドレス全体を表示します。[バーコードを読み取るアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)は、隣にある商品の番号を読み取ります。番号の確認にはオンラインの[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)も使え、テスト用の番号は[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで作れます。

これらのツールは[QR Code AI](https://qrcode-ai.com/ja-JP)が提供しています。[PythonでQRコードを読み取るガイド](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Pythonでバーコードを読み取るガイド](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)では、最初の読み取りを別の言葉で説明しています。
