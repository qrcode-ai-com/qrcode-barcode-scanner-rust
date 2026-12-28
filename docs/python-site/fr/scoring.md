---
english: e3160594f6a0
myst:
  html_meta:
    description: Vérifier qu’un QR code se scanne bien, en Python. Une note de 0 à 100 pour le flou, le contraste, l’inclinaison, la rotation, la taille et la lumière, avant et après.
---

# Vérifier qu’un QR code se scanne bien, en Python

Un QR code peut se scanner sur votre écran et échouer sur une affiche. Calculée en Python, une note de 0 à 100 dit quelle marge il lui reste. Le scanner dégrade l’image de six façons et regarde jusqu’où le code se lit encore.

Voici la même affiche deux fois : une impression neuve, et une copie pâlie par le soleil.

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o poster-clear.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-clear.jpg
curl -fsSL -o poster-faded.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-faded.jpg
```

```python
import qrcode_barcode_scanner as qr

for name in ("poster-clear.jpg", "poster-faded.jpg"):
    with open(name, "rb") as image:
        report = qr.scan(image.read(), budget_ms=0)
    text = report["detections"][0]["content"]["text"]
    print(name, text, report["score"]["value"], report["score"]["grade"])
```

```text
poster-clear.jpg https://qrcode-ai.com 92 excellent
poster-faded.jpg https://qrcode-ai.com 55 fair
```

```{image} images/score-light.webp
:alt: La même affiche sur un mur violet, deux fois. L’impression neuve obtient 92, avec quatre barres pleines sur six. La copie pâlie obtient 55 : sa barre de contraste est vide, et seule la rotation est pleine
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: La même affiche sur un mur violet, deux fois. L’impression neuve obtient 92, avec quatre barres pleines sur six. La copie pâlie obtient 55 : sa barre de contraste est vide, et seule la rotation est pleine
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Aujourd’hui, les deux se lisent. La copie pâlie a moins de marge, et `axes` montre où elle la perd :

```python
for axis in report["score"]["axes"]:
    print(axis["axis"], axis["passed"], "of", axis["total"])
```

```text
resolution 3 of 5
blur 3 of 5
contrast 0 of 5
perspective 3 of 5
rotation 5 of 5
lighting 3 of 5
```

Dans l’ordre : taille, flou, contraste, perspective, rotation et lumière.

## Ce que disent les nombres

| Note | Mention |
| --- | --- |
| 80 à 100 | `excellent` |
| 70 à 79 | `good` (bon) |
| 60 à 69 | `acceptable` |
| 40 à 59 | `fair` (moyen) |
| 0 à 39 | `poor` (faible) |

- La note juge seulement la première détection. Quand une image contient un QR code, c’est lui.
- `budget_ms=0` donne au scan tout le temps qu’il lui faut : la même image donne donc la même note.
- `None` veut dire que le code n’a pas été jugé. Ce n’est pas un zéro. Aucun code n’a été trouvé, le profil `frame` a servi, ou le temps a manqué.
- La note est une estimation logicielle. Elle ne remplace ni un vérificateur matériel, ni un certificat ISO/IEC 15415.

## Améliorer un code fragile

`hints` donne la liste de ce qui aiderait :

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

Ce conseil demande une encre plus foncée ou un papier plus clair. Une impression plus grande ajoute aussi de la marge. Un code fragile peut n’avoir aucun conseil : le scanner n’a alors trouvé aucune cause dans l’image, et souvent le code est petit dans une grande image. Après un changement, scannez la nouvelle image et comparez les deux notes. La note compte surtout pour un code qui n’est pas fait de simples carrés noirs. Un logo cache une partie du code, et une image derrière lui baisse le contraste : notez chaque version avant de l’imprimer. Vous pouvez refaire le code dans le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code), puis tester une copie imprimée avec l’[application scanner QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app).

## Confirmer sur le papier

Une note se mesure sur une image. Avant un grand tirage, imprimez un exemplaire et lisez-le avec un téléphone, à la distance où se tiendront vos lecteurs : l’[application QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) pour un QR code, l’[application code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) pour le code-barres de la même étiquette. Le [lecteur QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) et le [scanner de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres) lisent le fichier exporté sans Python.

Si la note reste basse, repartez d’un code propre : le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) et le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) de [QR Code AI](https://qrcode-ai.com/fr-FR) gardent la marge vide pour vous. Les guides des [QR codes en Python](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et des [codes-barres en Python](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python) reviennent sur le premier scan.
