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
0.14.1
```

## Pin the version in a project

Pin the exact version, and refuse a build from source. A prebuilt wheel needs no Rust compiler:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.1
```

## Platforms with a prebuilt wheel

| System | Processor |
| --- | --- |
| Linux with glibc (Debian, Ubuntu, Fedora and most others) | x86-64, ARM64 |
| Linux with musl (Alpine) | x86-64 |
| macOS | Apple silicon, Intel |
| Windows | x86-64 |

If pip answers that it finds no matching distribution, compare your Python version and system with the [files of this release](https://pypi.org/project/qrcode-barcode-scanner/0.14.1/#files).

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

## License

The package is free for commercial use under `MIT AND Apache-2.0`. The project's own code is MIT. The GS1 Barcode Syntax Dictionary and the reader code derived from rxing keep their Apache-2.0 license, and their notices are in the wheel.

Next: [read a QR code](read-qr-codes.md) or [read a barcode](read-barcodes.md).
