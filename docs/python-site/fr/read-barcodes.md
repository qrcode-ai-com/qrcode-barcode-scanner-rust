---
english: 743723921518
myst:
  html_meta:
    description: Scanner un code-barres EAN-13, UPC-A, Code 128, GS1-128 ou ITF-14 dans une image avec Python. Gardez les zéros du début et obtenez le GTIN, le lot et le numéro de série.
---

# Scanner un code-barres en Python, depuis une image

Pour scanner un code-barres en Python, le même appel `scan()` suffit. Voici une canette de soda avec un EAN-13, le code-barres des produits du commerce.

```{image} ../images/photo-drink.webp
:alt: Une canette de soda à l’orange sanguine couchée sur une table rouge, entre des tranches d’orange et des glaçons, avec un code-barres EAN-13 imprimé sur le côté
:class: photo
:width: 1200
:height: 800
```

Installez le scanner et téléchargez l’image :

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("drink.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 2400482700159
```

## Obtenir le numéro du produit

Un code-barres EAN ou UPC porte un GTIN, le numéro qui identifie un produit. Il est dans `payload`, toujours sur 14 chiffres :

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

Un numéro dont les deux premiers chiffres vont de 20 à 29, comme celui-ci, est donné par un magasin à ses propres articles : `payload` contient alors `restricted_circulation`. Le code-barres d’un livre est lui aussi un EAN-13 : ses 13 chiffres commencent par 978 ou 979, et c’est l’ISBN. Pour vos essais, prenez un livre dont vous connaissez l’ISBN.

## Garder les zéros du début

```{image} images/barcode-light.webp
:alt: Une boîte de céréales avec un code-barres UPC-A, souligné là où le scanner l’a lu, à côté des lignes Python qui affichent son format, ses 12 chiffres et son numéro de produit à 14 chiffres
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: Une boîte de céréales avec un code-barres UPC-A, souligné là où le scanner l’a lu, à côté des lignes Python qui affichent son format, ses 12 chiffres et son numéro de produit à 14 chiffres
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

L’UPC-A, le code-barres des produits en Amérique du Nord, a 12 chiffres. Le premier est souvent un zéro, comme sur cette carte cadeau.

```{image} ../images/photo-gift-card.webp
:alt: Une carte cadeau verte et crème pour dix cafés, avec un code-barres UPC-A, à côté d’une tasse de café sur une table bleu nuit
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o gift-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/gift-card.jpg
```

```python
with open("gift-card.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

print(code["symbology"], code["content"]["text"], code["payload"]["gtin"])
print(int(code["content"]["text"]))
```

```text
upc_a 012345678905 00012345678905
12345678905
```

La seconde ligne montre l’erreur : `int()` perd le zéro, et le numéro ne correspond plus à votre catalogue. Enregistrez les chiffres comme du texte, et comparez les produits par `gtin`, qui a 14 chiffres pour tous les formats. Pour d’autres essais, tapez un numéro de produit dans le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres), en UPC-A pour l’Amérique du Nord ou en EAN-13 pour le reste du monde.

## Lire une étiquette Code 128

Le Code 128 est courant sur les étiquettes de stock et d’expédition, et il accepte les lettres. L’étiquette de ce colis en porte un, à côté d’un QR code.

```{image} images/parcel.webp
:alt: Un colis vert sur une table en bois vert. Son étiquette porte un QR code vert foncé et un large code-barres Code 128, au milieu de poires, de noix et d’un sécateur rouge
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats` limite le scan aux formats demandés : le QR code de l’étiquette est donc laissé de côté. Sans lui, tous les formats sont lus.

Les noms sont ceux du rapport. Une autre écriture est refusée, et le message donne les noms possibles :

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

Écrivez `ean13`. `qr.capabilities()["symbologies"]` donne la liste entière.

## Obtenir le lot et le numéro de série d’un carton

Un code-barres GS1-128 est un Code 128 qui contient plusieurs champs. Chaque champ commence par un nombre qui dit ce qui suit : `01` pour le produit, `10` pour le lot, `21` pour le numéro de série. Le scanner les sépare pour vous.

```{image} ../images/photo-carton.webp
:alt: Un carton orange de clémentines sur une nappe orange. Son étiquette porte un long code-barres GS1-128 avec le produit, le lot et le numéro de série
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o carton.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/carton.jpg
```

```python
with open("carton.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

for field in code["payload"]["elements"]:
    print(field["ai"], field["value"])
print(code["payload"]["conformant"])
```

```text
01 09506000134352
10 4827
21 0042
True
```

`conformant` vaut `True` quand chaque champ suit les règles GS1. Quand il vaut `False`, `issues` dit quelle règle n’est pas respectée.

Un médicament ou une petite pièce porte souvent les mêmes champs dans un code carré, un Data Matrix : les lignes ci-dessus le lisent aussi. Un carton qui n’a besoin que de son numéro de produit utilise un ITF-14, qui porte le nom `itf` dans un rapport. Le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) crée ces trois formats pour vos essais.

## Quand un code-barres n’est pas trouvé

- Gardez toutes les barres dans l’image, avec du blanc de chaque côté. Un code-barres auquel il manque une barre échoue souvent.
- Remplissez la photo avec le code-barres. Les barres fines ont besoin de pixels : approchez-vous au lieu de zoomer.
- Scannez la photo d’origine, pas son aperçu réduit.

La taille est une cause fréquente. Le code-barres de la canette, en haut de cette page, fait 376 pixels de large. Réduit au tiers, il n’est plus trouvé :

```sh
python -m pip install pillow
```

```python
import io

from PIL import Image

with Image.open("drink.jpg") as image:
    small = image.convert("RGB").resize((500, 333))

file = io.BytesIO()
small.save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"])

file = io.BytesIO()
small.resize((1500, 1000)).save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"][0]["content"]["text"])
```

```text
[]
2400482700159
```

La barre la plus fine de la petite copie fait environ un pixel de large. L’agrandir à sa taille d’origine a suffi ici, parce que la copie est nette. Une photo floue a perdu ses barres : reprenez-la de plus près.

Vous ne savez pas d’où vient le problème ? Ouvrez le fichier dans le [scanner de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres), ou imprimez un Code 128 dont vous connaissez le contenu et scannez-le à la place.

Dans une réserve, un téléphone tranche plus vite qu’un fichier : l’[application code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) vérifie le chiffre de contrôle d’un EAN ou d’un UPC, et l’[application QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) lit les codes carrés de la même étiquette, sans connexion. Pour un code carré à tester, passez par le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code), et relisez-le dans le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code).

[QR Code AI](https://qrcode-ai.com/fr-FR), qui publie ce paquet, a aussi un [guide Python des codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python) et un [guide Python des QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python).
