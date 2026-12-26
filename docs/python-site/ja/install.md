---
english: c3ce3e78b747
myst:
  html_meta:
    description: Python用のQRコード・バーコードリーダーをPyPIからインストールする方法。Linux、macOS、Windows用のビルド済みwheelがあり、CPython 3.9以降で動きます。システムライブラリは不要です。
---

# Python用QRコード・バーコードリーダーのインストール

このQRコード・バーコードリーダーは、CPython 3.9以降で動きます。[PyPI](https://pypi.org/project/qrcode-barcode-scanner/)からインストールしてください。

```sh
python -m pip install qrcode-barcode-scanner
```

インストールするときの名前はハイフン、インポートするときの名前はアンダースコアでつなぎます。

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

`ModuleNotFoundError`が出るときは、別のPythonにインストールされています。単独の`pip`コマンドではなく、上のように、プログラムを動かす`python`でインストールしてください。`python -c "import sys; print(sys.executable)"`で、そのPythonの場所が表示されます。仮想環境なら、環境のフォルダーの中のパスになります。

## プロジェクトでバージョンを固定する

バージョンを正確に固定し、ソースからのビルドを行わないようにします。ビルド済みのwheelなら、Rustのコンパイラは必要ありません。

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## ビルド済みwheelがある環境

| システム | プロセッサ |
| --- | --- |
| glibcを使うLinux（Debian、Ubuntu、Fedoraなど、ほとんどのディストリビューション） | x86-64、ARM64 |
| muslを使うLinux（Alpine） | x86-64 |
| macOS | Appleシリコン、Intel |
| Windows | x86-64 |

合うwheelがないと、pipは次のエラーを出します。これはPython 3.8での例です。

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

そのすぐ上の行に、お使いのPythonでインストールできるバージョンが並びます。Pythonのバージョンとシステムを[このリリースのファイル一覧](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files)と見比べて、新しいPythonを使ってください。ARM64のAlpine用のwheelはありません。Debianベースのイメージを使うか、Rustのコンパイラでソースからビルドしてください。

## 読み取れるコードの種類

読み取れるのは20種類です。インストールしたバージョンに、一覧を出させることができます。

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

残りは、EAN-8（JAN短縮）、UPC-A、UPC-E、Code 128、Code 39、Code 93、Codabar（NW-7）、ITF、TelepenとGS1 DataBarの各種類です。

```{image} images/formats-light.webp
:alt: スキャナーが読み取るコードの4つの分類を、それぞれ実物で示した図。QRコード、そのほかの二次元コード、商品のバーコード、そのほかのバーコード
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: スキャナーが読み取るコードの4つの分類を、それぞれ実物で示した図。QRコード、そのほかの二次元コード、商品のバーコード、そのほかのバーコード
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

ラベルのコードの種類がわからないときは、読み取ってみてください。`symbology`に種類の名前が入ります。形を見比べたいときや印刷したいときは、[バーコード作成](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)のページで種類を選べます。

## インストールせずに読み取る

Pythonのない人には、オンラインの[QRコード読み取り](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)か[バーコードリーダー](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A)で画像を開いてもらえます。手元のラベルなら、iPhoneとAndroid用の[QRコード読み取りアプリ](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)と[バーコードリーダーアプリ](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/app)で読み取れます。自分で決めた文字列でインストールを確かめるには、[QRコードを作成](https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90)するか、バーコードを作り、そのファイルを読み取ってください。

これらはすべて、このパッケージと同じ[QR Code AI](https://qrcode-ai.com/ja-JP)が作っています。短いガイドでは、別の例で最初の読み取りを紹介しています。[QRコード用](https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)と[バーコード用](https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A/sdk/python)があります。

## ライセンス

パッケージは`MIT AND Apache-2.0 AND ISC`で、商用でも無料で使えます。プロジェクト自身のコードはMITです。GS1 Barcode Syntax Dictionaryと、rxingをもとにした読み取りのコードはApache-2.0、quircをもとにしたQRコードの検出のコードはISCのままで、それぞれの表示はwheelに入っています。

次は、[QRコードを読み取る](read-qr-codes.md)か[バーコードを読み取る](read-barcodes.md)へ進んでください。
