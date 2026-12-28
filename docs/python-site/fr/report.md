---
english: 43c05ff3f9a0
myst:
  html_meta:
    description: Tous les champs du rapport de scan en Python. Codes trouvés, texte exact et octets, sens du texte, position, note, conseils, étapes et versions, avec de vraies valeurs.
---

# Rapport de scan d’un QR code ou d’un code-barres en Python

En Python, chaque scan de QR code ou de code-barres renvoie un simple `dict` à cinq clés, avec `scan()` comme avec `scan_frame()`. Cette page lit celui d’un colis, dont l’étiquette porte un QR code et un code-barres Code 128.

```{image} images/parcel.webp
:alt: Un colis vert sur une table en bois vert. Son étiquette porte un QR code vert foncé et un large code-barres Code 128, au milieu de poires, de noix et d’un sécateur rouge
:class: photo
:width: 1280
:height: 854
```

Installez le scanner et téléchargez l’image :

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), budget_ms=0)

print(sorted(report))
```

```text
['detections', 'hints', 'score', 'trace', 'versions']
```

| Clé | Ce qu’elle contient |
| --- | --- |
| `detections` | une entrée par contenu différent, 16 au plus. Vide quand aucun code n’est trouvé |
| `score` | la note du premier code, ou `None` quand il n’a pas été jugé. Voir [la note de lisibilité](scoring.md) |
| `hints` | ce qu’il faut changer pour améliorer la note |
| `trace` | les étapes du scan, leur durée, et si la limite de temps l’a arrêté |
| `versions` | la version du scanner et celle du format du rapport |

## Une détection

```{image} images/report-light.webp
:alt: Un colis vert, son QR code numéroté 1 et son code-barres numéroté 2, à côté de l’entrée de chacun dans le rapport : format, texte, type et géométrie
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: Un colis vert, son QR code numéroté 1 et son code-barres numéroté 2, à côté de l’entrée de chacun dans le rapport : format, texte, type et géométrie
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

```python
code = report["detections"][1]
print(code["symbology"])
print(code["content"])
print(code["payload"])
```

```text
code128
{'charset': 'utf8', 'raw': 'U1RPQ0stNDgyNw==', 'symbology_identifier': ']C0', 'text': 'STOCK-4827'}
{'kind': 'text'}
```

| Champ | Ce qu’il contient |
| --- | --- |
| `symbology` | le format du code, comme `qr_code` ou `ean13` |
| `content.text` | le texte du code |
| `content.raw` | les octets derrière le texte, en base64. Utilisez-les quand `charset` vaut `unknown` |
| `payload` | le sens du texte : son type, `kind`, et des champs comme `url`, `ssid` ou `gtin` |
| `occurrences` | la place de chaque exemplaire imprimé, en pixels de l’image d’origine, et dans une image en couleur son `red_ratio` : la lumière rouge de sa partie sombre rapportée à celle de sa partie claire, `0.0` pour du noir sur blanc ; et pour un QR code, ce que l’image montre à cet endroit (`surface`) : clair sur fond sombre ou non, ses deux tons, et la part de sa marge qui est libre de chaque côté |
| `meta` | pour un QR code, sa version, son niveau de correction d’erreurs et son masque |

Pour retrouver les octets d’origine, décodez `raw` :

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## Le sens du texte

`payload["kind"]` dit quels champs attendre :

| Type | Champs |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, la carte ou le rendez-vous en entier |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | aucun : utilisez `content["text"]` |

Un champ appartient à un type. Demander son numéro de produit à une étiquette de stock échoue, car cette étiquette est un simple texte :

```python
try:
    print(code["payload"]["gtin"])
except KeyError as error:
    print("no field", error)

print(code["payload"].get("gtin"))
```

```text
no field 'gtin'
None
```

Utilisez `.get()`, ou regardez d’abord le type. Traitez comme du texte un type que vous ne connaissez pas : une nouvelle version peut en ajouter.

Pour essayer une branche de votre programme, [créez un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) de ce type. Un SMS préparé donne `sms`, un numéro de téléphone `tel`, un e-mail prêt à envoyer `email` et un lieu sur une carte `geo`. C’est vrai quand le code contient la donnée elle-même. Un code qui passe par un lien court, pour que sa destination puisse changer après l’impression, donne `url`.

## Enregistrer le rapport

Le rapport n’est fait que de dictionnaires, de listes, de textes et de nombres : `json` l’écrit tel quel.

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 397.0, "y": 658.5}, {"x": 864.5, "y": 658.5}], "reader": "rxing"}
```

Les points sont en pixels de l’image scannée. Un code-barres en a deux, les bouts de la ligne qui a été lue ; un QR code ou un Data Matrix a ses quatre coins.

## Le scan est-il allé au bout ?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 7, 'scanner': '0.16.0', 'score_contract': 6}
```

Quand `budget_exhausted` vaut `True`, le temps a manqué. Une liste vide veut alors dire « pas terminé », et non « aucun code ».

Les nouvelles versions ajoutent des champs et n’en retirent jamais. Ignorez les clés et les formats que vous ne connaissez pas. La [référence du rapport](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) et le [schéma JSON](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) donnent tous les détails (en anglais).

## Voir le même code ailleurs

Le rapport est fait pour votre programme. Pour montrer à quelqu’un ce que contient un code, ouvrez l’image dans le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou le [lecteur de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres), ou lisez l’étiquette avec l’[application QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) ou l’[application code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app). Un texte saisi dans le [générateur de QR codes](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) doit revenir inchangé dans `content["text"]` : c’est un bon premier test pour votre programme.

[QR Code AI](https://qrcode-ai.com/fr-FR) publie ce paquet. Ses guides partent de l’installation, [pour scanner des QR codes en Python](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et [pour scanner des codes-barres en Python](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python).
