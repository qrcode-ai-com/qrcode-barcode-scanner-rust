---
english: c3ce3e78b747
myst:
  html_meta:
    description: Instale pelo PyPI o leitor de QR Code e código de barras para Python. Wheels prontos para Linux, macOS e Windows, CPython 3.9 ou mais recente, sem biblioteca do sistema.
---

# Instalar o leitor de QR Code e código de barras para Python

Este leitor de QR Code precisa do CPython 3.9 ou mais recente. Instale o pacote pelo [PyPI](https://pypi.org/project/qrcode-barcode-scanner/):

```sh
python -m pip install qrcode-barcode-scanner
```

O nome para instalar leva hifens, e o nome para importar leva sublinhados:

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

Se o Python responder `ModuleNotFoundError`, o pacote foi parar em outro interpretador. Instale com o `python` que roda o seu programa, como acima, e não com um comando `pip` separado. `python -c "import sys; print(sys.executable)"` mostra o caminho desse interpretador; em um ambiente virtual, ele fica dentro da pasta do ambiente.

## Fixar a versão em um projeto

Fixe a versão exata e não permita a compilação a partir do código-fonte. Um wheel pronto não precisa do compilador Rust:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Sistemas com um wheel pronto

| Sistema | Processador |
| --- | --- |
| Linux com glibc (Debian, Ubuntu, Fedora e a maioria dos outros) | x86-64, ARM64 |
| Linux com musl (Alpine) | x86-64 |
| macOS | chip Apple, Intel |
| Windows | x86-64 |

Quando nenhum wheel serve, o pip responde com este erro. Aqui, com o Python 3.8:

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

A linha acima dele mostra as versões que o seu Python pode instalar. Compare a sua versão do Python e o seu sistema com os [arquivos desta versão](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files) e use um Python mais recente. Não há wheel para Alpine em ARM64: use uma imagem Debian ou compile o código-fonte com um compilador Rust.

## Quais formatos são lidos?

O pacote lê 20 formatos. Peça a lista à versão instalada:

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

Os outros são EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen e a família GS1 DataBar.

```{image} images/formats-light.webp
:alt: As quatro famílias de códigos que o pacote lê, cada uma em um objeto: QR Codes, códigos 2D e empilhados, códigos de barras do varejo e outros códigos de barras
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: As quatro famílias de códigos que o pacote lê, cada uma em um objeto: QR Codes, códigos 2D e empilhados, códigos de barras do varejo e outros códigos de barras
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

Não sabe qual código está na sua etiqueta? Leia a etiqueta: o campo `symbology` traz o nome do formato. Para comparar os formatos ou imprimir um deles, use o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras).

## Ler um código sem instalar nada

Quem não tem Python pode abrir a imagem no [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou no [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras). Para ler a etiqueta com o celular, há o [aplicativo de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [aplicativo de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app), para iPhone e Android. Para testar a instalação com um texto seu, [crie um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou um código de barras e leia o arquivo.

Todas essas ferramentas são do [QR Code AI](https://qrcode-ai.com/pt-BR), assim como este pacote. Os guias curtos mostram outra primeira leitura, [para QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e [para código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python).

## Licença

O pacote é gratuito, inclusive para uso comercial, sob `MIT AND Apache-2.0 AND ISC`. O código do projeto usa a licença MIT. O GS1 Barcode Syntax Dictionary e o código de leitura que vem do rxing mantêm a licença Apache-2.0, a busca de QR Codes que vem do quirc mantém a licença ISC, e os avisos de todos estão no wheel.

Continue com [ler um QR Code](read-qr-codes.md) ou [ler um código de barras](read-barcodes.md).
