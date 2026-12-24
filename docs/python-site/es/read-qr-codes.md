---
english: fe4135b542fc
myst:
  html_meta:
    description: Escanear un código QR con Python a partir de una imagen, sin conexión. Obtén el texto, el nombre y la contraseña de un wifi y las cuatro esquinas del código en píxeles.
---

# Escanear un código QR con Python, desde una imagen

Para escanear un código QR con Python, pasa los bytes de un archivo PNG, JPEG, WebP o GIF a `scan()`. Aquí tienes, para probar, la tarjeta del wifi de una cafetería.

```{image} ../images/photo-wifi-card.webp
:alt: Una tarjeta naranja con un código QR para el wifi de una cafetería, al sol, junto a una flor naranja, una taza de café y un cruasán
:class: photo
:width: 1200
:height: 800
```

Instala el lector y descarga la foto:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/wifi-card.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("wifi-card.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

## Obtener los campos y no solo el texto

`payload` contiene lo que significa el texto. En un código de wifi, son el nombre de la red, la contraseña y el tipo de seguridad:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

Para tu propia red puedes [crear un código QR de wifi](https://qrcode-ai.com/es-ES/generador-qr) como este. Una tarjeta de contacto funciona igual.

```{image} ../images/photo-contact-card.webp
:alt: Una acreditación en una funda transparente sobre una pared verde, con el nombre Nina Fiore y un código QR verde oscuro
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o contact-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/contact-card.jpg
```

```python
with open("contact-card.jpg", "rb") as image:
    contact = qr.scan(image.read())["detections"][0]["payload"]

print(contact["kind"], "|", contact["name"], "|", contact["tel"], "|", contact["email"])
```

```text
me_card | Fiore,Nina | +33639980077 | None
```

Un campo que no está en el código vale `None`, como `email` aquí. Los teléfonos también guardan un formato de contacto más largo, la vCard: su tipo es `v_card`, y `payload["raw"]` contiene la tarjeta entera.

Los demás tipos son `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` y `gs1_digital_link`. Un texto normal es de tipo `text`. Si aparece un tipo que no conoces, trátalo como texto.

## Saber dónde está el código

```{image} images/corners-light.webp
:alt: Un cartel de concierto con su código QR rodeado y las cuatro esquinas numeradas en sentido horario desde la superior izquierda, junto a las coordenadas de cada esquina en píxeles
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: Un cartel de concierto con su código QR rodeado y las cuatro esquinas numeradas en sentido horario desde la superior izquierda, junto a las coordenadas de cada esquina en píxeles
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Cada copia impresa de un código es una entrada de `occurrences`, con puntos en píxeles de la imagen original. La siguiente foto muestra una acreditación y una caja con el mismo código QR, y un código de barras Code 128 en la caja.

```{image} ../images/photo-badge-and-box.webp
:alt: Una acreditación violeta y una caja de bienvenida naranja sobre una mesa lila. Las dos llevan el mismo código QR, y la caja tiene además un código de barras Code 128
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o badge-and-box.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/badge-and-box.jpg
```

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrcode-ai.com/qr-code-scanner 2 quad
code128 482700 1 segment
```

Un código QR da un `quad`, sus cuatro esquinas en sentido horario. Un código de barras da un `segment`, dos puntos de la línea que se ha leído.

## Leer solo códigos QR

Indica los formatos que esperas. Los demás lectores no se ejecutan:

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
Un código QR puede contener cualquier texto, incluido el enlace a un sitio peligroso. El lector nunca abre un enlace. Muestra la dirección a una persona, o compruébala, antes de que tu programa la abra.
:::

## Cuando no se encuentra ningún código QR

Una imagen sin códigos da una lista vacía, no una excepción. Compruébalo antes de tomar la primera entrada:

```python
def first_text(data):
    codes = qr.scan(data, formats=["qr_code"])["detections"]
    return codes[0]["content"]["text"] if codes else None

with open("wifi-card.jpg", "rb") as image:
    print(first_text(image.read()))
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

Si la imagen sí muestra un código, revisa tres cosas. El margen vacío que rodea el código debe estar en la imagen. El código debe verse nítido al tamaño que envías. Y la lectura debe haber terminado: si `report["trace"]["budget_exhausted"]` vale `True`, vuelve a leer con `budget_ms=0`. La guía enseña cada causa con fotos, en [por qué no se lee un código QR o de barras](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) (en inglés).

## Preparar un código de prueba

Con el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr), haz un código para una dirección que conozcas, un número de teléfono, un archivo o una cita, y compara el texto que escribiste con el que se ha leído. El [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) te da una segunda lectura del mismo archivo.

Un código ya impreso se lee con el teléfono: la [aplicación para escanear códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) muestra la dirección completa antes de abrir nada, y la [aplicación para escanear códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app) lee el número del producto que está al lado. Para ese número tienes también el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras), y puedes [crear un código de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) para tus pruebas.

Estas herramientas son de [QR Code AI](https://qrcode-ai.com/es-ES). Su [guía de Python para leer códigos QR](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y su [guía de Python para leer códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python) explican la primera lectura de otra manera.
