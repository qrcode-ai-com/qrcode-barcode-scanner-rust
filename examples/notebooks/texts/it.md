<!-- words
text = testo
payload = contenuto
place = posizione
score = Voto del primo QR code:
or = oppure
size = Ogni immagine di esempio è larga 1500 pixel e alta 1000.
example = per esempio
no code = Nessun codice trovato.
set image = Scrivi il nome di un’immagine in MY_IMAGE ed esegui di nuovo questa cella.
finished = Nessun codice trovato, e la lettura è arrivata alla fine.
not an image = Non è un’immagine:
coffee = Un cappuccino e un cornetto su un tavolino al sole, senza nessun codice nell’immagine
-->
<!-- cell: intro -->
{banner}

# Leggere QR code e codici a barre con Python

{colab}

{languages}

Questo notebook legge tutti i QR code e tutti i codici a barre di un’immagine con il pacchetto Python
[`qrcode-barcode-scanner`]({pypi}) {version}. Le prime due celle di codice lo installano e leggono un QR
code e un codice a barre Code 128 sull’etichetta di un pacco. Il decodificatore, scritto in Rust, è
dentro il pacchetto Python, che non invia le tue immagini da nessuna parte. Su Colab, un file che
aggiungi resta sulla macchina di quel servizio per la durata della sessione.

Non vuoi scrivere codice? Apri la tua immagine nel [lettore QR code online]({qr_scanner}) o nel
[lettore di codici a barre online]({bc_scanner}). Per il tuo progetto ci sono la guida per
[leggere QR code con Python]({qr_python}) e quella per
[leggere codici a barre con Python]({bc_python}). Per preparare immagini di prova,
[crea un QR code]({qr_create}) con un link, una rete Wi-Fi o un contatto, oppure usa il
[generatore di codici a barre]({bc_create}) per un EAN o un UPC.

Questo video legge un’immagine in Python e poi un’intera cartella in un notebook: dieci immagini, undici codici, in
37 secondi. [Guardare il video su YouTube]({film}), con sottotitoli in italiano.

{poster}
<!-- cell: install-title -->
## 1. Installare il pacchetto

Un solo wheel, nessun altro pacchetto da installare. L’avviso sul riavvio del kernel è normale la prima
volta: vai al passo 2.
<!-- cell: sample-title -->
## 2. Leggere un QR code e un codice a barre

La cella scarica l’immagine di un pacco, controlla che sia il file giusto, la mostra e scrive quello che
il lettore trova sull’etichetta.
<!-- cell: report-title -->
## 3. Capire il rapporto

Un rapporto è un `dict`. Per ogni codice trovi il formato, il testo esatto, il tipo di contenuto e la
posizione nell’immagine, in pixel: quattro angoli per un QR code, due estremi per un Code 128. Il voto
dice se il QR code si leggerà bene una volta stampato.
<!-- cell: pick-title -->
## 4. Scegliere un’altra immagine e vedere ogni codice

Cinque immagini di esempio contengono codici veri. La cella contorna ogni codice letto, a partire dai
punti del rapporto. Scrivi un altro nome in `PICTURE` ed eseguila di nuovo. Sul banco del mercato ci sono
cinque codici di cinque formati.

{pictures}
<!-- cell: own-title -->
## 5. Leggere la tua immagine

Apri l’elenco dei file con l’icona della cartella, a sinistra, e trascinaci un’immagine PNG, JPEG, WebP o
GIF. Su Colab, `from google.colab import files; files.upload()` in una cella nuova apre la scelta dei
file. Scrivi qui sotto il nome del file ed esegui la cella. Un link letto viene mostrato come testo e non
viene mai aperto.

Per leggere con il telefono ci sono l’[app lettore QR code]({qr_app}) e
l’[app lettore di codici a barre]({bc_app}), per iPhone e Android. Tutte e due leggono i codici anche
offline e sono di [QR Code AI]({home}).
<!-- cell: scan-title -->
## 6. Scegliere un profilo

Usa `full` per una foto o un file. `fast` salta i passaggi lunghi della lettura dei QR code e dà un voto
parziale. `frame` decodifica soltanto, per le immagini di una fotocamera, e non dà un voto.
`budget_ms=0` toglie il limite di tempo.
<!-- cell: outcomes-title -->
## 7. Un’immagine senza codici e un file che non è un’immagine

Un’immagine senza codici dà una lista vuota: è un risultato, non un errore. Se invece nell’immagine vedi
un codice, la [guida per leggere un codice in una foto]({guide}) elenca quattro cose da controllare. Byte
che non sono un’immagine sollevano `ValueError` con il codice `QRS-001`.
<!-- cell: formats -->
## Codici riconosciuti

{formats}

I codici di formati diversi nella stessa immagine arrivano in un unico rapporto.
<!-- cell: more -->
## Che cosa leggere dopo

- [La documentazione Python in italiano]({docs}): installare, leggere, gestire gli errori
- [I campi del rapporto]({docs}report/), uno per uno
- [Il voto di leggibilità]({docs}scoring/): come si calcola
- [Lo stesso motore nel tuo browser]({demo}), senza installare niente
- [Il progetto su GitHub, presentato in italiano]({readme})

Per togliere il pacchetto da questa sessione, esegui `%pip uninstall --yes qrcode-barcode-scanner`.
