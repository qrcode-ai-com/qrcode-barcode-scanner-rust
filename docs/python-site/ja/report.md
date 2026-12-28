---
english: 43c05ff3f9a0
myst:
  html_meta:
    description: Pythonの読み取りレポートの全項目。見つかったコード、正確な文字列とバイト列、文字列の意味、位置、点数、改善のヒント、処理の記録、バージョンを、実際の値で説明します。
---

# Pythonの読み取りレポート：QRコードとバーコード

PythonでのQRコード読み取りの結果は、5つのキーを持つ普通の`dict`で返ります。`scan()`でも`scan_frame()`でも同じ形です。このページでは、ラベルにQRコードとCode 128のバーコードが付いた小包のレポートを見ていきます。

```{image} images/parcel.webp
:alt: 藍色の布の上のクラフト紙色の箱。ラベルには紺色のQRコードと横長のCode 128バーコードがあり、まわりには柚子と煎茶
:class: photo
:width: 1280
:height: 854
```

スキャナーをインストールして、画像をダウンロードします。

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), budget_ms=0)

print(sorted(report))
```

```text
['detections', 'hints', 'score', 'trace', 'versions']
```

| キー | 中身 |
| --- | --- |
| `detections` | 内容の異なるコードごとに1項目、最大16項目。コードが見つからなければ空 |
| `score` | 最初のコードの読み取りやすさ。調べなかったときは`None`。[読み取りやすさの点数](scoring.md)を参照 |
| `hints` | 点数を上げるために変えるとよいこと |
| `trace` | 読み取りの手順とかかった時間、制限時間で止まったかどうか |
| `versions` | スキャナーのバージョンと、レポートの形式のバージョン |

## 見つかったコードの項目

```{image} images/report-light.webp
:alt: クラフト紙色の小包のQRコードに1、バーコードに2の番号を付け、それぞれの種類、文字列、意味の種類、位置の形を横に並べた図
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: クラフト紙色の小包のQRコードに1、バーコードに2の番号を付け、それぞれの種類、文字列、意味の種類、位置の形を横に並べた図
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

```python
code = report["detections"][1]
print(code["symbology"])
print(code["content"])
print(code["payload"])
```

```text
code128
{'charset': 'utf8', 'raw': 'U1RPQ0stNDgyNw==', 'symbology_identifier': ']C0', 'text': 'STOCK-4827'}
{'kind': 'text'}
```

| 項目 | 中身 |
| --- | --- |
| `symbology` | `qr_code`や`ean13`など、コードの種類 |
| `content.text` | コードの文字列 |
| `content.raw` | 文字列のもとになったバイト列（base64）。`charset`が`unknown`のときに使う |
| `payload` | 文字列の意味。種類を表す`kind`と、`url`、`ssid`、`gtin`などの項目 |
| `occurrences` | 印刷されたコードそれぞれの位置。元の画像のピクセルで表す。カラー画像では `red_ratio` も入る。暗い部分の赤い光を明るい部分の赤い光で割った値で、白地に黒なら `0.0`。QR コードでは、その場所の画像の様子を示す `surface` も入る。暗い地に明るいコードかどうか、二つの明るさ、各辺の余白がどこまで空いているかを表す |
| `meta` | QRコードの場合、バージョン、誤り訂正レベル、マスク |

元のバイト列を取り出すには、`raw`をデコードします。

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## 文字列の意味

`payload["kind"]`を見ると、どの項目があるかがわかります。

| 種類 | 項目 |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`、`password`、`security`、`hidden` |
| `me_card` | `name`、`tel`、`email`、`url` |
| `v_card`、`v_event` | `raw`（連絡先や予定の全体） |
| `email` | `to`、`subject`、`body` |
| `sms` | `number`、`body` |
| `tel` | `number` |
| `geo` | `lat`、`lon` |
| `crypto` | `scheme`、`address`、`amount` |
| `gs1`、`gs1_digital_link` | `gtin`、`elements`、`conformant`、`issues` |
| `text` | なし。`content["text"]`を使う |

項目は種類ごとに決まっています。在庫のラベルに商品番号を求めると失敗します。このラベルの中身は、ただの文字列だからです。

```python
try:
    print(code["payload"]["gtin"])
except KeyError as error:
    print("no field", error)

print(code["payload"].get("gtin"))
```

```text
no field 'gtin'
None
```

`.get()`を使うか、先に種類を確かめてください。新しいバージョンで種類が増えることがあるので、知らない種類は文字列として扱います。

プログラムの分岐を試すには、[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで、その種類のコードを作ります。ショートメッセージは`sms`、電話番号は`tel`、宛先や件名を入れたメールは`email`、地図の場所は`geo`になります。これは、コードにデータそのものが入っている場合です。印刷後に行き先を変えられるように短いリンクを通すコードは、`url`になります。

## レポートを保存する

レポートは普通の辞書、リスト、文字列、数値、真偽値、`None`だけでできているので、`json`でそのまま書き出せます。

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 393.0, "y": 662.5}, {"x": 925.5, "y": 662.5}], "reader": "rxing"}
```

点の座標は、読み取った画像のピクセルです。バーコードには読み取った線の両端の2点、QRコードやData Matrixには四隅の4点があります。

## 読み取りは最後まで終わったか

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 7, 'scanner': '0.16.0', 'score_contract': 6}
```

`budget_exhausted`が`True`なら、時間切れです。そのときの空のリストは、「コードがない」ではなく「まだ終わっていない」という意味です。

新しいバージョンでは、項目が増えることはあっても、なくなることはありません。知らないキーや種類は無視してください。[レポートのリファレンス](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx)（英語）と[JSON Schema](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json)（英語）に、すべての詳細があります。

## 同じコードをほかの方法で見る

レポートはプログラムのためのものです。コードの中身をほかの人に見せるときは、オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)か[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で画像を開くか、印刷したものを[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)や[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)で読み取ってください。[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)や[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで入力した文字列は、`content["text"]`にそのまま返ってくるはずです。プログラムの最初のテストに向いています。

このパッケージは[QR Code AI](https://qrcode-ai.com/ja-JP)が公開しています。ガイドはインストールから始まり、[PythonでQRコードを読み取る方法](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Pythonでバーコードを読み取る方法](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)を説明しています。
