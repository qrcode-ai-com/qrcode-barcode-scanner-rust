---
english: fe4135b542fc
myst:
  html_meta:
    description: Ler QR Code com Python a partir de uma imagem, sem internet. Receba o texto, o nome e a senha de um Wi-Fi e os quatro cantos do código em pixels.
---

# Ler QR Code com Python, a partir de uma imagem

Para ler QR Code com Python, passe os bytes de um arquivo PNG, JPEG, WebP ou GIF para `scan()`. Para testar, aqui está o cartão do Wi-Fi de uma cafeteria.

```{image} ../images/photo-wifi-card.webp
:alt: Um cartão laranja com um QR Code do Wi-Fi de uma cafeteria, ao sol, ao lado de uma flor laranja, uma xícara de café e um croissant
:class: photo
:width: 1200
:height: 800
```

Instale o leitor e baixe a foto:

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

## Receber os campos, e não só o texto

`payload` traz o significado do texto. Em um código de Wi-Fi, são o nome da rede, a senha e o tipo de segurança:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

Para a sua rede, você pode [criar um QR Code de Wi-Fi](https://qrcode-ai.com/pt-BR/gerador-qr-code) como este. Um cartão de contato funciona do mesmo jeito.

```{image} ../images/photo-contact-card.webp
:alt: Um crachá em um porta-crachá transparente sobre uma parede verde, com o nome Nina Fiore e um QR Code verde-escuro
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

Um campo que não está no código vale `None`, como `email` aqui. Os celulares também salvam um formato de contato mais longo, o vCard: o tipo dele é `v_card`, e `payload["raw"]` traz o cartão inteiro.

Os outros tipos são `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` e `gs1_digital_link`. Um texto simples tem o tipo `text`. Trate como texto um tipo que você não conhece.

## Descobrir onde está o código

```{image} images/corners-light.webp
:alt: Um cartaz de show com o QR Code contornado e os quatro cantos numerados em sentido horário a partir do canto superior esquerdo, ao lado das coordenadas de cada canto em pixels
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: Um cartaz de show com o QR Code contornado e os quatro cantos numerados em sentido horário a partir do canto superior esquerdo, ao lado das coordenadas de cada canto em pixels
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Cada cópia impressa de um código é uma entrada de `occurrences`, com pontos em pixels da imagem original. A próxima foto mostra um crachá e uma caixa com o mesmo QR Code, e um código de barras Code 128 na caixa.

```{image} ../images/photo-badge-and-box.webp
:alt: Um crachá roxo e uma caixa de boas-vindas laranja sobre uma mesa lilás. Os dois têm o mesmo QR Code, e a caixa tem também um código de barras Code 128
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

Um QR Code dá um `quad`, os quatro cantos em sentido horário. Um código de barras dá um `segment`, dois pontos da linha que foi lida.

## Ler somente QR Code

Informe os formatos que você espera. Os outros leitores não rodam:

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
Um QR Code pode conter qualquer texto, inclusive o link de um site perigoso. O leitor nunca abre um link. Mostre o endereço a uma pessoa, ou confira, antes que o seu programa abra.
:::

## Quando nenhum QR Code é encontrado

Uma imagem sem código dá uma lista vazia, não uma exceção. Confira isso antes de pegar a primeira entrada:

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

Se a imagem mostra mesmo um código, confira três coisas. A margem vazia em volta do código precisa estar na imagem. O código precisa estar nítido no tamanho que você envia. E a leitura precisa ter terminado: quando `report["trace"]["budget_exhausted"]` vale `True`, leia de novo com `budget_ms=0`. O guia mostra cada causa em fotos, em [por que um QR Code ou código de barras não é lido](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning) (em inglês).

## Criar um código de teste

Com o [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code), crie um código para um endereço que você conhece, um número de telefone, um arquivo ou um compromisso, e compare o texto digitado com o texto lido. O [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) dá uma segunda leitura do mesmo arquivo.

Um código já impresso se lê com o celular: o [aplicativo para ler QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) mostra o endereço inteiro antes de abrir qualquer coisa, e o [aplicativo para ler código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) lê o número do produto ao lado. Para esse número, há também o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras), e você pode [criar um código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) para os seus testes.

Essas ferramentas são do [QR Code AI](https://qrcode-ai.com/pt-BR). O [guia Python para ler QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e o [guia Python para ler código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python) explicam a primeira leitura de outro jeito.
