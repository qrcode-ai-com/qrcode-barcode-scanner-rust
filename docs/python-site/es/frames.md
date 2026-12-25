---
english: 737bd767a68f
myst:
  html_meta:
    description: Escanea una imagen de Pillow, un array de NumPy o la imagen de una cámara en Python. Los códigos QR y de barras se leen en los píxeles RGBA, sin archivo temporal.
---

# Escanear una imagen de Pillow o de una cámara en Python

Para escanear en Python una imagen que ya está en memoria, pasa sus píxeles a `scan_frame()`. La función recibe bytes RGBA, un ancho y un alto, y devuelve el mismo informe que `scan()`. Este ejemplo abre la imagen de ejemplo de un paquete con [Pillow](https://pypi.org/project/pillow/).

```{image} images/parcel.webp
:alt: Un paquete naranja sobre una superficie naranja a pleno sol. Su etiqueta lleva un código QR marrón y un código de barras Code 128 ancho, entre mandarinas y almendras
:class: photo
:width: 1280
:height: 854
```

Instala los dos paquetes y descarga la imagen:

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("parcel.jpg").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrcode-ai.com/es-ES
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: Una tarjeta de embarque vista en el encuadre de una cámara, con su código Aztec rodeado, junto a la llamada que pasa los píxeles, el ancho y el alto, y el texto obtenido
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: Una tarjeta de embarque vista en el encuadre de una cámara, con su código Aztec rodeado, junto a la llamada que pasa los píxeles, el ancho y el alto, y el texto obtenido
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Pasar cuatro bytes por píxel

Hacen falta exactamente `width * height * 4` bytes: rojo, verde, azul y alfa. Una imagen con tres bytes por píxel se rechaza, y el mensaje da las dos longitudes:

```python
rgb = frame.convert("RGB")
try:
    qr.scan_frame(rgb.tobytes(), rgb.width, rgb.height)
except ValueError as error:
    print(error)
```

```text
buffer length 4500000 does not match expected 6000000 [QRS-004]
```

Con Pillow, `convert("RGBA")` lo resuelve. Una imagen de OpenCV es un array de NumPy en orden BGR: usa `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)` y pasa después `frame.tobytes()`, con `frame.shape[1]` como ancho y `frame.shape[0]` como alto.

## Leer un flujo de vídeo sin repetir

Una cámara muestra la misma etiqueta en muchas imágenes. Recuerda lo que ya has leído, por formato y por bytes, y actúa una sola vez:

```python
empty = Image.new("RGBA", frame.size, "white")
seen = set()

for picture in (empty, frame, frame):
    report = qr.scan_frame(picture.tobytes(), picture.width, picture.height, budget_ms=0)
    for code in report["detections"]:
        key = (code["symbology"], code["content"]["raw"])
        if key not in seen:
            seen.add(key)
            print("new:", code["content"]["text"])

print(report["score"])
```

```text
new: https://qrcode-ai.com/es-ES
new: STOCK-4827
None
```

La tercera imagen no muestra nada. La nota es `None` porque el perfil `frame`, el predeterminado de `scan_frame()`, lee un código sin evaluarlo. Vacía `seen` cuando llegue el artículo siguiente.

Para ganar tiempo, indica los formatos que esperas con `formats=["qr_code"]`, o pasa solo la parte de la imagen donde está la etiqueta, con `frame.crop((left, top, right, bottom))`.

## Elegir un perfil

| Perfil | Para qué | Tiempo límite |
| --- | --- | --- |
| `full` (predeterminado en `scan`) | una imagen, con la nota completa | 4000 ms |
| `fast` | un archivo enviado, cuando el tiempo importa | 800 ms |
| `frame` (predeterminado en `scan_frame`) | una imagen de cámara entre muchas, sin nota | 80 ms |

`budget_ms` sustituye el tiempo del perfil, y `budget_ms=0` quita el límite, como en los ejemplos de esta página. En un bucle en directo, quédate con los 80 ms del perfil `frame`: un código que falla en una imagen puede leerse en la siguiente.

El paquete no abre la cámara: las imágenes las da tu programa. Para ver cómo se comporta una lectura en directo antes de escribir tu propio lector, abre la cámara de tu equipo en el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o en el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras).

Un lector con cámara ya terminado te ayuda a ajustar el tuyo. En un teléfono, la [aplicación de lectura de códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación de lectura de códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) ponen una marca en cada código visible, hasta 16 a la vez.

Para grabar un código cuyo texto conoces, [crea un código QR](https://qrcode-ai.com/es-ES/generador-qr) o [crea un código de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras). [QR Code AI](https://qrcode-ai.com/es-ES) explica también el paquete en dos guías cortas, [los códigos QR en Python](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y [los códigos de barras en Python](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python).
