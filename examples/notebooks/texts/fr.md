<!-- words
text = texte
payload = contenu
place = position
score = Note du premier QR code :
or = ou
size = Chaque image d’exemple fait 1500 pixels de large et 1000 de haut.
example = par exemple
no code = Aucun code trouvé.
set image = Écrivez le nom d’une image dans MY_IMAGE, puis relancez cette cellule.
finished = Aucun code trouvé, et le scan est allé au bout.
not an image = Pas une image :
coffee = Un café crème et un croissant sur une table en terrasse, au soleil, sans aucun code sur l’image
-->
<!-- cell: intro -->
{banner}

# Scanner un QR code et un code-barres avec Python

{colab}

{languages}

Ce notebook lit tous les QR codes et tous les codes-barres d’une image avec le paquet Python
[`qrcode-barcode-scanner`]({pypi}) {version}. Les deux premières cellules de code l’installent, puis
lisent un QR code et un code-barres Code 128 sur l’étiquette d’un colis. Le décodeur, écrit en Rust,
est dans le paquet, qui n’envoie vos images nulle part. Sur Colab, un fichier que vous ajoutez reste
sur la machine de ce service le temps de la session.

Pas de code à écrire ? Ouvrez votre image dans le [scanner QR code en ligne]({qr_scanner}) ou dans le
[lecteur de codes-barres en ligne]({bc_scanner}). Pour votre propre projet, suivez le guide
[lire des QR codes en Python]({qr_python}) ou le guide [lire des codes-barres en Python]({bc_python}).
Pour fabriquer vos images d’essai, [créez un QR code]({qr_create}) pour un lien, un Wi-Fi ou un
contact, ou prenez le [générateur de codes-barres]({bc_create}) pour un EAN ou un UPC.

Cette vidéo lit une image en Python, puis tout un dossier dans un notebook : dix images, onze codes, en
37 secondes. [Voir la vidéo sur YouTube]({film}), avec des sous-titres en français.

{poster}
<!-- cell: install-title -->
## 1. Installer le paquet

Un seul wheel, et aucun autre paquet à installer. Le message sur le redémarrage du noyau est normal
après une première installation : passez à l’étape 2.
<!-- cell: sample-title -->
## 2. Scanner un QR code et un code-barres

La cellule télécharge l’image d’un colis, vérifie que c’est le bon fichier, l’affiche, puis écrit ce
que le scanner lit sur l’étiquette.
<!-- cell: report-title -->
## 3. Lire le rapport

Un rapport est un `dict`. Chaque détection donne le format, le texte exact, le type de contenu et la
position du code dans l’image, en pixels : quatre coins pour un QR code, deux extrémités pour un
Code 128. La note dit si le QR code se scannera bien une fois imprimé.
<!-- cell: pick-title -->
## 4. Choisir une autre image et voir chaque code

Cinq images d’exemple portent de vrais codes. La cellule entoure chaque code lu, à partir des points du
rapport. Écrivez un autre nom dans `PICTURE` et relancez-la. La table de marché réunit cinq codes de
cinq formats.

{pictures}
<!-- cell: own-title -->
## 5. Scanner votre image

Ouvrez la liste des fichiers avec l’icône de dossier, à gauche, et déposez-y une image PNG, JPEG, WebP
ou GIF. Sur Colab, `from google.colab import files; files.upload()` dans une nouvelle cellule ouvre un
sélecteur de fichiers. Écrivez le nom du fichier ci-dessous, puis lancez la cellule. Un lien décodé
s’affiche en texte et n’est jamais ouvert.

Pour scanner à la main, prenez l’[application scanner QR code]({qr_app}) ou l’[application pour
codes-barres]({bc_app}), sur iPhone et Android. Toutes deux lisent les codes hors connexion et viennent
de [QR Code AI]({home}).
<!-- cell: scan-title -->
## 6. Choisir un profil

Prenez `full` pour une photo ou un fichier. `fast` saute les étapes longues de la lecture des QR codes
et donne une note partielle. `frame` ne fait que décoder, pour les images d’une caméra, sans note.
`budget_ms=0` retire la limite de temps.
<!-- cell: outcomes-title -->
## 7. Une image sans code, et un fichier qui n’est pas une image

Une image sans code donne une liste vide : c’est un résultat, pas une erreur. Si vous voyez pourtant un
code dans l’image, le [guide pour lire un code dans une photo]({guide}) donne quatre points à vérifier.
Des octets qui ne sont pas une image lèvent `ValueError` avec le code `QRS-001`.
<!-- cell: formats -->
## Les codes reconnus

{formats}

Des codes de formats différents dans une même image reviennent dans un seul rapport.
<!-- cell: more -->
## Pour aller plus loin

- [La documentation Python en français]({docs}) : installer, lire, traiter les erreurs
- [Les champs du rapport]({docs}report/), un par un
- [La note de lisibilité]({docs}scoring/) : comment elle se calcule
- [Le même moteur dans votre navigateur]({demo}), sans rien installer
- [Le projet sur GitHub, présenté en français]({readme})

Pour retirer le paquet de cette session, lancez `%pip uninstall --yes qrcode-barcode-scanner`.
