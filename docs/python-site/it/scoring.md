---
english: e3160594f6a0
myst:
  html_meta:
    description: Controllare se un QR code si legge bene, con Python. Un voto da 0 a 100 per sfocatura, contrasto, prospettiva, rotazione, dimensione e luce, prima e dopo.
---

# Controllare con Python se un QR code si legge bene

Un QR code può leggersi sul tuo schermo e non leggersi più su un manifesto. Con Python puoi controllare quanto margine gli resta, con un voto da 0 a 100. Il lettore peggiora l’immagine in sei modi e guarda fino a che punto il codice si legge ancora.

Ecco lo stesso manifesto due volte: una stampa nuova e una copia sbiadita dal sole.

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
:alt: Lo stesso manifesto due volte su una parete viola. La stampa nuova prende 92, con quattro barre piene su sei. Quella sbiadita prende 55: la barra del contrasto è vuota, e solo quella della rotazione è piena
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: Lo stesso manifesto due volte su una parete viola. La stampa nuova prende 92, con quattro barre piene su sei. Quella sbiadita prende 55: la barra del contrasto è vuota, e solo quella della rotazione è piena
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Oggi si leggono tutti e due. La copia sbiadita ha meno margine, e `axes` mostra dove lo perde:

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

Nell’ordine: dimensione, sfocatura, contrasto, prospettiva, rotazione e luce.

## Che cosa dicono i numeri

| Voto | Giudizio |
| --- | --- |
| da 80 a 100 | `excellent` (ottimo) |
| da 70 a 79 | `good` (buono) |
| da 60 a 69 | `acceptable` (sufficiente) |
| da 40 a 59 | `fair` (mediocre) |
| da 0 a 39 | `poor` (scarso) |

- Il voto valuta solo il primo codice trovato. Se nell’immagine c’è un QR code, è quello.
- `budget_ms=0` dà alla lettura tutto il tempo che le serve, quindi la stessa immagine prende sempre lo stesso voto.
- `None` vuol dire che il codice non è stato valutato. Non è uno zero. Non è stato trovato nessun codice, è stato usato il profilo `frame`, oppure è mancato il tempo.
- Il voto è una stima fatta dal software. Non sostituisce un verificatore hardware né un certificato ISO/IEC 15415.

## Migliorare un codice debole

`hints` elenca che cosa aiuterebbe:

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

Questo consiglio chiede un inchiostro più scuro o una carta più chiara. Anche una stampa più grande dà margine. Un codice debole può non avere consigli: il lettore non ha trovato allora una causa nell’immagine, e spesso il codice è piccolo in un’immagine grande. Dopo una modifica, leggi la nuova immagine e confronta i due voti. Il voto serve soprattutto quando il codice non è fatto solo di quadrati neri. Un logo copre una parte del codice, e un’immagine dietro abbassa il contrasto: valuta ogni versione prima di stamparla. Puoi rifare il codice nel [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code), poi provare una copia stampata con l’[app lettore QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app).

## Confermarlo sulla carta

Il voto si misura su un’immagine. Prima di una grande tiratura, stampa una copia e leggila con un telefono, dalla distanza a cui staranno i tuoi lettori: l’[app per QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) per un QR code, l’[app per codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) per il codice a barre della stessa etichetta. Il [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) e il [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre) leggono il file esportato senza Python.

Se il voto resta basso, riparti da un codice pulito: il [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code) e il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode) di [QR Code AI](https://qrcode-ai.com/it-IT) lasciano da soli il margine vuoto. Le guide ai [QR code in Python](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e ai [codici a barre in Python](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python) riportano alla prima lettura.
