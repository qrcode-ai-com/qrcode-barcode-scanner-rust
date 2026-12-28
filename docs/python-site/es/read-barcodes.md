---
english: 743723921518
myst:
  html_meta:
    description: Lector de códigos de barras en Python para EAN-13, UPC-A, Code 128, GS1-128 e ITF-14. Conserva los ceros iniciales y obtén el GTIN, el lote y el número de serie.
---

# Lector de códigos de barras en Python, desde una imagen

Para tener un lector de códigos de barras en Python basta con la misma llamada, `scan()`. Aquí lee una lata de refresco con un EAN-13, el código de barras de los productos de las tiendas.

```{image} ../images/photo-drink.webp
:alt: Una lata de refresco de naranja sanguina tumbada en una mesa roja, entre rodajas de naranja y cubitos de hielo, con un código de barras EAN-13 impreso en el lateral
:class: photo
:width: 1200
:height: 800
```

Instala el lector y descarga la imagen:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("drink.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["symbology"], code["content"]["text"])
```

```text
ean13 2400482700159
```

## Obtener el número del producto

Un código de barras EAN o UPC lleva un GTIN, el número que identifica un producto. Está en `payload` y siempre tiene 14 dígitos:

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

Los números que empiezan por un prefijo del 20 al 29, como este, los asigna una tienda a sus propios artículos. En ese caso, `payload` contiene `restricted_circulation`. El código de barras de un libro también es un EAN-13: sus 13 dígitos empiezan por 978 o 979 y son el ISBN. Para tus pruebas te sirve un libro cuyo ISBN conozcas.

## Conservar los ceros iniciales

```{image} images/barcode-light.webp
:alt: Una caja de cereales con un código de barras UPC-A, marcado donde se ha leído, junto a las líneas de Python que muestran su formato, sus 12 dígitos y su número de producto de 14 dígitos
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: Una caja de cereales con un código de barras UPC-A, marcado donde se ha leído, junto a las líneas de Python que muestran su formato, sus 12 dígitos y su número de producto de 14 dígitos
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

El UPC-A, el código de barras de los productos en Norteamérica, tiene 12 dígitos. El primero suele ser un cero, como en esta tarjeta regalo.

```{image} ../images/photo-gift-card.webp
:alt: Una tarjeta regalo verde y crema para diez cafés, con un código de barras UPC-A, junto a una taza de café en una mesa azul marino
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o gift-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/gift-card.jpg
```

```python
with open("gift-card.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

print(code["symbology"], code["content"]["text"], code["payload"]["gtin"])
print(int(code["content"]["text"]))
```

```text
upc_a 012345678905 00012345678905
12345678905
```

La segunda línea muestra el error: `int()` pierde el cero, y el número ya no coincide con tu catálogo. Guarda los dígitos como texto y compara los productos por `gtin`, que tiene 14 dígitos en todos los formatos. Para hacer más pruebas, escribe un número de producto en el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras), en EAN-13 o, para Norteamérica, en UPC-A.

## Leer una etiqueta Code 128

El Code 128 es habitual en las etiquetas de almacén y de envío, y admite letras. La etiqueta de este paquete lleva uno junto a un código QR.

```{image} images/parcel.webp
:alt: Un paquete naranja sobre una superficie naranja a pleno sol. Su etiqueta lleva un código QR marrón y un código de barras Code 128 ancho, entre mandarinas y almendras
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
```

```python
with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["code128", "ean13", "upc_a"])

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
code128 STOCK-4827
```

`formats` limita la lectura a los formatos indicados, por eso el código QR de la etiqueta no aparece. Sin esa opción se leen todos los formatos.

Los nombres son los del informe. Si escribes otro, la llamada lo rechaza y el mensaje enumera los nombres posibles:

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

Lo correcto es `ean13`. `qr.capabilities()["symbologies"]` da la lista completa.

## Obtener el lote y el número de serie de una caja

Un código de barras GS1-128 es un Code 128 con varios campos. Cada campo empieza por un número que indica lo que sigue: `01` para el producto, `10` para el lote, `21` para el número de serie. El lector los separa por ti.

```{image} ../images/photo-carton.webp
:alt: Una caja de cartón naranja con clementinas sobre un mantel naranja. Su etiqueta lleva un código de barras GS1-128 largo con el producto, el lote y el número de serie
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o carton.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/carton.jpg
```

```python
with open("carton.jpg", "rb") as image:
    code = qr.scan(image.read())["detections"][0]

for field in code["payload"]["elements"]:
    print(field["ai"], field["value"])
print(code["payload"]["conformant"])
```

```text
01 09506000134352
10 4827
21 0042
True
```

`conformant` vale `True` cuando todos los campos cumplen las reglas de GS1. Cuando vale `False`, `issues` dice qué regla no se cumple.

Un medicamento o una pieza pequeña suele llevar los mismos campos en un código cuadrado, un Data Matrix: las líneas de arriba también lo leen. Una caja que solo necesita su número de producto usa un ITF-14, que en el informe se llama `itf`. El [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) hace estos tres formatos para tus pruebas.

## Cuando no se encuentra ningún código de barras

- Mantén todas las barras en la imagen, con un margen blanco a cada lado. Un código de barras al que le falta una barra falla a menudo.
- Llena la foto con el código de barras. Las barras finas necesitan píxeles: acércate en lugar de usar el zoom.
- Lee la foto original, no su vista previa reducida.

El tamaño es una causa frecuente. El código de barras de la lata, al principio de esta página, mide 376 píxeles de ancho. Reducido a un tercio, ya no se encuentra:

```sh
python -m pip install pillow
```

```python
import io

from PIL import Image

with Image.open("drink.jpg") as image:
    small = image.convert("RGB").resize((500, 333))

file = io.BytesIO()
small.save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"])

file = io.BytesIO()
small.resize((1500, 1000)).save(file, "PNG")
print(qr.scan(file.getvalue(), budget_ms=0)["detections"][0]["content"]["text"])
```

```text
[]
2400482700159
```

La barra más fina de la copia pequeña mide más o menos un píxel. Aquí ha bastado con devolverla a su tamaño original, porque la copia es nítida. Una foto borrosa ha perdido las barras: repítela más de cerca.

¿No sabes de dónde viene el problema? Abre el archivo en el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras), o imprime un Code 128 cuyo contenido conozcas y léelo en su lugar.

En un almacén, un teléfono lo aclara antes que un archivo: la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) comprueba el dígito de control de un EAN o de un UPC, y la [aplicación para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) lee los códigos cuadrados de la misma etiqueta, sin conexión. Si necesitas un código cuadrado de prueba, hazlo con el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr) y compruébalo en el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr).

[QR Code AI](https://qrcode-ai.com/es-ES), que publica este paquete, tiene también una [guía de códigos de barras en Python](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python) y una [guía de códigos QR en Python](https://qrcode-ai.com/es-ES/lector-qr/sdk/python).
