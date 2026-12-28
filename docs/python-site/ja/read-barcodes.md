---
english: 743723921518
myst:
  html_meta:
    description: Pythonをバーコードリーダーに。画像からEAN-13（JAN）、UPC-A、Code 128、GS1-128、ITF-14を読み取り、先頭のゼロを残したまま、GTIN、ロット番号、シリアル番号を取り出せます。
---

# Pythonのバーコードリーダーで画像を読み取る

Pythonのバーコードリーダーとしても、使うのは同じ`scan()`です。ここでは、店頭の商品に付いているEAN-13（JANコード）の例として、ソーダの缶を読み取ります。

```{image} ../images/photo-drink.webp
:alt: 赤いテーブルの上で、オレンジの輪切りと氷の間に横たわるブラッドオレンジソーダの缶。側面にEAN-13のバーコードが印刷されている
:class: photo
:width: 1200
:height: 800
```

スキャナーをインストールして、画像をダウンロードします。

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("drink.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 2400482700159
```

## 商品番号を取り出す

EANやUPCのバーコードには、商品を識別する番号、GTINが入っています。`payload`にあり、いつも14桁です。

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

この例のように20から29で始まる番号は、店が自分の商品に付ける番号です。その場合は`payload`に`restricted_circulation`が入ります。日本の事業者のJANコードは、45か49で始まります。本のバーコードもEAN-13です。978か979で始まる13桁がISBNなので、手元の本でも試せます。

## 先頭のゼロを残す

```{image} images/barcode-light.webp
:alt: UPC-Aのバーコードが付いたシリアルの箱。スキャナーが読み取った位置に線があり、横に種類、12桁の数字、14桁の商品番号を表示するPythonの行が並ぶ
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: UPC-Aのバーコードが付いたシリアルの箱。スキャナーが読み取った位置に線があり、横に種類、12桁の数字、14桁の商品番号を表示するPythonの行が並ぶ
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

北米の商品に付いているUPC-Aは12桁です。このギフトカードのように、最初の数字がゼロのことがよくあります。

```{image} ../images/photo-gift-card.webp
:alt: 紺色のテーブルに置かれた、コーヒー10杯分の緑とクリーム色のギフトカード。UPC-Aのバーコードがあり、隣にコーヒーが1杯
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o gift-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/gift-card.jpg
```

```python
with open("gift-card.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

print(code["symbology"], code["content"]["text"], code["payload"]["gtin"])
print(int(code["content"]["text"]))
```

```text
upc_a 012345678905 00012345678905
12345678905
```

2行目がよくある間違いです。`int()`を使うとゼロが消えて、番号が商品台帳と合わなくなります。数字は文字列のまま保存し、商品を比べるときは、どの種類でも14桁になる`gtin`を使ってください。別の番号で試すときは、[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで、EAN-13やUPC-Aに商品番号を入力します。

## Code 128のラベルを読み取る

Code 128は在庫や発送のラベルによく使われ、英字も入れられます。この小包のラベルにも、QRコードの横にひとつ付いています。

```{image} images/parcel.webp
:alt: 藍色の布の上のクラフト紙色の箱。ラベルには紺色のQRコードと横長のCode 128バーコードがあり、まわりには柚子と煎茶
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats`を指定すると、その種類だけを読み取るので、ラベルのQRコードは結果に入りません。指定しなければ、すべての種類を読み取ります。

名前は、レポートに出てくるものと同じです。違う書き方をするとエラーになり、使える名前がメッセージに並びます。

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

正しくは`ean13`です。`qr.capabilities()["symbologies"]`で、すべての名前がわかります。

## 箱のロット番号とシリアル番号を取り出す

GS1-128は、複数の項目を入れたCode 128です。それぞれの項目は、内容を表す番号で始まります。`01`が商品、`10`がロット番号、`21`がシリアル番号です。スキャナーが項目ごとに分けて返します。

```{image} ../images/photo-carton.webp
:alt: オレンジ色の布に置かれた、クレメンタインみかんのオレンジ色の段ボール箱。ラベルには、商品番号、ロット番号、シリアル番号の入った長いGS1-128バーコードがある
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o carton.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/carton.jpg
```

```python
with open("carton.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

for field in code["payload"]["elements"]:
    print(field["ai"], field["value"])
print(code["payload"]["conformant"])
```

```text
01 09506000134352
10 4827
21 0042
True
```

すべての項目がGS1の規則どおりなら、`conformant`は`True`です。`False`のときは、どの規則に合わないのかが`issues`に入ります。

医薬品や小さな部品では、同じ項目を四角いコード、Data Matrixに入れることがよくあります。上のプログラムは、それもそのまま読み取れます。商品番号だけでよい段ボール箱には、ITF-14が使われます。レポートでの名前は`itf`です。どの種類も、[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページでテスト用に作れます。

## バーコードが見つからないとき

- すべてのバーを画像に入れ、左右に白い余白を残します。バーが1本でも欠けたバーコードは、読み取れないことがよくあります。
- バーコードを大きく写します。細いバーにはピクセルが必要です。ズームではなく、近づいて撮ってください。
- 縮小したプレビューではなく、元の写真を読み取ります。

よくある原因は大きさです。このページの最初にある缶のバーコードは、幅が376ピクセルあります。3分の1に縮めると、見つからなくなります。

```sh
python -m pip install pillow
```

```python
import io

from PIL import Image

with Image.open("drink.jpg") as image:
    small = image.convert("RGB").resize((500, 333))

file = io.BytesIO()
small.save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"])

file = io.BytesIO()
small.resize((1500, 1000)).save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"][0]["content"]["text"])
```

```text
[]
2400482700159
```

縮めた画像では、いちばん細いバーの幅が1ピクセルほどしかありません。この例では画像がはっきりしているので、元の大きさに広げるだけで読み取れました。ぼけた写真では、バーそのものが失われています。もっと近くから撮り直してください。

原因がわからないときは、オンラインの[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)でファイルを開くか、中身のわかっているCode 128を印刷して読み取ってみてください。

倉庫では、ファイルよりスマートフォンのほうが早く確かめられます。[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)はEANやUPCのチェックデジットを確認し、[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)は同じラベルの四角いコードを、通信なしで読み取ります。四角いコードの見本は[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで作り、オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で確かめられます。

このパッケージを公開している[QR Code AI](https://qrcode-ai.com/ja-JP)には、[Python用のバーコードのガイド](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Python用のQRコードのガイド](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)もあります。
