---
english: f00e6dcafb11
myst:
  html_meta:
    description: Lector QR y lector de códigos de barras para Python. Instala un wheel, llama a scan() con una imagen y obtén el texto, el formato y la posición de cada código.
---

# Lector QR y de códigos de barras para Python

Este lector QR se usa desde tu programa en Python: una sola llamada lee los códigos QR y los códigos de barras de una imagen. Te da el texto exacto, el formato y la posición de cada código: QR, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 y otros. El decodificador va dentro del wheel. No tienes que instalar ninguna biblioteca del sistema, y ninguna imagen sale de tu equipo.

```sh
python -m pip install qrcode-barcode-scanner
```

## Tu primera lectura

Descarga la imagen de ejemplo de un paquete. Su etiqueta lleva un código QR y un código de barras Code 128:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
```

```{image} images/parcel.webp
:alt: Un paquete naranja sobre una superficie naranja a pleno sol. Su etiqueta lleva un código QR marrón y un código de barras Code 128 ancho, entre mandarinas y almendras
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Después, léela:

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

Se muestran los dos textos:

```text
qr_code https://qrcode-ai.com/es-ES
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: Cinco códigos en una mesa de mercado roja, un QR, un Data Matrix, un Aztec, un EAN-13 y un Code 128, cada uno marcado donde el lector lo ha medido, junto a la llamada de Python y los cinco textos obtenidos
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: Cinco códigos en una mesa de mercado roja, un QR, un Data Matrix, un Aztec, un EAN-13 y un Code 128, cada uno marcado donde el lector lo ha medido, junto a la llamada de Python y los cinco textos obtenidos
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

La misma llamada lee los códigos de una imagen: aquí, cinco formatos en una mesa de mercado, entre tomates y aceitunas. Es una de las cinco [imágenes de prueba en español](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/es) que puedes descargar y leer.

Para probar sin instalar nada, abre el [cuaderno en español en Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.es.ipynb) o [en Binder](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.16.0?urlpath=doc/tree/examples/notebooks/scan-images.es.ipynb): lee estas imágenes y después la tuya.

Una imagen sin códigos no es un error: `report["detections"]` es una lista vacía. Si aun así ves un código en la imagen, consulta [por qué no se lee un código QR o de barras](https://qrcode-ai-com.github.io/es/codigo-qr-no-funciona/).

## El vídeo, en 37 segundos

Este vídeo lee una imagen en Python y después toda una carpeta en un cuaderno: diez imágenes, once códigos, una tabla. Tiene música y ninguna voz. Las palabras de la pantalla están en inglés, con subtítulos en español.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=es&amp;cc_lang_pref=es&amp;cc_load_policy=1" title="Leer códigos QR y códigos de barras de una imagen en Python (un solo pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

El reproductor es de YouTube. También puedes [ver el vídeo en YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## Qué leer después

- [Instalar](install.md): versiones de Python, sistemas y versión fija
- [Leer un código QR](read-qr-codes.md): enlaces, códigos de wifi y posiciones
- [Leer un código de barras](read-barcodes.md): EAN, UPC y Code 128, sin perder los ceros iniciales
- [Leer una imagen de Pillow o de una cámara](frames.md): píxeles en lugar de un archivo
- [Los campos del informe](report.md): qué contiene cada clave
- [La nota de legibilidad](scoring.md): cómo se leerá un código una vez impreso
- [Límites y errores](limits.md): tiempo, tamaño y entradas rechazadas

## Probar sin escribir código

¿No sabes si una foto se puede leer? Ábrela en el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o en el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras): los dos leen la imagen en tu navegador. Para leer con el teléfono tienes la [aplicación lector QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación lector de códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app), para iPhone y Android.

También puedes preparar imágenes de prueba con un contenido que ya conoces. [Crea un código QR](https://qrcode-ai.com/es-ES/generador-qr) para una dirección web, una red wifi, un contacto o un archivo. Para una referencia de almacén, un EAN o un UPC, usa el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras).

[QR Code AI](https://qrcode-ai.com/es-ES) tiene además una guía corta del [SDK de Python para códigos QR](https://qrcode-ai.com/es-ES/lector-qr/sdk/python) y otra del [SDK de Python para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python). Para otros lenguajes y herramientas hay guías que te ayudan a [leer códigos QR](https://qrcode-ai.com/es-ES/lector-qr/integrations) y a [leer códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/integrations) en tus programas.

<!-- qrcode-ai-readme-actions:v2 -->

### Preguntar a una IA

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=%C2%BFC%C3%B3mo%20leo%20un%20c%C3%B3digo%20QR%20y%20un%20c%C3%B3digo%20de%20barras%20de%20una%20imagen%20con%20Python%3F%20Se%20trata%20del%20paquete%20de%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20abierto%20y%20publicado%20por%20QR%20Code%20AI.%20Contexto%20de%20la%20documentaci%C3%B3n%2C%20que%20debes%20comprobar%20en%20las%20fuentes%3A%20una%20sola%20llamada%20lee%20los%20c%C3%B3digos%20QR%20y%20de%20barras%20de%20una%20imagen%20y%20devuelve%20un%20dict%20con%20el%20texto%2C%20el%20formato%20y%20la%20posici%C3%B3n%20de%20cada%20c%C3%B3digo.%20Lee%20primero%20las%20p%C3%A1ginas%20p%C3%BAblicas%20de%20abajo%20y%20c%C3%ADtalas%3B%20si%20no%20puedes%20abrir%20una%20p%C3%A1gina%20o%20comprobar%20un%20dato%2C%20dilo.%20Dame%20el%20ejemplo%20m%C3%A1s%20corto%20que%20funcione%20y%20el%20resultado%20que%20debo%20ver%2C%20y%20despu%C3%A9s%20los%20l%C3%ADmites%20y%20la%20licencia.%20No%20inventes%20comandos%20de%20instalaci%C3%B3n%2C%20medidas%20ni%20comparaciones.%20Responde%20en%20espa%C3%B1ol.%20Fuentes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fes%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-qr%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=%C2%BFC%C3%B3mo%20leo%20un%20c%C3%B3digo%20QR%20y%20un%20c%C3%B3digo%20de%20barras%20de%20una%20imagen%20con%20Python%3F%20Se%20trata%20del%20paquete%20de%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20abierto%20y%20publicado%20por%20QR%20Code%20AI.%20Contexto%20de%20la%20documentaci%C3%B3n%2C%20que%20debes%20comprobar%20en%20las%20fuentes%3A%20una%20sola%20llamada%20lee%20los%20c%C3%B3digos%20QR%20y%20de%20barras%20de%20una%20imagen%20y%20devuelve%20un%20dict%20con%20el%20texto%2C%20el%20formato%20y%20la%20posici%C3%B3n%20de%20cada%20c%C3%B3digo.%20Lee%20primero%20las%20p%C3%A1ginas%20p%C3%BAblicas%20de%20abajo%20y%20c%C3%ADtalas%3B%20si%20no%20puedes%20abrir%20una%20p%C3%A1gina%20o%20comprobar%20un%20dato%2C%20dilo.%20Dame%20el%20ejemplo%20m%C3%A1s%20corto%20que%20funcione%20y%20el%20resultado%20que%20debo%20ver%2C%20y%20despu%C3%A9s%20los%20l%C3%ADmites%20y%20la%20licencia.%20No%20inventes%20comandos%20de%20instalaci%C3%B3n%2C%20medidas%20ni%20comparaciones.%20Responde%20en%20espa%C3%B1ol.%20Fuentes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fes%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-qr%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=%C2%BFC%C3%B3mo%20leo%20un%20c%C3%B3digo%20QR%20y%20un%20c%C3%B3digo%20de%20barras%20de%20una%20imagen%20con%20Python%3F%20Se%20trata%20del%20paquete%20de%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20abierto%20y%20publicado%20por%20QR%20Code%20AI.%20Contexto%20de%20la%20documentaci%C3%B3n%2C%20que%20debes%20comprobar%20en%20las%20fuentes%3A%20una%20sola%20llamada%20lee%20los%20c%C3%B3digos%20QR%20y%20de%20barras%20de%20una%20imagen%20y%20devuelve%20un%20dict%20con%20el%20texto%2C%20el%20formato%20y%20la%20posici%C3%B3n%20de%20cada%20c%C3%B3digo.%20Lee%20primero%20las%20p%C3%A1ginas%20p%C3%BAblicas%20de%20abajo%20y%20c%C3%ADtalas%3B%20si%20no%20puedes%20abrir%20una%20p%C3%A1gina%20o%20comprobar%20un%20dato%2C%20dilo.%20Dame%20el%20ejemplo%20m%C3%A1s%20corto%20que%20funcione%20y%20el%20resultado%20que%20debo%20ver%2C%20y%20despu%C3%A9s%20los%20l%C3%ADmites%20y%20la%20licencia.%20No%20inventes%20comandos%20de%20instalaci%C3%B3n%2C%20medidas%20ni%20comparaciones.%20Responde%20en%20espa%C3%B1ol.%20Fuentes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fes%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-qr%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=%C2%BFC%C3%B3mo%20leo%20un%20c%C3%B3digo%20QR%20y%20un%20c%C3%B3digo%20de%20barras%20de%20una%20imagen%20con%20Python%3F%20Se%20trata%20del%20paquete%20de%20Python%20de%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20abierto%20y%20publicado%20por%20QR%20Code%20AI.%20Contexto%20de%20la%20documentaci%C3%B3n%2C%20que%20debes%20comprobar%20en%20las%20fuentes%3A%20una%20sola%20llamada%20lee%20los%20c%C3%B3digos%20QR%20y%20de%20barras%20de%20una%20imagen%20y%20devuelve%20un%20dict%20con%20el%20texto%2C%20el%20formato%20y%20la%20posici%C3%B3n%20de%20cada%20c%C3%B3digo.%20Lee%20primero%20las%20p%C3%A1ginas%20p%C3%BAblicas%20de%20abajo%20y%20c%C3%ADtalas%3B%20si%20no%20puedes%20abrir%20una%20p%C3%A1gina%20o%20comprobar%20un%20dato%2C%20dilo.%20Dame%20el%20ejemplo%20m%C3%A1s%20corto%20que%20funcione%20y%20el%20resultado%20que%20debo%20ver%2C%20y%20despu%C3%A9s%20los%20l%C3%ADmites%20y%20la%20licencia.%20No%20inventes%20comandos%20de%20instalaci%C3%B3n%2C%20medidas%20ni%20comparaciones.%20Responde%20en%20espa%C3%B1ol.%20Fuentes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fes%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-qr%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fes-ES%2Flector-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok y Perplexity se abren con una pregunta sobre esta página. En Gemini, Copilot, DeepSeek, Meta AI y Qwen, pega la pregunta de abajo. Es posible que te pidan una cuenta. Comprueba la respuesta en la documentación.

<details>
<summary>Copiar la pregunta como texto</summary>

> ¿Cómo leo un código QR y un código de barras de una imagen con Python? Se trata del paquete de Python de QR Code & Barcode Scanner, de código abierto y publicado por QR Code AI. Contexto de la documentación, que debes comprobar en las fuentes: una sola llamada lee los códigos QR y de barras de una imagen y devuelve un dict con el texto, el formato y la posición de cada código. Lee primero las páginas públicas de abajo y cítalas; si no puedes abrir una página o comprobar un dato, dilo. Dame el ejemplo más corto que funcione y el resultado que debo ver, y después los límites y la licencia. No inventes comandos de instalación, medidas ni comparaciones. Responde en español. Fuentes públicas: https://qrcode-barcode-scanner.readthedocs.io/es/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/es-ES/lector-qr/sdk/python https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Instalar <install>
Leer un código QR <read-qr-codes>
Leer un código de barras <read-barcodes>
Pillow y cámara <frames>
Campos del informe <report>
Nota de legibilidad <scoring>
Límites y errores <limits>
```
