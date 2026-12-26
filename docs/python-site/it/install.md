---
english: c3ce3e78b747
myst:
  html_meta:
    description: Installa da PyPI il lettore QR code e di codici a barre per Python. Wheel pronti per Linux, macOS e Windows, da CPython 3.9 in su e senza librerie di sistema.
---

# Installare il lettore QR code e di codici a barre per Python

Questo lettore QR code richiede CPython 3.9 o una versione più recente. Installa il pacchetto da [PyPI](https://pypi.org/project/qrcode-barcode-scanner/):

```sh
python -m pip install qrcode-barcode-scanner
```

Il nome da installare si scrive con i trattini, quello da importare con i trattini bassi:

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

Se Python risponde `ModuleNotFoundError`, il pacchetto è finito in un altro interprete. Installalo con il `python` che esegue il tuo programma, come sopra, e non con un comando `pip` a parte. `python -c "import sys; print(sys.executable)"` mostra il percorso di quell’interprete; in un ambiente virtuale si trova nella cartella dell’ambiente.

## Fissare la versione in un progetto

Fissa la versione esatta ed escludi la compilazione dai sorgenti. Un wheel già pronto non ha bisogno del compilatore Rust:

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Sistemi con un wheel pronto

| Sistema | Processore |
| --- | --- |
| Linux con glibc (Debian, Ubuntu, Fedora e quasi tutti gli altri) | x86-64, ARM64 |
| Linux con musl (Alpine) | x86-64 |
| macOS | chip Apple, Intel |
| Windows | x86-64 |

Quando nessun wheel va bene, pip risponde con questo errore. Qui, con Python 3.8:

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

La riga sopra elenca le versioni che il tuo Python può installare. Confronta la tua versione di Python e il tuo sistema con i [file di questa versione](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files), poi passa a un Python più recente. Non c’è un wheel per Alpine su ARM64: parti da un’immagine Debian, o compila i sorgenti con un compilatore Rust.

## Quali formati legge?

Il pacchetto legge 20 formati. Chiedi l’elenco alla versione installata:

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

Gli altri sono EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen e la famiglia GS1 DataBar.

```{image} images/formats-light.webp
:alt: Le quattro famiglie di codici che il pacchetto legge, ognuna su un oggetto: QR code, codici 2D e impilati, codici a barre del commercio e altri codici a barre
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: Le quattro famiglie di codici che il pacchetto legge, ognuna su un oggetto: QR code, codici 2D e impilati, codici a barre del commercio e altri codici a barre
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

Non sai quale codice c’è sulla tua etichetta? Leggila: il campo `symbology` dà il nome del formato. Per confrontare i formati o stamparne uno, usa il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode).

## Leggere un codice senza installare niente

Chi non ha Python può aprire l’immagine nel [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o nel [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre). Per leggere l’etichetta con il telefono ci sono l’[app per QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app per codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app), per iPhone e Android. Per provare la tua installazione con un testo tuo, [crea un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) o un codice a barre e leggi il file.

Tutti questi strumenti sono di [QR Code AI](https://qrcode-ai.com/it-IT), come questo pacchetto. Le sue brevi guide mostrano un’altra prima lettura, [per i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e [per i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python).

## Licenza

Il pacchetto è gratuito, anche per uso commerciale, con licenza `MIT AND Apache-2.0 AND ISC`. Il codice del progetto ha licenza MIT. Il GS1 Barcode Syntax Dictionary e il codice di lettura che deriva da rxing mantengono la licenza Apache-2.0, la ricerca dei codici QR che deriva da quirc mantiene la licenza ISC, e i loro avvisi sono nel wheel.

Continua con [leggere un QR code](read-qr-codes.md) o [leggere un codice a barre](read-barcodes.md).
