---
english: e3160594f6a0
myst:
  html_meta:
    description: Comprobar si un código QR se lee bien, con Python. Una nota de 0 a 100 para desenfoque, contraste, inclinación, giro, tamaño y luz, con un antes y un después.
---

# Comprobar con Python si un código QR se lee bien

Un código QR puede leerse en tu pantalla y fallar en un cartel. Con Python puedes comprobar cuánto margen le queda, con una nota de 0 a 100. El lector empeora la imagen de seis maneras y mira hasta dónde se sigue leyendo el código.

Aquí está el mismo cartel dos veces: una copia recién impresa y otra descolorida por el sol.

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o poster-clear.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-clear.jpg
curl -fsSL -o poster-faded.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/poster-faded.jpg
```

```python
import qrcode_barcode_scanner as qr

for name in ("poster-clear.jpg", "poster-faded.jpg"):
    with open(name, "rb") as image:
        report = qr.scan(image.read(), budget_ms=0)
    text = report["detections"][0]["content"]["text"]
    print(name, text, report["score"]["value"], report["score"]["grade"])
```

```text
poster-clear.jpg https://qrcode-ai.com 92 excellent
poster-faded.jpg https://qrcode-ai.com 55 fair
```

```{image} images/score-light.webp
:alt: El mismo cartel dos veces en una pared violeta. El recién impreso saca un 92, con cuatro de seis barras llenas. El descolorido saca un 55: su barra de contraste está vacía, y solo la del giro está llena
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: El mismo cartel dos veces en una pared violeta. El recién impreso saca un 92, con cuatro de seis barras llenas. El descolorido saca un 55: su barra de contraste está vacía, y solo la del giro está llena
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Hoy se leen los dos. La copia descolorida tiene menos margen, y `axes` muestra dónde lo pierde:

```python
for axis in report["score"]["axes"]:
    print(axis["axis"], axis["passed"], "of", axis["total"])
```

```text
resolution 3 of 5
blur 3 of 5
contrast 0 of 5
perspective 3 of 5
rotation 5 of 5
lighting 3 of 5
```

Por orden: tamaño, desenfoque, contraste, perspectiva, giro y luz.

## Qué dicen los números

| Nota | Valoración |
| --- | --- |
| 80 a 100 | `excellent` (excelente) |
| 70 a 79 | `good` (buena) |
| 60 a 69 | `acceptable` (suficiente) |
| 40 a 59 | `fair` (regular) |
| 0 a 39 | `poor` (baja) |

- La nota evalúa solo el primer código encontrado. Si la imagen tiene un código QR, es ese.
- `budget_ms=0` da a la lectura todo el tiempo que necesita, así que la misma imagen saca siempre la misma nota.
- `None` significa que el código no se ha evaluado. No es un cero. No se ha encontrado ningún código, se ha usado el perfil `frame` o ha faltado tiempo.
- La nota es una estimación por software. No sustituye a un verificador físico ni a un certificado ISO/IEC 15415.

## Mejorar un código débil

`hints` enumera lo que ayudaría:

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

Este consejo pide tinta más oscura o papel más claro. Imprimir más grande también da margen. Un código débil puede no tener ningún consejo: el lector no encontró entonces una causa en la imagen, y a menudo el código es pequeño dentro de una imagen grande. Después de un cambio, lee la imagen nueva y compara las dos notas. La nota es más útil cuando el código no está hecho solo de cuadrados negros. Un logotipo tapa una parte del código, y una imagen detrás baja el contraste: evalúa cada diseño antes de imprimirlo. Puedes rehacer el código en el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr) y probar una copia impresa con la [aplicación lector QR](https://qrcode-ai.com/es-ES/lector-qr/app).

## Confirmarlo en papel

La nota se mide en una imagen. Antes de una tirada grande, imprime una copia y léela con un teléfono, a la distancia a la que estarán tus lectores: la [aplicación para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) para un código QR, la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) para el código de barras de la misma etiqueta. El [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) y el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras) leen el archivo exportado sin Python.

Si la nota sigue baja, empieza de nuevo con un código limpio: el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr) y el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) de [QR Code AI](https://qrcode-ai.com/es-ES) dejan el margen vacío por ti. Las guías de [códigos QR en Python](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y de [códigos de barras en Python](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python) vuelven a la primera lectura.
