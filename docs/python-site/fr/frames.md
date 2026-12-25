---
english: 737bd767a68f
myst:
  html_meta:
    description: Scanner une image Pillow, un tableau NumPy ou l’image d’une caméra en Python. Les QR codes et les codes-barres se lisent dans les pixels RGBA, sans fichier temporaire.
---

# Scanner une image Pillow ou une caméra en Python

Pour scanner en Python une image déjà en mémoire, passez ses pixels à `scan_frame()`. La fonction prend des octets RGBA, une largeur et une hauteur, et renvoie le même rapport que `scan()`. Cet exemple ouvre l’image d’exemple d’un colis avec [Pillow](https://pypi.org/project/pillow/).

```{image} images/parcel.webp
:alt: Un colis vert sur une table en bois vert. Son étiquette porte un QR code vert foncé et un large code-barres Code 128, au milieu de poires, de noix et d’un sécateur rouge
:class: photo
:width: 1280
:height: 854
```

Installez les deux paquets et téléchargez l’image :

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("parcel.jpg").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrcode-ai.com/fr-FR
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: Une carte d’embarquement vue dans le cadre d’une caméra, son code Aztec entouré, à côté de l’appel qui passe les pixels, la largeur et la hauteur, et du texte obtenu
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: Une carte d’embarquement vue dans le cadre d’une caméra, son code Aztec entouré, à côté de l’appel qui passe les pixels, la largeur et la hauteur, et du texte obtenu
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Donner quatre octets par pixel

Il faut exactement `width * height * 4` octets : rouge, vert, bleu et alpha. Une image à trois octets par pixel est refusée, et le message donne les deux longueurs :

```python
rgb = frame.convert("RGB")
try:
    qr.scan_frame(rgb.tobytes(), rgb.width, rgb.height)
except ValueError as error:
    print(error)
```

```text
buffer length 4500000 does not match expected 6000000 [QRS-004]
```

Avec Pillow, `convert("RGBA")` règle le problème. Une image OpenCV est un tableau NumPy dans l’ordre BGR : utilisez `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)`, puis passez `frame.tobytes()`, avec `frame.shape[1]` pour la largeur et `frame.shape[0]` pour la hauteur.

## Lire un flux sans répéter

Une caméra montre la même étiquette sur de nombreuses images. Retenez ce que vous avez déjà lu, par format et par octets, et n’agissez qu’une fois :

```python
empty = Image.new("RGBA", frame.size, "white")
seen = set()

for picture in (empty, frame, frame):
    report = qr.scan_frame(picture.tobytes(), picture.width, picture.height, budget_ms=0)
    for code in report["detections"]:
        key = (code["symbology"], code["content"]["raw"])
        if key not in seen:
            seen.add(key)
            print("new:", code["content"]["text"])

print(report["score"])
```

```text
new: https://qrcode-ai.com/fr-FR
new: STOCK-4827
None
```

La troisième image n’affiche rien. La note vaut `None` parce que le profil `frame`, celui de `scan_frame()` par défaut, lit un code sans le juger. Videz `seen` quand l’objet suivant arrive.

Pour gagner du temps, nommez les formats attendus avec `formats=["qr_code"]`, ou passez seulement la partie de l’image où se trouve l’étiquette, avec `frame.crop((left, top, right, bottom))`.

## Choisir un profil

| Profil | Pour quoi | Temps accordé |
| --- | --- | --- |
| `full` (par défaut pour `scan`) | une image, avec la note complète | 4000 ms |
| `fast` | un fichier envoyé, quand le temps compte | 800 ms |
| `frame` (par défaut pour `scan_frame`) | une image de caméra parmi d’autres, sans note | 80 ms |

`budget_ms` remplace le temps du profil, et `budget_ms=0` enlève la limite, comme dans les exemples de cette page. Dans une boucle en direct, gardez les 80 ms du profil `frame` : un code manqué sur une image peut être lu sur la suivante.

Le paquet n’ouvre pas de caméra : c’est votre programme qui fournit les images. Pour voir comment se comporte un scan en direct avant d’écrire le vôtre, ouvrez la caméra de votre ordinateur dans le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou dans le [scanner de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres).

Un scanner caméra prêt à l’emploi aide à régler le vôtre. Sur un téléphone, l’[application de scan QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) et l’[application de scan de codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) posent une étiquette sur chaque code visible, jusqu’à 16 à la fois.

Pour filmer un code dont vous connaissez le texte, [créez un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou [créez un code-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres). [QR Code AI](https://qrcode-ai.com/fr-FR) explique aussi le paquet dans deux guides courts, [les QR codes en Python](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et [les codes-barres en Python](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python).
