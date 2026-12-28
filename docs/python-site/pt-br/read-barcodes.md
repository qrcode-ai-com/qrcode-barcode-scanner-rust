---
english: 743723921518
myst:
  html_meta:
    description: Leitor de código de barras em Python para EAN-13, UPC-A, Code 128, GS1-128 e ITF-14. Mantenha os zeros à esquerda e receba o GTIN, o lote e o número de série.
---

# Leitor de código de barras em Python, a partir de uma imagem

Para ter um leitor de código de barras em Python, a mesma chamada `scan()` basta. Aqui ela lê uma lata de refrigerante com um EAN-13, o código de barras dos produtos do varejo.

```{image} ../images/photo-drink.webp
:alt: Uma lata de refrigerante de laranja sanguínea deitada em uma mesa vermelha, entre fatias de laranja e cubos de gelo, com um código de barras EAN-13 impresso na lateral
:class: photo
:width: 1200
:height: 800
```

Instale o leitor e baixe a imagem:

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

## Receber o número do produto

Um código de barras EAN ou UPC traz um GTIN, o número que identifica um produto. Ele está em `payload` e sempre tem 14 dígitos:

```python
print(code["payload"]["gtin"])
```

```text
02400482700159
```

Um número cujos dois primeiros dígitos vão de 20 a 29, como este, é dado por uma loja aos seus próprios itens. Nesse caso, `payload` contém `restricted_circulation`. No Brasil, os números dados pela GS1 começam com 789 ou 790. O código de barras de um livro também é um EAN-13: os 13 dígitos começam com 978 ou 979 e são o ISBN. Para testar, pegue um livro cujo ISBN você conhece.

## Manter os zeros à esquerda

```{image} images/barcode-light.webp
:alt: Uma caixa de cereal com um código de barras UPC-A, marcado onde foi lido, ao lado das linhas de Python que mostram o formato, os 12 dígitos e o número de produto com 14 dígitos
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/barcode-dark.webp
:alt: Uma caixa de cereal com um código de barras UPC-A, marcado onde foi lido, ao lado das linhas de Python que mostram o formato, os 12 dígitos e o número de produto com 14 dígitos
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

O UPC-A, o código de barras dos produtos na América do Norte, tem 12 dígitos. O primeiro muitas vezes é zero, como neste vale-presente.

```{image} ../images/photo-gift-card.webp
:alt: Um vale-presente verde e creme para dez cafés, com um código de barras UPC-A, ao lado de uma xícara de café em uma mesa azul-marinho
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

A segunda linha mostra o erro: `int()` perde o zero, e o número não corresponde mais ao seu catálogo. Guarde os dígitos como texto e compare os produtos por `gtin`, que tem 14 dígitos em todos os formatos. Para outros testes, digite um número de produto no [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras), em EAN-13 ou, para a América do Norte, em UPC-A.

## Ler uma etiqueta Code 128

O Code 128 é comum em etiquetas de estoque e de envio, e aceita letras. A etiqueta desta encomenda tem um, ao lado de um QR Code.

```{image} images/parcel.webp
:alt: Uma encomenda cor-de-rosa sobre uma mesa cor-de-rosa. A etiqueta traz um QR Code roxo-escuro e um código de barras Code 128 largo, entre goiabas, cajus e grãos de café
:class: photo
:width: 1280
:height: 854
:loading: lazy
```

```sh
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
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

`formats` limita a leitura aos formatos pedidos, por isso o QR Code da etiqueta fica de fora. Sem essa opção, todos os formatos são lidos.

Os nomes são os mesmos do relatório. Outra grafia é recusada, e a mensagem traz os nomes possíveis:

```python
try:
    qr.scan(b"", formats=["ean-13"])
except ValueError as error:
    print(str(error).split(";")[0])
```

```text
invalid option `formats`: unknown symbology `ean-13`
```

O certo é `ean13`. `qr.capabilities()["symbologies"]` dá a lista completa.

## Receber o lote e o número de série de uma caixa

Um código de barras GS1-128 é um Code 128 com vários campos. Cada campo começa com um número que diz o que vem depois: `01` para o produto, `10` para o lote, `21` para o número de série. O leitor separa os campos para você.

```{image} ../images/photo-carton.webp
:alt: Uma caixa de papelão laranja com tangerinas sobre uma toalha laranja. A etiqueta traz um código de barras GS1-128 comprido com o produto, o lote e o número de série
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

`conformant` vale `True` quando todos os campos seguem as regras da GS1. Quando vale `False`, `issues` diz qual regra não foi seguida.

Um medicamento ou uma peça pequena costuma trazer os mesmos campos em um código quadrado, um Data Matrix: as linhas acima também leem esse código. Uma caixa que só precisa do número do produto usa um ITF-14, que no relatório se chama `itf`. O [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) cria esses três formatos para os seus testes.

## Quando nenhum código de barras é encontrado

- Mantenha todas as barras na imagem, com uma margem branca dos dois lados. Um código de barras em que falta uma barra costuma falhar.
- Preencha a foto com o código de barras. As barras finas precisam de pixels: chegue mais perto em vez de usar o zoom.
- Leia a foto original, não a miniatura.

O tamanho é uma causa frequente. O código de barras da lata, no começo desta página, tem 376 pixels de largura. Reduzido a um terço, ele não é mais encontrado:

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

A barra mais fina da cópia pequena tem cerca de um pixel de largura. Aqui bastou ampliar até o tamanho original, porque a cópia é nítida. Uma foto desfocada perdeu as barras: tire outra, mais de perto.

Não sabe de onde vem o problema? Abra o arquivo no [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras), ou imprima um Code 128 cujo conteúdo você conhece e leia esse no lugar.

No estoque, um celular resolve mais rápido que um arquivo: o [aplicativo de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) confere o dígito verificador de um EAN ou de um UPC, e o [aplicativo de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) lê os códigos quadrados da mesma etiqueta, sem internet. Para testar um código quadrado, crie um no [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) e confira no [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code).

O [QR Code AI](https://qrcode-ai.com/pt-BR), que publica este pacote, também tem um [guia Python de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python) e um [guia Python de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python).
