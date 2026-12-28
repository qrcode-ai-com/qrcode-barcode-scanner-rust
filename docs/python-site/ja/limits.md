---
english: 3044cfa6febf
myst:
  html_meta:
    description: Python用QRコード・バーコードスキャナーの制限とエラー。制限時間、画像の大きさ、正しくない入力、知らない人から届いたファイルの扱い、読み取れないものをまとめました。
---

# PythonのQRコード読み取りの制限とエラー

## コードがなくてもエラーではない

PythonでのQRコード読み取りでは、何もない画像を渡しても、例外は起きず、`report["detections"]`が空のリストになります。次の例では、[Pillow](https://pypi.org/project/pillow/)で白い画像を作ります。

```sh
python -m pip install qrcode-barcode-scanner pillow
```

```python
import io

import qrcode_barcode_scanner as qr
from PIL import Image

blank = io.BytesIO()
Image.new("RGB", (200, 200), "white").save(blank, "PNG")
print(qr.scan(blank.getvalue(), budget_ms=0)["detections"])
```

```text
[]
```

## 正しくない入力はValueErrorになる

メッセージの最後には、いつも同じコードが付くので、プログラムで判定できます。

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| コード | 原因 |
| --- | --- |
| `QRS-001` | 画像として読めないバイト列だった |
| `QRS-002` | 画像の幅か高さが`max_dimension`を超えている |
| `QRS-003` | 画像のピクセル数が`max_pixels`を超えている |
| `QRS-006` | オプションに、スキャナーの知らない値が入っている |

## 届いたファイルに上限を付ける

標準では、一辺10,000ピクセル、全体で6,400万ピクセルまでの画像を受け付けます。知らない人からファイルが届く場合は、どちらも下げてください。大きさは、ピクセルを読み込む前に確認されます。

```{image} images/parcel.webp
:alt: 藍色の布の上のクラフト紙色の箱。ラベルには紺色のQRコードと横長のCode 128バーコードがあり、まわりには柚子と煎茶
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

この画像の長いほうの辺は1,500ピクセルで、次の例の上限を超えています。

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    data = image.read()

try:
    qr.scan(data, max_dimension=1000)
except ValueError as error:
    print(error)
```

```text
image 1500x1000 exceeds limit 1000 [QRS-002]
```

## 制限時間

`full`の読み取りは4000 ms、`fast`は800 ms、`frame`は80 msで止まります。`budget_ms`で別の時間を指定でき、`0`にすると制限がなくなります。時間は、ファイルをデコードしたあとから数えます。時間切れになると`report["trace"]["budget_exhausted"]`が`True`になり、レポートにはそれまでに見つかったコードが入ります。

## バーコードのまわりに白い余白を残す

```{image} images/margin-light.webp
:alt: 缶に付いたEAN-13のバーコードの2枚の画像。最初と最後のバーがないと何も見つからず、四方に白い余白を付けると2400482700159が返る
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: 缶に付いたEAN-13のバーコードの2枚の画像。最初と最後のバーがないと何も見つからず、四方に白い余白を付けると2400482700159が返る
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

EAN-13とUPC-Aのバーコードは、両端のバーで切り取った画像でも読み取れます。足りない白い余白は、リーダーが自分で補います。次のときは、いまも余白が必要です。

- EAN-8やUPC-Eの両端が切り取られている
- 画像に、QRコードなど別の種類のコードも入っている
- 切り取りがバーの中まで入っている

左右に、いちばん細いバーのおよそ4本分、UPC-Eでは7本分の余白を残してください。画像が切り取られすぎているときは、自分で余白を足してください。次の例では、缶のサンプル画像を両端のバーで切り取り、次に最初と最後のバーを除いて切り取り、最後に同じ画像に余白を付けます。

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # 最初と最後のバーで切り取る
short = can.crop((820, 480, 1200, 612))  # 最初と最後のバーを除いて切り取る
framed = ImageOps.expand(short, border=short.width // 10, fill="white")
for picture in (whole, short, framed):
    file = io.BytesIO()
    picture.save(file, "PNG")
    print([code["content"]["text"] for code in qr.scan(file.getvalue(), budget_ms=0)["detections"]])
```

```text
['2400482700159']
[]
['2400482700159']
```

短い種類のEAN-8とUPC-Eが使われる小さなパッケージでは、余白がなくなりがちです。試すときは[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで書き出し、バーコードのファイルだけでなく、完成したデザインを読み取ってください。

## できることとできないこと

- 1つのレポートに入るのは、内容の異なるコードが最大16個、それぞれの位置も最大16か所です。
- 切れたコード、隠れたコード、ひどくぼけたコードは、読み取れないことがあります。スマートフォンが何フレームかかけて読み取れた場合でも同じです。
- 文字列は、知らない人が書いたデータです。確認しないまま、リンクを開いたり、コマンドを実行したり、クエリに組み込んだりしないでください。
- EANやUPCのバーコードには、日付も価格も商品名も入っていません。入っているのは、調べるための番号です。

不具合や、読み取れるはずなのに読み取れないコードを見つけたら、共有できる画像を添えて[Issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues)でお知らせください。セキュリティの問題は、[セキュリティポリシー](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md)（英語）の手順でお願いします。

## プログラムで読み取れないとき

プログラムを直す前に、同じ画像をほかの方法で読み取ってみてください。オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)と[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)には、ファイルをそのまま渡せます。[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)と[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)なら、印刷したものを通信なしで直接読み取れます。どれでも読み取れなければ、原因は画像か印刷にあります。[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)か[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで、コードを作り直してください。

[QR Code AI](https://qrcode-ai.com/ja-JP)には、Python用のガイドがほかに2つあります。[QRコード用](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[バーコード用](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)です。
