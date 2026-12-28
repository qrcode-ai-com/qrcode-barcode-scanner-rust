<p align="center">
  <b>Polski</b>&nbsp;· <a href="../../README.md">English</a>&nbsp;· <a href="README.fr.md">Français</a>&nbsp;· <a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>&nbsp;· <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a>&nbsp;· <a href="README.it.md">Italiano</a>&nbsp;· <a href="README.id.md">Bahasa&nbsp;Indonesia</a>&nbsp;· <a href="README.ja.md">日&NoBreak;本&NoBreak;語</a>&nbsp;· <a href="README.ko.md">한&NoBreak;국&NoBreak;어</a>&nbsp;· <a href="README.zh-CN.md">简&NoBreak;体&NoBreak;中&NoBreak;文</a>&nbsp;· <a href="README.ru.md">Русский</a>&nbsp;· <a href="README.ar.md">العربية</a>
</p>

<details align="center">
<summary>Więcej języków</summary>
<p align="center">
  <a href="README.af.md">Afrikaans</a>&nbsp;· <a href="README.ms.md">Bahasa&nbsp;Melayu</a>&nbsp;· <a href="README.ca.md">Català</a>&nbsp;· <a href="README.cs.md">Čeština</a>&nbsp;· <a href="README.da.md">Dansk</a>&nbsp;· <a href="README.is.md">Íslenska</a>&nbsp;· <a href="README.lt.md">Lietuvių</a>&nbsp;· <a href="README.hu.md">Magyar</a>&nbsp;· <a href="README.nl.md">Nederlands</a>&nbsp;· <a href="README.nb.md">Norsk&nbsp;bokmål</a>&nbsp;· <a href="README.ro.md">Română</a>&nbsp;· <a href="README.sk.md">Slovenčina</a>&nbsp;· <a href="README.sl.md">Slovenščina</a>&nbsp;· <a href="README.sr.md">Srpski</a>&nbsp;· <a href="README.fi.md">Suomi</a>&nbsp;· <a href="README.sv.md">Svenska</a>&nbsp;· <a href="README.vi.md">Tiếng&nbsp;Việt</a>&nbsp;· <a href="README.tr.md">Türkçe</a>&nbsp;· <a href="README.el.md">Ελληνικά</a>&nbsp;· <a href="README.bg.md">Български</a>&nbsp;· <a href="README.uk.md">Українська</a>&nbsp;· <a href="README.he.md">עברית</a>&nbsp;· <a href="README.hi.md">हिन्दी</a>&nbsp;· <a href="README.ta.md">தமிழ்</a>&nbsp;· <a href="README.th.md">ไทย</a>&nbsp;· <a href="README.zh-TW.md">繁&NoBreak;體&NoBreak;中&NoBreak;文</a>
</p>
</details>

<p align="center">
  <a href="https://qrcode-ai.com/pl-PL">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-pl-dark.webp?v=6a4c4e2c8dc9">
      <img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/heroes/scanner-hero-pl-light.webp?v=d47a0a46ba75" alt="Jeden silnik napisany w Ruście odczytuje kod QR na plakacie koncertu, kod kreskowy EAN-13 na puszce napoju i kod Aztec na karcie pokładowej, dla Rusta, Node.js, przeglądarki, Pythona, Go, PHP i wiersza poleceń" width="100%">
    </picture>
  </a>
</p>

# Skaner kodów QR i kodów kreskowych, open source

Ten otwartoźródłowy skaner kodów QR i kodów kreskowych działa na Twoim komputerze albo wewnątrz Twojego programu. Podaj mu zdjęcie, zrzut ekranu lub obraz z kamery, a dostaniesz tekst, format i położenie każdego kodu QR i każdego kodu kreskowego. Masz do wyboru polecenie `qrscan` oraz biblioteki dla JavaScriptu, Pythona, Rusta, .NET, Go, PHP, Swifta, Kotlina i Fluttera. Kody są odczytywane na Twoim urządzeniu, a żaden obraz nie jest nigdzie wysyłany.

[![Wersja](https://img.shields.io/crates/v/qrcode-barcode-scanner?style=flat-square&label=Wersja&color=6366f1)](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases) [![Licencja MIT](https://img.shields.io/badge/MIT-6366f1?style=flat-square&label=Licencja)](../../LICENSING.md)

[Szybki start](#szybki-start) · [Przykłady](#przykłady-na-obrazach) · [Instalacja](#instalacja) · [Kamera](#skanowanie-kamerą) · [Formaty](#obsługiwane-formaty) · [Błędy](#częste-błędy) · [Pytania](#częste-pytania)

## Do czego się przydaje

- **Paczki i magazyn.** Zdjęcie etykiety daje numer przesyłki i kod towaru, bez przepisywania.
- **Towar na półce.** Numer EAN-13 produktu albo kod GS1 Data Matrix z opakowania wraz z numerem GTIN, numerem partii i datą ważności.
- **Bilety i karty pokładowe.** Tekst zapisany w kodzie QR, Aztec lub PDF417. O tym, czy bilet jest ważny, decyduje już Twój system.
- **Plakaty, menu i opakowania.** Przed drukiem sprawdzisz, czy kod QR z logo i kolorami nadal da się odczytać.
- **Zrzuty ekranu.** Wyciągniesz link z kodu QR widocznego na ekranie, bez sięgania po telefon.

## Szybki start

<p align="center">
  <a href="../assets/scenes/pl/parcel.jpg"><img src="../assets/scenes/pl/parcel.jpg" alt="Fioletowa paczka wśród śliwek i miodu. Na etykiecie jest ciemnozielony kod QR na jasnozielonym tle, a pod nim długi kod kreskowy" width="100%"></a>
</p>

Na etykiecie tej paczki śliwek i miodu jest jeden kod QR i jeden kod kreskowy. Zainstaluj `qrscan` przez Homebrew w systemie macOS lub Linux ([Windows i inne systemy](#wiersz-poleceń)), a potem odczytaj obraz:

```sh
brew install qrcode-ai-com/tap/qrscan
curl -fsSL -o parcel.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pl/parcel.jpg
qrscan parcel.jpg --plain
```

Jedno skanowanie daje oba kody: link z kodu QR i kod towaru z kodu kreskowego.

```text
qr_code	https://qrcode-ai.com/pl-PL
code128	STOCK-4827
```

Opcja `--plain` wypisuje tu po jednym wierszu dla każdego kodu, z jego formatem i tekstem. Bez niej polecenie `qrscan parcel.jpg` wypisuje cały raport w formacie JSON, razem z położeniem każdego kodu na obrazie, a `qrscan parcel.jpg --pretty` pokazuje czytelne podsumowanie.

Chcesz spróbować bez instalowania? [Strona demonstracyjna](https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/pl/) odczytuje Twoje obrazy w przeglądarce, tym samym silnikiem.

<!-- qrcode-ai-readme-film:v1 -->

<p align="center">
  <a href="https://qrcode-ai-com.github.io/pl/filmy/rust-odczyt-kodow-qr-kreskowych-obraz/"><img src="https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/films/front-page.jpg?v=d2d2da5ca305" alt="Zobacz skaner w działaniu" width="640"></a>
</p>

**[Zobacz skaner w działaniu](https://qrcode-ai-com.github.io/pl/filmy/rust-odczyt-kodow-qr-kreskowych-obraz/)**<br>
Ten film powoli wchodzi do środka jednego skanu: kwadraciki, rogi, litery i to, co się dzieje, gdy na kod kapnie sok z wiśni. Z polskimi napisami.<!-- /qrcode-ai-readme-film:v1 -->

## Przykłady na obrazach

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/pl/market.jpg"><img src="../assets/scenes/pl/market.jpg" alt="Stragan widziany z góry: czereśnie, białe szparagi, koperek, trzy etykiety i paragon, a na nich pięć wydrukowanych kodów" width="100%"></a>
      <p><b>Kilka kodów naraz</b><br>Trzy etykiety i paragon, pięć kodów, pięć formatów:</p>
      <p>Kod QR: <code>https://qrcode-ai.com/pl-PL</code><br>EAN-13: <code>2400612002405</code><br>Data Matrix: <code>SKRZYNKA-07</code><br>Code 128: <code>48120612</code><br>Aztec: <code>ZAPLACONO 49,00</code>, czyli „zapłacono 49,00”</p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/samples/poster-faded.jpg"><img src="../assets/samples/poster-faded.jpg" alt="Wyblakły plakat na fioletowej ścianie: z kodu QR został tylko jasny lila na kremowym tle" width="100%"></a>
      <p><b>Wyblakły kod</b><br>Plakat po miesiącach na słońcu. Druk wyblakł, kod QR nadal daje się odczytać, ale jego ocena spadła do 55 na 100. Gdy plakat <a href="../assets/samples/poster-clear.jpg">był nowy</a>, miał 92.</p>
      <p>Kod QR: <code>https://qrcode-ai.com</code></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="../assets/scenes/drink.jpg"><img src="../assets/scenes/drink.jpg" alt="Puszka napoju z czerwonych pomarańczy z rysunkiem lisa i ostro wydrukowanym kodem kreskowym z boku" width="100%"></a>
      <p><b>Wyraźny kod kreskowy</b><br>Puszka napoju z czerwonych pomarańczy, jak przy kasie. Skaner odczytuje wszystkie trzynaście cyfr:</p>
      <p>EAN-13: <code>2400482700159</code></p>
    </td>
    <td width="50%" valign="top">
      <a href="../assets/readme/objects/coffee-without-code.jpg"><img src="../assets/readme/objects/coffee-without-code.jpg" alt="Filiżanka kawy i rogalik na kawiarnianym stoliku w słońcu, nigdzie nie ma kodu" width="100%"></a>
      <p><b>Brak kodu</b><br>Kawa, rogalik i nic do odczytania. Lista <code>detections</code> jest pusta, a <code>qrscan</code> kończy pracę z kodem wyjścia <code>1</code>. To odpowiedź, a nie awaria.</p>
    </td>
  </tr>
</table>

Żeby samodzielnie odczytać obraz straganu, wyłącz limit czasu opcją `--budget-ms 0`:

```sh
curl -fsSL -O https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/scenes/pl/market.jpg
qrscan market.jpg --plain --budget-ms 0
```

Osiem [przykładowych obrazów](../assets/scenes/README.md) i dokładne teksty wszystkich kodów znajdziesz w repozytorium (po angielsku).

## Instalacja

Każdy pakiet używa tego samego silnika, a raport wszędzie ma tę samą budowę. Dostępna wersja to 0.16.0. Strony pakietów i sklepy z rozszerzeniami są w większości po angielsku.

### Wiersz poleceń

W systemach macOS i Linux polecenie zainstalujesz z [repozytorium Homebrew](https://github.com/qrcode-ai-com/homebrew-tap): `brew install qrcode-ai-com/tap/qrscan`. W systemie Windows użyj [repozytorium Scoop](https://github.com/qrcode-ai-com/scoop-bucket):

```powershell
scoop bucket add qrcode-ai https://github.com/qrcode-ai-com/scoop-bucket
scoop install qrcode-ai/qrcode-barcode-scanner
```

Są też pakiety dla systemów Debian, Ubuntu, Fedora, Arch Linux, Nix i Termux. Polecenia dla każdego z nich podaje [strona o instalacji](https://qrcode-ai-com.github.io/pl/instalacja-skanera-qr/).

### JavaScript

Jest jeden pakiet [dla Node.js](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner) i osobny [dla przeglądarki](https://www.npmjs.com/package/@qrcode-ai-com/qrcode-barcode-scanner-wasm), który działa dzięki WebAssembly:

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner
```

```sh
npm install @qrcode-ai-com/qrcode-barcode-scanner-wasm
```

Odczytaj obraz paczki w Node.js:

```js
// scan.mjs
import { readFile } from "node:fs/promises";
import { scan } from "@qrcode-ai-com/qrcode-barcode-scanner";

const report = await scan(await readFile("parcel.jpg"), { profile: "fast" });
for (const detection of report.detections) {
  console.log(detection.symbology, detection.content.text);
}
```

```sh
node scan.mjs
```

Na stronie internetowej `file` to plik wybrany przez użytkownika. Nie opuszcza on jego przeglądarki:

```js
import { loadScanner } from "@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto";

const scanner = await loadScanner();
const report = scanner.scan(await file.arrayBuffer());
```

### Python

[Pakiet z PyPI](https://pypi.org/project/qrcode-barcode-scanner/) zainstalujesz poleceniem `pip`:

```sh
pip install qrcode-barcode-scanner
```

```python
# scan.py
from pathlib import Path
import qrcode_barcode_scanner as qr

report = qr.scan(Path("parcel.jpg").read_bytes(), "fast")
for detection in report["detections"]:
    print(detection["symbology"], detection["content"]["text"])
```

```sh
python scan.py
```

### Rust

Sam silnik jest [biblioteką w serwisie crates.io](https://crates.io/crates/qrcode-barcode-scanner):

```sh
cargo init --name first-scan
cargo add qrcode-barcode-scanner
```

```rust
// src/main.rs
use qrcode_barcode_scanner::{ImageInput, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = std::fs::read("parcel.jpg")?;
    let report = Scanner::default().scan(ImageInput::encoded(&image))?;

    for code in &report.detections {
        println!("{} {}", code.symbology.name(), code.content.text.escape_debug());
    }
    Ok(())
}
```

```sh
cargo run --release
```

### Kontener Docker

[Publiczny obraz](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/pkgs/container/qrcode-barcode-scanner) odczytuje zdjęcie z bieżącego folderu, bez dostępu do sieci, w systemie Linux na AMD64 i ARM64:

```sh
docker run --rm --network none --mount type=bind,src="$PWD",dst=/input,readonly \
  ghcr.io/qrcode-ai-com/qrcode-barcode-scanner:0.16.0 /input/photo.jpg --pretty
```

### Aplikacje mobilne i inne języki

| Dla | Instalacja |
|---|---|
| Flutter<br>[pub.dev](https://pub.dev/packages/qr_barcode_scanner) | `flutter pub add qr_barcode_scanner` |
| Android, w Kotlinie<br>[JitPack](https://jitpack.io/#qrcode-ai-com/qrcode-barcode-scanner) | `implementation("com.github.qrcode-ai-com:qrcode-barcode-scanner:0.16.0")` |
| iOS i macOS, w Swifcie<br>[Swift Package Index](https://swiftpackageindex.com/qrcode-ai-com/qrcode-barcode-scanner-swift) | `.package(url: "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-swift.git", from: "0.16.0")` |
| C# i .NET<br>[NuGet](https://www.nuget.org/packages/QRCodeAI.QRCodeBarcodeScanner) | `dotnet add package QRCodeAI.QRCodeBarcodeScanner` |
| Go<br>[pkg.go.dev](https://pkg.go.dev/github.com/qrcode-ai-com/qrcode-barcode-scanner-go) | `go get github.com/qrcode-ai-com/qrcode-barcode-scanner-go@latest` |
| PHP<br>[Packagist](https://packagist.org/packages/qrcode-ai-com/qrcode-barcode-scanner) | `composer require qrcode-ai-com/qrcode-barcode-scanner` |
| Ruby<br>[RubyGems](https://rubygems.org/gems/qrcode-barcode-scanner) | `gem install qrcode-barcode-scanner` |

Pakiety dla Go i PHP uruchamiają polecenie `qrscan`, więc najpierw zainstaluj to polecenie. Dla Androida dodaj w Gradle repozytorium `https://jitpack.io`. [Przewodnik po pakietach](../guides/choosing-a-surface.mdx) (po angielsku) podaje, na jakich systemach sprawdzono wersje dla Fluttera, Androida i iOS.

Jeśli wolisz wyjść od swojego języka programowania, zajrzyj na polskie strony o [SDK do skanowania kodów QR](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-qr/sdk) i [SDK do skanowania kodów kreskowych](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-kreskowych/sdk): opisują każdy pakiet i pokazują pierwszy przykład kodu.

### Edytory, przeglądarka i automatyzacja

| Gdzie | Co zrobisz |
|---|---|
| [VS Code](https://marketplace.visualstudio.com/items?itemName=qrcode-ai-com.qrcode-barcode-scanner), a dla podobnych edytorów [Open VSX](https://open-vsx.org/extension/qrcode-ai-com/qrcode-barcode-scanner) | Klikniesz obraz w projekcie prawym przyciskiem i zobaczysz tekst każdego kodu<br>`code --install-extension qrcode-ai-com.qrcode-barcode-scanner` |
| [Firefox](https://addons.mozilla.org/pl/firefox/addon/qr-code-barcode-scanner/)<br>[Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/qr-code-barcode-scanner/aofklbbejdglckdfoboellkpbmebgcpg) | Odczytasz kod QR lub kod kreskowy ze strony, zrzutu ekranu albo pliku |
| [Obsidian](https://community.obsidian.md/plugins/qrcode-barcode-scanner) | Wstawisz do notatki teksty kodów z obrazu w swoim sejfie |
| [WordPress](https://pl.wordpress.org/plugins/qr-code-ai-qr-barcode-scanner/) | Dodasz skaner do strony swojej witryny blokiem lub shortcode’em |
| [Joomla](https://extensions.joomla.org/extension/qr-code-barcode-scanner/) | Dodasz moduł skanera do stron witryny |
| [GitHub Actions](https://github.com/marketplace/actions/qr-code-barcode-scanner) | Zatrzymasz publikację, jeśli na obrazie w repozytorium brakuje oczekiwanego kodu |
| [n8n](https://www.npmjs.com/package/@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner) | Odczytasz obrazy w przepływie pracy na własnym serwerze. Instalacja z menu community nodes:<br>`@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner` |
| [Node-RED](https://flows.nodered.org/node/@qrcode-ai-com/node-red-qrcode-barcode-scanner) | Odczytasz obrazy, które przechodzą przez przepływ<br>`npm install @qrcode-ai-com/node-red-qrcode-barcode-scanner` |
| [JupyterLab](https://pypi.org/project/jupyterlab-qrcode-barcode-scanner/) | Klikniesz prawym przyciskiem obraz leżący obok notatników<br>`python -m pip install jupyterlab-qrcode-barcode-scanner` |
| [Agenci programistyczni](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-plugin) | Poprosisz agenta AI, żeby przez serwer MCP odczytał kody z obrazu w projekcie<br>`npx skills add qrcode-ai-com/qrcode-barcode-scanner-plugin --skill qrcode-barcode-scanner` |

[Pełna lista](../../distribution/README.md) (po angielsku) pokazuje stan każdego pakietu i rozszerzenia.

## Skanowanie kamerą

Na stronie internetowej pakiet WebAssembly otwiera kamerę, w telefonie wybiera tylny aparat i odczytuje obraz klatka po klatce:

```js
import { loadScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/auto';
import { createCameraScanner } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/camera';

const scanner = await loadScanner();
const camera = createCameraScanner({
  video: document.querySelector('video'),
  scanFrame: (rgba, width, height) => scanner.scan_frame(rgba, width, height),
  onResult: (report) => showCodes(report.detections),
  onError: (error) => showMessage(error.code),
});

startButton.addEventListener('click', () => camera.start());
stopButton.addEventListener('click', () => camera.stop());
```

Funkcje `showCodes` i `showMessage` piszesz samodzielnie. Przeglądarka otwiera kamerę tylko na stronie HTTPS albo na `localhost`, i to dopiero za zgodą użytkownika, a odczytany link nigdy nie otwiera się sam. [Przewodnik dla przeglądarki](../../crates/qrcode-ai-scanner-wasm/README.md#scan-with-the-camera) (po angielsku) pokazuje też, jak obrysować każdy kod na obrazie.

## Sprawdzanie jakości kodu QR

Kod QR, który działa na ekranie, może przestać działać po wydrukowaniu w małym rozmiarze. Profil `full` sprawdza rozmiar, rozmycie, kontrast, perspektywę, obrót, światło, margines i zapas korekcji błędów. Na koniec dostajesz ocenę od 0 do 100 i wskazówki. W skrypcie ta linia powiedzie się tylko wtedy, gdy plakat dostanie co najmniej 70:

```sh
score=$(qrscan poster.png --score-only --budget-ms 0) && [ "$score" -ge 70 ]
```

| Profil | Kiedy go wybrać |
|---|---|
| `full` | Domyślny: najdokładniejsze szukanie i ocena jakości |
| `fast` | Szybsza odpowiedź dla wyraźnych obrazów |
| `frame` | Obraz z kamery, bez oceny |

Pomiary są wzorowane na normie ISO 15415 i nie zastępują certyfikatu. [Sposób liczenia oceny](../SCORING.md) opisujemy po angielsku.

## Obsługiwane formaty

| Grupa | Formaty |
|---|---|
| Kody QR | QR Code, Micro QR, prostokątny Micro QR (rMQR) |
| Inne kody 2D | Data Matrix, Aztec, PDF417, MaxiCode |
| Handel | EAN-13, EAN-8, UPC-A, UPC-E |
| Inne kody kreskowe | Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded, Telepen |

Skaner może nie znaleźć kodu Aztec, który nie leży na środku obrazu, albo mocno przekrzywionego kodu Aztec lub PDF417. Nie wiesz, jak nazywa się dany kod? Przewodnik pokazuje [każdy format na prawdziwym przedmiocie](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/formats) (po angielsku).

## Częste błędy

| Co widzisz | Dlaczego | Co zrobić |
|---|---|---|
| `unsupported or corrupt image`<br>`QRS-001` | Plik jest dokumentem PDF, zdjęciem HEIC albo stroną internetową zapisaną jako `.png` | Zapisz go jako PNG, JPEG, WebP lub GIF |
| `exceeds limit`<br>`QRS-002` lub `QRS-003` | Bok obrazu ma ponad 10&nbsp;000 pikseli albo cały obraz ponad 64&nbsp;miliony pikseli | Zmniejsz obraz albo podnieś limit dla plików, którym ufasz |
| `buffer length … does not match expected …`<br>`QRS-004` | Obraz z kamery nie jest w formacie RGBA | Przekaż dokładnie `width * height * 4` bajtów w kolejności RGBA |
| ``unknown symbology `qrcode` ``<br>`QRS-006` | Nazwy formatów muszą być takie same jak w raporcie | Wpisz `qr_code`. Komunikat błędu wymienia wszystkie nazwy |
| Brakuje kodów, a `trace.budget_exhausted` ma wartość `true` | Limit czasu przerwał szukanie | Daj więcej czasu: `--budget-ms 0`, w JavaScripcie `budgetMs: 0`, w Pythonie `budget_ms=0` |

## Częste pytania

**Widzę kod, a skaner go nie znajduje. Dlaczego?**<br>Najczęściej kod jest za mały, rozmazany, ucięty albo wydrukowany bez białego marginesu. Zrób zdjęcie z bliska i na wprost, a potem spróbuj ponownie z opcją `--budget-ms 0`. Osiem przyczyn na obrazach: [dlaczego kod QR nie działa](https://qrcode-ai-com.github.io/pl/kod-qr-nie-dziala/).

**Czy odczyta kilka kodów z jednego zdjęcia?**<br>Tak. Jedno skanowanie szuka wszystkich formatów i zwraca każdy kod wraz z położeniem. Jeśli interesują Cię tylko niektóre formaty, podaj ich nazwy: `--formats ean13,code128`.

**A kod QR uszkodzony albo zasłonięty przez logo?**<br>Zwykle tak, bo korekcja błędów odtwarza brakujące miejsca. Gdy zasłonięta część jest zbyt duża, żaden czytnik nie odzyska tekstu.

**Czy moje obrazy trafiają do internetu?**<br>Nie. Skaner działa wewnątrz Twojego programu, nie otwiera żadnego połączenia i nie wysyła żadnego obrazu. Sieć jest potrzebna tylko do instalacji.

**Jak odczytać kod QR z pliku PDF?**<br>Najpierw zamień każdą stronę na obraz, na przykład poleceniem `pdftoppm -r 200 -png file.pdf page`, a potem odczytaj te obrazy.

**Czy jest darmowy, także w produkcie komercyjnym?**<br>Tak. Wystarczy zachować teksty licencji dołączone do pakietu.

## QR Code AI

Ten silnik powstał dla QR Code AI. Jeśli chcesz od razu coś zeskanować, otwórz [skaner kodów QR online](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-qr) lub [skaner kodów kreskowych online](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-kreskowych): oba działają z kamerą, plikiem lub wklejonym obrazem, bez zakładania konta. Na iPhone’a i Androida są [aplikacja do skanowania kodów QR](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-qr/app) i [aplikacja do skanowania kodów kreskowych](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-kreskowych/app), darmowe, bez reklam i działające bez internetu.

Ten projekt tylko odczytuje kody, nie tworzy ich. Jeśli potrzebujesz nowego kodu, możesz [stworzyć kod QR](https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-qr) z własnym logo i kolorami albo użyć [generatora kodów kreskowych](https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-kreskowych) dla EAN-13, UPC-A, Code 128 lub Data Matrix. Poradniki po polsku pokazują, jak dodać [odczyt kodów QR](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-qr/integrations) i [odczyt kodów kreskowych](https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-kreskowych/integrations) do programów, których używasz. Całą resztę znajdziesz na [qrcode-ai.com](https://qrcode-ai.com/pl-PL).

## Dokumentacja, pomoc i licencja

Jest też krótki przewodnik po polsku: [jak zeskanować kod QR lub kod kreskowy ze zdjęcia](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/pl).

Szczegółowa dokumentacja jest po angielsku: [przewodnik i samouczki](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner), [polecenie `qrscan`](../api/cli.mdx), strony o [Node.js](../api/node.mdx), [przeglądarce](../api/wasm.mdx), [Pythonie](https://qrcode-barcode-scanner.readthedocs.io/en/latest/) i [Ruście](https://docs.rs/qrcode-barcode-scanner/latest/qrcode_barcode_scanner/), [wszystkie pola raportu](../api/report.mdx) oraz [porównanie z innymi czytnikami](../comparison.mdx).

Jakiś kod się nie odczytuje? Otwórz [zgłoszenie](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/issues), dołącz zdjęcie i podaj używaną wersję. Luki w zabezpieczeniach zgłaszaj zgodnie z [polityką bezpieczeństwa](../../SECURITY.md) (po angielsku).

Kod źródłowy projektu jest na [licencji MIT](../../LICENSE), a pakiety zawierające silnik na `MIT AND Apache-2.0 AND ISC`. Możesz ich używać, zmieniać je i rozpowszechniać, także w płatnych produktach, jeśli zachowasz teksty licencji. [Przewodnik po licencjach](../../LICENSING.md) (po angielsku) omawia każdy pakiet.

<sub>Nazwy i logo języków oraz narzędzi należą do ich właścicieli. Służą tylko do wskazania narzędzia i nie oznaczają partnerstwa. Marki, wydarzenie i ceny na obrazach są zmyślone.</sub>
