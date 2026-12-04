# Checking a packing label in Canva · Vérifier une étiquette dans Canva

Before printing a packing label, check that its barcode matches the item being packed. This example uses a fictional **Studio Dispatch** shipment of field notebooks. The three views show the scanner running on that label in the Canva editor.

Avant d’imprimer une étiquette, vérifiez que son code-barres correspond à l’article à expédier. Cet exemple utilise un colis fictif de carnets **Studio Dispatch**. Les trois vues montrent le scanner en train de lire cette étiquette dans l’éditeur Canva.

[Download the sample label · Télécharger l’étiquette (PNG)](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/canva/examples/packing-label/studio-dispatch-packing-label.png)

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

[![Canva shows two results, a QR link marked Differs and a Code 128 reference marked Matches. Canva affiche deux résultats, un lien QR indiqué Differs et une référence Code 128 indiquée Matches.](read-results.jpg)](read-results.jpg)

The Canva interface and Canva trademarks shown in these images belong to Canva. Third-party artwork and marks remain the property of their respective owners. [Licensing notes](../../LICENSE-NOTES.md)

L’interface et les marques Canva visibles dans ces images appartiennent à Canva. Les illustrations et marques de tiers appartiennent à leurs titulaires respectifs. [Informations sur les licences](../../LICENSE-NOTES.md)
