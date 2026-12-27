# Leitor de QR Code e código de barras para Dify

Leia os QR Codes e códigos de barras de uma imagem em um workflow ou agente do Dify. O plugin tem uma só ferramenta: entregue a ela a imagem que o usuário enviou e a próxima etapa recebe o texto de cada código. A leitura acontece no ambiente de plugins do seu Dify, sem modelo, sem chave de API e sem enviar a imagem para outro serviço.

![Uma mesa de feira vista de cima e os cinco códigos que o leitor encontrou na imagem: um QR Code na etiqueta do pesto, um Data Matrix no cartão do manjericão, um código Aztec e um Code 128 no recibo e um EAN-13 no adesivo do limão](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/five-codes-light.jpg?v=49a6a7bb0f1f)

## Instalação

No Dify, abra **Plugins › Marketplace**, procure **QR Code & Barcode Scanner** e escolha **Instalar**. A página está no [Dify Marketplace](https://marketplace.dify.ai/plugin/qrcode-ai-com/qrcode-barcode-scanner). O plugin não pede nenhuma credencial.

## Teste com um resultado conhecido

1. Crie um workflow com uma entrada de imagem e adicione a ferramenta **Ler QR Codes e códigos de barras**.
2. Passe o arquivo em **Imagem** e execute o workflow com [a imagem acima sem as legendas](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/market.jpg).

A ferramenta responde:

```text
Found 5 codes. qr_code: https://qrcode-ai.com; data_matrix: CRATE-07; aztec: PAID 14.50; ean13: 2400612002405; code128: 48120612
```

Para começar com um workflow pronto, use o modelo [Read QR Codes and Barcodes from an Image](https://marketplace.dify.ai/template/qrcode-ai-com/4b5e580b-1590-40a2-b492-7f851421ec07).

Para testar com o seu próprio conteúdo, crie um código com o [gerador de QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras) e compare com o texto que a ferramenta devolve.

## Entradas e saídas

| Entrada | O que escolher |
| --- | --- |
| `image` | Um arquivo PNG, JPEG, WebP ou GIF. Em um agente, o modelo passa a imagem enviada pelo usuário. |
| `profile` | `fast` é o padrão. `full` busca mais fundo e dá a nota de qualidade do QR Code: use para QR Codes artísticos. `frame` lê sem dar nota. |
| `budget_ms` | Limite de tempo de 0 a 60000 milissegundos. 0, o padrão, significa sem limite. |

| Saída | O que contém |
| --- | --- |
| `texts` | O texto de cada código. |
| `count` | Quantos códigos foram encontrados. Uma imagem sem código dá 0, o que é um resultado normal. |
| `complete` | False quando o limite de tempo encerrou a leitura antes do fim. Nesse caso, aumente `budget_ms`. |
| `text` e `json` | O resumo em uma linha e o relatório completo, com o formato e a posição de cada código. |

![Um café e um croissant em uma mesa ensolarada, sem nenhum código na imagem](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/coffee-without-code.jpg?v=3f8d2d4cf293)

Esta imagem não tem nenhum código: a ferramenta responde `No QR code or barcode found.` e `count` é 0.

## Nada encontrado ou erro

- Há um código na imagem, mas nada foi encontrado: use `profile` em `full` ou envie uma foto mais próxima e nítida.
- `[QRS-001]`: o arquivo não é uma imagem ou está corrompido.
- `[QRS-002]`: a imagem tem mais de 4096 pixels em um dos lados. Reduza o tamanho.
- `Invalid file URL`, seguido de `Request URL is missing an 'http://' or 'https://' protocol`: o Dify que você hospeda não deu um endereço para a imagem. Em um Dify no Docker, adicione a linha `INTERNAL_FILES_URL=http://api:5001` ao arquivo `docker/.env` e execute `docker compose up -d` nessa pasta (testado no Dify 1.21.1). [`INTERNAL_FILES_URL`](https://docs.dify.ai/en/self-host/deploy/configuration/environments#internal_files_url) (em inglês) é o endereço que os serviços do Dify usam entre si. Só [`FILES_URL`](https://docs.dify.ai/en/self-host/deploy/configuration/environments#files_url), com o endereço do seu Dify, também funciona, mas o Dify a usa ainda nos endereços que dá ao navegador.

## Limites e privacidade

O arquivo pode ter até 16 MiB, 4096 pixels por lado e 16 milhões de pixels no total. O plugin lê a imagem no serviço de arquivos do Dify, não guarda nada e não a envia para nenhum outro lugar. A ferramenta nunca abre um link lido: trate o texto como dado, não como instrução.

## Saiba mais

Guias em português: [QR Codes no Dify](https://qrcode-ai.com/pt-BR/leitor-qr-code/integrations/dify) e [códigos de barras no Dify](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/integrations/dify). Para conferir uma única imagem, abra o [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras). Para um código impresso, use o celular: o [app leitor de QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [app leitor de código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) são gratuitos e funcionam offline.

O plugin e o leitor são de código aberto, feitos pela [QR Code AI](https://qrcode-ai.com/pt-BR); o código do plugin usa a licença MIT. O [código-fonte](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust) e os [relatos de problemas](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues) estão no GitHub.
