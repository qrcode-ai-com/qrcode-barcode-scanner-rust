---
english: fe4135b542fc
myst:
  html_meta:
    description: Scansiona un QR code con Python da un’immagine, senza connessione. Ottieni il testo, il nome e la password di un Wi-Fi e i quattro angoli del codice in pixel.
---

# Scansiona un QR code con Python, da un’immagine

Per scansionare un QR code con Python, passa i byte di un file PNG, JPEG, WebP o GIF a `scan()`. Per provare, ecco il cartoncino con il Wi-Fi di un bar.

```{image} ../images/photo-wifi-card.webp
:alt: Un cartoncino arancione con un QR code per il Wi-Fi di un bar, al sole accanto a un fiore arancione, una tazza di caffè e un cornetto
:class: photo
:width: 1200
:height: 800
```

Installa il lettore e scarica la foto:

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

## Ottenere i campi, non solo il testo

`payload` contiene il significato del testo. Per un codice Wi-Fi sono il nome della rete, la password e il tipo di sicurezza:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

Per la tua rete puoi [creare un QR code Wi-Fi](https://qrcode-ai.com/it-IT/crea-qr-code) come questo. Un biglietto con un contatto funziona allo stesso modo.

```{image} ../images/photo-contact-card.webp
:alt: Un badge in una custodia trasparente su una parete verde, con il nome Nina Fiore e un QR code verde scuro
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

Un campo che manca nel codice vale `None`, come `email` qui. I telefoni salvano anche un formato di contatto più lungo, la vCard: il suo tipo è `v_card`, e `payload["raw"]` contiene la scheda intera.

Gli altri tipi sono `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` e `gs1_digital_link`. Un testo semplice ha il tipo `text`. Tratta come testo un tipo che non conosci.

## Trovare dove si trova il codice

```{image} images/corners-light.webp
:alt: La locandina di un concerto con il QR code contornato e i quattro angoli numerati in senso orario a partire da quello in alto a sinistra, accanto alle coordinate di ogni angolo in pixel
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: La locandina di un concerto con il QR code contornato e i quattro angoli numerati in senso orario a partire da quello in alto a sinistra, accanto alle coordinate di ogni angolo in pixel
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Ogni copia stampata di un codice è una voce di `occurrences`, con i punti in pixel dell’immagine originale. La prossima foto mostra un badge e una scatola con lo stesso QR code, e un codice a barre Code 128 sulla scatola.

```{image} ../images/photo-badge-and-box.webp
:alt: Un badge viola e una scatola di benvenuto arancione su un tavolo lilla. Tutti e due portano lo stesso QR code, e la scatola ha anche un codice a barre Code 128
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

Un QR code dà un `quad`, i suoi quattro angoli in senso orario. Un codice a barre dà un `segment`, due punti sulla linea che è stata letta.

## Leggere solo i QR code

Indica i formati che ti aspetti. Gli altri lettori non partono:

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
Un QR code può contenere qualsiasi testo, anche il link di un sito pericoloso. Il lettore non apre mai un link. Mostra l’indirizzo a una persona, o controllalo, prima che il tuo programma lo apra.
:::

## Quando non si trova nessun QR code

Un’immagine senza codici dà una lista vuota, non un’eccezione. Controllalo prima di prendere la prima voce:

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

Se nell’immagine il codice c’è davvero, controlla tre cose. Il margine vuoto intorno al codice deve essere nell’immagine. Il codice deve essere nitido alla dimensione a cui lo invii. E la lettura deve essere arrivata in fondo: quando `report["trace"]["budget_exhausted"]` vale `True`, leggi di nuovo con `budget_ms=0`. La guida mostra ogni causa con le foto, in [perché un QR code o un codice a barre non si legge](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) (in inglese).

## Preparare un codice di prova

Con il [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code) crea un codice per un indirizzo che conosci, un numero di telefono, un file o un appuntamento, poi confronta il testo scritto con quello letto. Il [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) ti dà una seconda lettura dello stesso file.

Un codice già stampato si legge con il telefono: l’[app per scansionare un QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) mostra l’indirizzo intero prima di aprire qualsiasi cosa, e l’[app per scansionare un codice a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) legge il numero del prodotto accanto. Per quel numero c’è anche il [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre), e per le tue prove puoi [creare un codice a barre](https://qrcode-ai.com/it-IT/generatore-barcode).

Questi strumenti sono di [QR Code AI](https://qrcode-ai.com/it-IT). La sua [guida Python per leggere i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e la sua [guida Python per leggere i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python) spiegano la prima lettura in un altro modo.
