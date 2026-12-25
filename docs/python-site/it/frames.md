---
english: 737bd767a68f
myst:
  html_meta:
    description: Leggi un’immagine di Pillow, un array NumPy o il fotogramma di una fotocamera in Python. QR code e codici a barre si leggono dai pixel RGBA, senza file temporanei.
---

# Leggere un’immagine di Pillow o di una fotocamera in Python

Per leggere in Python i QR code di un’immagine già in memoria, passa i suoi pixel a `scan_frame()`. La funzione prende byte RGBA, una larghezza e un’altezza, e restituisce lo stesso rapporto di `scan()`. Questo esempio apre l’immagine di esempio di un pacco con [Pillow](https://pypi.org/project/pillow/).

```{image} images/parcel.webp
:alt: Una scatola di cartone su un piano color terracotta. Sull’etichetta ci sono un QR code marrone scuro e un largo codice a barre Code 128, tra bergamotti, olive e pasta corta
:class: photo
:width: 1280
:height: 854
```

Installa i due pacchetti e scarica l’immagine:

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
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
qr_code https://qrcode-ai.com/it-IT
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: Una carta d’imbarco inquadrata da una fotocamera, con il codice Aztec contornato, accanto alla chiamata che passa i pixel, la larghezza e l’altezza, e al testo ottenuto
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: Una carta d’imbarco inquadrata da una fotocamera, con il codice Aztec contornato, accanto alla chiamata che passa i pixel, la larghezza e l’altezza, e al testo ottenuto
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Passare quattro byte per pixel

Servono esattamente `width * height * 4` byte: rosso, verde, blu e alfa. Un’immagine con tre byte per pixel viene rifiutata, e il messaggio dà le due lunghezze:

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

Con Pillow basta `convert("RGBA")`. Un’immagine di OpenCV è un array NumPy in ordine BGR: usa `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)`, poi passa `frame.tobytes()`, con `frame.shape[1]` come larghezza e `frame.shape[0]` come altezza.

## Leggere un flusso video senza ripetizioni

Una fotocamera mostra la stessa etichetta in molte immagini. Ricorda che cosa hai già letto, per formato e per byte, e agisci una volta sola:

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
new: https://qrcode-ai.com/it-IT
new: STOCK-4827
None
```

La terza immagine non mostra nulla. Il voto vale `None` perché il profilo `frame`, quello predefinito di `scan_frame()`, legge un codice senza valutarlo. Svuota `seen` quando arriva l’articolo successivo.

Per risparmiare tempo, indica i formati che ti aspetti con `formats=["qr_code"]`, o passa solo la parte dell’immagine in cui si trova l’etichetta, con `frame.crop((left, top, right, bottom))`.

## Scegliere un profilo

| Profilo | Per che cosa | Tempo limite |
| --- | --- | --- |
| `full` (predefinito per `scan`) | un’immagine, con il voto completo | 4000 ms |
| `fast` | un file caricato, quando il tempo conta | 800 ms |
| `frame` (predefinito per `scan_frame`) | un’immagine della fotocamera tra molte, senza voto | 80 ms |

`budget_ms` sostituisce il tempo del profilo, e `budget_ms=0` toglie il limite, come negli esempi di questa pagina. In un ciclo in tempo reale tieni gli 80 ms del profilo `frame`: un codice mancato in un’immagine può essere letto nella successiva.

Il pacchetto non apre la fotocamera: le immagini le fornisce il tuo programma. Per vedere come si comporta una lettura dal vivo prima di scrivere la tua, apri la fotocamera del computer nel [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o nel [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre).

Un lettore con fotocamera già finito ti aiuta a regolare il tuo. Su un telefono, l’[app che scansiona i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app che scansiona i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) mettono un segno su ogni codice visibile, fino a 16 alla volta.

Per riprendere un codice di cui conosci il testo, [crea un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) o [crea un codice a barre](https://qrcode-ai.com/it-IT/generatore-barcode). [QR Code AI](https://qrcode-ai.com/it-IT) spiega il pacchetto anche in due brevi guide, [i QR code in Python](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e [i codici a barre in Python](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python).
