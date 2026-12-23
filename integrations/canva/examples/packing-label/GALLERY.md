# Checking a packing label in Canva · Vérifier une étiquette dans Canva

Before printing a packing label, check that its barcode matches the item being packed. This example uses a fictional **Studio Dispatch** shipment of field notebooks. The three views show app version 0.1.8 reading that label in the Canva editor.

Avant d’imprimer une étiquette, vérifiez que son code-barres correspond à l’article à expédier. Cet exemple utilise un colis fictif de carnets **Studio Dispatch**. Les trois vues montrent la version 0.1.8 de l’app en train de lire cette étiquette dans l’éditeur Canva.

[Download the sample label · Télécharger l’étiquette (PNG)](studio-dispatch-packing-label.png?raw=1)

## Select the label · Sélectionner l’étiquette

Import the PNG into a Canva design. Select the image on the canvas and open **QR Barcode Scanner**. The panel confirms that one image is selected.

Importez le PNG dans un design Canva. Sélectionnez l’image sur la page, puis ouvrez **QR Barcode Scanner**. Le panneau confirme qu’une image est sélectionnée.

[![The Studio Dispatch packing label selected in Canva beside the scanner panel. Étiquette Studio Dispatch sélectionnée dans Canva, à côté du panneau du scanner.](select-label.jpg)](select-label.jpg)

## Enter the stock reference · Saisir la référence de stock

Type `STOCK-4827` in **Expected text**, then choose **Scan selected image**. The app compares each decoded value with the reference, character for character.

Saisissez `STOCK-4827` dans **Expected text**, puis cliquez sur **Scan selected image**. L’app compare chaque valeur décodée à la référence, caractère par caractère.

[![The expected-text field contains STOCK-4827 and the scan button is enabled. Le champ de comparaison contient STOCK-4827 et le bouton de scan est actif.](scan-stock-reference.jpg)](scan-stock-reference.jpg)

## Read both results · Lire les deux résultats

| Format | Decoded value · Valeur décodée | Comparison · Comparaison |
| --- | --- | --- |
| Code 128 | `STOCK-4827` | **Matches** · référence exacte |
| QR Code | `https://qrc-ai.com/76xMa` | **Differs** · le QR contient un lien |

Both codes were read. **Differs** describes the comparison with the stock reference. The QR link has a different purpose on the label.

Le scanner a lu les deux codes. **Differs** indique que le lien du QR diffère de la référence de stock. C’est le Code 128 qui identifie l’article.

[![Canva shows two result cards, a QR link marked Differs and a Code 128 reference marked Matches. Canva affiche deux cartes de résultat, un lien QR indiqué Differs et une référence Code 128 indiquée Matches.](read-results.jpg)](read-results.jpg)

## Check the printed label · Contrôler l’étiquette imprimée

On paper, read the label again with a phone. The [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) shows where the link leads, and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) shows the reference. A colleague without Canva can open the PNG in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner). To make your own label, start from the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator). The guides for [QR codes in Canva](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/canva) and [barcodes in Canva](https://qrcode-ai.com/en-US/barcode-scanner/integrations/canva) show more examples from [QR Code AI](https://qrcode-ai.com/en-US).

Une fois l’étiquette imprimée, relisez-la avec un téléphone. L’[application scanner QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) montre où mène le lien, et l’[application scanner code-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) affiche la référence. Sans Canva, ouvrez le PNG dans le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou le [scanner code-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres). Pour votre propre étiquette, partez du [générateur de QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou du [générateur de code-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres) de [QR Code AI](https://qrcode-ai.com/fr-FR). D’autres guides en français montrent le scanner dans vos outils, pour les [QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/integrations) et pour les [codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/integrations).

The Canva interface and Canva trademarks shown in these images belong to Canva. Third-party artwork and marks remain the property of their respective owners. [Licensing notes](../../LICENSE-NOTES.md)

L’interface et les marques Canva visibles dans ces images appartiennent à Canva. Les illustrations et marques de tiers appartiennent à leurs titulaires respectifs. [Informations sur les licences](../../LICENSE-NOTES.md)
