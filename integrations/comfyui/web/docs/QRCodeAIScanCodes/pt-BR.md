# Leitor de QR Code e código de barras

Este nó lê todos os QR Codes e códigos de barras de uma imagem e diz se ela contém o texto que você espera. A leitura acontece no seu próprio computador. O nó nunca abre um endereço lido.

## Conferir a etiqueta de um pacote

![Uma caixa cor-de-rosa vista de cima sobre uma mesa da mesma cor: a etiqueta branca traz um QR Code roxo-escuro e um código de barras largo](QRCodeAIScanCodes/pt-BR.webp)

1. Abra a [imagem de exemplo do pacote](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/pt-br/parcel.jpg) no GitHub, salve com **Download raw file** e escolha a imagem em **Carregar Imagem**.
2. Conecte **Carregar Imagem** a este nó. Deixe **perfil** em `fast` e escreva `STOCK-4827` em **texto esperado** (`expected_text`).
3. Clique em **Executar**. O nó mostra estas duas linhas:

```text
image 1: 2 found: qr_code 'https://qrcode-ai.com/pt-BR', code128 'STOCK-4827'
expected 'STOCK-4827': found
```

As linhas são iguais em todos os idiomas: dois códigos lidos e o texto esperado encontrado. Troque o último número por 8 e execute de novo. O código de barras continua sendo lido, mas a última linha termina com `not found` (não encontrado).

## Entradas e saídas

Entre parênteses está o nome usado na API.

- **imagem** (`image`)<br>Uma imagem ou um lote de imagens.
- **perfil** (`profile`)<br>`fast` serve para a maioria das imagens e `full` para QR Codes artísticos. `frame` lê sem dar nota.
- **limite de tempo (ms)** (`budget_ms`)<br>O tempo máximo por imagem. 0 é sem limite.
- **texto esperado** (`expected_text`)<br>Opcional. O texto exato que cada imagem deve conter.
- **textos lidos** (`texts`)<br>Um texto por linha, na ordem do lote.
- **relatório JSON** (`report_json`)<br>O relatório completo de cada imagem.
- **confere** (`matches`)<br>`true` se cada imagem contém o texto esperado. Sem texto esperado, basta um código por imagem.
- **quantidade de códigos** (`count`)<br>O total de todas as imagens.

## Conferir um QR Code depois de editar a imagem

1. Carregue uma imagem com um QR Code e deixe **texto esperado** vazio.
2. Execute e copie para **texto esperado** o endereço que o nó mostra.
3. Conecte a imagem editada e execute de novo. Para QR Codes artísticos, escolha o perfil `full`.

## Se o resultado surpreender

- **`no code found`**: nenhum código foi lido. Tente a imagem no tamanho original e mantenha a margem clara em volta do código.
- **`not found`**: nenhum código contém exatamente o texto esperado. Compare cada caractere, inclusive as maiúsculas e a barra no fim de um endereço.
- **`missing from image 2`**: em um lote, todas as imagens precisam conter o texto esperado. O nó informa o número daquelas em que ele falta.

## Guias e outras ferramentas

Para testar com um texto que você já conhece, você pode [criar um QR Code](https://qrcode-ai.com/pt-BR/gerador-qr-code) ou usar o [gerador de código de barras](https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras). Para conferir uma imagem exportada, abra o [leitor de QR Code online](https://qrcode-ai.com/pt-BR/leitor-qr-code) ou o [leitor de código de barras online](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras). No celular, o [aplicativo para ler QR Code](https://qrcode-ai.com/pt-BR/leitor-qr-code/app) e o [aplicativo para código de barras](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/app) funcionam até sem internet.

Este nó tem dois guias, com a instalação, um exemplo e as dúvidas mais comuns: um para [ler QR Code no ComfyUI](https://qrcode-ai.com/pt-BR/leitor-qr-code/integrations/comfyui) e outro para [ler código de barras no ComfyUI](https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras/integrations/comfyui). O nó é feito pelo [QR Code AI](https://qrcode-ai.com/pt-BR).
