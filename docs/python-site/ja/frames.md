---
english: 737bd767a68f
myst:
  html_meta:
    description: Pillowの画像、NumPyの配列、カメラの映像から、PythonでQRコードとバーコードを読み取る方法。RGBAのピクセルをそのまま渡すので、一時ファイルは要りません。
---

# Pythonでカメラの映像やPillowの画像を読み取る

画像がすでにメモリにあるときは、PythonでのQRコード読み取りに`scan_frame()`を使い、ピクセルをそのまま渡します。RGBAのバイト列、幅、高さを受け取り、`scan()`と同じレポートを返します。この例では、小包のサンプル画像を[Pillow](https://pypi.org/project/pillow/)で開きます。

```{image} images/parcel.webp
:alt: 藍色の布の上のクラフト紙色の箱。ラベルには紺色のQRコードと横長のCode 128バーコードがあり、まわりには柚子と煎茶
:class: photo
:width: 1280
:height: 854
```

2つのパッケージをインストールして、画像をダウンロードします。

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("parcel.jpg").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrcode-ai.com/ja-JP
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: カメラの枠の中に見える搭乗券。Aztecコードが枠で囲まれ、横にピクセル、幅、高さを渡す呼び出しと、返ってきた文字列が並ぶ
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: カメラの枠の中に見える搭乗券。Aztecコードが枠で囲まれ、横にピクセル、幅、高さを渡す呼び出しと、返ってきた文字列が並ぶ
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## 1ピクセルに4バイトを渡す

バイト列の長さは、ちょうど`width * height * 4`でなければなりません。赤、緑、青、アルファの順です。1ピクセルが3バイトの画像はエラーになり、メッセージに両方の長さが出ます。

```python
rgb = frame.convert("RGB")
try:
    qr.scan_frame(rgb.tobytes(), rgb.width, rgb.height)
except ValueError as error:
    print(error)
```

```text
buffer length 4500000 does not match expected 6000000 [QRS-004]
```

Pillowなら、`convert("RGBA")`で解決します。OpenCVのフレームはBGRの順のNumPy配列です。`cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)`で変換してから`frame.tobytes()`を渡し、幅には`frame.shape[1]`、高さには`frame.shape[0]`を使います。

## 映像を重複なしで読み取る

カメラには、同じラベルが何フレームも続けて写ります。読み取ったものを種類とバイト列で覚えておき、処理は1回だけにします。

```python
empty = Image.new("RGBA", frame.size, "white")
seen = set()

for picture in (empty, frame, frame):
    report = qr.scan_frame(picture.tobytes(), picture.width, picture.height, budget_ms=0)
    for code in report["detections"]:
        key = (code["symbology"], code["content"]["raw"])
        if key not in seen:
            seen.add(key)
            print("new:", code["content"]["text"])

print(report["score"])
```

```text
new: https://qrcode-ai.com/ja-JP
new: STOCK-4827
None
```

3つ目のフレームでは何も表示されません。点数が`None`なのは、`scan_frame()`の標準である`frame`プロファイルが、読み取りだけを行い、点数を付けないためです。次の品物が来たら、`seen`を空にしてください。

時間を短くするには、`formats=["qr_code"]`のように必要な種類を指定するか、`frame.crop((left, top, right, bottom))`でラベルのある部分だけを渡します。

## プロファイルを選ぶ

| プロファイル | 使いどころ | 制限時間 |
| --- | --- | --- |
| `full`（`scan`の標準） | 1枚の画像。点数もすべて付ける | 4000 ms |
| `fast` | アップロードされた画像など、速さが大切なとき | 800 ms |
| `frame`（`scan_frame`の標準） | 次々に届くカメラの1フレーム。点数は付けない | 80 ms |

`budget_ms`を指定すると、プロファイルの制限時間の代わりになります。このページの例のように`budget_ms=0`とすると、制限がなくなります。映像を続けて読み取るときは、`frame`プロファイルの80 msのままにしてください。あるフレームで読めなかったコードも、次のフレームで読み取れます。

このパッケージはカメラを開きません。フレームはプログラムの側で用意します。自分で書く前に動きを見たいときは、オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)か[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で、パソコンのカメラを開いてみてください。

完成したカメラのスキャナーは、自分のプログラムを調整するときの手本になります。スマートフォンでは、[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)と[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)が、映っているコードのひとつひとつに目印を付けます。一度に16個までです。

中身のわかっているコードを撮影するなら、[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)か[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで作れます。[QR Code AI](https://qrcode-ai.com/ja-JP)では、このパッケージを[PythonでのQRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Pythonでのバーコード読み取り](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)の2つの短いガイドでも説明しています。
