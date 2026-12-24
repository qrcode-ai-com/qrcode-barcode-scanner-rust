---
myst:
  html_meta:
    description: Install the Python QR code and barcode scanner from PyPI. Prebuilt wheels for Linux, macOS and Windows, CPython 3.9 and later, with no system library.
---

# Install the Python QR code and barcode scanner

You need CPython 3.9 or later. Install the package from [PyPI](https://pypi.org/project/qrcode-barcode-scanner/):

```sh
python -m pip install qrcode-barcode-scanner
```

The name to install has hyphens; the name to import has underscores:

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

If Python answers `ModuleNotFoundError`, the package went to another interpreter. Install it with the `python` that runs your program, as above, and not with a separate `pip` command. `python -c "import sys; print(sys.executable)"` prints the path of that interpreter; in a virtual environment, the path is inside the environment's folder.

## Pin the version in a project

Pin the exact version, and refuse a build from source. A prebuilt wheel needs no Rust compiler:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Platforms with a prebuilt wheel

| System | Processor |
| --- | --- |
| Linux with glibc (Debian, Ubuntu, Fedora and most others) | x86-64, ARM64 |
| Linux with musl (Alpine) | x86-64 |
| macOS | Apple silicon, Intel |
| Windows | x86-64 |

When no wheel fits, pip answers with this error. Here, on Python 3.8:

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

The line above it lists the versions that your Python can install. Compare your Python version and your system with the [files of this release](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files), then use a newer Python. On Alpine with an ARM64 processor there is no wheel: use an image based on Debian, or build from source with a Rust compiler.

## Which formats does it read?

The package reads 20 formats. Ask the installed version for its list:

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

The others are EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen and the GS1 DataBar family.

```{image} ../assets/brand/formats-light.webp
:alt: The four families of codes the scanner reads, each on an object: QR codes, matrix and stacked codes, retail barcodes and other barcodes
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} ../assets/brand/formats-dark.webp
:alt: The four families of codes the scanner reads, each on an object: QR codes, matrix and stacked codes, retail barcodes and other barcodes
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

Not sure which one is on your label? This [comparison of barcode types](https://qrcode-ai.com/en-US/barcode-generator/types) shows what each one looks like and what it can hold. For an asset tag or a tool, the usual choice is a [Code 39 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-39); for a part too small for bars, it is a [Data Matrix code](https://qrcode-ai.com/en-US/barcode-generator/data-matrix).

## Read a code without installing anything

A colleague without Python can open the picture in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or read the label with the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app), on iPhone and Android. To test your install with a value of your own, make a code with the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator), then scan the file.

All of them are made by [QR Code AI](https://qrcode-ai.com/en-US), like this package. Its short guides show another first scan, [for QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and [for barcodes](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python).

## License

The package is free for commercial use under `MIT AND Apache-2.0 AND ISC`. The project's own code is MIT. The GS1 Barcode Syntax Dictionary and the reader code derived from rxing keep their Apache-2.0 license, the QR code search derived from quirc keeps its ISC license, and their notices are in the wheel.

Next: [read a QR code](read-qr-codes.md) or [read a barcode](read-barcodes.md).
