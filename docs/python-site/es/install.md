---
english: c3ce3e78b747
myst:
  html_meta:
    description: Instala desde PyPI el lector QR y de códigos de barras para Python. Wheels listos para Linux, macOS y Windows, con CPython 3.9 o posterior y sin bibliotecas del sistema.
---

# Instalar el lector QR y de códigos de barras para Python

Este lector QR necesita CPython 3.9 o posterior. Instala el paquete desde [PyPI](https://pypi.org/project/qrcode-barcode-scanner/):

```sh
python -m pip install qrcode-barcode-scanner
```

El nombre para instalar lleva guiones, y el nombre para importar, guiones bajos:

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

Si Python responde `ModuleNotFoundError`, el paquete se instaló en otro intérprete. Instálalo con el `python` que ejecuta tu programa, como arriba, y no con un comando `pip` suelto. `python -c "import sys; print(sys.executable)"` muestra la ruta de ese intérprete; en un entorno virtual, está dentro de la carpeta del entorno.

## Fijar la versión en un proyecto

Fija la versión exacta y no permitas la compilación desde el código fuente. Un wheel ya preparado no necesita el compilador de Rust:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Sistemas con un wheel listo

| Sistema | Procesador |
| --- | --- |
| Linux con glibc (Debian, Ubuntu, Fedora y casi todos los demás) | x86-64, ARM64 |
| Linux con musl (Alpine) | x86-64 |
| macOS | chip de Apple, Intel |
| Windows | x86-64 |

Si ningún wheel sirve, pip responde con este error. Aquí, con Python 3.8:

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

La línea anterior indica las versiones que tu Python puede instalar. Compara tu versión de Python y tu sistema con los [archivos de esta versión](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files) y usa un Python más reciente. No hay wheel para Alpine en ARM64: parte de una imagen de Debian, o compila el código fuente con un compilador de Rust.

## ¿Qué formatos lee?

El paquete lee 20 formatos. Pide la lista a la versión instalada:

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

Los demás son EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen y la familia GS1 DataBar.

```{image} images/formats-light.webp
:alt: Las cuatro familias de códigos que lee el paquete, cada una en un objeto: códigos QR, códigos 2D y apilados, códigos de barras del comercio y otros códigos de barras
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: Las cuatro familias de códigos que lee el paquete, cada una en un objeto: códigos QR, códigos 2D y apilados, códigos de barras del comercio y otros códigos de barras
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

¿No sabes qué código lleva tu etiqueta? Léela: el campo `symbology` da el nombre del formato. Para comparar los formatos o imprimir uno, usa el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras).

## Leer un código sin instalar nada

Quien no tenga Python puede abrir la imagen en el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o en el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras). Para leer la etiqueta con el teléfono están la [aplicación para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app), para iPhone y Android. Para probar tu instalación con un texto tuyo, [crea un código QR](https://qrcode-ai.com/es-ES/generador-qr) o uno de barras y lee el archivo.

Todas estas herramientas son de [QR Code AI](https://qrcode-ai.com/es-ES), igual que este paquete. Sus guías cortas enseñan otra primera lectura, [para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y [para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python).

## Licencia

El paquete es gratuito, también para uso comercial, con licencia `MIT AND Apache-2.0 AND ISC`. El código del proyecto tiene licencia MIT. El GS1 Barcode Syntax Dictionary y el código de lectura que procede de rxing conservan su licencia Apache-2.0, y la búsqueda de códigos QR que procede de quirc, su licencia ISC. Sus avisos van dentro del wheel.

Sigue con [leer un código QR](read-qr-codes.md) o [leer un código de barras](read-barcodes.md).
