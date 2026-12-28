---
english: 43c05ff3f9a0
myst:
  html_meta:
    description: Tutti i campi del rapporto di lettura in Python. Codici trovati, testo esatto e byte, significato, posizione, voto, consigli, passaggi e versioni, con valori reali.
---

# Rapporto del lettore QR code e di codici a barre in Python

In Python, ogni lettura di un QR code o di un codice a barre restituisce un semplice `dict` con cinque chiavi, con `scan()` come con `scan_frame()`. Questa pagina esamina il rapporto di un pacco, con un QR code e un codice a barre Code 128 sull’etichetta.

```{image} images/parcel.webp
:alt: Una scatola di cartone su un piano color terracotta. Sull’etichetta ci sono un QR code marrone scuro e un largo codice a barre Code 128, tra bergamotti, olive e pasta corta
:class: photo
:width: 1280
:height: 854
```

Installa il lettore e scarica l’immagine:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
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

| Chiave | Che cosa contiene |
| --- | --- |
| `detections` | una voce per ogni contenuto diverso, 16 al massimo. Vuota quando non si trova nessun codice |
| `score` | il voto del primo codice, o `None` quando non è stato valutato. Vedi [il voto di leggibilità](scoring.md) |
| `hints` | che cosa cambiare per migliorare il voto |
| `trace` | i passaggi della lettura, la loro durata e se il tempo limite l’ha fermata |
| `versions` | la versione del lettore e quella del formato del rapporto |

## Un codice trovato

```{image} images/report-light.webp
:alt: Un pacco di cartone con il QR code numerato 1 e il codice a barre numerato 2, accanto alla voce di ognuno nel rapporto: formato, testo, tipo e geometria
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: Un pacco di cartone con il QR code numerato 1 e il codice a barre numerato 2, accanto alla voce di ognuno nel rapporto: formato, testo, tipo e geometria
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

| Campo | Che cosa contiene |
| --- | --- |
| `symbology` | il formato del codice, come `qr_code` o `ean13` |
| `content.text` | il testo del codice |
| `content.raw` | i byte dietro il testo, in base64. Usali quando `charset` vale `unknown` |
| `payload` | il significato del testo: il suo tipo, `kind`, e campi come `url`, `ssid` o `gtin` |
| `occurrences` | dove si trova ogni copia stampata, in pixel dell’immagine originale, e in un’immagine a colori il suo `red_ratio`: la luce rossa della parte scura divisa per quella della parte chiara, `0.0` per il nero su bianco; e per un codice QR, ciò che l’immagine mostra in quel punto (`surface`): chiaro su scuro o no, i suoi due toni e quanta parte della zona di quiete è libera su ogni lato |
| `meta` | per un QR code, la versione, il livello di correzione degli errori e la maschera |

Per ritrovare i byte originali, decodifica `raw`:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## Il significato del testo

`payload["kind"]` dice quali campi aspettarsi:

| Tipo | Campi |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, la scheda o l’appuntamento per intero |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | nessuno: usa `content["text"]` |

Ogni campo appartiene a un tipo. Chiedere il numero di prodotto a un’etichetta di magazzino non riesce, perché quell’etichetta è un testo semplice:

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

Usa `.get()`, o guarda prima il tipo. Tratta come testo un tipo che non conosci: una nuova versione può aggiungerne altri.

Per provare un ramo del tuo programma, [crea un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) di quel tipo. Un SMS già pronto dà `sms`, un numero di telefono `tel`, un’email pronta da inviare `email` e un luogo sulla mappa `geo`. Questo vale quando il codice contiene i dati stessi. Un codice che passa da un link breve, così che la destinazione possa cambiare dopo la stampa, dà `url`.

## Salvare il rapporto

Il rapporto è fatto solo di dizionari, liste, testi e numeri: `json` lo scrive così com’è.

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 341.0, "y": 648.5}, {"x": 826.0, "y": 648.5}], "reader": "rxing"}
```

I punti sono in pixel dell’immagine letta. Un codice a barre ne ha due, le estremità della linea che è stata letta; un QR code o un Data Matrix ha i suoi quattro angoli.

## La lettura è arrivata in fondo?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 7, 'scanner': '0.16.0', 'score_contract': 6}
```

Quando `budget_exhausted` vale `True`, è mancato il tempo. Una lista vuota allora vuol dire «non finito», e non «nessun codice».

Le nuove versioni aggiungono campi e non ne tolgono mai. Ignora le chiavi e i formati che non conosci. Il [riferimento del rapporto](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) e lo [schema JSON](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) danno tutti i dettagli (in inglese).

## Vedere lo stesso codice altrove

Il rapporto è fatto per il tuo programma. Per mostrare a qualcuno che cosa contiene un codice, apri l’immagine nel [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o nel [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre), oppure leggi l’etichetta con l’[app per QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) o l’[app per codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app). Un testo scritto nel [generatore di QR code](https://qrcode-ai.com/it-IT/crea-qr-code) o nel [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode) deve tornare identico in `content["text"]`: è un buon primo test per il tuo programma.

[QR Code AI](https://qrcode-ai.com/it-IT) pubblica questo pacchetto. Le sue guide partono dall’installazione, [per leggere i QR code in Python](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e [per leggere i codici a barre in Python](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python).
