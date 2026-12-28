<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <b>Español</b>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Más idiomas</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/es-ES">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-es-dark.webp?v=87bf880dbdf9">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-es-light.webp?v=486870140ba2" alt="Un solo motor escrito en Rust lee el código QR de un cartel de concierto, el código de barras EAN-13 de una lata y el código Aztec de una tarjeta de embarque, para Rust, Node.js, el navegador, Python, Go, PHP y la línea de comandos" width="100%">
    </picture>
  </a>
</p>

# Lector QR y de códigos de barras, de código abierto

Un lector QR de código abierto para escanear códigos QR y códigos de barras desde tu ordenador o desde tu propio programa. Dale una foto, una captura de pantalla o la imagen de una cámara y te devuelve el texto, el formato y la posición de cada código. Es un comando, `qrscan`, y una biblioteca para JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin y Flutter. Todo se lee en tu dispositivo y ninguna imagen se envía a ningún sitio.

[![Versión](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=versi%C3%B3n&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licencia MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=licencia)](../../LICENSING.md)

[Inicio rápido](#inicio-rápido) · [Ejemplos con imágenes](#ejemplos-con-imágenes) · [Instalación](#instalación) · [Cámara](#escanear-con-la-cámara) · [Formatos](#formatos-compatibles) · [Errores](#errores-frecuentes) · [Preguntas](#preguntas-frecuentes)

## Para qué sirve

- **Paquetes y almacén.** La foto de una etiqueta te da el número del paquete y la referencia del artículo, sin teclear nada.
- **Productos de la tienda.** El EAN-13 de un producto, o el Data Matrix GS1 de una caja con su GTIN, su lote y su fecha de caducidad.
- **Entradas y tarjetas de embarque.** El texto de los códigos QR, Aztec y PDF417. Después, tu programa decide si la entrada es válida.
- **Carteles, cartas de restaurante y envases.** Antes de imprimir, compruebas que el código QR se sigue leyendo con su logotipo y sus colores.
- **Capturas de pantalla.** Sacas el enlace de un código QR que tienes en la pantalla, sin usar el móvil.

## Inicio rápido

<p align="center">
  <a href="../assets/scenes/es/parcel.jpg"><img src="../assets/scenes/es/parcel.jpg" alt="Un paquete naranja entre mandarinas y almendras. La etiqueta lleva un código QR marrón sobre fondo amarillo y, debajo, un código de barras largo" width="100%"></a>
</p>

La etiqueta de este paquete de mandarinas y almendras lleva un código QR y un código de barras. Instala `qrscan` con Homebrew, en macOS o Linux ([Windows y otros sistemas](#línea-de-comandos)), y lee la imagen:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/parcel.jpg
qrscan parcel.jpg --plain
```

Una sola lectura da los dos códigos, el enlace del código QR y la referencia del código de barras:

```text
qr_code	https://qrcode-ai.com/es-ES
code128	STOCK-4827
```

`--plain` escribe aquí una línea por código, con su formato y su texto. Sin `--plain`, `qrscan parcel.jpg` escribe el informe completo en JSON, con la posición de cada código en la imagen, y `qrscan parcel.jpg --pretty` muestra un resumen fácil de leer.

Para probarlo sin instalar nada, esta [página de demostración](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/es/) lee tus imágenes en el navegador, con el mismo motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/es/videos/rust-leer-codigos-qr-y-de-barras-imagen/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Mira cómo funciona el lector" width="640"></a>
</p>

**[Mira cómo funciona el lector](https://qrcode-ai-com.github.io/es/videos/rust-leer-codigos-qr-y-de-barras-imagen/)**<br>
Este video entra despacio en un solo escaneo: los cuadrados, las esquinas, las letras y qué pasa cuando cae jugo de cereza sobre el código. Con subtítulos.<!-- /qrcode-ai-readme-film:v1 -->

## Ejemplos con imágenes

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/es/market.jpg"><img src="../assets/scenes/es/market.jpg" alt="Un puesto de mercado visto desde arriba: tomates, pimientos, aceitunas, tres etiquetas y un tique de compra, con cinco códigos impresos" width="100%"></a>
      <p><b>Varios códigos a la vez</b><br>Tres etiquetas y un tique de compra: cinco códigos de cinco formatos.</p>
      <p>Código QR: <code>https://qrcode-ai.com/es-ES</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>CAJA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>PAGADO 14,50</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Un cartel descolorido en una pared violeta: el código QR ya solo es malva claro sobre crema" width="100%"></a>
      <p><b>Un código gastado</b><br>Un cartel que ha pasado meses al sol. La tinta ha perdido color, el código QR todavía se lee y su nota ha bajado a 55 sobre 100. <a href="../assets/samples/poster-clear.jpg">Recién impreso</a>, el cartel sacaba un 92.</p>
      <p>Código QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Una lata de refresco de naranja sanguina con un zorro dibujado y un código de barras nítido en el lateral" width="100%"></a>
      <p><b>Un código de barras nítido</b><br>Una lata de refresco de naranja sanguina, como en la caja del súper. El lector da las trece cifras:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Una taza de café y un cruasán en la mesa de una cafetería, al sol, sin ningún código" width="100%"></a>
      <p><b>Ningún código</b><br>Un café, un cruasán y nada que leer. La lista <code>detections</code> queda vacía y <code>qrscan</code> termina con el código de salida <code>1</code>: es una respuesta, no un fallo.</p>
    </td>
  </tr>
</table>

Para leer tú mismo la imagen del mercado, quita el límite de tiempo con `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/es/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Las ocho [imágenes de ejemplo](../assets/scenes/README.md) y el texto exacto de sus códigos están en el repositorio (en inglés).

## Instalación

Todos los paquetes llevan el mismo motor y devuelven un informe con la misma forma. La versión publicada es la 0.16.0.

### Línea de comandos

En macOS y Linux, el [repositorio de Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) instala el comando con `brew install qrcode-ai-com/tap/qrscan`. En Windows, usa el [repositorio de Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

También hay paquetes para Debian, Ubuntu, Fedora, Arch Linux, Nix y Termux: la [página de instalación](https://qrcode-ai-com.github.io/es/instalar-lector-codigos-barras/) da el comando de cada uno.

### JavaScript

Hay un paquete [para Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) y otro [para el navegador](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), en WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Con Node.js, lee la imagen del paquete:

```js
// scan.mjs
import { readFile } from "node:fs/promises";
import { scan } from "@qrcode-ai-com/qrcode-barcode-scanner";

const report = await scan(await readFile("parcel.jpg"), { profile: "fast" });
for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

```sh
node scan.mjs
```

En una página web, `file` es el archivo que elige el visitante, y no sale de su navegador:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

El [paquete de PyPI](https://pypi.org/project/qrcode-barcode-scanner/) se instala con `pip`:

```sh
pip install qrcode-barcode-scanner
```

```python
# scan.py
from pathlib import Path
import qrcode_barcode_scanner as qr

report = qr.scan(Path("parcel.jpg").read_bytes(), "fast")
for detection in report["detections"]:
    print(detection["symbology"], detection["content"]["text"])
```

```sh
python scan.py
```

### Rust

El motor es una [biblioteca publicada en crates.io](https://crates.io/crates/qrcode-barcode-scanner):

```sh
cargo init --name first-scan
cargo add qrcode-barcode-scanner
```

```rust
// src/main.rs
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read("parcel.jpg")?;
    let report = Scanner::default().scan(ImageInput::encoded(&image))?;

    for code in &report.detections {
        println!("{} {}", code.symbology.name(), code.content.text.escape_debug());
    }
    Ok(())
}
```

```sh
cargo run --release
```

### Contenedor Docker

La [imagen pública](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lee una foto de la carpeta actual sin conexión de red, en Linux AMD64 y ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplicaciones móviles y otros lenguajes

| Para | Instalación |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, con Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS y macOS, con Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# y .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Los paquetes de Go y PHP llaman al comando `qrscan`, que se instala antes. Para Android, añade el repositorio `https://jitpack.io` en Gradle. Para Flutter, Android e iOS, la [guía para elegir paquete](../guides/choosing-a-surface.mdx) (en inglés) dice en qué sistemas se ha probado cada uno.

Si prefieres partir de tu lenguaje de programación, las páginas en español del [SDK para leer códigos QR](https://qrcode-ai.com/es-ES/lector-qr/sdk) y del [SDK para leer códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/sdk) presentan cada paquete y un primer ejemplo de código.

### Editores, navegador y automatización

| Dónde | Qué haces allí |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner) y, para los editores compatibles, [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Clic derecho en una imagen del proyecto: aparece el texto de cada código<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/es-ES/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Leer un código QR o de barras que ves en una página, en una captura de pantalla o en un archivo |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Insertar en una nota el texto de los códigos de una imagen de tu bóveda |
| [WordPress](https://es.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Añadir un lector a una página de tu web, con un bloque o un shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Añadir un módulo de lectura a las páginas de tu web |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Detener una publicación si falta un código esperado en una imagen del repositorio |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Leer las imágenes de un flujo de trabajo en tu propio servidor. Se instala desde los nodos de la comunidad:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Leer las imágenes que pasan por un flujo<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Clic derecho en una imagen, junto a tus notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agentes de programación](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Dejar que un agente lea los códigos de una imagen del proyecto, con un servidor MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

La [lista completa](../../distribution/README.md) (en inglés) indica el estado de cada paquete y de cada extensión.

## Escanear con la cámara

En una página web, el paquete WebAssembly abre la cámara, elige la trasera del móvil y lee imagen por imagen:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';
import { createCameraScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/camera';

const scanner = await loadScanner();
const camera = createCameraScanner({
  video: document.querySelector('video'),
  scanFrame: (rgba, width, height) => scanner.scan_frame(rgba, width, height),
  onResult: (report) => showCodes(report.detections),
  onError: (error) => showMessage(error.code),
});

startButton.addEventListener('click', () => camera.start());
stopButton.addEventListener('click', () => camera.stop());
```

`showCodes` y `showMessage` son funciones tuyas. El navegador solo abre la cámara en una página HTTPS o en `localhost`, y con el permiso del visitante. Un enlace leído nunca se abre solo. La [guía del navegador](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (en inglés) enseña también a dibujar un marco alrededor de cada código.

## Comprobar la calidad de un código QR

Un código QR puede leerse en tu pantalla y fallar cuando se imprime en pequeño. El perfil `full` lo pone a prueba: tamaño, desenfoque, contraste, perspectiva, giro, luz, margen blanco y reserva de corrección. Te da una nota de 0 a 100 y consejos. En un script, esta línea solo sale bien si el cartel llega a 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Perfil | Cuándo elegirlo |
|---|---|
| `full` | El predeterminado: la búsqueda más a fondo, con la nota de calidad |
| `fast` | Una respuesta más rápida con imágenes nítidas |
| `frame` | Las imágenes de una cámara, sin nota |

Estas medidas se inspiran en la norma ISO 15415 y no equivalen a una certificación. El [cálculo de la nota](../SCORING.md) está explicado en inglés.

## Formatos compatibles

| Familia | Formatos |
|---|---|
| Códigos QR | Código QR, Micro QR, Micro QR rectangular (rMQR) |
| Otros códigos 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Comercio | EAN-13, EAN-8, UPC-A, UPC-E |
| Otros códigos de barras | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Un código Aztec que no está en el centro, o un Aztec o un PDF417 muy girado, puede quedar sin leer. ¿No sabes cómo se llama tu código? La guía enseña [cada formato en un objeto real](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (en inglés).

## Errores frecuentes

| Lo que ves | Por qué | Qué hacer |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | El archivo es un PDF, una foto HEIC o una página web guardada como `.png` | Conviértelo a PNG, JPEG, WebP o GIF |
| `exceeds limit`<br>`QRS-002` o `QRS-003` | La imagen pasa de 10 000 píxeles por lado o de 64 millones de píxeles en total | Redúcela, o sube el límite si te fías del archivo |
| `buffer length … does not match expected …`<br>`QRS-004` | La imagen de la cámara no está en RGBA | Pasa exactamente `width * height * 4` bytes, en el orden RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Los formatos se llaman como en el informe | Escribe `qr_code`: el mensaje da todos los nombres |
| Faltan códigos y `trace.budget_exhausted` vale `true` | El límite de tiempo ha cortado la búsqueda | Dale más tiempo: `--budget-ms 0`, `budgetMs: 0` en JavaScript, `budget_ms=0` en Python |

## Preguntas frecuentes

**¿Por qué no encuentra ningún código si yo veo uno?**<br>Casi siempre es demasiado pequeño, está borroso, cortado o impreso sin su margen blanco. Repite la foto más de cerca y de frente, y vuelve a probar con `--budget-ms 0`. Ocho causas con imágenes: [por qué no funciona un código QR](https://qrcode-ai-com.github.io/es/codigo-qr-no-funciona/).

**¿Puede leer varios códigos en una sola foto?**<br>Sí. Una lectura busca todos los formatos y devuelve cada código con su posición. Si solo esperas algunos formatos, nómbralos: `--formats ean13,code128`.

**¿Y un código QR dañado o con un logotipo encima?**<br>Muchas veces sí: la corrección de errores recupera lo que falta. Si hay demasiado tapado, ningún lector puede recuperar el texto.

**¿Mis imágenes se envían a Internet?**<br>No. El lector funciona dentro de tu programa, no abre ninguna conexión y no envía ninguna imagen. Solo la instalación necesita red.

**¿Cómo leo un código QR que está en un PDF?**<br>Convierte primero cada página en imagen, por ejemplo con `pdftoppm -r 200 -png file.pdf page`, y lee después las imágenes.

**¿Es gratis, también para un producto comercial?**<br>Sí. Conserva los textos de licencia que vienen con el paquete.

## QR Code AI

Este motor se escribió para QR Code AI. Si quieres leer un código ahora mismo, abre el [lector QR en línea](https://qrcode-ai.com/es-ES/lector-qr) o el [lector de códigos de barras en línea](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras): usan la cámara, un archivo o una imagen pegada, y no piden cuenta. Para iPhone y Android están la [aplicación para escanear códigos QR](https://qrcode-ai.com/es-ES/lector-qr/app) y la [aplicación para códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/app), gratis, sin anuncios y también sin conexión.

Este proyecto lee códigos, no los crea. Para eso puedes [crear un código QR](https://qrcode-ai.com/es-ES/generador-qr) con tu logotipo y tus colores, o usar el [generador de códigos de barras](https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras) para un EAN-13, un UPC-A, un Code 128 o un Data Matrix. Las guías en español explican cómo conectar con tus herramientas la [lectura de códigos QR](https://qrcode-ai.com/es-ES/lector-qr/integrations) y la [lectura de códigos de barras](https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras/integrations), y todo lo demás está en [qrcode-ai.com](https://qrcode-ai.com/es-ES).

## Documentación, ayuda y licencia

Hay una guía breve en español: [escanear un código QR o de barras desde una foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/es). También están en español la [documentación de Python](https://qrcode-barcode-scanner.readthedocs.io/es/latest/) y el [cuaderno para Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.es.ipynb), que lee un código QR y un código de barras paso a paso.

La documentación detallada está en inglés: la [guía y sus tutoriales](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), el [comando `qrscan`](../api/cli.mdx), las páginas de [Node.js](../api/node.mdx), [navegador](../api/wasm.mdx) y [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), el [informe campo por campo](../api/report.mdx) y la [comparación con otros lectores](../comparison.mdx).

¿Un código se resiste? Abre una [incidencia](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) con la foto y la versión que usas. Para avisar de un fallo de seguridad, sigue la [política de seguridad](../../SECURITY.md) (en inglés).

El código del proyecto tiene [licencia MIT](../../LICENSE), y los paquetes que llevan el motor, `MIT AND Apache-2.0 AND ISC`. Puedes usarlo, modificarlo y redistribuirlo, también en un producto de pago, si conservas los textos de licencia. La [guía de licencias](../../LICENSING.md) (en inglés) detalla cada paquete.

<sub>Los nombres y logotipos de los lenguajes y herramientas pertenecen a sus propietarios. Señalan una herramienta y no indican ninguna colaboración. Las marcas, el concierto y los precios de las imágenes son inventados.</sub>
