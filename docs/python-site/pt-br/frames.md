---
english: 737bd767a68f
myst:
  html_meta:
    description: Leia uma imagem do Pillow, um array do NumPy ou a imagem de uma câmera em Python. QR Codes e códigos de barras são lidos nos pixels RGBA, sem arquivo temporário.
---

# Ler uma imagem do Pillow ou de uma câmera em Python

Para ler em Python um QR Code de uma imagem que já está na memória, passe os pixels para `scan_frame()`. A função recebe bytes RGBA, uma largura e uma altura, e devolve o mesmo relatório que `scan()`. Este exemplo abre a imagem de exemplo de uma encomenda com o [Pillow](https://pypi.org/project/pillow/).

```{image} images/parcel.webp
:alt: Uma encomenda cor-de-rosa sobre uma mesa cor-de-rosa. A etiqueta traz um QR Code roxo-escuro e um código de barras Code 128 largo, entre goiabas, cajus e grãos de café
:class: photo
:width: 1280
:height: 854
```

Instale os dois pacotes e baixe a imagem:

```sh
python -m pip install qrcode-barcode-scanner pillow
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pt-br/parcel.jpg
```

```python
import qrcode_barcode_scanner as qr
from PIL import Image

frame = Image.open("parcel.jpg").convert("RGBA")
report = qr.scan_frame(frame.tobytes(), frame.width, frame.height, profile="fast", budget_ms=0)

for code in report["detections"]:
    print(code["symbology"], code["content"]["text"])
```

```text
qr_code https://qrcode-ai.com/pt-BR
code128 STOCK-4827
```

```{image} images/frame-light.webp
:alt: Um cartão de embarque visto no quadro de uma câmera, com o código Aztec contornado, ao lado da chamada que passa os pixels, a largura e a altura, e do texto lido
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/frame-dark.webp
:alt: Um cartão de embarque visto no quadro de uma câmera, com o código Aztec contornado, ao lado da chamada que passa os pixels, a largura e a altura, e do texto lido
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

## Passar quatro bytes por pixel

São necessários exatamente `width * height * 4` bytes: vermelho, verde, azul e alfa. Uma imagem com três bytes por pixel é recusada, e a mensagem mostra os dois tamanhos:

```python
rgb = frame.convert("RGB")
try:
    qr.scan_frame(rgb.tobytes(), rgb.width, rgb.height)
except ValueError as error:
    print(error)
```

```text
buffer length 4500000 does not match expected 6000000 [QRS-004]
```

No Pillow, `convert("RGBA")` resolve. Uma imagem do OpenCV é um array do NumPy na ordem BGR: use `cv2.cvtColor(frame, cv2.COLOR_BGR2RGBA)` e depois passe `frame.tobytes()`, com `frame.shape[1]` como largura e `frame.shape[0]` como altura.

## Ler um vídeo sem repetir

Uma câmera mostra a mesma etiqueta em muitas imagens. Guarde o que você já leu, por formato e por bytes, e aja uma única vez:

```python
empty = Image.new("RGBA", frame.size, "white")
seen = set()

for picture in (empty, frame, frame):
    report = qr.scan_frame(picture.tobytes(), picture.width, picture.height, budget_ms=0)
    for code in report["detections"]:
        key = (code["symbology"], code["content"]["raw"])
        if key not in seen:
            seen.add(key)
            print("new:", code["content"]["text"])

print(report["score"])
```

```text
new: https://qrcode-ai.com/pt-BR
new: STOCK-4827
None
```

A terceira imagem não mostra nada. A nota vale `None` porque o perfil `frame`, o padrão de `scan_frame()`, lê um código sem avaliar. Esvazie `seen` quando chegar o próximo item.

Para ganhar tempo, informe os formatos esperados com `formats=["qr_code"]`, ou passe só a parte da imagem onde está a etiqueta, com `frame.crop((left, top, right, bottom))`.

## Escolher um perfil

| Perfil | Para quê | Tempo limite |
| --- | --- | --- |
| `full` (padrão de `scan`) | uma imagem, com a nota completa | 4000 ms |
| `fast` | um arquivo enviado, quando o tempo conta | 800 ms |
| `frame` (padrão de `scan_frame`) | uma imagem de câmera entre muitas, sem nota | 80 ms |

`budget_ms` substitui o tempo do perfil, e `budget_ms=0` tira o limite, como nos exemplos desta página. Em um laço ao vivo, fique com os 80 ms do perfil `frame`: um código que não foi lido em uma imagem pode ser lido na seguinte.

O pacote não abre a câmera: quem fornece as imagens é o seu programa. Para ver como uma leitura ao vivo se comporta antes de escrever a sua, abra a câmera do computador no [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou no [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras).

Um leitor com câmera já pronto ajuda a ajustar o seu. No celular, o [aplicativo de leitura de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [aplicativo de leitura de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) põem uma marca em cada código visível, até 16 de uma vez.

Para filmar um código cujo texto você conhece, [crie um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou [crie um código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras). O [QR Code AI](https://qrcode-ai.com/pt-BR) também explica o pacote em dois guias curtos, [QR Code em Python](https://qrcode-ai.com/pt-BR/leitor-qr-code/sdk/python) e [código de barras em Python](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/sdk/python).
