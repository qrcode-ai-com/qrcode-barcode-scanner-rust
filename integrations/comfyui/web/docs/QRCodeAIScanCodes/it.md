# Lettore QR code e codici a barre

Questo nodo legge tutti i QR code e i codici a barre di un’immagine e dice se contiene il testo che ti aspetti. La lettura avviene sul tuo computer. Il nodo non apre mai un indirizzo che ha letto.

## Controllare l’etichetta di un pacco

![Una scatola di cartone vista dall’alto su un piano color terracotta: l’etichetta bianca porta un QR code marrone scuro e un codice a barre largo](QRCodeAIScanCodes/it.webp)

1. Apri l’[immagine di esempio del pacco](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/it/parcel.jpg) su GitHub, salvala con **Download raw file** e sceglila in **Carica Immagine**.
2. Collega **Carica Immagine** a questo nodo. Lascia **profilo** su `fast` e scrivi `STOCK-4827` in **testo atteso** (`expected_text`).
3. Fai clic su **Esegui**. Il nodo mostra queste due righe:

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/it-IT', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Le righe sono uguali in tutte le lingue: due codici letti e il testo atteso trovato. Cambia l’ultima cifra in 8 ed esegui di nuovo. Il codice a barre si legge ancora, ma l’ultima riga finisce con `not found` (non trovato).

## Input e output

Tra parentesi c’è il nome usato dall’API.

- **immagine** (`image`)<br>Un’immagine o un batch di immagini.
- **profilo** (`profile`)<br>`fast` va bene per quasi tutte le immagini, `full` per i QR code artistici. `frame` legge senza dare un punteggio.
- **limite di tempo (ms)** (`budget_ms`)<br>Il tempo massimo per immagine. 0 vuol dire nessun limite.
- **testo atteso** (`expected_text`)<br>Facoltativo. Il testo esatto che ogni immagine deve contenere.
- **testi letti** (`texts`)<br>Un testo per riga, nell’ordine del batch.
- **rapporto JSON** (`report_json`)<br>Il rapporto completo di ogni immagine.
- **corrisponde** (`matches`)<br>`true` se ogni immagine contiene il testo atteso. Senza testo atteso basta un codice per immagine.
- **numero di codici** (`count`)<br>Il totale di tutte le immagini.

## Controllare un QR code dopo un ritocco

1. Carica un’immagine con un QR code e lascia vuoto **testo atteso**.
2. Esegui e copia in **testo atteso** l’indirizzo che il nodo mostra.
3. Collega l’immagine ritoccata ed esegui di nuovo. Per i QR code artistici scegli il profilo `full`.

## Se il risultato ti sorprende

- **`no code found`**: non è stato letto nessun codice. Prova l’immagine nelle dimensioni originali e mantieni il margine chiaro intorno al codice.
- **`not found`**: nessun codice contiene esattamente il testo atteso. Confronta ogni carattere, comprese le maiuscole e la barra alla fine di un indirizzo.
- **`missing from image 2`**: in un batch ogni immagine deve contenere il testo atteso. Il nodo indica il numero di quelle in cui manca.

## Guide e altri strumenti

Per provare con un testo che conosci già, puoi [creare un QR code](https://qrcode-ai.com/it-IT/crea-qr-code) o usare il [generatore di codici a barre](https://qrcode-ai.com/it-IT/generatore-barcode). Per controllare un’immagine esportata, apri il [lettore QR code online](https://qrcode-ai.com/it-IT/lettore-qr-code) o il [lettore di codici a barre online](https://qrcode-ai.com/it-IT/lettore-codice-barre). Sul telefono, l’[app per leggere i QR code](https://qrcode-ai.com/it-IT/lettore-qr-code/app) e l’[app per i codici a barre](https://qrcode-ai.com/it-IT/lettore-codice-barre/app) funzionano anche offline.

A questo nodo sono dedicate due guide, con l’installazione, un esempio e le domande più frequenti: una per [leggere i QR code in ComfyUI](https://qrcode-ai.com/it-IT/lettore-qr-code/integrations/comfyui), l’altra per [leggere i codici a barre in ComfyUI](https://qrcode-ai.com/it-IT/lettore-codice-barre/integrations/comfyui). Il nodo è realizzato da [QR Code AI](https://qrcode-ai.com/it-IT).
