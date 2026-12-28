---
english: e3160594f6a0
myst:
  html_meta:
    description: Verificar se um QR Code é fácil de ler, com Python. Uma nota de 0 a 100 para desfoque, contraste, inclinação, rotação, tamanho e luz, com antes e depois.
---

# Verificar com Python se um QR Code é fácil de ler

Um QR Code pode ser lido na sua tela e falhar em um cartaz. Com Python, você verifica quanta folga ele ainda tem, em uma nota de 0 a 100. O leitor piora a imagem de seis maneiras e vê até onde o código continua sendo lido.

Aqui está o mesmo cartaz duas vezes: uma impressão nova e uma cópia desbotada pelo sol.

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
:alt: O mesmo cartaz duas vezes em uma parede roxa. A impressão nova tira 92, com quatro das seis barras cheias. A desbotada tira 55: a barra de contraste está vazia, e só a de rotação está cheia
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/score-dark.webp
:alt: O mesmo cartaz duas vezes em uma parede roxa. A impressão nova tira 92, com quatro das seis barras cheias. A desbotada tira 55: a barra de contraste está vazia, e só a de rotação está cheia
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Hoje, os dois são lidos. A cópia desbotada tem menos folga, e `axes` mostra onde ela se perde:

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

Na ordem: tamanho, desfoque, contraste, perspectiva, rotação e luz.

## O que dizem os números

| Nota | Avaliação |
| --- | --- |
| 80 a 100 | `excellent` (excelente) |
| 70 a 79 | `good` (boa) |
| 60 a 69 | `acceptable` (suficiente) |
| 40 a 59 | `fair` (regular) |
| 0 a 39 | `poor` (fraca) |

- A nota avalia só o primeiro código encontrado. Se a imagem tem um QR Code, é ele.
- `budget_ms=0` dá à leitura todo o tempo necessário, por isso a mesma imagem recebe sempre a mesma nota.
- `None` quer dizer que o código não foi avaliado. Não é um zero. Nenhum código foi encontrado, o perfil `frame` foi usado ou faltou tempo.
- A nota é uma estimativa por software. Ela não substitui um verificador físico nem um certificado ISO/IEC 15415.

## Melhorar um código fraco

`hints` lista o que ajudaria:

```python
print([hint["hint"] for hint in report["hints"]])
```

```text
['increase_contrast']
```

Esta dica pede tinta mais escura ou papel mais claro. Imprimir maior também dá folga. Um código fraco pode não ter dica: o leitor não encontrou então uma causa na imagem, e muitas vezes o código é pequeno numa imagem grande. Depois de uma mudança, leia a imagem nova e compare as duas notas. A nota ajuda mais quando o código não é feito só de quadrados pretos. Um logo cobre uma parte do código, e uma imagem atrás dele reduz o contraste: avalie cada versão antes de imprimir. Você pode refazer o código no [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) e testar uma cópia impressa com o [aplicativo leitor de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app).

## Confirmar no papel

A nota é medida em uma imagem. Antes de uma tiragem grande, imprima uma cópia e leia com um celular, à distância em que as pessoas vão estar: o [aplicativo de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) para um QR Code, o [aplicativo de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) para o código de barras da mesma etiqueta. O [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) e o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras) leem o arquivo exportado sem Python.

Se a nota continuar baixa, recomece com um código limpo: o [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) e o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) do [QR Code AI](https://qrcode-ai.com/pt-BR) já deixam a margem vazia. Os guias de [QR Code em Python](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e de [código de barras em Python](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python) voltam à primeira leitura.
