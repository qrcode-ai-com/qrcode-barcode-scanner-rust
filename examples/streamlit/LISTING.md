# Streamlit Community Cloud listing · QR Code & Barcode Scanner

The app is online since 22 December 2026: <https://qrcode-barcode-scanner.streamlit.app>. It offers
its sample pictures and takes no upload. It still shows the earlier black and white samples, in English
only; the sync under "Later" brings the nine colourful ones and the languages.

## Two choices

1. **Samples only, or uploads too.** Streamlit's
   [terms of use](https://streamlit.io/terms-of-use) allow an app that processes personal data
   only for personal and non-commercial purposes, and forbid financial, health and other sensitive
   personal data. Codes on contact cards, tickets and boarding passes hold such data.
   So the online app is **samples only**, and sends visitors with their own image to the online
   scanners. The **Secrets** field below makes that choice; an empty field accepts uploads.
2. **Which GitHub account connects.** Streamlit asks for the right to write to public repositories.
   The organization `qrcode-ai-com` blocks third-party applications, and that protection stays on.
   The app is therefore deployed from the fork `ThibautMelen/qrcode-barcode-scanner-rust`, which has
   its workflows turned off and publishes nothing. Never grant private repositories, and never press
   **Grant** beside the organization.

## Values

| Field | Value |
| --- | --- |
| Repository | `ThibautMelen/qrcode-barcode-scanner-rust`, the fork |
| Branch | `main` |
| Main file path | `examples/streamlit/streamlit_app.py` |
| App URL | `qrcode-barcode-scanner` |
| Python version | `3.12` |
| Secrets, for samples only | `QRSCAN_SAMPLE_ONLY = "1"` |
| Sharing | public |

Title of the app, if a form asks: `QR code and barcode scanner`. Description:

```text
Read every QR code and barcode in an image with the open-source QR Code & Barcode Scanner. Pick a picture, such as a parcel, a drink can or a boarding pass: each code is listed with its format and exact text, and marked on the image. Copy the Python code, or download the full JSON report.
```

Picture: [`media/app-sample-scan-light.webp`](media/app-sample-scan-light.webp), and the same in dark.

## Deploy it again, click by click

1. Open <https://share.streamlit.io/>, choose **Continue to sign-in**, and sign in with an emailed
   code, Google or GitHub. Read the terms, fill in the account form, then **Continue**.
2. **Workspaces**, then **Connect GitHub account**. Read the scopes, then **Authorize streamlit**.
3. **Create app**, then **Yup, I have an app**. Fill in the first four values of the table.
4. **Advanced settings**: Python 3.12, paste the secret, **Save**, then **Deploy**.

The Python version cannot change later without deleting the app.

## Check it, signed out

Open <https://qrcode-barcode-scanner.streamlit.app> in a private window. If it sleeps, press
**Yes, get this app back up!**

- The first screen shows `https://qrc-ai.com/76xMa` and `STOCK-4827`, and no yellow warning.
- **Café menu** shows `https://qrcode-ai.com/qr-code-generator`, **Skincare** its product number and batch,
  and **Market** five codes. **No code** says that nothing was found and links the guide.
- The note under the result names version `0.14.2`.
- With the secret set, there is no **Upload an image**.
- The pictures and the nine assistant badges load.

Then each language, once. Open its address, look at the first screen, press **Market** and follow one
link to QR Code AI:

| Address | Title of the page | End of the parcel's QR code | One code of the market table |
| --- | --- | --- | --- |
| `/?lang=fr` | Lecteur QR code et code-barres | `/fr-FR` | `PAYE 14,50` |
| `/?lang=de` | QR-Code-Scanner und Barcode-Scanner | `/de-DE` | `BEZAHLT 14,50` |
| `/?lang=es` | Lector QR y de códigos de barras | `/es-ES` | `PAGADO 14,50` |
| `/?lang=pt-br` | Leitor de QR Code e código de barras | `/pt-BR` | `PAGO 43,50` |
| `/?lang=it` | Lettore QR code e codici a barre | `/it-IT` | `PAGATO 14,50` |
| `/?lang=ja` | QRコード読み取り・バーコードリーダー | `/ja-JP` | `JPY 1930` |
| `/?lang=id` | Scan QR code dan barcode | `/id-ID` | `LUNAS 53.000` |
| `/?lang=nl` | QR-code en barcode scannen | `/nl-NL` | `BETAALD 19,05` |
| `/?lang=pl` | Skaner kodów QR i kodów kreskowych | `/pl-PL` | `ZAPLACONO 49,00` |
| `/?lang=sv` | Skanna QR-kod och streckkod | `/sv-SE` | `BETALT 204,00` |
| `/?lang=vi` | Quét mã QR và mã vạch | `/vi-VN` | `DA TRA 68.000` |
| `/?lang=tr` | QR kod ve barkod okuyucu | `/tr-TR` | `TRY 520,00` |
| `/?lang=ru` | Сканер QR-кодов и штрихкодов | `/ru-RU` | `OPLACHENO 1425` |
| `/?lang=ar` | قارئ الباركود ورمز QR | `/ar-AE` | `AED 61.00` |
| `/?lang=th` | สแกนคิวอาร์โค้ดและบาร์โค้ด | `/th-TH` | `THB 145` |
| `/?lang=ko` | QR코드와 바코드 스캔 | `/ko-KR` | `KRW 22,500` |
| `/?lang=zh-cn` | 二维码和条形码扫描器 | `/zh-CN` | `CNY 45.00` |
| `/?lang=zh-tw` | QR Code 與條碼掃描器 | `/zh-TW` | `TWD 320` |
| `/?lang=hu` | QR-kód- és vonalkódolvasó | `/hu-HU` | `HUF 5500` |
| `/?lang=uk` | Сканер QR-кодів і штрихкодів | `/uk-UA` | `UAH 500` |
| `/?lang=he` | סורק ברקוד ו־QR | `/he-IL` | `ILS 70` |
| `/?lang=ro` | Scanare cod QR și cod de bare | `/ro-RO` | `RON 68` |
| `/?lang=el` | QR code scanner και barcode scanner | `/el-GR` | `EUR 14,00` |
| `/?lang=cs` | Čtečka QR kódů a čárových kódů | `/cs-CZ` | `CZK 360` |
| `/?lang=hi` | क्यूआर कोड और बारकोड स्कैनर | `/hi-IN` | `INR 270` |
| `/?lang=da` | Scan QR-kode og stregkode | `/da-DK` | `DKK 150` |
| `/?lang=fi` | Viivakoodinlukija ja QR-koodinlukija | `/fi-FI` | `EUR 24,00` |
| `/?lang=nb` | Strekkodeleser og QR-kodeskanner | `/no-NO` | `NOK 260` |
| `/?lang=bg` | Сканиране на QR код и баркод | `/bg-BG` | `EUR 14,00` |
| `/?lang=ms` | Imbas kod QR dan kod bar | `/ms-MY` | `MYR 32.00` |
| `/?lang=lt` | QR kodo ir brūkšninių kodų skaitytuvas | `/lt-LT` | `EUR 14,00` |
| `/?lang=sk` | Čítačka čiarových kódov a QR kódov | `/sk-SK` | `EUR 15,00` |
| `/?lang=sl` | Skeniranje QR kode in črtne kode | `/sl-SI` | `EUR 16,00` |
| `/?lang=sr` | Bar kod čitač i QR skener | `/sr-RS` | `RSD 970` |
| `/?lang=ca` | Escanejar codi QR i codi de barres | `/ca-ES` | `EUR 15,00` |
| `/?lang=is` | QR-kóðaskanni og strikamerkjaskanni | `/is-IS` | `ISK 3800` |
| `/?lang=af` | QR-kode-skandeerder en strepieskodeleser | `/af-ZA` | `ZAR 160` |
| `/?lang=ta` | QR கோடு ஸ்கேனர், பார்கோடு ஸ்கேனர் | `/ta-IN` | `INR 250` |

- The banner under the scanner is in the language for the first six, in English for the others. It
  comes from the branch `main` of the scanner repository, as the pictures do when the fork lacks them.
- In Arabic the page is mirrored, and code, addresses and the report read from left to right.
- The menu at the top right names every language. Choose another one: the page changes, the picture
  stays the one you had, and the address ends with the new `?lang=`.
- With no `?lang=`, a browser in French opens the page in French. One in Chinese opens the simplified
  page, or the traditional one for Taiwan, Hong Kong and Macao.
- No page shows a red error. After an update, the host can keep the helper files of the version before
  in memory: the app reads them again at each visit. If an error stays, use **Reboot app** in the **⋮**
  menu.
- Two things stay in English on every page: the menu, the tooltips and the bar of Streamlit itself, and
  the instructions to run the app on a machine, whose link says so. In the twelve languages with English
  pictures, the guide and the list of formats are in English too, and their links say it.

## Later

Community Cloud follows the branch of the fork. After a new engine version is merged in
`requirements.txt`, synchronize the fork; the app then updates by itself:

```sh
gh repo sync ThibautMelen/qrcode-barcode-scanner-rust --branch main
```

An app with no visitor for 12 hours sleeps until
someone wakes it. To remove it: the **⋮** menu beside the app, then **Delete**. Then revoke Streamlit
in GitHub's settings.

The terms and the deployment pages were read on 21 November 2026.
