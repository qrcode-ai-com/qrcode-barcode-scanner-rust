---
english: 3044cfa6febf
myst:
  html_meta:
    description: Limiti ed errori del lettore QR code e di codici a barre per Python. Tempo limite, dimensioni delle immagini, dati rifiutati, file sconosciuti e ciò che non si legge.
---

# Limiti ed errori del lettore QR code per Python

## Non trovare codici non è un errore

Con un’immagine vuota, questo lettore QR code per Python restituisce una lista vuota, senza eccezioni. Questo esempio ne disegna una con [Pillow](https://pypi.org/project/pillow/):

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

## Un dato non valido solleva ValueError

Il messaggio finisce con un codice stabile, che puoi controllare:

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Codice | Quando |
| --- | --- |
| `QRS-001` | i byte non sono un’immagine leggibile |
| `QRS-002` | l’immagine è più larga o più alta di `max_dimension` |
| `QRS-003` | l’immagine ha più pixel di `max_pixels` |
| `QRS-006` | un’opzione ha un valore che il lettore non conosce |

## Mettere limiti ai file che ricevi

Se non indichi altro, un’immagine può avere 10.000 pixel per lato e 64 milioni di pixel in tutto. Abbassa entrambi i limiti quando a mandarti i file sono sconosciuti. La dimensione viene controllata prima di leggere i pixel.

```{image} images/parcel.webp
:alt: Una scatola di cartone su un piano color terracotta. Sull’etichetta ci sono un QR code marrone scuro e un largo codice a barre Code 128, tra bergamotti, olive e pasta corta
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Il lato lungo di questa immagine è di 1500 pixel, più del limite del prossimo esempio:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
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

## Il tempo limite

Una lettura `full` si ferma dopo 4000 ms, `fast` dopo 800 ms e `frame` dopo 80 ms. Passa `budget_ms` per scegliere un’altra durata, o `0` per non metterne nessuna. Il tempo parte dopo la decodifica del file. Quando è finito, `report["trace"]["budget_exhausted"]` vale `True` e il rapporto contiene ciò che è stato trovato fino a quel momento.

## Lasciare un margine bianco intorno a un codice a barre

```{image} images/margin-light.webp
:alt: Il codice a barre EAN-13 di una lattina, due volte. Senza la prima e l’ultima barra, non si trova nulla. Con un margine bianco su ogni lato, il lettore restituisce 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: Il codice a barre EAN-13 di una lattina, due volte. Senza la prima e l’ultima barra, non si trova nulla. Con un margine bianco su ogni lato, il lettore restituisce 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Un codice a barre EAN-13 o UPC-A si legge in un’immagine tagliata a filo delle barre: il lettore aggiunge da sé il margine bianco che manca. Il margine serve ancora quando:

- un EAN-8 o un UPC-E è tagliato su entrambi i lati;
- l’immagine contiene anche un codice di un altro tipo, per esempio un QR code;
- il taglio entra nelle barre.

Lascia su ogni lato circa 4 volte la larghezza della barra più sottile, e 7 volte per l’UPC-E. Se le tue immagini arrivano ritagliate troppo strette, aggiungi tu il margine. Qui l’immagine di esempio di una lattina è tagliata a filo delle barre, poi senza la prima e l’ultima, poi ancora così, ma con un margine:

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # tagliato alla prima e all’ultima barra
short = can.crop((820, 480, 1200, 612))  # senza la prima e l’ultima barra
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

Il margine si perde facilmente su una confezione piccola, proprio dove si usano i due formati corti, EAN-8 e UPC-E. Per provarne uno, esportalo dal [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode) e leggi la grafica finita, non solo il file del codice.

## Che cosa aspettarti

- Un rapporto contiene al massimo 16 codici diversi, e 16 copie di ognuno.
- Un codice tagliato, coperto o molto sfocato può non essere letto, anche se un telefono ci riesce dopo più immagini.
- Il testo è un dato che arriva da uno sconosciuto. Non aprire un link, non eseguire un comando e non costruire una query con quel testo senza controllarlo.
- Un codice a barre EAN o UPC non contiene date, prezzi o nomi di prodotto. Contiene un numero che cerchi nel tuo archivio.

Hai trovato un errore, o un codice che dovrebbe leggersi? [Apri una segnalazione](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) con l’immagine, se puoi condividerla. Per un problema di sicurezza, segui la [politica di sicurezza](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md) (in inglese).

## Quando il tuo programma non legge il codice

Dai la stessa immagine a un altro lettore prima di cambiare il tuo codice. Il [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) e il [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre) prendono il file così com’è; l’[app lettore QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app lettore di codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) leggono direttamente l’etichetta, senza connessione. Se nessuno la legge, il problema è nell’immagine o nella stampa: rifai il codice con il [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code) o il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode).

[QR Code AI](https://qrcode-ai.com/it-IT) ha due guide Python oltre a questa documentazione, [per i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e [per i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python).
