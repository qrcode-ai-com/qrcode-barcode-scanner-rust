---
english: f00e6dcafb11
myst:
  html_meta:
    description: Un scanner QR code et codes-barres pour Python. Installez un wheel, appelez scan() sur une image, et lisez le texte, le format et la position de chaque code.
---

# Scanner QR code et codes-barres en Python

Ce scanner QR code s’appelle depuis votre programme Python : un seul appel lit les QR codes et les codes-barres d’une image. Vous recevez le texte exact, le format et la position de chaque code : QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 et d’autres. Le décodeur est dans le wheel. Il n’y a aucune bibliothèque système à installer, et aucune image ne quitte votre machine.

```sh
python -m pip install qrcode-barcode-scanner
```

## Votre premier scan

Téléchargez l’image d’exemple d’un colis, dont l’étiquette porte un QR code et un code-barres Code 128 :

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/fr/parcel.jpg
```

```{image} images/parcel.webp
:alt: Un colis vert sur une table en bois vert. Son étiquette porte un QR code vert foncé et un large code-barres Code 128, au milieu de poires, de noix et d’un sécateur rouge
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Puis scannez-la :

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

Les deux textes s’affichent :

```text
qr_code https://qrcode-ai.com/fr-FR
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: Cinq codes sur une nappe de marché couleur abricot, un QR code, un Data Matrix, un code Aztec, un EAN-13 et un Code 128, chacun entouré là où le scanner l’a mesuré, à côté de l’appel Python et des cinq textes obtenus
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: Cinq codes sur une nappe de marché couleur abricot, un QR code, un Data Matrix, un code Aztec, un EAN-13 et un Code 128, chacun entouré là où le scanner l’a mesuré, à côté de l’appel Python et des cinq textes obtenus
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

Le même appel lit les codes d’une image : ici, cinq formats sur une table de marché, entre les abricots et le thym. C’est l’une des cinq [images d’essai en français](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/fr) que vous pouvez télécharger et scanner.

Pour essayer sans rien installer, ouvrez le [notebook en français dans Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.fr.ipynb) ou [dans Binder](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.15.0?urlpath=doc/tree/examples/notebooks/scan-images.fr.ipynb) : il lit ces images, puis la vôtre.

Une image sans code n’est pas une erreur : `report["detections"]` est une liste vide. Si vous voyez pourtant un code dans l’image, lisez [pourquoi un QR code ou un code-barres ne se scanne pas](https://qrcode-ai-com.github.io/fr/qr-code-ne-fonctionne-pas/).

## La vidéo, en 37 secondes

Cette vidéo lit une image en Python, puis tout un dossier dans un notebook : dix images, onze codes, un tableau. Elle a une musique et pas de voix. Les mots à l’écran sont en anglais, avec des sous-titres en français.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=fr&amp;cc_lang_pref=fr&amp;cc_load_policy=1" title="Lire QR codes et codes-barres dans une image en Python (un seul pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

Le lecteur est celui de YouTube. Vous pouvez aussi [voir la vidéo sur YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## Et ensuite

- [Installer](install.md) : versions de Python, systèmes et version figée
- [Lire un QR code](read-qr-codes.md) : liens, codes Wi-Fi et positions
- [Scanner un code-barres](read-barcodes.md) : EAN, UPC et Code 128, sans perdre les zéros du début
- [Scanner une image Pillow ou une caméra](frames.md) : des pixels au lieu d’un fichier
- [Les champs du rapport](report.md) : ce que contient chaque clé
- [La note de lisibilité](scoring.md) : comment un code se lira une fois imprimé
- [Limites et erreurs](limits.md) : temps, taille et entrées refusées

## Essayer sans écrire de code

Vous doutez qu’une photo soit lisible ? Ouvrez-la dans le [scanner QR code en ligne](https://qrcode-ai.com/fr-FR/scanner-qr-code) ou dans le [lecteur de codes-barres en ligne](https://qrcode-ai.com/fr-FR/scanner-code-barres) : les deux décodent dans votre navigateur. Pour scanner à la main, prenez l’[application scanner QR code](https://qrcode-ai.com/fr-FR/scanner-qr-code/app) ou l’[application pour codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/app), sur iPhone et Android.

Vous pouvez aussi fabriquer des images d’essai dont vous connaissez le contenu. [Créez un QR code](https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code) pour une adresse web, un réseau Wi-Fi, un contact ou un fichier. Pour une référence de stock, un EAN ou un UPC, utilisez le [générateur de codes-barres](https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres).

[QR Code AI](https://qrcode-ai.com/fr-FR) propose aussi un guide court du [SDK Python pour QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python) et un autre du [SDK Python pour codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python). Pour les autres langages et outils, voyez les guides qui aident à [lire des QR codes](https://qrcode-ai.com/fr-FR/scanner-qr-code/integrations) et à [lire des codes-barres](https://qrcode-ai.com/fr-FR/scanner-code-barres/integrations) dans vos logiciels.

<!-- qrcode-ai-readme-actions:v2 -->

### Demander à une IA

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Comment%20lire%20un%20QR%20code%20et%20un%20code-barres%20dans%20une%20image%20avec%20Python%C2%A0%3F%20Il%20s%E2%80%99agit%20du%20paquet%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20et%20publi%C3%A9%20par%20QR%20Code%20AI.%20Contexte%20donn%C3%A9%20par%20la%20documentation%2C%20%C3%A0%20v%C3%A9rifier%20dans%20les%20sources%C2%A0%3A%20un%20seul%20appel%20lit%20les%20QR%20codes%20et%20les%20codes-barres%20d%E2%80%99une%20image%20et%20renvoie%20un%20dict%20avec%20le%20texte%2C%20le%20format%20et%20la%20position%20de%20chaque%20code.%20Lisez%20d%E2%80%99abord%20les%20pages%20publiques%20ci-dessous%20et%20citez-les%C2%A0%3B%20si%20une%20page%20est%20inaccessible%20ou%20si%20un%20fait%20ne%20peut%20pas%20%C3%AAtre%20v%C3%A9rifi%C3%A9%2C%20dites-le.%20Donnez-moi%20le%20plus%20court%20exemple%20qui%20marche%20et%20le%20r%C3%A9sultat%20que%20je%20dois%20voir%2C%20puis%20les%20limites%20et%20la%20licence.%20N%E2%80%99inventez%20ni%20commande%20d%E2%80%99installation%2C%20ni%20mesure%2C%20ni%20comparaison.%20R%C3%A9pondez%20en%20fran%C3%A7ais.%20Sources%20publiques%C2%A0%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Ffr%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-code-barres%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Comment%20lire%20un%20QR%20code%20et%20un%20code-barres%20dans%20une%20image%20avec%20Python%C2%A0%3F%20Il%20s%E2%80%99agit%20du%20paquet%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20et%20publi%C3%A9%20par%20QR%20Code%20AI.%20Contexte%20donn%C3%A9%20par%20la%20documentation%2C%20%C3%A0%20v%C3%A9rifier%20dans%20les%20sources%C2%A0%3A%20un%20seul%20appel%20lit%20les%20QR%20codes%20et%20les%20codes-barres%20d%E2%80%99une%20image%20et%20renvoie%20un%20dict%20avec%20le%20texte%2C%20le%20format%20et%20la%20position%20de%20chaque%20code.%20Lisez%20d%E2%80%99abord%20les%20pages%20publiques%20ci-dessous%20et%20citez-les%C2%A0%3B%20si%20une%20page%20est%20inaccessible%20ou%20si%20un%20fait%20ne%20peut%20pas%20%C3%AAtre%20v%C3%A9rifi%C3%A9%2C%20dites-le.%20Donnez-moi%20le%20plus%20court%20exemple%20qui%20marche%20et%20le%20r%C3%A9sultat%20que%20je%20dois%20voir%2C%20puis%20les%20limites%20et%20la%20licence.%20N%E2%80%99inventez%20ni%20commande%20d%E2%80%99installation%2C%20ni%20mesure%2C%20ni%20comparaison.%20R%C3%A9pondez%20en%20fran%C3%A7ais.%20Sources%20publiques%C2%A0%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Ffr%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-code-barres%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Comment%20lire%20un%20QR%20code%20et%20un%20code-barres%20dans%20une%20image%20avec%20Python%C2%A0%3F%20Il%20s%E2%80%99agit%20du%20paquet%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20et%20publi%C3%A9%20par%20QR%20Code%20AI.%20Contexte%20donn%C3%A9%20par%20la%20documentation%2C%20%C3%A0%20v%C3%A9rifier%20dans%20les%20sources%C2%A0%3A%20un%20seul%20appel%20lit%20les%20QR%20codes%20et%20les%20codes-barres%20d%E2%80%99une%20image%20et%20renvoie%20un%20dict%20avec%20le%20texte%2C%20le%20format%20et%20la%20position%20de%20chaque%20code.%20Lisez%20d%E2%80%99abord%20les%20pages%20publiques%20ci-dessous%20et%20citez-les%C2%A0%3B%20si%20une%20page%20est%20inaccessible%20ou%20si%20un%20fait%20ne%20peut%20pas%20%C3%AAtre%20v%C3%A9rifi%C3%A9%2C%20dites-le.%20Donnez-moi%20le%20plus%20court%20exemple%20qui%20marche%20et%20le%20r%C3%A9sultat%20que%20je%20dois%20voir%2C%20puis%20les%20limites%20et%20la%20licence.%20N%E2%80%99inventez%20ni%20commande%20d%E2%80%99installation%2C%20ni%20mesure%2C%20ni%20comparaison.%20R%C3%A9pondez%20en%20fran%C3%A7ais.%20Sources%20publiques%C2%A0%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Ffr%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-code-barres%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Comment%20lire%20un%20QR%20code%20et%20un%20code-barres%20dans%20une%20image%20avec%20Python%C2%A0%3F%20Il%20s%E2%80%99agit%20du%20paquet%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20open%20source%20et%20publi%C3%A9%20par%20QR%20Code%20AI.%20Contexte%20donn%C3%A9%20par%20la%20documentation%2C%20%C3%A0%20v%C3%A9rifier%20dans%20les%20sources%C2%A0%3A%20un%20seul%20appel%20lit%20les%20QR%20codes%20et%20les%20codes-barres%20d%E2%80%99une%20image%20et%20renvoie%20un%20dict%20avec%20le%20texte%2C%20le%20format%20et%20la%20position%20de%20chaque%20code.%20Lisez%20d%E2%80%99abord%20les%20pages%20publiques%20ci-dessous%20et%20citez-les%C2%A0%3B%20si%20une%20page%20est%20inaccessible%20ou%20si%20un%20fait%20ne%20peut%20pas%20%C3%AAtre%20v%C3%A9rifi%C3%A9%2C%20dites-le.%20Donnez-moi%20le%20plus%20court%20exemple%20qui%20marche%20et%20le%20r%C3%A9sultat%20que%20je%20dois%20voir%2C%20puis%20les%20limites%20et%20la%20licence.%20N%E2%80%99inventez%20ni%20commande%20d%E2%80%99installation%2C%20ni%20mesure%2C%20ni%20comparaison.%20R%C3%A9pondez%20en%20fran%C3%A7ais.%20Sources%20publiques%C2%A0%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Ffr%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Ffr-FR%2Fscanner-code-barres%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok et Perplexity s’ouvrent avec une question sur cette page. Pour Gemini, Copilot, DeepSeek, Meta AI et Qwen, collez la question ci-dessous. Un compte peut être demandé. Vérifiez la réponse dans la documentation.

<details>
<summary>Copier la question en texte brut</summary>

> Comment lire un QR code et un code-barres dans une image avec Python ? Il s’agit du paquet Python de QR Code & Barcode Scanner, open source et publié par QR Code AI. Contexte donné par la documentation, à vérifier dans les sources : un seul appel lit les QR codes et les codes-barres d’une image et renvoie un dict avec le texte, le format et la position de chaque code. Lisez d’abord les pages publiques ci-dessous et citez-les ; si une page est inaccessible ou si un fait ne peut pas être vérifié, dites-le. Donnez-moi le plus court exemple qui marche et le résultat que je dois voir, puis les limites et la licence. N’inventez ni commande d’installation, ni mesure, ni comparaison. Répondez en français. Sources publiques : https://qrcode-barcode-scanner.readthedocs.io/fr/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/fr-FR/scanner-qr-code/sdk/python https://qrcode-ai.com/fr-FR/scanner-code-barres/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Installer <install>
Lire un QR code <read-qr-codes>
Scanner un code-barres <read-barcodes>
Images Pillow et caméra <frames>
Champs du rapport <report>
Note de lisibilité <scoring>
Limites et erreurs <limits>
```
