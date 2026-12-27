---
english: f00e6dcafb11
myst:
  html_meta:
    description: 画像からのQRコード読み取りとバーコード読み取りを、Pythonの関数ひとつで。wheelを1つ入れてscan()を呼ぶだけで、文字列、種類、位置がわかります。システムライブラリは不要です。
---

# PythonのQRコード読み取り・バーコードリーダー

QRコード読み取りとバーコードリーダーの機能を、Pythonの関数ひとつで使えるライブラリです。画像の中のコードを探し、それぞれの正確な文字列、種類、位置を返します。QRコード、Data Matrix、PDF417、EAN-13（JAN）、UPC-A、Code 128などに対応しています。デコーダーはwheelに入っているので、システムライブラリを入れる必要はありません。画像がお使いのマシンの外に出ることもありません。

```sh
python -m pip install qrcode-barcode-scanner
```

## はじめての読み取り

小包のサンプル画像をダウンロードします。ラベルには、QRコードとCode 128のバーコードが付いています。

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/ja/parcel.jpg
```

```{image} images/parcel.webp
:alt: 藍色の布の上のクラフト紙色の箱。ラベルには紺色のQRコードと横長のCode 128バーコードがあり、まわりには柚子と煎茶
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

画像を読み取ります。

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

両方の文字列が表示されます。

```text
qr_code https://qrcode-ai.com/ja-JP
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: 紫の布を敷いた朝市の台にある5つのコード（QRコード、Data Matrix、Aztec、EAN-13、Code 128）。スキャナーが測った位置をそれぞれ枠や線で示し、横にPythonのコードと返ってきた5つの文字列を並べている
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: 紫の布を敷いた朝市の台にある5つのコード（QRコード、Data Matrix、Aztec、EAN-13、Code 128）。スキャナーが測った位置をそれぞれ枠や線で示し、横にPythonのコードと返ってきた5つの文字列を並べている
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

同じ呼び出しで、画像の中の複数のコードも読み取れます。上の例では、朝市の台にある5種類のコードを一度に読み取りました。この画像は、ダウンロードして試せる5枚の[日本語のテスト用画像](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/ja)のひとつです。

インストールせずに試すなら、[Google Colabの日本語ノートブック](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.ja.ipynb)または[Binderの日本語ノートブック](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.ja.ipynb)を開いてください。この5枚の画像のあとに、自分の画像も読み取れます。

コードのない画像はエラーになりません。`report["detections"]`が空のリストになるだけです。画像にコードが見えているのに空になるときは、[QRコードやバーコードが読み取れない理由](https://qrcode-ai-com.github.io/ja/qr-%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8C%E3%81%AA%E3%81%84/)をご覧ください。

## 37秒の動画で見る

この動画では、1枚の画像をPythonで読み取り、続けてノートブックでフォルダーごと読み取ります。画像10枚、コード11個、表は1つです。音楽だけで、音声の説明はありません。画面の文字は英語で、日本語字幕が付きます。

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=ja&amp;cc_lang_pref=ja&amp;cc_load_policy=1" title="Pythonで画像からQRコード・バーコードを読み取る方法（pip install 1回だけ）" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

プレーヤーはYouTubeのものです。[YouTubeで動画を見る](https://www.youtube.com/watch?v=-jW8lIWXmTo)こともできます。

## 次に読むページ

- [インストール](install.md)：Pythonのバージョン、対応する環境、バージョンの固定
- [QRコードを読み取る](read-qr-codes.md)：リンク、Wi-Fiのコード、位置
- [バーコードを読み取る](read-barcodes.md)：EAN（JAN）、UPC、Code 128。先頭のゼロも残ります
- [Pillowの画像やカメラの映像を読み取る](frames.md)：ファイルの代わりにピクセルを渡す
- [レポートの項目](report.md)：それぞれのキーの中身
- [読み取りやすさの点数](scoring.md)：印刷したあとの読み取りやすさ
- [制限とエラー](limits.md)：時間、大きさ、正しくない入力

## コードを書かずに試す

そもそも読み取れる写真かどうか、確かめたいときもあります。オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)か[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で写真を開いてください。どちらもブラウザの中で読み取ります。スマートフォンで読み取るなら、iPhoneとAndroid用の[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)と[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)があります。

中身のわかっているテスト画像を、自分で作ることもできます。[QRコード作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページでは、ウェブサイトのアドレス、Wi-Fi、連絡先、ファイルのコードを作れます。在庫の管理番号、EAN（JAN）、UPCなら、[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページをお使いください。

[QR Code AI](https://qrcode-ai.com/ja-JP)には、[Python用QRコード読み取りSDK](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[Python用バーコード読み取りSDK](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)の短いガイドもあります。ほかの言語やツールで使うときは、[QRコード読み取りの連携ガイド](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations)と[バーコード読み取りの連携ガイド](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/integrations)が役に立ちます。

<!-- qrcode-ai-readme-actions:v2 -->

### AIに質問する

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Python%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%8B%E3%82%89QR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8B%E3%81%AB%E3%81%AF%E3%80%81%E3%81%A9%E3%81%86%E3%81%99%E3%82%8C%E3%81%B0%E3%82%88%E3%81%84%E3%81%A7%E3%81%99%E3%81%8B%EF%BC%9FQR%20Code%20AI%E3%81%8C%E5%85%AC%E9%96%8B%E3%81%97%E3%81%A6%E3%81%84%E3%82%8B%E3%82%AA%E3%83%BC%E3%83%97%E3%83%B3%E3%82%BD%E3%83%BC%E3%82%B9%E3%80%8CQR%20Code%20%26%20Barcode%20Scanner%E3%80%8D%E3%81%AEPython%E3%83%91%E3%83%83%E3%82%B1%E3%83%BC%E3%82%B8%E3%81%AB%E3%81%A4%E3%81%84%E3%81%A6%E3%81%AE%E8%B3%AA%E5%95%8F%E3%81%A7%E3%81%99%E3%80%82%E3%83%89%E3%82%AD%E3%83%A5%E3%83%A1%E3%83%B3%E3%83%88%E3%81%AB%E3%81%82%E3%82%8B%E5%89%8D%E6%8F%90%EF%BC%88%E5%87%BA%E5%85%B8%E3%81%A7%E7%A2%BA%E8%AA%8D%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%EF%BC%89%EF%BC%9A1%E5%9B%9E%E3%81%AE%E5%91%BC%E3%81%B3%E5%87%BA%E3%81%97%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%AE%E4%B8%AD%E3%81%AEQR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A%E3%80%81%E3%81%9D%E3%82%8C%E3%81%9E%E3%82%8C%E3%81%AE%E6%96%87%E5%AD%97%E5%88%97%E3%80%81%E7%A8%AE%E9%A1%9E%E3%80%81%E4%BD%8D%E7%BD%AE%E3%82%92dict%E3%81%A7%E8%BF%94%E3%81%97%E3%81%BE%E3%81%99%E3%80%82%E3%81%BE%E3%81%9A%E4%B8%8B%E3%81%AE%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%92%E8%AA%AD%E3%81%BF%E3%80%81%E5%87%BA%E5%85%B8%E3%81%A8%E3%81%97%E3%81%A6%E7%A4%BA%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E9%96%8B%E3%81%91%E3%81%AA%E3%81%84%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%84%E7%A2%BA%E8%AA%8D%E3%81%A7%E3%81%8D%E3%81%AA%E3%81%84%E7%82%B9%E3%81%8C%E3%81%82%E3%82%8C%E3%81%B0%E3%80%81%E3%81%9D%E3%81%86%E6%9B%B8%E3%81%84%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%8B%95%E4%BD%9C%E3%81%99%E3%82%8B%E6%9C%80%E3%82%82%E7%9F%AD%E3%81%84%E4%BE%8B%E3%81%A8%E8%A1%A8%E7%A4%BA%E3%81%95%E3%82%8C%E3%82%8B%E3%81%AF%E3%81%9A%E3%81%AE%E7%B5%90%E6%9E%9C%E3%80%81%E3%81%9D%E3%81%AE%E3%81%82%E3%81%A8%E3%81%AB%E5%88%B6%E9%99%90%E3%81%A8%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9%E3%82%92%E6%95%99%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB%E3%81%AE%E3%82%B3%E3%83%9E%E3%83%B3%E3%83%89%E3%80%81%E6%B8%AC%E5%AE%9A%E7%B5%90%E6%9E%9C%E3%80%81%E6%AF%94%E8%BC%83%E3%82%92%E4%BD%9C%E3%82%8A%E8%A9%B1%E3%81%A7%E8%A3%9C%E3%82%8F%E3%81%AA%E3%81%84%E3%81%A7%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E6%97%A5%E6%9C%AC%E8%AA%9E%E3%81%A7%E7%AD%94%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%EF%BC%9A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fja%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2Fqr%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2F%25E3%2583%2590%25E3%2583%25BC%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Python%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%8B%E3%82%89QR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8B%E3%81%AB%E3%81%AF%E3%80%81%E3%81%A9%E3%81%86%E3%81%99%E3%82%8C%E3%81%B0%E3%82%88%E3%81%84%E3%81%A7%E3%81%99%E3%81%8B%EF%BC%9FQR%20Code%20AI%E3%81%8C%E5%85%AC%E9%96%8B%E3%81%97%E3%81%A6%E3%81%84%E3%82%8B%E3%82%AA%E3%83%BC%E3%83%97%E3%83%B3%E3%82%BD%E3%83%BC%E3%82%B9%E3%80%8CQR%20Code%20%26%20Barcode%20Scanner%E3%80%8D%E3%81%AEPython%E3%83%91%E3%83%83%E3%82%B1%E3%83%BC%E3%82%B8%E3%81%AB%E3%81%A4%E3%81%84%E3%81%A6%E3%81%AE%E8%B3%AA%E5%95%8F%E3%81%A7%E3%81%99%E3%80%82%E3%83%89%E3%82%AD%E3%83%A5%E3%83%A1%E3%83%B3%E3%83%88%E3%81%AB%E3%81%82%E3%82%8B%E5%89%8D%E6%8F%90%EF%BC%88%E5%87%BA%E5%85%B8%E3%81%A7%E7%A2%BA%E8%AA%8D%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%EF%BC%89%EF%BC%9A1%E5%9B%9E%E3%81%AE%E5%91%BC%E3%81%B3%E5%87%BA%E3%81%97%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%AE%E4%B8%AD%E3%81%AEQR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A%E3%80%81%E3%81%9D%E3%82%8C%E3%81%9E%E3%82%8C%E3%81%AE%E6%96%87%E5%AD%97%E5%88%97%E3%80%81%E7%A8%AE%E9%A1%9E%E3%80%81%E4%BD%8D%E7%BD%AE%E3%82%92dict%E3%81%A7%E8%BF%94%E3%81%97%E3%81%BE%E3%81%99%E3%80%82%E3%81%BE%E3%81%9A%E4%B8%8B%E3%81%AE%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%92%E8%AA%AD%E3%81%BF%E3%80%81%E5%87%BA%E5%85%B8%E3%81%A8%E3%81%97%E3%81%A6%E7%A4%BA%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E9%96%8B%E3%81%91%E3%81%AA%E3%81%84%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%84%E7%A2%BA%E8%AA%8D%E3%81%A7%E3%81%8D%E3%81%AA%E3%81%84%E7%82%B9%E3%81%8C%E3%81%82%E3%82%8C%E3%81%B0%E3%80%81%E3%81%9D%E3%81%86%E6%9B%B8%E3%81%84%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%8B%95%E4%BD%9C%E3%81%99%E3%82%8B%E6%9C%80%E3%82%82%E7%9F%AD%E3%81%84%E4%BE%8B%E3%81%A8%E8%A1%A8%E7%A4%BA%E3%81%95%E3%82%8C%E3%82%8B%E3%81%AF%E3%81%9A%E3%81%AE%E7%B5%90%E6%9E%9C%E3%80%81%E3%81%9D%E3%81%AE%E3%81%82%E3%81%A8%E3%81%AB%E5%88%B6%E9%99%90%E3%81%A8%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9%E3%82%92%E6%95%99%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB%E3%81%AE%E3%82%B3%E3%83%9E%E3%83%B3%E3%83%89%E3%80%81%E6%B8%AC%E5%AE%9A%E7%B5%90%E6%9E%9C%E3%80%81%E6%AF%94%E8%BC%83%E3%82%92%E4%BD%9C%E3%82%8A%E8%A9%B1%E3%81%A7%E8%A3%9C%E3%82%8F%E3%81%AA%E3%81%84%E3%81%A7%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E6%97%A5%E6%9C%AC%E8%AA%9E%E3%81%A7%E7%AD%94%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%EF%BC%9A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fja%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2Fqr%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2F%25E3%2583%2590%25E3%2583%25BC%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Python%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%8B%E3%82%89QR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8B%E3%81%AB%E3%81%AF%E3%80%81%E3%81%A9%E3%81%86%E3%81%99%E3%82%8C%E3%81%B0%E3%82%88%E3%81%84%E3%81%A7%E3%81%99%E3%81%8B%EF%BC%9FQR%20Code%20AI%E3%81%8C%E5%85%AC%E9%96%8B%E3%81%97%E3%81%A6%E3%81%84%E3%82%8B%E3%82%AA%E3%83%BC%E3%83%97%E3%83%B3%E3%82%BD%E3%83%BC%E3%82%B9%E3%80%8CQR%20Code%20%26%20Barcode%20Scanner%E3%80%8D%E3%81%AEPython%E3%83%91%E3%83%83%E3%82%B1%E3%83%BC%E3%82%B8%E3%81%AB%E3%81%A4%E3%81%84%E3%81%A6%E3%81%AE%E8%B3%AA%E5%95%8F%E3%81%A7%E3%81%99%E3%80%82%E3%83%89%E3%82%AD%E3%83%A5%E3%83%A1%E3%83%B3%E3%83%88%E3%81%AB%E3%81%82%E3%82%8B%E5%89%8D%E6%8F%90%EF%BC%88%E5%87%BA%E5%85%B8%E3%81%A7%E7%A2%BA%E8%AA%8D%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%EF%BC%89%EF%BC%9A1%E5%9B%9E%E3%81%AE%E5%91%BC%E3%81%B3%E5%87%BA%E3%81%97%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%AE%E4%B8%AD%E3%81%AEQR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A%E3%80%81%E3%81%9D%E3%82%8C%E3%81%9E%E3%82%8C%E3%81%AE%E6%96%87%E5%AD%97%E5%88%97%E3%80%81%E7%A8%AE%E9%A1%9E%E3%80%81%E4%BD%8D%E7%BD%AE%E3%82%92dict%E3%81%A7%E8%BF%94%E3%81%97%E3%81%BE%E3%81%99%E3%80%82%E3%81%BE%E3%81%9A%E4%B8%8B%E3%81%AE%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%92%E8%AA%AD%E3%81%BF%E3%80%81%E5%87%BA%E5%85%B8%E3%81%A8%E3%81%97%E3%81%A6%E7%A4%BA%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E9%96%8B%E3%81%91%E3%81%AA%E3%81%84%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%84%E7%A2%BA%E8%AA%8D%E3%81%A7%E3%81%8D%E3%81%AA%E3%81%84%E7%82%B9%E3%81%8C%E3%81%82%E3%82%8C%E3%81%B0%E3%80%81%E3%81%9D%E3%81%86%E6%9B%B8%E3%81%84%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%8B%95%E4%BD%9C%E3%81%99%E3%82%8B%E6%9C%80%E3%82%82%E7%9F%AD%E3%81%84%E4%BE%8B%E3%81%A8%E8%A1%A8%E7%A4%BA%E3%81%95%E3%82%8C%E3%82%8B%E3%81%AF%E3%81%9A%E3%81%AE%E7%B5%90%E6%9E%9C%E3%80%81%E3%81%9D%E3%81%AE%E3%81%82%E3%81%A8%E3%81%AB%E5%88%B6%E9%99%90%E3%81%A8%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9%E3%82%92%E6%95%99%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB%E3%81%AE%E3%82%B3%E3%83%9E%E3%83%B3%E3%83%89%E3%80%81%E6%B8%AC%E5%AE%9A%E7%B5%90%E6%9E%9C%E3%80%81%E6%AF%94%E8%BC%83%E3%82%92%E4%BD%9C%E3%82%8A%E8%A9%B1%E3%81%A7%E8%A3%9C%E3%82%8F%E3%81%AA%E3%81%84%E3%81%A7%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E6%97%A5%E6%9C%AC%E8%AA%9E%E3%81%A7%E7%AD%94%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%EF%BC%9A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fja%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2Fqr%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2F%25E3%2583%2590%25E3%2583%25BC%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Python%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%8B%E3%82%89QR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8B%E3%81%AB%E3%81%AF%E3%80%81%E3%81%A9%E3%81%86%E3%81%99%E3%82%8C%E3%81%B0%E3%82%88%E3%81%84%E3%81%A7%E3%81%99%E3%81%8B%EF%BC%9FQR%20Code%20AI%E3%81%8C%E5%85%AC%E9%96%8B%E3%81%97%E3%81%A6%E3%81%84%E3%82%8B%E3%82%AA%E3%83%BC%E3%83%97%E3%83%B3%E3%82%BD%E3%83%BC%E3%82%B9%E3%80%8CQR%20Code%20%26%20Barcode%20Scanner%E3%80%8D%E3%81%AEPython%E3%83%91%E3%83%83%E3%82%B1%E3%83%BC%E3%82%B8%E3%81%AB%E3%81%A4%E3%81%84%E3%81%A6%E3%81%AE%E8%B3%AA%E5%95%8F%E3%81%A7%E3%81%99%E3%80%82%E3%83%89%E3%82%AD%E3%83%A5%E3%83%A1%E3%83%B3%E3%83%88%E3%81%AB%E3%81%82%E3%82%8B%E5%89%8D%E6%8F%90%EF%BC%88%E5%87%BA%E5%85%B8%E3%81%A7%E7%A2%BA%E8%AA%8D%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%EF%BC%89%EF%BC%9A1%E5%9B%9E%E3%81%AE%E5%91%BC%E3%81%B3%E5%87%BA%E3%81%97%E3%81%A7%E7%94%BB%E5%83%8F%E3%81%AE%E4%B8%AD%E3%81%AEQR%E3%82%B3%E3%83%BC%E3%83%89%E3%81%A8%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E3%82%92%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A%E3%80%81%E3%81%9D%E3%82%8C%E3%81%9E%E3%82%8C%E3%81%AE%E6%96%87%E5%AD%97%E5%88%97%E3%80%81%E7%A8%AE%E9%A1%9E%E3%80%81%E4%BD%8D%E7%BD%AE%E3%82%92dict%E3%81%A7%E8%BF%94%E3%81%97%E3%81%BE%E3%81%99%E3%80%82%E3%81%BE%E3%81%9A%E4%B8%8B%E3%81%AE%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%92%E8%AA%AD%E3%81%BF%E3%80%81%E5%87%BA%E5%85%B8%E3%81%A8%E3%81%97%E3%81%A6%E7%A4%BA%E3%81%97%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E9%96%8B%E3%81%91%E3%81%AA%E3%81%84%E3%83%9A%E3%83%BC%E3%82%B8%E3%82%84%E7%A2%BA%E8%AA%8D%E3%81%A7%E3%81%8D%E3%81%AA%E3%81%84%E7%82%B9%E3%81%8C%E3%81%82%E3%82%8C%E3%81%B0%E3%80%81%E3%81%9D%E3%81%86%E6%9B%B8%E3%81%84%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%8B%95%E4%BD%9C%E3%81%99%E3%82%8B%E6%9C%80%E3%82%82%E7%9F%AD%E3%81%84%E4%BE%8B%E3%81%A8%E8%A1%A8%E7%A4%BA%E3%81%95%E3%82%8C%E3%82%8B%E3%81%AF%E3%81%9A%E3%81%AE%E7%B5%90%E6%9E%9C%E3%80%81%E3%81%9D%E3%81%AE%E3%81%82%E3%81%A8%E3%81%AB%E5%88%B6%E9%99%90%E3%81%A8%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9%E3%82%92%E6%95%99%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E3%82%A4%E3%83%B3%E3%82%B9%E3%83%88%E3%83%BC%E3%83%AB%E3%81%AE%E3%82%B3%E3%83%9E%E3%83%B3%E3%83%89%E3%80%81%E6%B8%AC%E5%AE%9A%E7%B5%90%E6%9E%9C%E3%80%81%E6%AF%94%E8%BC%83%E3%82%92%E4%BD%9C%E3%82%8A%E8%A9%B1%E3%81%A7%E8%A3%9C%E3%82%8F%E3%81%AA%E3%81%84%E3%81%A7%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E6%97%A5%E6%9C%AC%E8%AA%9E%E3%81%A7%E7%AD%94%E3%81%88%E3%81%A6%E3%81%8F%E3%81%A0%E3%81%95%E3%81%84%E3%80%82%E5%85%AC%E9%96%8B%E3%83%9A%E3%83%BC%E3%82%B8%EF%BC%9A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fja%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2Fqr%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fja-JP%2F%25E3%2583%2590%25E3%2583%25BC%25E3%2582%25B3%25E3%2583%25BC%25E3%2583%2589%25E8%25AA%25AD%25E3%2581%25BF%25E5%258F%2596%25E3%2582%258A%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT、Claude、Grok、Perplexityは、このページについての質問が入った状態で開きます。Gemini、Copilot、DeepSeek、Meta AI、Qwenでは、下の質問文を貼り付けてください。ログインが必要な場合があります。答えはドキュメントで確認してください。

<details>
<summary>質問文をテキストでコピーする</summary>

> Pythonで画像からQRコードとバーコードを読み取るには、どうすればよいですか？QR Code AIが公開しているオープンソース「QR Code & Barcode Scanner」のPythonパッケージについての質問です。ドキュメントにある前提（出典で確認してください）：1回の呼び出しで画像の中のQRコードとバーコードを読み取り、それぞれの文字列、種類、位置をdictで返します。まず下の公開ページを読み、出典として示してください。開けないページや確認できない点があれば、そう書いてください。動作する最も短い例と表示されるはずの結果、そのあとに制限とライセンスを教えてください。インストールのコマンド、測定結果、比較を作り話で補わないでください。日本語で答えてください。公開ページ： https://qrcode-barcode-scanner.readthedocs.io/ja/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

インストール <install>
QRコードを読み取る <read-qr-codes>
バーコードを読み取る <read-barcodes>
Pillowの画像とカメラ <frames>
レポートの項目 <report>
読み取りやすさの点数 <scoring>
制限とエラー <limits>
```
