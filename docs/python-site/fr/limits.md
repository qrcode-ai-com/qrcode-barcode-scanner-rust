---
english: 3044cfa6febf
myst:
  html_meta:
    description: Limites et erreurs du scanner QR code et code-barres pour Python. Temps accordé, taille des images, entrées refusées, fichiers inconnus et ce qui ne se lit pas.
---

# Limites et erreurs du scanner QR code pour Python

## L’absence de code n’est pas une erreur

Sur une image vide, ce scanner QR code pour Python renvoie une liste vide, sans exception. Cet exemple en dessine une avec [Pillow](https://pypi.org/project/pillow/) :

```sh
python -m pip install qrcode-barcode-scanner pillow
```

```python
import io

import qrcode_barcode_scanner as qr
from PIL import Image

blank = io.BytesIO()
Image.new("RGB", (200, 200), "white").save(blank, "PNG")
print(qr.scan(blank.getvalue(), budget_ms=0)["detections"])
```

```text
[]
```

## Une entrée invalide lève ValueError

Le message se termine par un code stable, que vous pouvez tester :

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Code | Quand |
| --- | --- |
| `QRS-001` | les octets ne sont pas une image lisible |
| `QRS-002` | l’image est plus large ou plus haute que `max_dimension` |
| `QRS-003` | l’image a plus de pixels que `max_pixels` |
| `QRS-006` | une option a une valeur que le scanner ne connaît pas |

## Fixer des limites pour les fichiers reçus

Par défaut, une image peut faire 10 000 pixels de côté et 64 millions de pixels en tout. Baissez les deux quand des inconnus vous envoient des fichiers. La taille est vérifiée avant la lecture des pixels.

```{image} images/parcel.webp
:alt: Un colis vert sur une table en bois vert. Son étiquette porte un QR code vert foncé et un large code-barres Code 128, au milieu de poires, de noix et d’un sécateur rouge
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Cette image fait 1 500 pixels sur son grand côté, plus que la limite fixée ci-dessous :

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    data = image.read()

try:
    qr.scan(data, max_dimension=1000)
except ValueError as error:
    print(error)
```

```text
image 1500x1000 exceeds limit 1000 [QRS-002]
```

## Le temps accordé

Un scan `full` s’arrête après 4000 ms, `fast` après 800 ms et `frame` après 80 ms. Passez `budget_ms` pour choisir une autre durée, ou `0` pour ne pas en fixer. Le décompte commence après le décodage du fichier. Quand il est écoulé, `report["trace"]["budget_exhausted"]` vaut `True` et le rapport contient ce qui a été trouvé jusque-là.

## Laisser une marge blanche autour d’un code-barres

```{image} images/margin-light.webp
:alt: Le code-barres EAN-13 d’une canette, deux fois. Sans sa première ni sa dernière barre, rien n’est trouvé. Avec une marge blanche tout autour, le scanner renvoie 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: Le code-barres EAN-13 d’une canette, deux fois. Sans sa première ni sa dernière barre, rien n’est trouvé. Avec une marge blanche tout autour, le scanner renvoie 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Un code-barres EAN-13 ou UPC-A se lit dans une image coupée au ras de ses barres : le scanner ajoute lui-même la marge blanche qui manque. La marge reste nécessaire quand :

- un EAN-8 ou un UPC-E est coupé des deux côtés ;
- l’image contient aussi un code d’un autre type, par exemple un QR code ;
- la coupe entre dans les barres.

Laissez de chaque côté environ 4 fois la largeur de la barre la plus fine, et 7 fois pour l’UPC-E. Quand vos images sont coupées trop court, ajoutez la marge vous-même. Ici, l’image d’exemple d’une canette est coupée au ras de ses barres, puis sans la première ni la dernière, puis encore ainsi mais avec une marge :

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # coupé à la première et à la dernière barre
short = can.crop((820, 480, 1200, 612))  # sans la première ni la dernière barre
framed = ImageOps.expand(short, border=short.width // 10, fill="white")
for picture in (whole, short, framed):
    file = io.BytesIO()
    picture.save(file, "PNG")
    print([code["content"]["text"] for code in qr.scan(file.getvalue(), budget_ms=0)["detections"]])
```

```text
['2400482700159']
[]
['2400482700159']
```

La marge se perd facilement sur un petit emballage, là où servent les deux formats courts, EAN-8 et UPC-E. Pour en tester un, exportez-le depuis le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres), puis scannez la maquette finie et pas seulement le fichier du code-barres.

## À quoi s’attendre

- Un rapport contient au plus 16 codes différents, et 16 exemplaires de chacun.
- Un code coupé, couvert ou très flou peut ne pas être lu, même si un téléphone y arrive après plusieurs images.
- Le texte est une donnée venue d’un inconnu. N’ouvrez pas un lien, ne lancez pas une commande et ne construisez pas une requête avec lui sans le vérifier.
- Un code-barres EAN ou UPC ne contient ni date, ni prix, ni nom de produit. Il contient un numéro que vous cherchez dans votre base.

Un bug, ou un code qui devrait se lire ? [Ouvrez un ticket](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) avec l’image, si vous pouvez la partager. Pour un problème de sécurité, suivez la [politique de sécurité](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md) (en anglais).

## Quand votre programme dit non

Donnez la même image à un autre lecteur avant de changer votre code. Le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) et le [lecteur de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres) prennent le fichier tel quel ; l’[application scanner QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) et l’[application pour codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) lisent directement l’étiquette, sans connexion. Si aucun ne la lit, c’est l’image ou l’impression qui est en cause : refaites le code avec le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres).

[QR Code AI](https://qrcode-ai.com/fr-FR) propose deux guides Python à côté de celui-ci, [pour les QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et [pour les codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python).
