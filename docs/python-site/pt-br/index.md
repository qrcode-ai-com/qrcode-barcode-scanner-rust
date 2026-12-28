---
english: f00e6dcafb11
myst:
  html_meta:
    description: Leitor de QR Code e de código de barras para Python. Instale um wheel, chame scan() com uma imagem e receba o texto, o formato e a posição de cada código.
---

# Leitor de QR Code e código de barras para Python

Este leitor de QR Code é chamado pelo seu programa em Python: uma única chamada lê os QR Codes e os códigos de barras de uma imagem. Você recebe o texto exato, o formato e a posição de cada código: QR Code, Data Matrix, PDF417, EAN-13, UPC-A, Code 128 e outros. O decodificador vem dentro do wheel. Não é preciso instalar nenhuma biblioteca do sistema, e nenhuma imagem sai da sua máquina.

```sh
python -m pip install qrcode-barcode-scanner
```

## Sua primeira leitura

Baixe a imagem de exemplo de uma encomenda. A etiqueta traz um QR Code e um código de barras Code 128:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
```

```{image} images/parcel.webp
:alt: Uma encomenda cor-de-rosa sobre uma mesa cor-de-rosa. A etiqueta traz um QR Code roxo-escuro e um código de barras Code 128 largo, entre goiabas, cajus e grãos de café
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

Depois, leia a imagem:

```python
import qrcode_barcode_scanner as qr

with open("parcel.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

Os dois textos aparecem:

```text
qr_code https://qrcode-ai.com/pt-BR
code128 STOCK-4827
```

```{image} images/scan-light.webp
:alt: Cinco códigos em uma mesa de feira com toalha amarela, um QR Code, um Data Matrix, um Aztec, um EAN-13 e um Code 128, cada um marcado onde o leitor o mediu, ao lado da chamada em Python e dos cinco textos lidos
:class: scan only-light-scan
:width: 1920
:height: 840
:loading: lazy
```

```{image} images/scan-dark.webp
:alt: Cinco códigos em uma mesa de feira com toalha amarela, um QR Code, um Data Matrix, um Aztec, um EAN-13 e um Code 128, cada um marcado onde o leitor o mediu, ao lado da chamada em Python e dos cinco textos lidos
:class: scan only-dark-scan
:width: 1920
:height: 840
:loading: lazy
```

A mesma chamada lê os códigos de uma imagem: aqui, cinco formatos em uma mesa de feira, entre maracujás e quiabos. É uma das cinco [imagens de teste em português](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/docs/assets/scenes/pt-br) que você pode baixar e ler.

Para testar sem instalar nada, abra o [notebook em português no Google Colab](https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/scan-images.pt-BR.ipynb) ou [no Binder](https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/demos-v0.16.0?urlpath=doc/tree/examples/notebooks/scan-images.pt-BR.ipynb): ele lê estas imagens e depois a sua.

Uma imagem sem código não é um erro: `report["detections"]` é uma lista vazia. Se mesmo assim você vê um código na imagem, consulte [por que um QR Code ou código de barras não é lido](https://qrcode-ai-com.github.io/pt-br/celular-nao-le-qr-code/).

## O vídeo, em 37 segundos

Este vídeo lê uma imagem em Python e depois uma pasta inteira em um notebook: dez imagens, onze códigos, uma tabela. Ele tem música e nenhuma voz. As palavras na tela estão em inglês, com legendas em português.

```{raw} html
<iframe class="film" src="https://www.youtube-nocookie.com/embed/-jW8lIWXmTo?hl=pt-BR&amp;cc_lang_pref=pt-BR&amp;cc_load_policy=1" title="Ler QR Code e código de barras de uma imagem em Python (um único pip install)" width="1280" height="720" allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen loading="lazy" referrerpolicy="strict-origin-when-cross-origin"></iframe>
```

O player é do YouTube. Você também pode [assistir ao vídeo no YouTube](https://www.youtube.com/watch?v=-jW8lIWXmTo).

## O que ler depois

- [Instalar](install.md): versões do Python, sistemas e versão fixa
- [Ler um QR Code](read-qr-codes.md): links, códigos de Wi-Fi e posições
- [Ler um código de barras](read-barcodes.md): EAN, UPC e Code 128, sem perder os zeros à esquerda
- [Ler uma imagem do Pillow ou de uma câmera](frames.md): pixels em vez de um arquivo
- [Os campos do relatório](report.md): o que cada chave contém
- [A nota de legibilidade](scoring.md): como um código será lido depois de impresso
- [Limites e erros](limits.md): tempo, tamanho e entradas recusadas

## Testar sem escrever código

Não sabe se uma foto pode ser lida? Abra no [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou no [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras): os dois leem a imagem no seu navegador. Para ler com o celular, use o [aplicativo leitor de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) ou o [aplicativo leitor de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app), para iPhone e Android.

Você também pode criar imagens de teste com um conteúdo que já conhece. [Crie um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) para um endereço web, uma rede Wi-Fi, um contato ou um arquivo. Para uma referência de estoque, um EAN ou um UPC, use o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras).

O [QR Code AI](https://qrcode-ai.com/pt-BR) tem ainda um guia curto do [SDK Python para QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e outro do [SDK Python para código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python). Para outras linguagens e ferramentas, há guias que ajudam a [ler QR Codes](https://qrcode-ai.com/pt-BR/leitor-qr-code/integrations) e a [ler códigos de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/integrations) no seu sistema.

<!-- qrcode-ai-readme-actions:v2 -->

### Perguntar a uma IA

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Como%20ler%20um%20QR%20Code%20e%20um%20c%C3%B3digo%20de%20barras%20de%20uma%20imagem%20com%20Python%3F%20A%20pergunta%20%C3%A9%20sobre%20o%20pacote%20Python%20do%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20aberto%20e%20publicado%20pelo%20QR%20Code%20AI.%20Contexto%20da%20documenta%C3%A7%C3%A3o%2C%20que%20voc%C3%AA%20deve%20conferir%20nas%20fontes%3A%20uma%20%C3%BAnica%20chamada%20l%C3%AA%20os%20QR%20Codes%20e%20c%C3%B3digos%20de%20barras%20de%20uma%20imagem%20e%20devolve%20um%20dict%20com%20o%20texto%2C%20o%20formato%20e%20a%20posi%C3%A7%C3%A3o%20de%20cada%20c%C3%B3digo.%20Leia%20primeiro%20as%20p%C3%A1ginas%20p%C3%BAblicas%20abaixo%20e%20cite%20cada%20uma%3B%20se%20uma%20p%C3%A1gina%20n%C3%A3o%20abrir%20ou%20um%20dado%20n%C3%A3o%20puder%20ser%20conferido%2C%20diga%20isso.%20Mostre%20o%20menor%20exemplo%20que%20funciona%20e%20o%20resultado%20que%20devo%20ver%2C%20e%20depois%20os%20limites%20e%20a%20licen%C3%A7a.%20N%C3%A3o%20invente%20comandos%20de%20instala%C3%A7%C3%A3o%2C%20medidas%20nem%20compara%C3%A7%C3%B5es.%20Responda%20em%20portugu%C3%AAs%20do%20Brasil.%20Fontes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fpt-br%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Como%20ler%20um%20QR%20Code%20e%20um%20c%C3%B3digo%20de%20barras%20de%20uma%20imagem%20com%20Python%3F%20A%20pergunta%20%C3%A9%20sobre%20o%20pacote%20Python%20do%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20aberto%20e%20publicado%20pelo%20QR%20Code%20AI.%20Contexto%20da%20documenta%C3%A7%C3%A3o%2C%20que%20voc%C3%AA%20deve%20conferir%20nas%20fontes%3A%20uma%20%C3%BAnica%20chamada%20l%C3%AA%20os%20QR%20Codes%20e%20c%C3%B3digos%20de%20barras%20de%20uma%20imagem%20e%20devolve%20um%20dict%20com%20o%20texto%2C%20o%20formato%20e%20a%20posi%C3%A7%C3%A3o%20de%20cada%20c%C3%B3digo.%20Leia%20primeiro%20as%20p%C3%A1ginas%20p%C3%BAblicas%20abaixo%20e%20cite%20cada%20uma%3B%20se%20uma%20p%C3%A1gina%20n%C3%A3o%20abrir%20ou%20um%20dado%20n%C3%A3o%20puder%20ser%20conferido%2C%20diga%20isso.%20Mostre%20o%20menor%20exemplo%20que%20funciona%20e%20o%20resultado%20que%20devo%20ver%2C%20e%20depois%20os%20limites%20e%20a%20licen%C3%A7a.%20N%C3%A3o%20invente%20comandos%20de%20instala%C3%A7%C3%A3o%2C%20medidas%20nem%20compara%C3%A7%C3%B5es.%20Responda%20em%20portugu%C3%AAs%20do%20Brasil.%20Fontes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fpt-br%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Como%20ler%20um%20QR%20Code%20e%20um%20c%C3%B3digo%20de%20barras%20de%20uma%20imagem%20com%20Python%3F%20A%20pergunta%20%C3%A9%20sobre%20o%20pacote%20Python%20do%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20aberto%20e%20publicado%20pelo%20QR%20Code%20AI.%20Contexto%20da%20documenta%C3%A7%C3%A3o%2C%20que%20voc%C3%AA%20deve%20conferir%20nas%20fontes%3A%20uma%20%C3%BAnica%20chamada%20l%C3%AA%20os%20QR%20Codes%20e%20c%C3%B3digos%20de%20barras%20de%20uma%20imagem%20e%20devolve%20um%20dict%20com%20o%20texto%2C%20o%20formato%20e%20a%20posi%C3%A7%C3%A3o%20de%20cada%20c%C3%B3digo.%20Leia%20primeiro%20as%20p%C3%A1ginas%20p%C3%BAblicas%20abaixo%20e%20cite%20cada%20uma%3B%20se%20uma%20p%C3%A1gina%20n%C3%A3o%20abrir%20ou%20um%20dado%20n%C3%A3o%20puder%20ser%20conferido%2C%20diga%20isso.%20Mostre%20o%20menor%20exemplo%20que%20funciona%20e%20o%20resultado%20que%20devo%20ver%2C%20e%20depois%20os%20limites%20e%20a%20licen%C3%A7a.%20N%C3%A3o%20invente%20comandos%20de%20instala%C3%A7%C3%A3o%2C%20medidas%20nem%20compara%C3%A7%C3%B5es.%20Responda%20em%20portugu%C3%AAs%20do%20Brasil.%20Fontes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fpt-br%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Como%20ler%20um%20QR%20Code%20e%20um%20c%C3%B3digo%20de%20barras%20de%20uma%20imagem%20com%20Python%3F%20A%20pergunta%20%C3%A9%20sobre%20o%20pacote%20Python%20do%20QR%20Code%20%26%20Barcode%20Scanner%2C%20de%20c%C3%B3digo%20aberto%20e%20publicado%20pelo%20QR%20Code%20AI.%20Contexto%20da%20documenta%C3%A7%C3%A3o%2C%20que%20voc%C3%AA%20deve%20conferir%20nas%20fontes%3A%20uma%20%C3%BAnica%20chamada%20l%C3%AA%20os%20QR%20Codes%20e%20c%C3%B3digos%20de%20barras%20de%20uma%20imagem%20e%20devolve%20um%20dict%20com%20o%20texto%2C%20o%20formato%20e%20a%20posi%C3%A7%C3%A3o%20de%20cada%20c%C3%B3digo.%20Leia%20primeiro%20as%20p%C3%A1ginas%20p%C3%BAblicas%20abaixo%20e%20cite%20cada%20uma%3B%20se%20uma%20p%C3%A1gina%20n%C3%A3o%20abrir%20ou%20um%20dado%20n%C3%A3o%20puder%20ser%20conferido%2C%20diga%20isso.%20Mostre%20o%20menor%20exemplo%20que%20funciona%20e%20o%20resultado%20que%20devo%20ver%2C%20e%20depois%20os%20limites%20e%20a%20licen%C3%A7a.%20N%C3%A3o%20invente%20comandos%20de%20instala%C3%A7%C3%A3o%2C%20medidas%20nem%20compara%C3%A7%C3%B5es.%20Responda%20em%20portugu%C3%AAs%20do%20Brasil.%20Fontes%20p%C3%BAblicas%3A%20https%3A%2F%2Fqrcode-barcode-scanner.readthedocs.io%2Fpt-br%2Flatest%2F%20https%3A%2F%2Fpypi.org%2Fproject%2Fqrcode-barcode-scanner%2F%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Ftree%2Fmain%2Fcrates%2Fqrcode-ai-scanner-py%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-qr-code%2Fsdk%2Fpython%20https%3A%2F%2Fqrcode-ai.com%2Fpt-BR%2Fleitor-c%25C3%25B3digo-barras%2Fsdk%2Fpython)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok e Perplexity abrem com uma pergunta sobre esta página. No Gemini, Copilot, DeepSeek, Meta AI e Qwen, cole a pergunta abaixo. Pode ser preciso ter uma conta. Confira a resposta na documentação.

<details>
<summary>Copiar a pergunta como texto</summary>

> Como ler um QR Code e um código de barras de uma imagem com Python? A pergunta é sobre o pacote Python do QR Code & Barcode Scanner, de código aberto e publicado pelo QR Code AI. Contexto da documentação, que você deve conferir nas fontes: uma única chamada lê os QR Codes e códigos de barras de uma imagem e devolve um dict com o texto, o formato e a posição de cada código. Leia primeiro as páginas públicas abaixo e cite cada uma; se uma página não abrir ou um dado não puder ser conferido, diga isso. Mostre o menor exemplo que funciona e o resultado que devo ver, e depois os limites e a licença. Não invente comandos de instalação, medidas nem comparações. Responda em português do Brasil. Fontes públicas: https://qrcode-barcode-scanner.readthedocs.io/pt-br/latest/ https://pypi.org/project/qrcode-barcode-scanner/ https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/crates/qrcode-ai-scanner-py https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

```{toctree}
:hidden:

Instalar <install>
Ler um QR Code <read-qr-codes>
Ler um código de barras <read-barcodes>
Pillow e câmera <frames>
Campos do relatório <report>
Nota de legibilidade <scoring>
Limites e erros <limits>
```
