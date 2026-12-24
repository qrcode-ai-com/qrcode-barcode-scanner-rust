---
english: fe4135b542fc
myst:
  html_meta:
    description: Lire un QR code dans une image avec Python, sans connexion. Récupérez le texte, le nom et le mot de passe d’un Wi-Fi, et les quatre coins du code en pixels.
---

# Lire un QR code dans une image avec Python

Pour lire un QR code en Python, passez les octets d’un fichier PNG, JPEG, WebP ou GIF à `scan()`. Voici pour essayer la carte Wi-Fi d’un café.

```{image} ../images/photo-wifi-card.webp
:alt: Une carte orange avec un QR code pour le Wi-Fi d’un café, posée au soleil à côté d’une fleur orange, d’une tasse de café et d’un croissant
:class: photo
:width: 1200
:height: 800
```

Installez le scanner et téléchargez la photo :

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/wifi-card.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("wifi-card.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

## Obtenir les champs, pas seulement le texte

`payload` contient le sens du texte. Pour un code Wi-Fi, ce sont le nom du réseau, le mot de passe et le type de sécurité :

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

Pour votre propre réseau, vous pouvez [créer un QR code Wi-Fi](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) comme celui-ci. Une carte de contact marche de la même façon.

```{image} ../images/photo-contact-card.webp
:alt: Un badge dans un porte-nom transparent sur un mur vert, avec le nom Nina Fiore et un QR code vert foncé
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o contact-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/contact-card.jpg
```

```python
with open("contact-card.jpg", "rb") as image:
    contact = qr.scan(image.read())["detections"][0]["payload"]

print(contact["kind"], "|", contact["name"], "|", contact["tel"], "|", contact["email"])
```

```text
me_card | Fiore,Nina | +33639980077 | None
```

Un champ absent du code vaut `None`, comme `email` ici. Les téléphones enregistrent aussi un format de contact plus long, la vCard : son type est `v_card`, et `payload["raw"]` contient la carte entière.

Les autres types sont `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` et `gs1_digital_link`. Un simple texte a le type `text`. Traitez comme du texte un type que vous ne connaissez pas.

## Trouver où est le code

```{image} images/corners-light.webp
:alt: Une affiche de concert dont le QR code est entouré, ses quatre coins numérotés dans le sens horaire depuis le coin en haut à gauche, à côté des coordonnées de chaque coin en pixels
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: Une affiche de concert dont le QR code est entouré, ses quatre coins numérotés dans le sens horaire depuis le coin en haut à gauche, à côté des coordonnées de chaque coin en pixels
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Chaque exemplaire imprimé d’un code est une entrée de `occurrences`, avec des points en pixels de l’image d’origine. Cette photo montre un badge et une boîte qui portent le même QR code, et un code-barres Code 128 sur la boîte.

```{image} ../images/photo-badge-and-box.webp
:alt: Un badge violet et une boîte de bienvenue orange sur une table lilas. Les deux portent le même QR code, et la boîte a aussi un code-barres Code 128
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o badge-and-box.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/badge-and-box.jpg
```

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrcode-ai.com/qr-code-scanner 2 quad
code128 482700 1 segment
```

Un QR code donne un `quad`, ses quatre coins dans le sens horaire. Un code-barres donne un `segment`, deux points sur la ligne qui a été lue.

## Lire seulement les QR codes

Nommez les formats que vous attendez. Les autres lecteurs ne tournent pas :

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
Un QR code peut contenir n’importe quel texte, y compris le lien d’un site dangereux. Le scanner n’ouvre jamais un lien. Montrez l’adresse à quelqu’un, ou vérifiez-la, avant que votre programme ne l’ouvre.
:::

## Quand un QR code n’est pas trouvé

Une image sans code donne une liste vide, pas une exception. Vérifiez-le avant de prendre la première entrée :

```python
def first_text(data):
    codes = qr.scan(data, formats=["qr_code"])["detections"]
    return codes[0]["content"]["text"] if codes else None

with open("wifi-card.jpg", "rb") as image:
    print(first_text(image.read()))
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

Si l’image montre bien un code, regardez trois choses. La marge vide autour du code doit être dans l’image. Le code doit être net à la taille que vous envoyez. Et le scan doit être allé au bout : quand `report["trace"]["budget_exhausted"]` vaut `True`, recommencez avec `budget_ms=0`. Le guide montre chaque cause en photo, dans [pourquoi un QR code ou un code-barres ne se scanne pas](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) (en anglais).

## Fabriquer un code d’essai

Avec le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code), créez un code pour une adresse que vous connaissez, un numéro de téléphone, un fichier ou un rendez-vous, puis comparez le texte saisi et le texte lu. Le [lecteur QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) vous donne une seconde lecture du même fichier.

Un code déjà imprimé se lit avec un téléphone : l’[application pour lire un QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) montre l’adresse entière avant d’ouvrir quoi que ce soit, et l’[application pour scanner un code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) lit le numéro du produit à côté. Pour ce numéro, il y a aussi le [scanner de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres), et vous pouvez [créer un code-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) pour vos essais.

Ces outils viennent de [QR Code AI](https://qrcode-ai.com/fr-FR). Son [guide Python pour lire des QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et son [guide Python pour lire des codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python) expliquent autrement le premier scan.
