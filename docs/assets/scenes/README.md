# Sample scenes

Eight colourful sample pictures to try the scanner on: a parcel, a gig poster, a can, a cafe card, a boarding pass, a cosmetic carton, a museum placard and a market table. Every code in them is real and reads with its exact text.

<p align="center">
  <img src="../brand/scenes-tour.webp" alt="The eight scenes one after the other. In each one the scanner outlines and numbers the codes, and their formats and texts appear below: five codes on the market table, two on the parcel and one in each of the six other scenes" width="100%">
</p>

| Scene | Picture | Colour | Codes and exact text |
| --- | --- | --- | --- |
| [Parcel](parcel.jpg) | ![A yellow parcel with a blue and yellow shipping label](parcel-thumb.webp) | `#f3c021` | QR Code `https://qrc-ai.com/76xMa`<br>Code 128 `STOCK-4827` |
| [Concert](concert.jpg) | ![A framed gig poster on a violet wall at night](concert-thumb.webp) | `#5a158f` | QR Code `https://qrcode-ai.com/qr-code-scanner` |
| [Drink](drink.jpg) | ![A can of blood orange soda with a laughing fox](drink-thumb.webp) | `#eb4c32` | EAN-13 `2400482700159` |
| [Cafe](cafe.jpg) | ![An orange menu card on a sunny cafe table](cafe-thumb.webp) | `#f07f20` | QR Code `https://qrcode-ai.com/qr-code-generator` |
| [Boarding](boarding.jpg) | ![A boarding pass over a red passport cover on cobalt blue](boarding-thumb.webp) | `#073ccf` | Aztec `DEMO AIR QA042 SEAT 12A` |
| [Skincare](skincare.jpg) | ![A pale pink carton beside a tube and a jar of cream](skincare-thumb.webp) | `#e64b88` | GS1 Data Matrix `010950600013435210AB12` |
| [Museum](museum.jpg) | ![A placard with a blue QR code on a turquoise wall](museum-thumb.webp) | `#12c5c1` | QR Code `https://qrcode-ai.com/barcode-scanner` |
| [Market](market.jpg) | ![Four printed labels among limes, basil and asparagus](market-thumb.webp) | `#90af3c` | QR Code `https://qrcode-ai.com`<br>EAN-13 `2400612002405`<br>Data Matrix `CRATE-07`<br>Code 128 `48120612`<br>Aztec `PAID 14.50` |

Each scene is a 1500 x 1000 JPEG with a 480 x 320 WebP thumbnail. [`scenes.json`](scenes.json) holds the title, alternative text, dominant colour, size, SHA-256, quality score, and the text and position of every code. The positions are in pixels of the JPEG, as the scanner reports them.

Every QR code opens a page of QR Code AI. The brands, the event, the airline and the places are invented. The two EAN-13 numbers start with 24, in the range kept for use inside a shop, so they name no product on sale. The GTIN on the carton is the GS1 example number used in the [scan report specification](../../../spec/01-report.md). It is printed with brackets and read without them, because the brackets are not part of the code.

## Try them

Drop a picture on the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), and use the guides for [QR codes in the SDK](https://qrcode-ai.com/en-US/qr-code-scanner/sdk) and [barcodes in the SDK](https://qrcode-ai.com/en-US/barcode-scanner/sdk) to read the same files from your own code. To print codes of your own, start from the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) of [QR Code AI](https://qrcode-ai.com/en-US).

You can also point a phone at a picture on your screen: the free [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) reads the codes of the concert, the cafe and the museum, and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) the product numbers and the parcel references.

<!-- qrcode-ai-readme-actions:v2 -->

### Ask AI

[![ChatGPT](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/chatgpt-v2.svg)](https://chatgpt.com/?q=Which%20of%20these%20sample%20pictures%20should%20I%20scan%20first%2C%20and%20what%20text%20should%20each%20code%20give%3F%20This%20is%20about%20Sample%20scenes%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Eight%20colourful%20sample%20pictures%20to%20try%20the%20scanner%20on%3A%20a%20parcel%2C%20a%20gig%20poster%2C%20a%20can%2C%20a%20cafe%20card%2C%20a%20boarding%20pass%2C%20a%20cosmetic%20carton%2C%20a%20museum%20placard%20and%20a%20market%20table.%20Every%20code%20in%20them%20is%20real%20and%20reads%20with%20its%20exact%20text.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fassets%2Fscenes%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Claude](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/claude-v2.svg)](https://claude.ai/new?q=Which%20of%20these%20sample%20pictures%20should%20I%20scan%20first%2C%20and%20what%20text%20should%20each%20code%20give%3F%20This%20is%20about%20Sample%20scenes%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Eight%20colourful%20sample%20pictures%20to%20try%20the%20scanner%20on%3A%20a%20parcel%2C%20a%20gig%20poster%2C%20a%20can%2C%20a%20cafe%20card%2C%20a%20boarding%20pass%2C%20a%20cosmetic%20carton%2C%20a%20museum%20placard%20and%20a%20market%20table.%20Every%20code%20in%20them%20is%20real%20and%20reads%20with%20its%20exact%20text.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fassets%2Fscenes%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Gemini](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/gemini-v2.svg)](https://gemini.google.com/)
[![Grok](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/grok-v2.svg)](https://grok.com/?q=Which%20of%20these%20sample%20pictures%20should%20I%20scan%20first%2C%20and%20what%20text%20should%20each%20code%20give%3F%20This%20is%20about%20Sample%20scenes%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Eight%20colourful%20sample%20pictures%20to%20try%20the%20scanner%20on%3A%20a%20parcel%2C%20a%20gig%20poster%2C%20a%20can%2C%20a%20cafe%20card%2C%20a%20boarding%20pass%2C%20a%20cosmetic%20carton%2C%20a%20museum%20placard%20and%20a%20market%20table.%20Every%20code%20in%20them%20is%20real%20and%20reads%20with%20its%20exact%20text.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fassets%2Fscenes%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Perplexity](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/perplexity-v2.svg)](https://www.perplexity.ai/?q=Which%20of%20these%20sample%20pictures%20should%20I%20scan%20first%2C%20and%20what%20text%20should%20each%20code%20give%3F%20This%20is%20about%20Sample%20scenes%2C%20part%20of%20the%20open-source%20QR%20Code%20%26%20Barcode%20Scanner%20by%20QR%20Code%20AI.%20Provided%20README%20context%20%28verify%20against%20the%20sources%29%3A%20Eight%20colourful%20sample%20pictures%20to%20try%20the%20scanner%20on%3A%20a%20parcel%2C%20a%20gig%20poster%2C%20a%20can%2C%20a%20cafe%20card%2C%20a%20boarding%20pass%2C%20a%20cosmetic%20carton%2C%20a%20museum%20placard%20and%20a%20market%20table.%20Every%20code%20in%20them%20is%20real%20and%20reads%20with%20its%20exact%20text.%20Read%20the%20public%20pages%20below%20first%20and%20cite%20them%3B%20if%20a%20page%20is%20unavailable%20or%20a%20fact%20cannot%20be%20checked%2C%20say%20so.%20Give%20me%20the%20shortest%20example%20that%20works%20and%20the%20output%20I%20should%20see%2C%20then%20the%20limits%20and%20the%20license.%20Do%20not%20invent%20installation%20commands%2C%20benchmark%20results%20or%20comparisons.%20Answer%20in%20my%20language.%20Public%20sources%3A%20https%3A%2F%2Fgithub.com%2Fqrcode-ai-com%2Fqrcode-barcode-scanner-rust%2Fblob%2Fmain%2Fdocs%2Fassets%2Fscenes%2FREADME.md%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-scanner%2Fsdk%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fqr-code-generator%20https%3A%2F%2Fqrcode-ai.com%2Fen-US%2Fbarcode-generator)
[![Copilot](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/copilot-v2.svg)](https://copilot.com/)
[![DeepSeek](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/deepseek-v2.svg)](https://chat.deepseek.com/)
[![Meta AI](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/meta-ai-v2.svg)](https://www.meta.ai/)
[![Qwen](https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/qwen-v2.svg)](https://qwen.ai/)

ChatGPT, Claude, Grok and Perplexity open with a question about this page. For Gemini, Copilot, DeepSeek, Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the documentation.

<details>
<summary>Copy the plain-text prompt</summary>

Use the code block's copy control, or select its complete text, then paste it into your assistant.

```text
Which of these sample pictures should I scan first, and what text should each code give? This is about Sample scenes, part of the open-source QR Code & Barcode Scanner by QR Code AI. Provided README context (verify against the sources): Eight colourful sample pictures to try the scanner on: a parcel, a gig poster, a can, a cafe card, a boarding pass, a cosmetic carton, a museum placard and a market table. Every code in them is real and reads with its exact text. Read the public pages below first and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest example that works and the output I should see, then the limits and the license. Do not invent installation commands, benchmark results or comparisons. Answer in my language. Public sources: https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/README.md https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner https://qrcode-ai.com/en-US/qr-code-scanner/sdk https://qrcode-ai.com/en-US/barcode-scanner/sdk https://qrcode-ai.com/en-US/qr-code-generator https://qrcode-ai.com/en-US/barcode-generator
```

</details>

<!-- /qrcode-ai-readme-actions:v2 -->

## Scenes in other languages

The parcel, the poster, the cafe card and the market table also exist in the languages below. Each language has sample pictures of its own, with products, prices and labels of the country, and codes of the same formats. The museum panel, where a folder has one, is the English picture with its label translated. The QR codes open QR Code AI in the language of the label.

| Language | Folder | Parcel |
| --- | --- | --- |
| French | [`fr/`](fr/) | ![A pear green parcel of pears and walnuts, with its label in French](fr/parcel-thumb.webp) |
| German | [`de/`](de/) | ![A violet parcel of plums and honey, with its label in German](de/parcel-thumb.webp) |
| Spanish | [`es/`](es/) | ![An orange parcel of mandarins and almonds, with its label in Spanish](es/parcel-thumb.webp) |
| Brazilian Portuguese | [`pt-br/`](pt-br/) | ![A pink parcel of coffee, cashew fruit and guava, with its label in Brazilian Portuguese](pt-br/parcel-thumb.webp) |
| Italian | [`it/`](it/) | ![A cardboard parcel of bergamots and olives, with its label in Italian](it/parcel-thumb.webp) |
| Japanese | [`ja/`](ja/) | ![A kraft paper parcel of yuzu and green tea, with its label in Japanese](ja/parcel-thumb.webp) |
| Polish | [`pl/`](pl/) | ![A violet parcel of plums and honey, with its label in Polish](pl/parcel-thumb.webp) |
| Swedish | [`sv/`](sv/) | ![A violet parcel of plums and honey, with its label in Swedish](sv/parcel-thumb.webp) |
| Dutch | [`nl/`](nl/) | ![A violet parcel of plums and honey, with its label in Dutch](nl/parcel-thumb.webp) |
| Russian | [`ru/`](ru/) | ![A violet parcel of plums and honey, with its label in Russian](ru/parcel-thumb.webp) |
| Indonesian | [`id/`](id/) | ![A turquoise parcel of rambutans and mangosteens, with its label in Indonesian](id/parcel-thumb.webp) |
| Vietnamese | [`vi/`](vi/) | ![A turquoise parcel of rambutans and mangosteens, with its label in Vietnamese](vi/parcel-thumb.webp) |
| Thai | [`th/`](th/) | ![A turquoise parcel of rambutans and mangosteens, with its label in Thai](th/parcel-thumb.webp) |
| Korean | [`ko/`](ko/) | ![A sage green parcel of persimmons and tea, with its label in Korean](ko/parcel-thumb.webp) |
| Traditional Chinese | [`zh-tw/`](zh-tw/) | ![A sage green parcel of persimmons and tea, with its label in Traditional Chinese](zh-tw/parcel-thumb.webp) |
| Simplified Chinese | [`zh-cn/`](zh-cn/) | ![A sage green parcel of persimmons and tea, with its label in Simplified Chinese](zh-cn/parcel-thumb.webp) |
| Turkish | [`tr/`](tr/) | ![An orange parcel of mandarins and almonds, with its label in Turkish](tr/parcel-thumb.webp) |
| Arabic | [`ar/`](ar/) | ![A pink parcel of dates and rose water, with its label in Arabic](ar/parcel-thumb.webp) |
| Hungarian | [`hu/`](hu/) | ![A lavender blue parcel of apricots and lavender, with its label in Hungarian](hu/parcel-thumb.webp) |
| Ukrainian | [`uk/`](uk/) | ![A yellow parcel of honey and walnuts, with its label in Ukrainian](uk/parcel-thumb.webp) |
| Hebrew | [`he/`](he/) | ![A deep blue parcel of clementines and almonds, with its label in Hebrew](he/parcel-thumb.webp) |
| Romanian | [`ro/`](ro/) | ![A yellow parcel of honey and walnuts, with its label in Romanian](ro/parcel-thumb.webp) |
| Greek | [`el/`](el/) | ![A deep blue parcel of mandarins and almonds, with its label in Greek](el/parcel-thumb.webp) |
| Czech | [`cs/`](cs/) | ![A lavender blue parcel of apricots and lavender, with its label in Czech](cs/parcel-thumb.webp) |
| Hindi | [`hi/`](hi/) | ![A pink parcel of tea and spices, with its label in Hindi](hi/parcel-thumb.webp) |
| Danish | [`da/`](da/) | ![A moss green parcel of bilberries and lingonberries, with its label in Danish](da/parcel-thumb.webp) |
| Finnish | [`fi/`](fi/) | ![A moss green parcel of bilberries and lingonberries, with its label in Finnish](fi/parcel-thumb.webp) |
| Norwegian | [`nb/`](nb/) | ![A moss green parcel of bilberries and lingonberries, with its label in Norwegian](nb/parcel-thumb.webp) |
| Bulgarian | [`bg/`](bg/) | ![A yellow parcel of honey and walnuts, with its label in Bulgarian](bg/parcel-thumb.webp) |
| Malay | [`ms/`](ms/) | ![A turquoise parcel of rambutans and mangosteens, with its label in Malay](ms/parcel-thumb.webp) |
| Lithuanian | [`lt/`](lt/) | ![A violet parcel of plums and honey, with its label in Lithuanian](lt/parcel-thumb.webp) |
| Slovak | [`sk/`](sk/) | ![A lavender blue parcel of apricots and lavender, with its label in Slovak](sk/parcel-thumb.webp) |
| Slovenian | [`sl/`](sl/) | ![A lavender blue parcel of apricots and lavender, with its label in Slovenian](sl/parcel-thumb.webp) |
| Serbian | [`sr/`](sr/) | ![A yellow parcel of honey and walnuts, with its label in Serbian](sr/parcel-thumb.webp) |
| Catalan | [`ca/`](ca/) | ![A deep blue parcel of mandarins and almonds, with its label in Catalan](ca/parcel-thumb.webp) |
| Icelandic | [`is/`](is/) | ![A moss green parcel of bilberries and lingonberries, with its label in Icelandic](is/parcel-thumb.webp) |
| Afrikaans | [`af/`](af/) | ![A deep blue parcel of mandarins and almonds, with its label in Afrikaans](af/parcel-thumb.webp) |
| Mexican Spanish | [`es-mx/`](es-mx/) | ![A pink parcel of guavas and coffee, with its label in Mexican Spanish](es-mx/parcel-thumb.webp) |
| European Portuguese | [`pt-pt/`](pt-pt/) | ![A deep blue parcel of tangerines and almonds, with its label in European Portuguese](pt-pt/parcel-thumb.webp) |
| Canadian French | [`fr-ca/`](fr-ca/) | ![A moss green parcel of bilberries and lingonberries, with its label in Canadian French](fr-ca/parcel-thumb.webp) |
| Traditional Chinese for Hong Kong | [`zh-hk/`](zh-hk/) | ![A sage green parcel of persimmons and tea, with its label in Traditional Chinese for Hong Kong](zh-hk/parcel-thumb.webp) |
| Tamil | [`ta/`](ta/) | ![A pink parcel of tea and spices, with its label in Tamil](ta/parcel-thumb.webp) |

Each folder has its own `scenes.json`, with the title and the alternative text in that language. The [online demo](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/) shows these sample pictures in each language.

## How they were made

An image model painted the settings with blank labels, and was asked for no text, no code, no brand and no person. It also painted the fox on the can and the artwork of the posters. The labels were then typeset and printed onto the paper of the picture in its own perspective and light. No image model drew a code: the QR codes come from the QR Code AI generator (Rust), and the other codes from zxing-cpp 3.1.1.

## Check them

```sh
python3 docs/assets/scenes/check.py
python3 docs/assets/scenes/check.py qrscan
```

The first command compares the files with `scenes.json`. The second also reads every code with the scanner you name, in the `full`, `fast` and `frame` profiles, and compares its text and position.

The kit was checked with `qrscan` 0.14.1, at full size and again at 1000 pixels wide in JPEG quality 80. Those scans, like the ones in `check.py`, have no time budget. With its default budget of 80 ms, `frame` can stop before the two barcodes of `market`; `--budget-ms 300` read all five codes in our test.

The score is a stress test of the printed code. The seven scenes with a QR code, a Data Matrix or an Aztec code score 72 to 80. `drink` holds only a barcode and scores 39, although all three profiles read it.

## Licence

The eight pictures, their thumbnails and `scenes.json` are project-authored and available under the MIT License of this repository. The QR Code AI logo inside four of the QR codes identifies the project.

<!-- qrscan-source-license:v1 -->

## Source license

Project-authored scanner code and documentation in this checkout are available under the [MIT License](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSE). You may use, modify and redistribute this source in open-source or proprietary applications, including commercial products, while preserving the copyright and permission notice. Thibaut Mélen & Nicolas Cella develop QR Code AI at SuperNovae Studio.

Retained third-party code, dependencies, artwork and test data keep their own licenses and notices. The [licensing guide](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/LICENSING.md) explains these component boundaries; the project license does not assign a license to an unrelated platform or service.

Published archives retain the license shipped with their version. A pinned engine, adapter or bundle may therefore have different terms from this working source. Read its packaged license and the [license history](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/guides/license-history.mdx) before reuse. The source change does not replace an archive or publish a new version.

<!-- /qrscan-source-license:v1 -->
