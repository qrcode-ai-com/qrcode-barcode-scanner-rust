---
english: c3ce3e78b747
myst:
  html_meta:
    description: Installez le lecteur QR code et code-barres pour Python depuis PyPI. Des wheels prêts pour Linux, macOS et Windows, CPython 3.9 ou plus, sans bibliothèque système.
---

# Installer le lecteur QR code et code-barres pour Python

Ce lecteur QR code demande CPython 3.9 ou une version plus récente. Installez le paquet depuis [PyPI](https://pypi.org/project/qrcode-barcode-scanner/) :

```sh
python -m pip install qrcode-barcode-scanner
```

Le nom à installer s’écrit avec des tirets, le nom à importer avec des tirets bas :

```python
import qrcode_barcode_scanner as qr

print(qr.__version__)
```

```text
0.14.2
```

Si Python répond `ModuleNotFoundError`, le paquet est allé dans un autre interpréteur. Installez-le avec le `python` qui lance votre programme, comme ci-dessus, et non avec une commande `pip` à part. `python -c "import sys; print(sys.executable)"` affiche le chemin de cet interpréteur ; dans un environnement virtuel, ce chemin est dans le dossier de l’environnement.

## Figer la version dans un projet

Figez la version exacte et refusez la compilation depuis les sources. Un wheel déjà construit n’a pas besoin du compilateur Rust :

```sh
python -m pip install --only-binary=:all: qrcode-barcode-scanner==0.14.2
```

## Systèmes avec un wheel prêt à installer

| Système | Processeur |
| --- | --- |
| Linux avec glibc (Debian, Ubuntu, Fedora et la plupart des autres) | x86-64, ARM64 |
| Linux avec musl (Alpine) | x86-64 |
| macOS | puce Apple, Intel |
| Windows | x86-64 |

Quand aucun wheel ne convient, pip répond par cette erreur. Ici, avec Python 3.8 :

> ERROR: No matching distribution found for qrcode-barcode-scanner==0.14.2

La ligne au-dessus donne les versions que votre Python peut installer. Comparez votre version de Python et votre système avec les [fichiers de cette version](https://pypi.org/project/qrcode-barcode-scanner/0.14.2/#files), puis prenez un Python plus récent. Il n’y a pas de wheel pour Alpine sur ARM64 : partez d’une image Debian, ou compilez depuis les sources avec un compilateur Rust.

## Quels formats sont lus ?

Le paquet lit 20 formats. Demandez la liste à la version installée :

```python
formats = qr.capabilities()["symbologies"]
print(len(formats))
print(", ".join(formats[:8]))
```

```text
20
qr_code, micro_qr_code, rectangular_micro_qr_code, data_matrix, aztec, pdf417, maxi_code, ean13
```

Les autres sont EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93, Codabar, ITF, Telepen et la famille GS1 DataBar.

```{image} images/formats-light.webp
:alt: Les quatre familles de codes que lit le scanner, chacune sur un objet : QR codes, codes 2D et empilés, codes-barres du commerce et autres codes-barres
:class: scan only-light-scan
:width: 1920
:height: 930
:loading: lazy
```

```{image} images/formats-dark.webp
:alt: Les quatre familles de codes que lit le scanner, chacune sur un objet : QR codes, codes 2D et empilés, codes-barres du commerce et autres codes-barres
:class: scan only-dark-scan
:width: 1920
:height: 930
:loading: lazy
```

Vous ne savez pas quel code porte votre étiquette ? Scannez-la : le champ `symbology` donne le nom du format. Pour comparer les formats entre eux ou en imprimer un, passez par le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres).

## Lire un code sans rien installer

Une personne qui n’a pas Python peut ouvrir l’image dans le [lecteur QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou le [scanner de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres). Pour lire l’étiquette avec un téléphone, il y a l’[application QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) et l’[application code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app), sur iPhone et Android. Pour tester votre installation avec un texte à vous, [fabriquez un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou un code-barres, puis scannez le fichier.

Tous ces outils viennent de [QR Code AI](https://qrcode-ai.com/fr-FR), comme ce paquet. Ses guides courts montrent un autre premier scan, [pour les QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et [pour les codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python).

## Licence

Le paquet est gratuit, usage commercial compris, sous `MIT AND Apache-2.0 AND ISC`. Le code du projet est sous licence MIT. Le GS1 Barcode Syntax Dictionary et le code de lecture tiré de rxing gardent leur licence Apache-2.0, la recherche des QR codes tirée de quirc garde sa licence ISC, et leurs mentions sont dans le wheel.

La suite : [lire un QR code](read-qr-codes.md) ou [scanner un code-barres](read-barcodes.md).
