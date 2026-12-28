---
english: e3160594f6a0
myst:
  html_meta:
    description: QRコードの読み取りやすさをPythonで調べる方法。ぼけ、コントラスト、傾き、回転、大きさ、明るさを試して0から100の点数を付けます。色あせる前と後の実例付きです。
---

# QRコードの読み取りやすさをPythonで調べる

画面では読み取れたQRコードが、ポスターにすると読み取れないことがあります。QRコード読み取りの余裕を、Pythonで0から100の点数にできます。スキャナーは画像を6つの方法で少しずつ悪くしていき、どこまで読み取れるかを数えます。

同じポスターで比べてみましょう。刷りたてのものと、日に当たって色あせたものです。

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o poster-clear.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-clear.jpg
curl -fsSL -o poster-faded.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-faded.jpg
```

```python
import qrcode_barcode_scanner as qr

for name in ("poster-clear.jpg", "poster-faded.jpg"):
    with open(name, "rb") as image:
        report = qr.scan(image.read(), budget_ms=0)
    text = report["detections"][0]["content"]["text"]
    print(name, text, report["score"]["value"], report["score"]["grade"])
```

```text
poster-clear.jpg https://qrcode-ai.com 92 excellent
poster-faded.jpg https://qrcode-ai.com 55 fair
```

```{image} images/score-light.webp
:alt: 紫の壁に貼られた同じポスターが2枚。刷りたては92点で、6本の棒のうち4本が最後まで伸びている。色あせたほうは55点で、コントラストの棒は空、最後まで伸びているのは回転だけ
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: 紫の壁に貼られた同じポスターが2枚。刷りたては92点で、6本の棒のうち4本が最後まで伸びている。色あせたほうは55点で、コントラストの棒は空、最後まで伸びているのは回転だけ
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

今はどちらも読み取れます。色あせたほうは余裕が少なく、どこで減ったのかは`axes`でわかります。

```python
for axis in report["score"]["axes"]:
    print(axis["axis"], axis["passed"], "of", axis["total"])
```

```text
resolution 3 of 5
blur 3 of 5
contrast 0 of 5
perspective 3 of 5
rotation 5 of 5
lighting 3 of 5
```

上から順に、大きさ、ぼけ、コントラスト、傾き、回転、明るさです。

## 点数の見方

| 点数 | 評価 |
| --- | --- |
| 80から100 | `excellent`（とても良い） |
| 70から79 | `good`（良い） |
| 60から69 | `acceptable`（十分） |
| 40から59 | `fair`（やや弱い） |
| 0から39 | `poor`（弱い） |

- 点数が付くのは、最初に見つかったコードだけです。画像にQRコードがあれば、それが対象になります。
- `budget_ms=0`にすると、必要なだけ時間をかけるので、同じ画像ならいつも同じ点数になります。
- `None`は0点ではなく、調べなかったという意味です。コードが見つからなかったか、`frame`プロファイルを使ったか、時間切れになったときです。
- 点数はソフトウェアによる目安です。専用の検証機や、ISO/IEC 15415の証明書の代わりにはなりません。

## 弱いコードを直す

`hints`には、効果のありそうな対策が入ります。

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

これは、インクを濃くするか、紙を明るくするというヒントです。大きく印刷しても、余裕が増えます。弱いコードでも、ヒントがないことがあります。画像から原因が見つからなかったという意味で、大きな画像の中の小さなコードによくあります。直したら新しい画像を読み取り、2つの点数を比べてください。点数がとくに役立つのは、ただの黒い四角ではないデザインのコードです。ロゴはコードの一部を隠し、背景の写真はコントラストを下げます。印刷する前に、案ごとに点数を調べてください。コードは[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで作り直し、印刷したものを[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)で試せます。

## 紙で確かめる

点数は画像で測ったものです。たくさん印刷する前に1枚だけ刷り、見る人が立つ距離からスマートフォンで読み取ってみてください。QRコードなら[QRコードを読み取るアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)、同じラベルのバーコードなら[バーコードを読み取るアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)が使えます。書き出したファイルは、オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)と[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)でも、Pythonなしで読み取れます。

点数が低いままなら、きれいなコードから作り直しましょう。[QR Code AI](https://qrcode-ai.com/ja-JP)の[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)と[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページでは、まわりの余白が自動で付きます。最初の読み取りに戻るときは、[PythonのQRコードのガイド](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Pythonのバーコードのガイド](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)をご覧ください。
