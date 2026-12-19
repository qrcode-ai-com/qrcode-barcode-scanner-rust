# QR Barcode Scanner · Print check

[![The scanner reads a QR reference link and a matching Code 128 on a parcel of notebooks](canva-result.png)](canva-result.png)

## Check a label before printing

Download the [parcel photograph](dispatch-parcel.png) or the [flat label](dispatch-label.png). Add it to a design as a single image. In QR Barcode Scanner, select the image, enter `STOCK-4827` in **Expected text** and choose **Scan selected image**.

| Code | Decoded value | Comparison |
| --- | --- | --- |
| Code 128 | `STOCK-4827` | Matches |
| QR Code | `https://qrc-ai.com/76xMa` | Differs |

The comparison checks each character, including case. Enter the URL in **Expected text** to check the QR code instead. To verify the printed layout, export the final page and scan the export. The editor reads the original image before cropping.

[![Expected text filled with the stock reference beside the full label](canva-selected.png)](canva-selected.png)

## Contrôler une étiquette avant impression

Téléchargez [le colis](dispatch-parcel.png) ou [l’étiquette seule](dispatch-label.png) et importez le PNG dans votre création. Sélectionnez l’image, saisissez `STOCK-4827` dans **Expected text** et cliquez sur **Scan selected image**. Le code-barres doit correspondre à la référence. Le QR code contient une adresse différente. Pour vérifier le recadrage et la mise en page, scannez ensuite le fichier exporté.

[English walkthrough](https://qrcode-ai-com.github.io/canva-qr-barcode-scanner/) · [Tutoriel en français](https://qrcode-ai-com.github.io/fr/scanner-qr-code-canva/)

## Production

The contextual views pair real captures of the 0.1.5 panel with the example artwork. The still life was generated for this demonstration. Both symbols were encoded separately and tested with scanner 0.14.0. The screenshots show the app in its test host. Access to the editor app depends on Canva distribution.
