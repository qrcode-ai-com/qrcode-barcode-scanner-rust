<!-- words
text = texto
payload = conteúdo
place = posição
score = Nota do primeiro QR Code:
or = ou
size = Cada imagem de exemplo tem 1500 pixels de largura e 1000 de altura.
example = por exemplo
no code = Nenhum código encontrado.
set image = Escreva o nome de uma imagem em MY_IMAGE e execute esta célula de novo.
finished = Nenhum código encontrado, e a leitura foi até o fim.
not an image = Não é uma imagem:
coffee = Um café com leite e um croissant em uma mesa ao sol, sem nenhum código na imagem
-->
<!-- cell: intro -->
{banner}

# Ler QR Code e código de barras com Python

{colab}

{languages}

Este notebook lê todos os QR Codes e todos os códigos de barras de uma imagem com o pacote Python
[`qrcode-barcode-scanner`]({pypi}) {version}. As duas primeiras células de código instalam o pacote e
leem um QR Code e um código de barras Code 128 na etiqueta de uma encomenda. O decodificador, escrito em
Rust, vem dentro do pacote, que não envia suas imagens para lugar nenhum. No Colab, um arquivo que você
adiciona fica na máquina desse serviço durante a sessão.

Não quer escrever código? Abra sua imagem no [leitor de QR Code online]({qr_scanner}) ou no
[leitor de código de barras online]({bc_scanner}). Para o seu projeto, siga o guia para
[ler QR Code com Python]({qr_python}) ou o guia para [ler código de barras com Python]({bc_python}).
Para fazer imagens de teste, [crie um QR Code]({qr_create}) com um link, uma rede Wi-Fi ou um contato,
ou use o [gerador de código de barras]({bc_create}) para um EAN ou um UPC.

Este vídeo lê uma imagem em Python e depois uma pasta inteira em um notebook: dez imagens, onze códigos, em
37 segundos. [Assistir ao vídeo no YouTube]({film}), com legendas em português.

{poster}
<!-- cell: install-title -->
## 1. Instalar o pacote

Um único wheel, sem nenhum outro pacote para instalar. O aviso sobre reiniciar o kernel é normal na
primeira vez: siga para a etapa 2.
<!-- cell: sample-title -->
## 2. Ler um QR Code e um código de barras

A célula baixa a imagem de uma encomenda, confere se é o arquivo certo, exibe essa imagem e escreve o
que o leitor encontra na etiqueta.
<!-- cell: report-title -->
## 3. Entender o relatório

Um relatório é um `dict`. Cada detecção traz o formato, o texto exato, o tipo de conteúdo e a posição do
código na imagem, em pixels: quatro cantos para um QR Code, duas extremidades para um Code 128. A nota
diz se o QR Code será fácil de ler depois de impresso.
<!-- cell: pick-title -->
## 4. Escolher outra imagem e ver cada código

Cinco imagens de exemplo têm códigos de verdade. A célula contorna cada código lido, a partir dos pontos do
relatório. Escreva outro nome em `PICTURE` e execute de novo. A mesa de feira reúne cinco códigos de
cinco formatos.

{pictures}
<!-- cell: own-title -->
## 5. Ler a sua imagem

Abra a lista de arquivos pelo ícone de pasta, à esquerda, e solte ali uma imagem PNG, JPEG, WebP ou GIF.
No Colab, `from google.colab import files; files.upload()` em uma célula nova abre um seletor de
arquivos. Escreva o nome do arquivo abaixo e execute a célula. Um link lido aparece como texto e nunca é
aberto.

Para ler com o celular, use o [aplicativo leitor de QR Code]({qr_app}) ou o
[aplicativo leitor de código de barras]({bc_app}), para iPhone e Android. Os dois leem códigos sem
internet e são da [QR Code AI]({home}).
<!-- cell: scan-title -->
## 6. Escolher um perfil

Use `full` para uma foto ou um arquivo. `fast` pula as etapas longas da leitura de QR Code e dá uma nota
parcial. `frame` só decodifica, para as imagens de uma câmera, e não dá nota. `budget_ms=0` tira o limite
de tempo.
<!-- cell: outcomes-title -->
## 7. Uma imagem sem código e um arquivo que não é uma imagem

Uma imagem sem código dá uma lista vazia: é um resultado, não um erro. Se mesmo assim você vê um código
na imagem, o [guia para ler um código em uma foto]({guide}) mostra quatro pontos para verificar. Bytes
que não são uma imagem geram `ValueError` com o código `QRS-001`.
<!-- cell: formats -->
## Códigos reconhecidos

{formats}

Códigos de formatos diferentes na mesma imagem voltam em um só relatório.
<!-- cell: more -->
## O que ler depois

- [A documentação Python em português]({docs}): instalar, ler e tratar os erros
- [Os campos do relatório]({docs}report/), um por um
- [A nota de legibilidade]({docs}scoring/): como ela é calculada
- [O mesmo motor no seu navegador]({demo}), sem instalar nada
- [O projeto no GitHub, apresentado em português]({readme})

Para remover o pacote desta sessão, execute `%pip uninstall --yes qrcode-barcode-scanner`.
