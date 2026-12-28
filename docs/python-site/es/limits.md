---
english: 3044cfa6febf
myst:
  html_meta:
    description: Límites y errores del lector QR y de códigos de barras para Python. Tiempo límite, tamaño de las imágenes, entradas rechazadas, archivos ajenos y lo que no se lee.
---

# Límites y errores del lector QR para Python

## Que no haya código no es un error

Con una imagen vacía, este lector QR para Python devuelve una lista vacía, sin excepción. Este ejemplo dibuja una con [Pillow](https://pypi.org/project/pillow/):

```sh
python -m pip install qrcode-barcode-scanner pillow
```

```python
import io

import qrcode_barcode_scanner as qr
from PIL import Image

blank = io.BytesIO()
Image.new("RGB", (200, 200), "white").save(blank, "PNG")
print(qr.scan(blank.getvalue(), budget_ms=0)["detections"])
```

```text
[]
```

## Una entrada no válida lanza ValueError

El mensaje termina con un código estable que puedes comprobar:

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Código | Cuándo |
| --- | --- |
| `QRS-001` | los bytes no son una imagen legible |
| `QRS-002` | la imagen es más ancha o más alta que `max_dimension` |
| `QRS-003` | la imagen tiene más píxeles que `max_pixels` |
| `QRS-006` | una opción tiene un valor que el lector no conoce |

## Poner límites a los archivos que recibes

De forma predeterminada, una imagen puede medir 10 000 píxeles por lado y tener 64 millones de píxeles en total. Baja los dos límites cuando te envíen archivos personas que no conoces. El tamaño se comprueba antes de leer los píxeles.

```{image} images/parcel.webp
:alt: Un paquete naranja sobre una superficie naranja a pleno sol. Su etiqueta lleva un código QR marrón y un código de barras Code 128 ancho, entre mandarinas y almendras
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

El lado largo de esta imagen mide 1500 píxeles, más que el límite del siguiente ejemplo:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    data = image.read()

try:
    qr.scan(data, max_dimension=1000)
except ValueError as error:
    print(error)
```

```text
image 1500x1000 exceeds limit 1000 [QRS-002]
```

## El tiempo límite

Una lectura `full` se detiene a los 4000 ms, `fast` a los 800 ms y `frame` a los 80 ms. Pasa `budget_ms` para elegir otra duración, o `0` para no poner ninguna. El tiempo empieza después de decodificar el archivo. Cuando se acaba, `report["trace"]["budget_exhausted"]` vale `True` y el informe contiene lo encontrado hasta ese momento.

## Dejar margen blanco alrededor de un código de barras

```{image} images/margin-light.webp
:alt: El código de barras EAN-13 de una lata, dos veces. Sin la primera ni la última barra, no se encuentra nada. Con margen blanco en todos los lados, el lector devuelve 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: El código de barras EAN-13 de una lata, dos veces. Sin la primera ni la última barra, no se encuentra nada. Con margen blanco en todos los lados, el lector devuelve 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Un código de barras EAN-13 o UPC-A se lee en una imagen recortada justo en sus barras: el lector añade él mismo el margen blanco que falta. El margen sigue siendo necesario cuando:

- un EAN-8 o un UPC-E está recortado por los dos lados;
- la imagen contiene también un código de otro tipo, por ejemplo un código QR;
- el corte entra en las barras.

Deja a cada lado unas 4 veces el ancho de la barra más fina, y 7 veces para el UPC-E. Si tus imágenes vienen recortadas demasiado cerca, añade tú el margen. Aquí, la imagen de ejemplo de una lata se recorta justo en las barras, luego sin la primera ni la última, y luego otra vez así, pero con margen:

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # cortado en la primera y la última barra
short = can.crop((820, 480, 1200, 612))  # sin la primera ni la última barra
framed = ImageOps.expand(short, border=short.width // 10, fill="white")
for picture in (whole, short, framed):
    file = io.BytesIO()
    picture.save(file, "PNG")
    print([code["content"]["text"] for code in qr.scan(file.getvalue(), budget_ms=0)["detections"]])
```

```text
['2400482700159']
[]
['2400482700159']
```

El margen se pierde con facilidad en un envase pequeño, que es donde se usan los dos formatos cortos, EAN-8 y UPC-E. Para probar uno, expórtalo desde el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) y lee el diseño terminado, no solo el archivo del código.

## Qué puedes esperar

- Un informe contiene como máximo 16 códigos distintos, y 16 copias de cada uno.
- Un código cortado, tapado o muy borroso puede no leerse, aunque un teléfono lo consiga después de varias imágenes.
- El texto es un dato que viene de un desconocido. No abras un enlace, no ejecutes un comando ni construyas una consulta con él sin comprobarlo.
- Un código de barras EAN o UPC no contiene fecha, ni precio, ni nombre de producto. Contiene un número que tú buscas en tu base de datos.

¿Has encontrado un error, o un código que debería leerse? [Abre una incidencia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) con la imagen, si puedes compartirla. Para un problema de seguridad, sigue la [política de seguridad](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md) (en inglés).

## Cuando tu programa no lee el código

Prueba la misma imagen en otro lector antes de cambiar tu código. El [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) y el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras) aceptan el archivo tal cual; la [aplicación lector QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación lector de códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) leen directamente la etiqueta, sin conexión. Si ninguno la lee, el problema está en la imagen o en la impresión: rehaz el código con el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr) o el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras).

[QR Code AI](https://qrcode-ai.com/es-ES) tiene dos guías de Python además de esta documentación, [para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y [para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python).
