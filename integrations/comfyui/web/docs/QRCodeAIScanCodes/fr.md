# Scanner QR code et code-barres

Ce nœud lit tous les QR codes et tous les codes-barres d’une image, et dit si elle contient le texte que vous attendez. La lecture se fait sur votre machine. Le nœud n’ouvre jamais une adresse qu’il a lue.

## Vérifier l’étiquette d’un colis

![Un colis vert poire vu de dessus sur une table verte : son étiquette blanche porte un QR code vert foncé et un large code-barres](QRCodeAIScanCodes/fr.webp)

1. Ouvrez l’[image d’exemple du colis](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/fr/parcel.jpg) sur GitHub, enregistrez-la avec **Download raw file**, puis choisissez-la dans **Charger Image**.
2. Reliez **Charger Image** à ce nœud. Laissez **profil** sur `fast` et écrivez `STOCK-4827` dans **texte attendu** (`expected_text`).
3. Cliquez sur **Exécuter**. Le nœud affiche ces deux lignes :

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/fr-FR', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

Ces lignes sont les mêmes dans toutes les langues : deux codes lus, et le texte attendu trouvé. Remplacez le dernier chiffre par 8 et relancez. Le code-barres se lit toujours, mais la dernière ligne finit par `not found` (introuvable).

## Entrées et sorties

Le nom entre parenthèses est celui que l’API utilise.

- **image** (`image`)<br>Une image ou un lot d’images.
- **profil** (`profile`)<br>`fast` convient à la plupart des images, `full` aux QR codes artistiques. `frame` lit sans donner de note.
- **limite de temps (ms)** (`budget_ms`)<br>Le temps maximal par image. 0 : sans limite.
- **texte attendu** (`expected_text`)<br>Facultatif. Le texte exact que chaque image doit contenir.
- **textes lus** (`texts`)<br>Un texte par ligne, dans l’ordre du lot.
- **rapport JSON** (`report_json`)<br>Le rapport complet de chaque image.
- **conforme** (`matches`)<br>`true` si chaque image contient le texte attendu. Sans texte attendu, un code par image suffit.
- **nombre de codes** (`count`)<br>Le total pour toutes les images.

## Vérifier un QR code après une retouche

1. Chargez une image qui contient un QR code et laissez **texte attendu** vide.
2. Exécutez, puis copiez l’adresse affichée sur le nœud dans **texte attendu**.
3. Reliez l’image retouchée et exécutez de nouveau. Pour un QR code artistique, choisissez le profil `full`.

## Quand le résultat surprend

- **`no code found`** : aucun code n’a été lu. Essayez l’image dans sa taille d’origine et gardez la marge claire autour du code.
- **`not found`** : aucun code ne porte exactement le texte attendu. Comparez chaque caractère, y compris les majuscules et la barre oblique à la fin d’une adresse.
- **`missing from image 2`** : dans un lot, chaque image doit contenir le texte attendu. Le nœud donne le numéro de celles où il manque.

## Guides et autres outils

Pour essayer avec un texte que vous connaissez, vous pouvez [créer un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) ou passer par le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres). Pour relire une image exportée, ouvrez le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou le [lecteur de code-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres). Sur téléphone, l’[application pour scanner un QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) et l’[application pour les codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app) marchent sans connexion.

Deux guides présentent ce nœud plus en détail, de l’installation aux questions courantes : l’un pour [scanner un QR code dans ComfyUI](https://qrcode-ai.com/fr-FR/scanner-qr-code/integrations/comfyui), l’autre pour [scanner un code-barres dans ComfyUI](https://qrcode-ai.com/fr-FR/scanner-code-barres/integrations/comfyui). Le nœud est fait par [QR Code AI](https://qrcode-ai.com/fr-FR).
