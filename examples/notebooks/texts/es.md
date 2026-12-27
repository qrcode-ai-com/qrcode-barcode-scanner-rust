<!-- words
text = texto
payload = contenido
place = posición
score = Nota del primer código QR:
or = o
size = Cada imagen de ejemplo mide 1500 píxeles de ancho y 1000 de alto.
example = por ejemplo
no code = No se ha encontrado ningún código.
set image = Escribe el nombre de una imagen en MY_IMAGE y vuelve a ejecutar esta celda.
finished = No se ha encontrado ningún código, y la lectura ha llegado hasta el final.
not an image = No es una imagen:
coffee = Un café con leche y un cruasán en una mesa al sol, sin ningún código en la imagen
-->
<!-- cell: intro -->
{banner}

# Leer códigos QR y códigos de barras con Python

{colab}

{languages}

Este cuaderno lee todos los códigos QR y todos los códigos de barras de una imagen con el paquete de
Python [`qrcode-barcode-scanner`]({pypi}) {version}. Las dos primeras celdas de código lo instalan y
leen un código QR y un código de barras Code 128 en la etiqueta de un paquete. El decodificador, escrito
en Rust, va dentro de la biblioteca, que no envía tus imágenes a ningún sitio. En Colab, un archivo que
añadas se queda en la máquina de ese servicio mientras dura la sesión.

¿No quieres escribir código? Abre tu imagen en el [lector QR en línea]({qr_scanner}) o en el
[lector de códigos de barras en línea]({bc_scanner}). Para tu propio proyecto tienes la guía para
[leer códigos QR con Python]({qr_python}) y la guía para
[leer códigos de barras con Python]({bc_python}). Para preparar imágenes de prueba,
[crea un código QR]({qr_create}) con un enlace, una red wifi o un contacto, o usa el
[generador de códigos de barras]({bc_create}) para un EAN o un UPC.

Este vídeo lee una imagen en Python y después toda una carpeta en un cuaderno: diez imágenes, once códigos, en
37 segundos. [Ver el vídeo en YouTube]({film}), con subtítulos en español.

{poster}
<!-- cell: install-title -->
## 1. Instalar el paquete

Un solo wheel, sin ningún otro paquete que instalar. El aviso sobre reiniciar el kernel es normal la
primera vez: sigue con el paso 2.
<!-- cell: sample-title -->
## 2. Leer un código QR y un código de barras

La celda descarga la imagen de un paquete, comprueba que es el archivo correcto, la muestra y escribe lo
que el lector encuentra en la etiqueta.
<!-- cell: report-title -->
## 3. Entender el informe

Un informe es un `dict`. Cada detección indica el formato, el texto exacto, el tipo de contenido y la
posición del código en la imagen, en píxeles: cuatro esquinas para un código QR, dos extremos para un
Code 128. La nota dice si el código QR se leerá bien una vez impreso.
<!-- cell: pick-title -->
## 4. Elegir otra imagen y ver cada código

Cinco imágenes de ejemplo llevan códigos reales. La celda rodea cada código leído con los puntos del
informe. Escribe otro nombre en `PICTURE` y vuelve a ejecutarla. La mesa del mercado reúne cinco códigos
de cinco formatos.

{pictures}
<!-- cell: own-title -->
## 5. Leer tu propia imagen

Abre la lista de archivos con el icono de carpeta, a la izquierda, y suelta ahí una imagen PNG, JPEG,
WebP o GIF. En Colab, `from google.colab import files; files.upload()` en una celda nueva abre un
selector de archivos. Escribe abajo el nombre del archivo y ejecuta la celda. Un enlace leído se muestra
como texto y nunca se abre.

Para leer con el teléfono tienes la [aplicación lector QR]({qr_app}) y la
[aplicación lector de códigos de barras]({bc_app}), para iPhone y Android. Las dos leen códigos sin
conexión y son de [QR Code AI]({home}).
<!-- cell: scan-title -->
## 6. Elegir un perfil

Usa `full` para una foto o un archivo. `fast` se salta los pasos largos de la lectura de códigos QR y da
una nota parcial. `frame` solo decodifica, para las imágenes de una cámara, y no da nota. `budget_ms=0`
quita el límite de tiempo.
<!-- cell: outcomes-title -->
## 7. Una imagen sin código y un archivo que no es una imagen

Una imagen sin código da una lista vacía: es un resultado, no un error. Si aun así ves un código en la
imagen, la [guía para leer un código en una foto]({guide}) te da cuatro cosas que comprobar. Unos bytes
que no son una imagen lanzan `ValueError` con el código `QRS-001`.
<!-- cell: formats -->
## Códigos que reconoce

{formats}

Los códigos de distintos formatos de una misma imagen llegan en un solo informe.
<!-- cell: more -->
## Qué leer después

- [La documentación de Python en español]({docs}): instalar, leer y tratar los errores
- [Los campos del informe]({docs}report/), uno por uno
- [La nota de legibilidad]({docs}scoring/): cómo se calcula
- [El mismo motor en tu navegador]({demo}), sin instalar nada
- [El proyecto en GitHub, presentado en español]({readme})

Para quitar el paquete de esta sesión, ejecuta `%pip uninstall --yes qrcode-barcode-scanner`.
