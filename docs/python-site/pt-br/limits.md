---
english: 3044cfa6febf
myst:
  html_meta:
    description: Limites e erros do leitor de QR Code e código de barras para Python. Tempo limite, tamanho das imagens, entradas recusadas, arquivos de terceiros e o que não é lido.
---

# Limites e erros do leitor de QR Code para Python

## Não encontrar um código não é um erro

Com uma imagem vazia, este leitor de QR Code para Python devolve uma lista vazia, sem exceção. Este exemplo desenha uma com o [Pillow](https://pypi.org/project/pillow/):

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

## Uma entrada inválida gera ValueError

A mensagem termina com um código fixo, que você pode testar:

```python
try:
    qr.scan(b"not an image")
except ValueError as error:
    print(str(error)[-9:])
```

```text
[QRS-001]
```

| Código | Quando |
| --- | --- |
| `QRS-001` | os bytes não são uma imagem legível |
| `QRS-002` | a imagem é mais larga ou mais alta que `max_dimension` |
| `QRS-003` | a imagem tem mais pixels que `max_pixels` |
| `QRS-006` | uma opção tem um valor que o leitor não conhece |

## Definir limites para os arquivos recebidos

Por padrão, uma imagem pode ter 10.000 pixels de lado e 64 milhões de pixels no total. Diminua os dois limites quando desconhecidos enviam arquivos. O tamanho é conferido antes da leitura dos pixels.

```{image} images/parcel.webp
:alt: Uma encomenda cor-de-rosa sobre uma mesa cor-de-rosa. A etiqueta traz um QR Code roxo-escuro e um código de barras Code 128 largo, entre goiabas, cajus e grãos de café
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

O lado maior desta imagem tem 1.500 pixels, mais que o limite do próximo exemplo:

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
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

## O tempo limite

Uma leitura `full` para depois de 4000 ms, `fast` depois de 800 ms e `frame` depois de 80 ms. Passe `budget_ms` para escolher outra duração, ou `0` para não definir nenhuma. O tempo começa depois que o arquivo é decodificado. Quando ele acaba, `report["trace"]["budget_exhausted"]` vale `True` e o relatório traz o que foi encontrado até ali.

## Deixar margem branca em volta de um código de barras

```{image} images/margin-light.webp
:alt: O código de barras EAN-13 de uma lata, duas vezes. Sem a primeira nem a última barra, nada é encontrado. Com margem branca em todos os lados, o leitor devolve 2400482700159
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/margin-dark.webp
:alt: O código de barras EAN-13 de uma lata, duas vezes. Sem a primeira nem a última barra, nada é encontrado. Com margem branca em todos os lados, o leitor devolve 2400482700159
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Um código de barras EAN-13 ou UPC-A é lido em uma imagem cortada rente às barras: o próprio leitor acrescenta a margem branca que falta. A margem continua necessária quando:

- um EAN-8 ou um UPC-E está cortado dos dois lados;
- a imagem também contém um código de outro tipo, por exemplo um QR Code;
- o corte entra nas barras.

Deixe de cada lado cerca de 4 vezes a largura da barra mais fina, e 7 vezes no UPC-E. Se as suas imagens chegam cortadas demais, acrescente a margem você mesmo. Aqui, a imagem de exemplo de uma lata é cortada rente às barras, depois sem a primeira nem a última, e depois assim de novo, mas com margem:

```sh
curl -fsSL -o drink.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/drink.jpg
```

```python
from PIL import ImageOps

with Image.open("drink.jpg") as image:
    can = image.convert("RGB")

whole = can.crop((816, 480, 1204, 612))  # cortado na primeira e na última barra
short = can.crop((820, 480, 1200, 612))  # sem a primeira nem a última barra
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

A margem se perde com facilidade em uma embalagem pequena, onde se usam os dois formatos curtos, EAN-8 e UPC-E. Para testar um deles, exporte do [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) e leia a arte final, não só o arquivo do código.

## O que esperar

- Um relatório traz no máximo 16 códigos diferentes, e 16 cópias de cada um.
- Um código cortado, coberto ou muito desfocado pode não ser lido, mesmo que um celular consiga depois de várias imagens.
- O texto é um dado que veio de um desconhecido. Não abra um link, não rode um comando e não monte uma consulta com ele sem conferir.
- Um código de barras EAN ou UPC não contém data, preço nem nome de produto. Ele contém um número que você procura no seu cadastro.

Encontrou um erro, ou um código que deveria ser lido? [Abra uma issue](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) com a imagem, se puder compartilhar. Para um problema de segurança, siga a [política de segurança](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/SECURITY.md) (em inglês).

## Quando o seu programa não lê o código

Teste a mesma imagem em outro leitor antes de mudar o seu código. O [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) e o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras) aceitam o arquivo como está; o [aplicativo leitor de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [aplicativo leitor de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) leem direto da etiqueta, sem internet. Se nenhum deles ler, o problema está na imagem ou na impressão: refaça o código com o [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras).

O [QR Code AI](https://qrcode-ai.com/pt-BR) tem dois guias Python além desta documentação, [para QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e [para código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python).
