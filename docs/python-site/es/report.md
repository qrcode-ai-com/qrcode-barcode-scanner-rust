---
english: 43c05ff3f9a0
myst:
  html_meta:
    description: Todos los campos del informe de lectura en Python. Códigos encontrados, texto exacto y bytes, significado, posición, nota, consejos, pasos y versiones, con valores reales.
---

# Informe del lector QR y de códigos de barras en Python

En Python, cada lectura de un código QR o de barras devuelve un simple `dict` con cinco claves, tanto con `scan()` como con `scan_frame()`. Esta página recorre el informe de un paquete cuya etiqueta lleva un código QR y un código de barras Code 128.

```{image} images/parcel.webp
:alt: Un paquete naranja sobre una superficie naranja a pleno sol. Su etiqueta lleva un código QR marrón y un código de barras Code 128 ancho, entre mandarinas y almendras
:class: photo
:width: 1280
:height: 854
```

Instala el lector y descarga la imagen:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read(), budget_ms=0)

print(sorted(report))
```

```text
['detections', 'hints', 'score', 'trace', 'versions']
```

| Clave | Qué contiene |
| --- | --- |
| `detections` | una entrada por cada contenido distinto, 16 como máximo. Vacía si no se encuentra ningún código |
| `score` | la nota del primer código, o `None` si no se ha evaluado. Consulta [la nota de legibilidad](scoring.md) |
| `hints` | qué cambiar para mejorar la nota |
| `trace` | los pasos de la lectura, su duración y si el tiempo límite la detuvo |
| `versions` | la versión del lector y la del formato del informe |

## Un código encontrado

```{image} images/report-light.webp
:alt: Un paquete naranja con su código QR numerado 1 y su código de barras numerado 2, junto a la entrada de cada uno en el informe: formato, texto, tipo y geometría
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: Un paquete naranja con su código QR numerado 1 y su código de barras numerado 2, junto a la entrada de cada uno en el informe: formato, texto, tipo y geometría
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

```python
code = report["detections"][1]
print(code["symbology"])
print(code["content"])
print(code["payload"])
```

```text
code128
{'charset': 'utf8', 'raw': 'U1RPQ0stNDgyNw==', 'symbology_identifier': ']C0', 'text': 'STOCK-4827'}
{'kind': 'text'}
```

| Campo | Qué contiene |
| --- | --- |
| `symbology` | el formato del código, como `qr_code` o `ean13` |
| `content.text` | el texto del código |
| `content.raw` | los bytes que hay detrás del texto, en base64. Úsalos cuando `charset` valga `unknown` |
| `payload` | lo que significa el texto: su tipo, `kind`, y campos como `url`, `ssid` o `gtin` |
| `occurrences` | dónde está cada copia impresa, en píxeles de la imagen original, y en una imagen en color su `red_ratio`: la luz roja de su parte oscura dividida entre la de su parte clara, `0.0` para negro sobre blanco; y en un código QR, lo que la imagen muestra ahí (`surface`): claro sobre oscuro o no, sus dos tonos y cuánto de su zona de silencio está libre en cada lado |
| `meta` | en un código QR, su versión, su nivel de corrección de errores y su máscara |

Para recuperar los bytes originales, decodifica `raw`:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## Lo que significa el texto

`payload["kind"]` te dice qué campos esperar:

| Tipo | Campos |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, la tarjeta o la cita completa |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | ninguno: usa `content["text"]` |

Cada campo pertenece a un tipo. Pedir el número de producto a una etiqueta de almacén falla, porque esa etiqueta es un texto normal:

```python
try:
    print(code["payload"]["gtin"])
except KeyError as error:
    print("no field", error)

print(code["payload"].get("gtin"))
```

```text
no field 'gtin'
None
```

Usa `.get()`, o mira primero el tipo. Si aparece un tipo que no conoces, trátalo como texto: una versión nueva puede añadir otros.

Para probar una rama de tu programa, [crea un código QR](https://qrcode-ai.com/es-ES/generador-qr) de ese tipo. Un SMS preparado da `sms`, un número de teléfono da `tel`, un correo listo para enviar da `email` y un lugar en el mapa da `geo`. Esto vale cuando el código contiene los propios datos. Un código que pasa por un enlace corto, para poder cambiar su destino después de imprimirlo, da `url`.

## Guardar el informe

El informe solo tiene diccionarios, listas, textos y números, así que `json` lo escribe tal cual:

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 323.5, "y": 659.5}, {"x": 819.5, "y": 659.5}], "reader": "rxing"}
```

Los puntos están en píxeles de la imagen leída. Un código de barras tiene dos, los extremos de la línea que se ha leído; un código QR o un Data Matrix tiene sus cuatro esquinas.

## ¿Ha terminado la lectura?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 7, 'scanner': '0.16.0', 'score_contract': 6}
```

Cuando `budget_exhausted` vale `True`, ha faltado tiempo. Una lista vacía significa entonces «sin terminar» y no «sin códigos».

Las versiones nuevas añaden campos y nunca los quitan. Ignora las claves y los formatos que no conozcas. La [referencia del informe](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) y el [esquema JSON](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) dan todos los detalles (en inglés).

## Ver el mismo código en otro sitio

El informe está hecho para tu programa. Para enseñar a alguien lo que contiene un código, abre la imagen en el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o en el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras), o lee la etiqueta con la [aplicación para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) o la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app). Un texto escrito en el [generador de códigos QR](https://qrcode-ai.com/es-ES/generador-qr) o en el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) debe volver sin cambios en `content["text"]`: es una buena primera prueba para tu programa.

[QR Code AI](https://qrcode-ai.com/es-ES) publica este paquete. Sus guías empiezan por la instalación, [para leer códigos QR en Python](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y [para leer códigos de barras en Python](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python).
