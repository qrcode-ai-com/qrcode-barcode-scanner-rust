---
english: a5e71feece3d
myst:
  html_meta:
    description: Todos os campos do relatório de leitura em Python. Códigos encontrados, texto exato e bytes, significado, posição, nota, dicas, etapas e versões, com valores reais.
---

# Relatório do leitor de QR Code e código de barras em Python

Em Python, cada leitura de QR Code ou de código de barras devolve um simples `dict` com cinco chaves, tanto com `scan()` quanto com `scan_frame()`. Esta página percorre o relatório de uma encomenda cuja etiqueta traz um QR Code e um código de barras Code 128.

```{image} images/parcel.webp
:alt: Uma encomenda cor-de-rosa sobre uma mesa cor-de-rosa. A etiqueta traz um QR Code roxo-escuro e um código de barras Code 128 largo, entre goiabas, cajus e grãos de café
:class: photo
:width: 1280
:height: 854
```

Instale o leitor e baixe a imagem:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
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

| Chave | O que contém |
| --- | --- |
| `detections` | uma entrada para cada conteúdo diferente, 16 no máximo. Vazia quando nenhum código é encontrado |
| `score` | a nota do primeiro código, ou `None` quando ele não foi avaliado. Veja [a nota de legibilidade](scoring.md) |
| `hints` | o que mudar para melhorar a nota |
| `trace` | as etapas da leitura, a duração delas e se o tempo limite a interrompeu |
| `versions` | a versão do leitor e a do formato do relatório |

## Um código encontrado

```{image} images/report-light.webp
:alt: Uma encomenda cor-de-rosa com o QR Code numerado 1 e o código de barras numerado 2, ao lado da entrada de cada um no relatório: formato, texto, tipo e geometria
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/report-dark.webp
:alt: Uma encomenda cor-de-rosa com o QR Code numerado 1 e o código de barras numerado 2, ao lado da entrada de cada um no relatório: formato, texto, tipo e geometria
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

| Campo | O que contém |
| --- | --- |
| `symbology` | o formato do código, como `qr_code` ou `ean13` |
| `content.text` | o texto do código |
| `content.raw` | os bytes por trás do texto, em base64. Use quando `charset` valer `unknown` |
| `payload` | o significado do texto: o tipo, `kind`, e campos como `url`, `ssid` ou `gtin` |
| `occurrences` | onde está cada cópia impressa, em pixels da imagem original, e em uma imagem colorida o seu `red_ratio`: a luz vermelha da parte escura dividida pela da parte clara, `0.0` para preto sobre branco; e, em um QR Code, o que a imagem mostra ali (`surface`): claro sobre escuro ou não, seus dois tons e quanto da sua zona de silêncio está livre em cada lado |
| `meta` | em um QR Code, a versão, o nível de correção de erros e a máscara |

Para recuperar os bytes originais, decodifique `raw`:

```python
import base64

print(base64.b64decode(code["content"]["raw"]))
```

```text
b'STOCK-4827'
```

## O significado do texto

`payload["kind"]` diz quais campos esperar:

| Tipo | Campos |
| --- | --- |
| `url` | `url` |
| `wifi` | `ssid`, `password`, `security`, `hidden` |
| `me_card` | `name`, `tel`, `email`, `url` |
| `v_card`, `v_event` | `raw`, o cartão ou o compromisso inteiro |
| `email` | `to`, `subject`, `body` |
| `sms` | `number`, `body` |
| `tel` | `number` |
| `geo` | `lat`, `lon` |
| `crypto` | `scheme`, `address`, `amount` |
| `gs1`, `gs1_digital_link` | `gtin`, `elements`, `conformant`, `issues` |
| `text` | nenhum: use `content["text"]` |

Cada campo pertence a um tipo. Pedir o número do produto a uma etiqueta de estoque falha, porque essa etiqueta é um texto simples:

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

Use `.get()`, ou olhe o tipo primeiro. Trate como texto um tipo que você não conhece: uma versão nova pode trazer outros.

Para testar um caminho do seu programa, [crie um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) desse tipo. Um SMS pronto dá `sms`, um número de telefone dá `tel`, um e-mail pronto para enviar dá `email` e um lugar no mapa dá `geo`. Isso vale quando o código contém os próprios dados. Um código que passa por um link curto, para que o destino possa mudar depois da impressão, dá `url`.

## Salvar o relatório

O relatório só tem dicionários, listas, textos e números, então `json` grava tudo como está:

```python
import json

saved = json.dumps(report)
print(json.loads(saved) == report)
print(json.dumps(code["occurrences"][0]["geometry"]))
```

```text
True
{"kind": "segment", "points": [{"x": 394.5, "y": 648.5}, {"x": 880.0, "y": 648.5}], "reader": "rxing"}
```

Os pontos estão em pixels da imagem lida. Um código de barras tem dois, as pontas da linha que foi lida; um QR Code ou um Data Matrix tem os quatro cantos.

## A leitura terminou?

```python
print(report["trace"]["budget_exhausted"])
print(report["versions"])
```

```text
False
{'pipeline': 6, 'scanner': '0.15.0', 'score_contract': 6}
```

Quando `budget_exhausted` vale `True`, faltou tempo. Nesse caso, uma lista vazia quer dizer “não terminou”, e não “nenhum código”.

As versões novas acrescentam campos e nunca retiram. Ignore as chaves e os formatos que você não conhece. A [referência do relatório](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/api/report.mdx) e o [esquema JSON](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/spec/scan-report.schema.json) trazem todos os detalhes (em inglês).

## Ver o mesmo código em outro lugar

O relatório é feito para o seu programa. Para mostrar a alguém o que há em um código, abra a imagem no [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou no [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras), ou leia a etiqueta com o [aplicativo de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) ou o [aplicativo de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app). Um texto digitado no [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou no [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) deve voltar igual em `content["text"]`: é um bom primeiro teste para o seu programa.

O [QR Code AI](https://qrcode-ai.com/pt-BR) publica este pacote. Os guias começam pela instalação, [para ler QR Code em Python](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e [para ler código de barras em Python](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python).
