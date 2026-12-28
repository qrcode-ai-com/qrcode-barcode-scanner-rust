---
english: 743723921518
myst:
  html_meta:
    description: Lettore di codici a barre in Python per EAN-13, UPC-A, Code 128, GS1-128 e ITF-14. Mantieni gli zeri iniziali e ottieni il GTIN, il lotto e il numero di serie.
---

# Lettore di codici a barre in Python, da un’immagine

Per avere un lettore di codici a barre in Python basta la stessa chiamata, `scan()`. Qui legge una lattina con un EAN-13, il codice a barre dei prodotti in vendita nei negozi.

```{image} ../images/photo-drink.webp
:alt: Una lattina di aranciata rossa sdraiata su un tavolo rosso, tra fette d’arancia e cubetti di ghiaccio, con un codice a barre EAN-13 stampato sul lato
:class: photo
:width: 1200
:height: 800
```

Installa il lettore e scarica l’immagine:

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

## Ottenere il numero del prodotto

Un codice a barre EAN o UPC porta un GTIN, il numero che identifica un prodotto. È in `payload` e ha sempre 14 cifre:

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

I numeri con un prefisso compreso tra 20 e 29, come questo, li assegna un negozio ai propri articoli: in quel caso `payload` contiene `restricted_circulation`. Anche il codice a barre di un libro è un EAN-13: le sue 13 cifre iniziano con 978 o 979 e sono l’ISBN. Per le tue prove basta un libro di cui conosci l’ISBN.

## Mantenere gli zeri iniziali

```{image} images/barcode-light.webp
:alt: Una scatola di cereali con un codice a barre UPC-A, segnato dove è stato letto, accanto alle righe Python che mostrano il formato, le 12 cifre e il numero di prodotto a 14 cifre
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: Una scatola di cereali con un codice a barre UPC-A, segnato dove è stato letto, accanto alle righe Python che mostrano il formato, le 12 cifre e il numero di prodotto a 14 cifre
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

L’UPC-A, il codice a barre dei prodotti in Nord America, ha 12 cifre. La prima è spesso uno zero, come su questa carta regalo.

```{image} ../images/photo-gift-card.webp
:alt: Una carta regalo verde e crema per dieci caffè, con un codice a barre UPC-A, accanto a una tazza di caffè su un tavolo blu notte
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

La seconda riga mostra l’errore: `int()` perde lo zero, e il numero non corrisponde più al tuo catalogo. Salva le cifre come testo e confronta i prodotti con `gtin`, che ha 14 cifre in ogni formato. Per altre prove, scrivi un numero di prodotto nel [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode), in EAN-13 o, per il Nord America, in UPC-A.

## Leggere un’etichetta Code 128

Il Code 128 è comune sulle etichette di magazzino e di spedizione, e accetta le lettere. Sull’etichetta di questo pacco ce n’è uno accanto a un QR code.

```{image} images/parcel.webp
:alt: Una scatola di cartone su un piano color terracotta. Sull’etichetta ci sono un QR code marrone scuro e un largo codice a barre Code 128, tra bergamotti, olive e pasta corta
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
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

`formats` limita la lettura ai formati richiesti, quindi il QR code dell’etichetta resta fuori. Senza questa opzione si leggono tutti i formati.

I nomi sono quelli del rapporto. Una scrittura diversa viene rifiutata, e il messaggio elenca i nomi possibili:

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

Il nome giusto è `ean13`. `qr.capabilities()["symbologies"]` dà l’elenco completo.

## Ottenere il lotto e il numero di serie di una scatola

Un codice a barre GS1-128 è un Code 128 con più campi. Ogni campo inizia con un numero che dice che cosa segue: `01` per il prodotto, `10` per il lotto, `21` per il numero di serie. Il lettore li separa per te.

```{image} ../images/photo-carton.webp
:alt: Una scatola di cartone arancione con clementine su una tovaglia arancione. Sull’etichetta c’è un lungo codice a barre GS1-128 con il prodotto, il lotto e il numero di serie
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

`conformant` vale `True` quando ogni campo segue le regole GS1. Quando vale `False`, `issues` dice quale regola non è rispettata.

Un farmaco o un piccolo pezzo di ricambio porta spesso gli stessi campi in un codice quadrato, un Data Matrix: le righe qui sopra leggono anche quello. Una scatola a cui basta il numero di prodotto usa un ITF-14, che nel rapporto si chiama `itf`. Il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode) crea questi tre formati per le tue prove.

## Quando non si trova nessun codice a barre

- Tieni tutte le barre nell’immagine, con un margine bianco ai due lati. Un codice a barre a cui manca una barra spesso non si legge.
- Riempi la foto con il codice a barre. Le barre sottili hanno bisogno di pixel: avvicinati invece di usare lo zoom.
- Leggi la foto originale, non la sua anteprima ridotta.

La dimensione è una causa frequente. Il codice a barre della lattina, all’inizio di questa pagina, è largo 376 pixel. Ridotto a un terzo, non si trova più:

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

La barra più sottile della copia piccola è larga circa un pixel. Qui è bastato riportarla alla dimensione originale, perché la copia è nitida. Una foto sfocata ha perso le barre: rifalla più da vicino.

Non capisci da dove viene il problema? Apri il file nel [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre), oppure stampa un Code 128 di cui conosci il contenuto e leggi quello.

In magazzino un telefono chiarisce le cose prima di un file: l’[app per codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) controlla la cifra di controllo di un EAN o di un UPC, e l’[app per QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) legge i codici quadrati della stessa etichetta, senza connessione. Se ti serve un codice quadrato di prova, crealo con il [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code) e ricontrollalo nel [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code).

[QR Code AI](https://qrcode-ai.com/it-IT), che pubblica questo pacchetto, ha anche una [guida Python ai codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python) e una [guida Python ai QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python).
