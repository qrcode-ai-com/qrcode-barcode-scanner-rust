---
english: f00e6dcafb11
myst:
  html_meta:
    description: Lettore QR code e di codici a barre per Python. Installa un wheel, chiama scan() su un’immagine e ottieni il testo, il formato e la posizione di ogni codice.
---

# Lettore QR code e di codici a barre per Python

Questo lettore QR code si usa dal tuo programma Python: una sola chiamata legge i QR code e i codici a barre di un’immagine. Ottieni il testo esatto, il formato e la posizione di ogni codice: QR code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 e altri. Il decodificatore è dentro il wheel. Non devi installare nessuna libreria di sistema, e nessuna immagine lascia il tuo computer.

```sh
python -m pip install qrcode-barcode-scanner
```

## La tua prima lettura

Scarica l’immagine di esempio di un pacco. Sull’etichetta ci sono un QR code e un codice a barre Code 128:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/it/parcel.jpg
```

```{image} images/parcel.webp
:alt: Una scatola di cartone su un piano color terracotta. Sull’etichetta ci sono un QR code marrone scuro e un largo codice a barre Code 128, tra bergamotti, olive e pasta corta
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Poi leggila:

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

Compaiono i due testi:

```text
qr_code https://qrcode-ai.com/it-IT
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: Cinque codici su un banco del mercato azzurro, un QR code, un Data Matrix, un Aztec, un EAN-13 e un Code 128, ognuno segnato dove il lettore lo ha misurato, accanto alla chiamata Python e ai cinque testi ottenuti
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: Cinque codici su un banco del mercato azzurro, un QR code, un Data Matrix, un Aztec, un EAN-13 e un Code 128, ognuno segnato dove il lettore lo ha misurato, accanto alla chiamata Python e ai cinque testi ottenuti
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

La stessa chiamata legge i codici di un’immagine: qui, cinque formati su un banco del mercato, tra basilico e pomodorini. È una delle cinque [immagini di prova in italiano](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/it) che puoi scaricare e leggere.

Per provare senza installare niente, apri il [notebook in italiano su Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.it.ipynb) o [su Binder](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.it.ipynb): legge queste immagini e poi la tua.

Un’immagine senza codici non è un errore: `report["detections"]` è una lista vuota. Se invece nell’immagine vedi un codice, leggi [perché un QR code o un codice a barre non si legge](https://qrcode-ai-com.github.io/it/qr-code-non-funziona/).

## Il video, in 37 secondi

Questo video legge un’immagine in Python e poi un’intera cartella in un notebook: dieci immagini, undici codici, una tabella. C’è la musica e nessuna voce. Le parole sullo schermo sono in inglese, con sottotitoli in italiano.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=it&amp;cc_lang_pref=it&amp;cc_load_policy=1" title="Leggere QR code e codici a barre da un’immagine in Python (un solo pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

Il lettore video è di YouTube. Puoi anche [guardare il video su YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## Che cosa leggere dopo

- [Installazione](install.md): versioni di Python, sistemi e versione fissa
- [Leggere un QR code](read-qr-codes.md): link, codici Wi-Fi e posizioni
- [Leggere un codice a barre](read-barcodes.md): EAN, UPC e Code 128, senza perdere gli zeri iniziali
- [Leggere un’immagine di Pillow o di una fotocamera](frames.md): pixel al posto di un file
- [I campi del rapporto](report.md): che cosa contiene ogni chiave
- [Il voto di leggibilità](scoring.md): come si leggerà un codice una volta stampato
- [Limiti ed errori](limits.md): tempo, dimensioni e dati rifiutati

## Provare senza scrivere codice

Non sai se una foto è leggibile? Aprila nel [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o nel [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre): entrambi leggono l’immagine nel tuo browser. Per leggere con il telefono ci sono l’[app lettore QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app lettore di codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app), per iPhone e Android.

Puoi anche preparare immagini di prova di cui conosci il contenuto. [Crea un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) per un indirizzo web, una rete Wi-Fi, un contatto o un file. Per un codice articolo, un EAN o un UPC, usa il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode).

[QR Code AI](https://qrcode-ai.com/it-IT) ha anche una breve guida all’[SDK Python per i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python) e una all’[SDK Python per i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python). Per altri linguaggi e strumenti ci sono guide che ti aiutano a [leggere i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/integrations) e a [leggere i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/integrations) nei tuoi programmi.

<!-- qrcode-ai-readme-actions:v2 -->

### Chiedere a un’IA

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Come%20leggo%20un%20QR%20code%20e%20un%20codice%20a%20barre%20da%20un%E2%80%99immagine%20con%20Python%3F%20Si%20tratta%20del%20pacchetto%20Python%20di%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20e%20pubblicato%20da%20QR%20Code%20AI.%20Contesto%20dalla%20documentazione%2C%20da%20verificare%20nelle%20fonti%3A%20una%20sola%20chiamata%20legge%20i%20QR%20code%20e%20i%20codici%20a%20barre%20di%20un%E2%80%99immagine%20e%20restituisce%20un%20dict%20con%20il%20testo%2C%20il%20formato%20e%20la%20posizione%20di%20ogni%20codice.%20Leggi%20prima%20le%20pagine%20pubbliche%20qui%20sotto%20e%20citale%3B%20se%20una%20pagina%20non%20si%20apre%20o%20un%20dato%20non%20si%20pu%C3%B2%20verificare%2C%20dillo.%20Dammi%20l%E2%80%99esempio%20pi%C3%B9%20breve%20che%20funziona%20e%20il%20risultato%20che%20devo%20vedere%2C%20poi%20i%20limiti%20e%20la%20licenza.%20Non%20inventare%20comandi%20di%20installazione%2C%20misure%20o%20confronti.%20Rispondi%20in%20italiano.%20Fonti%20pubbliche%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fit%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-codice-barre%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Come%20leggo%20un%20QR%20code%20e%20un%20codice%20a%20barre%20da%20un%E2%80%99immagine%20con%20Python%3F%20Si%20tratta%20del%20pacchetto%20Python%20di%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20e%20pubblicato%20da%20QR%20Code%20AI.%20Contesto%20dalla%20documentazione%2C%20da%20verificare%20nelle%20fonti%3A%20una%20sola%20chiamata%20legge%20i%20QR%20code%20e%20i%20codici%20a%20barre%20di%20un%E2%80%99immagine%20e%20restituisce%20un%20dict%20con%20il%20testo%2C%20il%20formato%20e%20la%20posizione%20di%20ogni%20codice.%20Leggi%20prima%20le%20pagine%20pubbliche%20qui%20sotto%20e%20citale%3B%20se%20una%20pagina%20non%20si%20apre%20o%20un%20dato%20non%20si%20pu%C3%B2%20verificare%2C%20dillo.%20Dammi%20l%E2%80%99esempio%20pi%C3%B9%20breve%20che%20funziona%20e%20il%20risultato%20che%20devo%20vedere%2C%20poi%20i%20limiti%20e%20la%20licenza.%20Non%20inventare%20comandi%20di%20installazione%2C%20misure%20o%20confronti.%20Rispondi%20in%20italiano.%20Fonti%20pubbliche%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fit%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-codice-barre%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Come%20leggo%20un%20QR%20code%20e%20un%20codice%20a%20barre%20da%20un%E2%80%99immagine%20con%20Python%3F%20Si%20tratta%20del%20pacchetto%20Python%20di%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20e%20pubblicato%20da%20QR%20Code%20AI.%20Contesto%20dalla%20documentazione%2C%20da%20verificare%20nelle%20fonti%3A%20una%20sola%20chiamata%20legge%20i%20QR%20code%20e%20i%20codici%20a%20barre%20di%20un%E2%80%99immagine%20e%20restituisce%20un%20dict%20con%20il%20testo%2C%20il%20formato%20e%20la%20posizione%20di%20ogni%20codice.%20Leggi%20prima%20le%20pagine%20pubbliche%20qui%20sotto%20e%20citale%3B%20se%20una%20pagina%20non%20si%20apre%20o%20un%20dato%20non%20si%20pu%C3%B2%20verificare%2C%20dillo.%20Dammi%20l%E2%80%99esempio%20pi%C3%B9%20breve%20che%20funziona%20e%20il%20risultato%20che%20devo%20vedere%2C%20poi%20i%20limiti%20e%20la%20licenza.%20Non%20inventare%20comandi%20di%20installazione%2C%20misure%20o%20confronti.%20Rispondi%20in%20italiano.%20Fonti%20pubbliche%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fit%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-codice-barre%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Come%20leggo%20un%20QR%20code%20e%20un%20codice%20a%20barre%20da%20un%E2%80%99immagine%20con%20Python%3F%20Si%20tratta%20del%20pacchetto%20Python%20di%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20e%20pubblicato%20da%20QR%20Code%20AI.%20Contesto%20dalla%20documentazione%2C%20da%20verificare%20nelle%20fonti%3A%20una%20sola%20chiamata%20legge%20i%20QR%20code%20e%20i%20codici%20a%20barre%20di%20un%E2%80%99immagine%20e%20restituisce%20un%20dict%20con%20il%20testo%2C%20il%20formato%20e%20la%20posizione%20di%20ogni%20codice.%20Leggi%20prima%20le%20pagine%20pubbliche%20qui%20sotto%20e%20citale%3B%20se%20una%20pagina%20non%20si%20apre%20o%20un%20dato%20non%20si%20pu%C3%B2%20verificare%2C%20dillo.%20Dammi%20l%E2%80%99esempio%20pi%C3%B9%20breve%20che%20funziona%20e%20il%20risultato%20che%20devo%20vedere%2C%20poi%20i%20limiti%20e%20la%20licenza.%20Non%20inventare%20comandi%20di%20installazione%2C%20misure%20o%20confronti.%20Rispondi%20in%20italiano.%20Fonti%20pubbliche%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fit%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fit-IT%2Flettore-codice-barre%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok e Perplexity si aprono con una domanda su questa pagina. In Gemini, Copilot, DeepSeek, Meta AI e Qwen incolla la domanda qui sotto. Può servire un account. Verifica la risposta nella documentazione.

<details>
<summary>Copiare la domanda come testo</summary>

> Come leggo un QR code e un codice a barre da un’immagine con Python? Si tratta del pacchetto Python di QR Code & Barcode Scanner, open source e pubblicato da QR Code AI. Contesto dalla documentazione, da verificare nelle fonti: una sola chiamata legge i QR code e i codici a barre di un’immagine e restituisce un dict con il testo, il formato e la posizione di ogni codice. Leggi prima le pagine pubbliche qui sotto e citale; se una pagina non si apre o un dato non si può verificare, dillo. Dammi l’esempio più breve che funziona e il risultato che devo vedere, poi i limiti e la licenza. Non inventare comandi di installazione, misure o confronti. Rispondi in italiano. Fonti pubbliche: https://qrcode-barcode-scanner.readthedocs.io/it/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/it-IT/lettore-qr-code/sdk/python https://qrcode-ai.com/it-IT/lettore-codice-barre/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Installazione <install>
Leggere un QR code <read-qr-codes>
Leggere un codice a barre <read-barcodes>
Pillow e fotocamera <frames>
Campi del rapporto <report>
Voto di leggibilità <scoring>
Limiti ed errori <limits>
```
