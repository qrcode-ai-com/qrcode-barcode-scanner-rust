<p align="center">
  <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <b>Português&nbsp;(Brasil)</b>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Mais idiomas</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.pl.md">Polski</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/pt-BR">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-pt-BR-dark.webp?v=1f50130106a5">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-pt-BR-light.webp?v=e811ff462963" alt="Um só motor escrito em Rust lê o QR Code de um cartaz de show, o código de barras EAN-13 de uma lata e o código Aztec de um cartão de embarque, para Rust, Node.js, navegador, Python, Go, PHP e linha de comando" width="100%">
    </picture>
  </a>
</p>

# Leitor de QR Code e código de barras, de código aberto

Um leitor de QR Code de código aberto para instalar no seu computador ou colocar dentro do seu programa. Envie uma foto, uma captura de tela ou a imagem de uma câmera: ele devolve o texto, o formato e a posição de cada QR Code e de cada código de barras. É um comando, o `qrscan`, e uma biblioteca para JavaScript, Python, Rust, .NET, Go, PHP, Swift, Kotlin e Flutter. A leitura acontece no seu aparelho, e nenhuma imagem sai dele.

[![Versão](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=vers%C3%A3o&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licença MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=licen%C3%A7a)](../../LICENSING.md)

[Início rápido](#início-rápido) · [Exemplos com imagens](#exemplos-com-imagens) · [Instalação](#instalação) · [Câmera](#ler-um-código-com-a-câmera) · [Formatos](#formatos-lidos) · [Erros](#erros-comuns) · [Perguntas](#perguntas-frequentes)

## Para que serve

- **Encomendas e estoque.** A foto de uma etiqueta dá o número da encomenda e a referência do item, sem digitar nada.
- **Produtos na prateleira.** O EAN-13 de um produto, ou o Data Matrix GS1 de uma caixa com GTIN, lote e validade.
- **Notas e cupons.** O link do QR Code impresso no papel, para abrir ou guardar no seu sistema.
- **Ingressos e cartões de embarque.** O texto dos códigos QR, Aztec e PDF417. Depois, o seu sistema decide se o ingresso vale.
- **Cartazes, cardápios e embalagens.** Antes de imprimir, você confere se o QR Code ainda é lido com o logo e as cores.
- **Capturas de tela.** Você pega o link de um QR Code que está na tela, sem tirar o celular do bolso.

## Início rápido

<p align="center">
  <a href="../assets/scenes/pt-br/parcel.jpg"><img src="../assets/scenes/pt-br/parcel.jpg" alt="Uma caixa cor-de-rosa entre goiabas, cajus e grãos de café. A etiqueta tem um QR Code roxo-escuro sobre fundo rosa-claro e, embaixo, um código de barras comprido" width="100%"></a>
</p>

A etiqueta desta caixa de café, caju e goiaba tem um QR Code e um código de barras. Instale o `qrscan` com o Homebrew, no macOS ou no Linux ([Windows e outros sistemas](#linha-de-comando)), e leia a imagem:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
qrscan parcel.jpg --plain
```

Uma única leitura dá os dois códigos, o link do QR Code e a referência do código de barras:

```text
qr_code	https://qrcode-ai.com/pt-BR
code128	STOCK-4827
```

Aqui, `--plain` escreve uma linha para cada código, com o formato e o texto. Sem `--plain`, `qrscan parcel.jpg` escreve o relatório completo em JSON, com a posição de cada código na imagem, e `qrscan parcel.jpg --pretty` mostra um resumo fácil de ler.

Para testar sem instalar nada, esta [página de demonstração](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/pt-br/) lê as suas imagens no navegador, com o mesmo motor.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/pt-br/videos/rust-ler-qr-code-codigo-de-barras/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Veja o leitor em ação" width="640"></a>
</p>

**[Veja o leitor em ação](https://qrcode-ai-com.github.io/pt-br/videos/rust-ler-qr-code-codigo-de-barras/)**<br>
Este vídeo entra devagar em uma única leitura: os quadradinhos, os cantos, as letras e o que acontece quando cai suco de cereja no código. Com legendas.<!-- /qrcode-ai-readme-film:v1 -->

## Exemplos com imagens

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/pt-br/market.jpg"><img src="../assets/scenes/pt-br/market.jpg" alt="Uma banca de feira vista de cima: mamão, maracujá, quiabo, três etiquetas e um cupom, com cinco códigos impressos" width="100%"></a>
      <p><b>Vários códigos de uma vez</b><br>Três etiquetas e um cupom: cinco códigos, em cinco formatos.</p>
      <p>QR Code: <code>https://qrcode-ai.com/pt-BR</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>CAIXA-07</code><br>Code 128: <code>48121009</code><br>Aztec: <code>PAGO 43,50</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Um cartaz desbotado em uma parede roxa: o QR Code é só um lilás claro sobre creme" width="100%"></a>
      <p><b>Um código desgastado</b><br>Um cartaz que passou meses no sol. A tinta desbotou, o QR Code ainda é lido e a nota caiu para 55 de 100. <a href="../assets/samples/poster-clear.jpg">Novo</a>, o cartaz tirava 92.</p>
      <p>QR Code: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Uma lata de soda de laranja-sanguínea com uma raposa desenhada e um código de barras nítido na lateral" width="100%"></a>
      <p><b>Um código de barras nítido</b><br>Uma lata de soda de laranja-sanguínea, como no caixa do mercado. O leitor dá os treze números:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Uma xícara de café e um croissant na mesa de uma cafeteria, ao sol, sem nenhum código" width="100%"></a>
      <p><b>Nenhum código</b><br>Um café, um croissant e nada para ler. A lista <code>detections</code> fica vazia e o <code>qrscan</code> termina com o código de saída <code>1</code>. Isso é uma resposta, não uma falha.</p>
    </td>
  </tr>
</table>

Para ler a imagem da feira no seu computador, tire o limite de tempo com `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

As oito [imagens de exemplo](../assets/scenes/README.md) e o texto exato dos códigos estão no repositório (em inglês).

## Instalação

O mesmo motor está em todos os pacotes, e o relatório tem sempre a mesma forma. A versão publicada é a 0.16.0.

### Linha de comando

No macOS e no Linux, o [repositório do Homebrew](https://github.com/qrcode-ai-com/homebrew-tap) instala o comando com `brew install qrcode-ai-com/tap/qrscan`. No Windows, use o [repositório do Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Debian, Ubuntu, Fedora, Arch Linux, Nix e Termux também têm pacote: a [página de instalação](https://qrcode-ai-com.github.io/pt-br/instalar-leitor-codigo-barras/) traz o comando de cada um.

### JavaScript

Há um pacote [para Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) e outro [para o navegador](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), em WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Com Node.js, leia a imagem da caixa:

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

Em uma página web, `file` é o arquivo que o visitante escolhe. Ele não sai do navegador:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

O [pacote do PyPI](https://pypi.org/project/qrcode-barcode-scanner/) é instalado com `pip`:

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

O motor é uma [biblioteca publicada no crates.io](https://crates.io/crates/qrcode-barcode-scanner):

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

### Contêiner Docker

A [imagem pública](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) lê uma foto da pasta atual sem usar a rede, no Linux AMD64 e ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplicativos móveis e outras linguagens

| Para | Instalação |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, com Kotlin<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS e macOS, com Swift<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# e .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Os pacotes de Go e PHP chamam o comando `qrscan`, que precisa ser instalado antes. Para Android, adicione o repositório `https://jitpack.io` ao Gradle. Para Flutter, Android e iOS, o [guia de escolha](../guides/choosing-a-surface.mdx) (em inglês) mostra em quais sistemas cada pacote foi testado.

Para começar pela sua linguagem de programação, veja as páginas em português do [SDK para ler QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk) e do [SDK para ler código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk): elas apresentam cada pacote e um primeiro exemplo de código.

### Editores, navegador e automação

| Onde | O que você faz ali |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner) e, para os editores compatíveis, [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Clique com o botão direito em uma imagem do projeto: o texto de cada código aparece<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/pt-BR/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Ler um QR Code ou código de barras que está em uma página, em uma captura de tela ou em um arquivo |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Inserir em uma nota o texto dos códigos de uma imagem do seu cofre |
| [WordPress](https://br.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Colocar um leitor em uma página do seu site, com um bloco ou um shortcode |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Colocar um módulo de leitura nas páginas do seu site |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Parar uma publicação quando falta um código esperado em uma imagem do repositório |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Ler as imagens de um fluxo de trabalho no seu próprio servidor. Instale pelos nós da comunidade:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Ler as imagens que passam por um fluxo<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Clique com o botão direito em uma imagem, ao lado dos seus notebooks<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agentes de programação](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Deixar um agente ler os códigos de uma imagem do projeto, com um servidor MCP<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

A [lista completa](../../distribution/README.md) (em inglês) mostra a situação de cada pacote e de cada extensão.

## Ler um código com a câmera

Em uma página web, o pacote WebAssembly abre a câmera, escolhe a traseira do celular e lê imagem por imagem:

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

`showCodes` e `showMessage` são funções suas. O navegador só abre a câmera em uma página HTTPS ou em `localhost`, e com a permissão do visitante. Um link lido nunca é aberto sozinho. O [guia do navegador](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (em inglês) também mostra como desenhar uma moldura em volta de cada código.

## Conferir a qualidade de um QR Code

Um QR Code pode ser lido na sua tela e falhar quando é impresso pequeno. O perfil `full` testa tamanho, desfoque, contraste, perspectiva, rotação, luz, margem branca e reserva de correção. Você recebe uma nota de 0 a 100 e dicas. Em um script, esta linha só dá certo se o cartaz tirar pelo menos 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Perfil | Quando usar |
|---|---|
| `full` | O padrão: a busca mais completa, com a nota de qualidade |
| `fast` | Uma resposta mais rápida em imagens nítidas |
| `frame` | As imagens de uma câmera, sem nota |

Essas medidas se inspiram na norma ISO 15415 e não valem como certificação. O [cálculo da nota](../SCORING.md) está explicado em inglês.

## Formatos lidos

| Família | Formatos |
|---|---|
| QR Codes | QR Code, Micro QR, Micro QR retangular (rMQR) |
| Outros códigos 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Varejo | EAN-13, EAN-8, UPC-A, UPC-E |
| Outros códigos de barras | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Um código Aztec fora do centro da imagem, ou um Aztec ou PDF417 muito inclinado, pode não ser lido. Não sabe o nome do seu código? O guia mostra [cada formato em um objeto real](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (em inglês).

## Erros comuns

| O que você vê | Por quê | O que fazer |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | O arquivo é um PDF, uma foto HEIC ou uma página web salva como `.png` | Converta para PNG, JPEG, WebP ou GIF |
| `exceeds limit`<br>`QRS-002` ou `QRS-003` | A imagem passa de 10.000 pixels de lado ou de 64 milhões de pixels no total | Reduza a imagem, ou aumente o limite para arquivos confiáveis |
| `buffer length … does not match expected …`<br>`QRS-004` | A imagem da câmera não está em RGBA | Passe exatamente `width * height * 4` bytes, na ordem RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Os formatos têm os mesmos nomes do relatório | Escreva `qr_code`: a mensagem traz todos os nomes |
| Faltam códigos e `trace.budget_exhausted` é `true` | O limite de tempo parou a busca | Dê mais tempo: `--budget-ms 0`, `budgetMs: 0` em JavaScript, `budget_ms=0` em Python |

## Perguntas frequentes

**Por que nenhum código é encontrado, se eu vejo um?**<br>Quase sempre ele está pequeno demais, desfocado, cortado ou impresso sem a margem branca. Tire a foto de novo, mais de perto e de frente, e rode outra vez com `--budget-ms 0`. Oito causas com imagens: [por que o celular não lê um QR Code](https://qrcode-ai-com.github.io/pt-br/celular-nao-le-qr-code/).

**Dá para ler vários códigos em uma foto só?**<br>Dá. Uma leitura procura todos os formatos e devolve cada código com a posição. Se você espera só alguns formatos, diga quais: `--formats ean13,code128`.

**E um QR Code danificado ou coberto por um logo?**<br>Muitas vezes, sim: a correção de erros recupera o que falta. Se uma parte grande demais está coberta, nenhum leitor consegue recuperar o texto.

**As minhas imagens vão para a internet?**<br>Não. O leitor roda dentro do seu programa, não abre conexão e não envia imagem nenhuma. Só a instalação precisa da rede.

**Como ler um QR Code que está em um PDF?**<br>Primeiro transforme cada página em imagem, por exemplo com `pdftoppm -r 200 -png file.pdf page`, e depois leia as imagens.

**É grátis, mesmo em um produto comercial?**<br>É. Mantenha os textos de licença que vêm com o pacote.

## QR Code AI

Este motor foi escrito para o QR Code AI. Para ler um código agora, abra o [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras): eles usam a câmera, um arquivo ou uma imagem colada, sem pedir conta. Para iPhone e Android, há o [aplicativo para ler QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [aplicativo para código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app), grátis, sem anúncios e que funcionam até sem internet.

Este projeto lê códigos, não cria. Para isso, você pode [criar um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) com o seu logo e as suas cores, ou usar o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) para EAN-13, UPC-A, Code 128 ou Data Matrix. Os guias em português explicam como levar para as suas ferramentas a [leitura de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/integrations) e a [leitura de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/integrations), e o resto está em [qrcode-ai.com](https://qrcode-ai.com/pt-BR).

## Documentação, ajuda e licença

Há um guia curto em português: [ler QR Code ou código de barras de uma foto](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/pt-br). Também estão em português a [documentação Python](https://qrcode-barcode-scanner.readthedocs.io/pt-br/latest/) e o [notebook para o Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.pt-BR.ipynb), que lê um QR Code e um código de barras passo a passo.

A documentação detalhada está em inglês: o [guia e os tutoriais](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), o [comando `qrscan`](../api/cli.mdx), as páginas de [Node.js](../api/node.mdx), [navegador](../api/wasm.mdx) e [Rust](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), o [relatório campo por campo](../api/report.mdx) e a [comparação com outros leitores](../comparison.mdx).

Um código não quer ser lido? Abra uma [issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) com a foto e a versão que você usa. Para avisar sobre uma falha de segurança, siga a [política de segurança](../../SECURITY.md) (em inglês).

O código do projeto está sob a [licença MIT](../../LICENSE), e os pacotes que trazem o motor, sob `MIT AND Apache-2.0 AND ISC`. Você pode usar, modificar e redistribuir, até em um produto pago, desde que mantenha os textos de licença. O [guia de licenças](../../LICENSING.md) (em inglês) explica cada pacote.

<sub>Os nomes e logos das linguagens e das ferramentas pertencem aos seus donos. Eles indicam uma ferramenta, não uma parceria. As marcas, o show e os preços das imagens são inventados.</sub>
