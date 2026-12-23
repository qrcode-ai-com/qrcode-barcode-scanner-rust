// The catalogs of _locales/ and the region whose pages each one links (null: no page in that
// language). Australian English takes the British pages, Latin American Spanish the Mexican ones.
// then the pages of qrcode-ai.com in each region. Every address answers 200, in its own language.
export const regions = {
  "am": null,
  "ar": "ar-AE",
  "bn": null,
  "bg": "bg-BG",
  "ca": "ca-ES",
  "zh_CN": "zh-CN",
  "zh_TW": "zh-TW",
  "hr": null,
  "cs": "cs-CZ",
  "da": "da-DK",
  "nl": "nl-NL",
  "en": "en-US",
  "en_AU": "en-GB",
  "en_GB": "en-GB",
  "en_US": "en-US",
  "et": null,
  "fil": null,
  "fi": "fi-FI",
  "fr": "fr-FR",
  "de": "de-DE",
  "el": "el-GR",
  "gu": null,
  "he": "he-IL",
  "hi": "hi-IN",
  "hu": "hu-HU",
  "id": "id-ID",
  "it": "it-IT",
  "ja": "ja-JP",
  "kn": null,
  "sw": null,
  "ko": "ko-KR",
  "lv": null,
  "lt": "lt-LT",
  "ms": "ms-MY",
  "ml": null,
  "mr": null,
  "no": "no-NO",
  "fa": null,
  "pl": "pl-PL",
  "pt_BR": "pt-BR",
  "pt_PT": "pt-PT",
  "ro": "ro-RO",
  "ru": "ru-RU",
  "sr": "sr-RS",
  "sk": "sk-SK",
  "sl": "sl-SI",
  "es": "es-ES",
  "es_419": "es-MX",
  "sv": "sv-SE",
  "ta": "ta-IN",
  "te": null,
  "th": "th-TH",
  "tr": "tr-TR",
  "uk": "uk-UA",
  "vi": "vi-VN",
  "af": "af-ZA",
  "is": "is-IS",
  "nb": "no-NO",
  "zh_HK": "zh-HK"
};
export const routes = {
  "en-US": {
    "QR_SCAN": "https://qrcode-ai.com/en-US/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/en-US/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/en-US/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/en-US/barcode-generator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/en-US/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/en-US/barcode-generator/code-128",
    "QR_GUIDE": "https://qrcode-ai.com/en-US/qr-code-scanner/integrations/browser-extension",
    "BAR_GUIDE": "https://qrcode-ai.com/en-US/barcode-scanner/integrations/browser-extension"
  },
  "fr-FR": {
    "QR_SCAN": "https://qrcode-ai.com/fr-FR/scanner-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/fr-FR/scanner-code-barres",
    "QR_GEN": "https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/fr-FR/cr%C3%A9er-qr-code/lien",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/fr-FR/g%C3%A9n%C3%A9rateur-codes-barres/code-128"
  },
  "de-DE": {
    "QR_SCAN": "https://qrcode-ai.com/de-DE/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/de-DE/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/de-DE/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/de-DE/barcode-generator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/de-DE/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/de-DE/barcode-generator/code-128"
  },
  "es-ES": {
    "QR_SCAN": "https://qrcode-ai.com/es-ES/lector-qr",
    "BAR_SCAN": "https://qrcode-ai.com/es-ES/lector-c%C3%B3digo-barras",
    "QR_GEN": "https://qrcode-ai.com/es-ES/generador-qr",
    "BAR_GEN": "https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/es-ES/generador-qr/enlace",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/es-ES/generar-c%C3%B3digos-barras/code-128"
  },
  "it-IT": {
    "QR_SCAN": "https://qrcode-ai.com/it-IT/lettore-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/it-IT/lettore-codice-barre",
    "QR_GEN": "https://qrcode-ai.com/it-IT/crea-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/it-IT/generatore-barcode",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/it-IT/crea-qr-code/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/it-IT/generatore-barcode/code-128"
  },
  "ja-JP": {
    "QR_SCAN": "https://qrcode-ai.com/ja-JP/qr%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A",
    "BAR_SCAN": "https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E8%AA%AD%E3%81%BF%E5%8F%96%E3%82%8A",
    "QR_GEN": "https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90",
    "BAR_GEN": "https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ja-JP/QR%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ja-JP/%E3%83%90%E3%83%BC%E3%82%B3%E3%83%BC%E3%83%89%E4%BD%9C%E6%88%90/code-128"
  },
  "pt-BR": {
    "QR_SCAN": "https://qrcode-ai.com/pt-BR/leitor-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/pt-BR/leitor-c%C3%B3digo-barras",
    "QR_GEN": "https://qrcode-ai.com/pt-BR/gerador-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/pt-BR/gerador-qr-code/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/pt-BR/gerador-c%C3%B3digo-barras/code-128"
  },
  "ko-KR": {
    "QR_SCAN": "https://qrcode-ai.com/ko-KR/qr%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88",
    "BAR_SCAN": "https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%8A%A4%EC%BA%90%EB%84%88",
    "QR_GEN": "https://qrcode-ai.com/ko-KR/QR%EC%BD%94%EB%93%9C-%EB%A7%8C%EB%93%A4%EA%B8%B0",
    "BAR_GEN": "https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%83%9D%EC%84%B1%EA%B8%B0",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ko-KR/QR%EC%BD%94%EB%93%9C-%EB%A7%8C%EB%93%A4%EA%B8%B0/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ko-KR/%EB%B0%94%EC%BD%94%EB%93%9C-%EC%83%9D%EC%84%B1%EA%B8%B0/code-128"
  },
  "zh-CN": {
    "QR_SCAN": "https://qrcode-ai.com/zh-CN/er-wei-ma-sao-miao-qi",
    "BAR_SCAN": "https://qrcode-ai.com/zh-CN/tiao-xing-ma-sao-miao-qi",
    "QR_GEN": "https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8",
    "BAR_GEN": "https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/zh-CN/%E4%BA%8C%E7%BB%B4%E7%A0%81%E7%94%9F%E6%88%90%E5%99%A8/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/zh-CN/tiao-xing-ma-sheng-cheng-qi/code-128"
  },
  "zh-TW": {
    "QR_SCAN": "https://qrcode-ai.com/zh-TW/qr-code-%E6%8E%83%E6%8F%8F%E5%99%A8",
    "BAR_SCAN": "https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8",
    "QR_GEN": "https://qrcode-ai.com/zh-TW/QR-Code%E7%94%A2%E7%94%9F%E5%99%A8",
    "BAR_GEN": "https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/zh-TW/QR-Code%E7%94%A2%E7%94%9F%E5%99%A8/%E7%B6%B2%E5%9D%80",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/zh-TW/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8/code-128"
  },
  "nl-NL": {
    "QR_SCAN": "https://qrcode-ai.com/nl-NL/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/nl-NL/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/nl-NL/qr-code-maken",
    "BAR_GEN": "https://qrcode-ai.com/nl-NL/barcodegenerator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/nl-NL/qr-code-maken/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/nl-NL/barcodegenerator/code-128"
  },
  "pl-PL": {
    "QR_SCAN": "https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-qr",
    "BAR_SCAN": "https://qrcode-ai.com/pl-PL/skaner-kod%C3%B3w-kreskowych",
    "QR_GEN": "https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-qr",
    "BAR_GEN": "https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-kreskowych",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-qr/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/pl-PL/generator-kod%C3%B3w-kreskowych/code-128"
  },
  "ru-RU": {
    "QR_SCAN": "https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0",
    "BAR_SCAN": "https://qrcode-ai.com/ru-RU/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2",
    "QR_GEN": "https://qrcode-ai.com/ru-RU/%D1%81%D0%BE%D0%B7%D0%B4%D0%B0%D1%82%D1%8C-qr-%D0%BA%D0%BE%D0%B4",
    "BAR_GEN": "https://qrcode-ai.com/ru-RU/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ru-RU/%D1%81%D0%BE%D0%B7%D0%B4%D0%B0%D1%82%D1%8C-qr-%D0%BA%D0%BE%D0%B4/%D1%81%D1%81%D1%8B%D0%BB%D0%BA%D0%B0",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ru-RU/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2/code-128"
  },
  "sv-SE": {
    "QR_SCAN": "https://qrcode-ai.com/sv-SE/qr-kodl%C3%A4sare",
    "BAR_SCAN": "https://qrcode-ai.com/sv-SE/streckkodsl%C3%A4sare",
    "QR_GEN": "https://qrcode-ai.com/sv-SE/skapa-qr-kod",
    "BAR_GEN": "https://qrcode-ai.com/sv-SE/skapa-streckkod",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/sv-SE/skapa-qr-kod/l%C3%A4nk",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/sv-SE/skapa-streckkod/code-128"
  },
  "tr-TR": {
    "QR_SCAN": "https://qrcode-ai.com/tr-TR/qr-kod-okuyucu",
    "BAR_SCAN": "https://qrcode-ai.com/tr-TR/barkod-okuyucu",
    "QR_GEN": "https://qrcode-ai.com/tr-TR/qr-kod-olu%C5%9Fturma",
    "BAR_GEN": "https://qrcode-ai.com/tr-TR/barkod-olu%C5%9Fturma",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/tr-TR/qr-kod-olu%C5%9Fturma/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/tr-TR/barkod-olu%C5%9Fturma/code-128"
  },
  "en-GB": {
    "QR_SCAN": "https://qrcode-ai.com/en-GB/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/en-GB/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/en-GB/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/en-GB/barcode-generator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/en-GB/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/en-GB/barcode-generator/code-128"
  },
  "es-MX": {
    "QR_SCAN": "https://qrcode-ai.com/es-MX/lector-qr",
    "BAR_SCAN": "https://qrcode-ai.com/es-MX/lector-c%C3%B3digo-barras",
    "QR_GEN": "https://qrcode-ai.com/es-MX/generador-de-qr",
    "BAR_GEN": "https://qrcode-ai.com/es-MX/generador-c%C3%B3digos-barras",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/es-MX/generador-de-qr/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/es-MX/generador-c%C3%B3digos-barras/code-128"
  },
  "fr-CA": {
    "QR_SCAN": "https://qrcode-ai.com/fr-CA/lecteur-code-qr",
    "BAR_SCAN": "https://qrcode-ai.com/fr-CA/lecteur-code-barres",
    "QR_GEN": "https://qrcode-ai.com/fr-CA/cr%C3%A9er-code-qr",
    "BAR_GEN": "https://qrcode-ai.com/fr-CA/g%C3%A9n%C3%A9rateur-codes-barres",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/fr-CA/cr%C3%A9er-code-qr/lien",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/fr-CA/g%C3%A9n%C3%A9rateur-codes-barres/code-128"
  },
  "af-ZA": {
    "QR_SCAN": "https://qrcode-ai.com/af-ZA/qr-kode-skandeerder",
    "BAR_SCAN": "https://qrcode-ai.com/af-ZA/strepieskode-skandeerder",
    "QR_GEN": "https://qrcode-ai.com/af-ZA/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/af-ZA/strepieskodegenerator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/af-ZA/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/af-ZA/strepieskodegenerator/code-128"
  },
  "ar-AE": {
    "QR_SCAN": "https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr",
    "BAR_SCAN": "https://qrcode-ai.com/ar-AE/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF",
    "QR_GEN": "https://qrcode-ai.com/ar-AE/%D8%A7%D9%86%D8%B4%D8%A7%D8%A1-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF",
    "BAR_GEN": "https://qrcode-ai.com/ar-AE/%D9%85%D9%88%D9%84%D8%AF-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF-%D9%84%D9%84%D9%85%D9%86%D8%AA%D8%AC%D8%A7%D8%AA",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ar-AE/%D8%A7%D9%86%D8%B4%D8%A7%D8%A1-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF/%D8%B1%D8%A7%D8%A8%D8%B7",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ar-AE/%D9%85%D9%88%D9%84%D8%AF-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF-%D9%84%D9%84%D9%85%D9%86%D8%AA%D8%AC%D8%A7%D8%AA/code-128"
  },
  "ar-SA": {
    "QR_SCAN": "https://qrcode-ai.com/ar-SA/%D9%85%D8%A7%D8%B3%D8%AD-%D8%B1%D9%85%D8%B2-qr",
    "BAR_SCAN": "https://qrcode-ai.com/ar-SA/%D9%85%D8%A7%D8%B3%D8%AD-%D8%A7%D9%84%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF",
    "QR_GEN": "https://qrcode-ai.com/ar-SA/%D8%A7%D9%86%D8%B4%D8%A7%D8%A1-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF",
    "BAR_GEN": "https://qrcode-ai.com/ar-SA/%D9%85%D9%88%D9%84%D8%AF-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF-%D9%84%D9%84%D9%85%D9%86%D8%AA%D8%AC%D8%A7%D8%AA",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ar-SA/%D8%A7%D9%86%D8%B4%D8%A7%D8%A1-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF/%D8%B1%D8%A7%D8%A8%D8%B7",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ar-SA/%D9%85%D9%88%D9%84%D8%AF-%D8%A8%D8%A7%D8%B1%D9%83%D9%88%D8%AF-%D9%84%D9%84%D9%85%D9%86%D8%AA%D8%AC%D8%A7%D8%AA/code-128"
  },
  "bg-BG": {
    "QR_SCAN": "https://qrcode-ai.com/bg-BG/qr-%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80",
    "BAR_SCAN": "https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D1%81%D0%BA%D0%B5%D0%BD%D0%B5%D1%80",
    "QR_GEN": "https://qrcode-ai.com/bg-BG/%D1%81%D1%8A%D0%B7%D0%B4%D0%B0%D0%B9%D1%82%D0%B5-qr-%D0%BA%D0%BE%D0%B4",
    "BAR_GEN": "https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/bg-BG/%D1%81%D1%8A%D0%B7%D0%B4%D0%B0%D0%B9%D1%82%D0%B5-qr-%D0%BA%D0%BE%D0%B4/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/bg-BG/%D0%B1%D0%B0%D1%80%D0%BA%D0%BE%D0%B4-%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80/code-128"
  },
  "ca-ES": {
    "QR_SCAN": "https://qrcode-ai.com/ca-ES/esc%C3%A0ner-codis-qr",
    "BAR_SCAN": "https://qrcode-ai.com/ca-ES/lector-codis-barres",
    "QR_GEN": "https://qrcode-ai.com/ca-ES/crear-codi-qr",
    "BAR_GEN": "https://qrcode-ai.com/ca-ES/generador-codis-barres",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ca-ES/crear-codi-qr/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ca-ES/generador-codis-barres/code-128"
  },
  "cs-CZ": {
    "QR_SCAN": "https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-qr-k%C3%B3d%C5%AF",
    "BAR_SCAN": "https://qrcode-ai.com/cs-CZ/%C4%8Dte%C4%8Dka-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF",
    "QR_GEN": "https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-qr-k%C3%B3d%C5%AF",
    "BAR_GEN": "https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-qr-k%C3%B3d%C5%AF/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/cs-CZ/gener%C3%A1tor-%C4%8D%C3%A1rov%C3%BDch-k%C3%B3d%C5%AF/code-128"
  },
  "da-DK": {
    "QR_SCAN": "https://qrcode-ai.com/da-DK/qr-kode-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/da-DK/stregkodescanner",
    "QR_GEN": "https://qrcode-ai.com/da-DK/lav-qr-kode",
    "BAR_GEN": "https://qrcode-ai.com/da-DK/stregkodegenerator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/da-DK/lav-qr-kode/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/da-DK/stregkodegenerator/code-128"
  },
  "el-GR": {
    "QR_SCAN": "https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/el-GR/%CF%83%CE%B1%CF%81%CF%89%CF%84%CE%AE%CF%82-barcode",
    "QR_GEN": "https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-barcode",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-qr-code/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/el-GR/%CE%B4%CE%B7%CE%BC%CE%B9%CE%BF%CF%85%CF%81%CE%B3%CE%AF%CE%B1-barcode/code-128"
  },
  "en-IN": {
    "QR_SCAN": "https://qrcode-ai.com/en-IN/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/en-IN/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/en-IN/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/en-IN/barcode-generator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/en-IN/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/en-IN/barcode-generator/code-128"
  },
  "en-SG": {
    "QR_SCAN": "https://qrcode-ai.com/en-SG/qr-code-scanner",
    "BAR_SCAN": "https://qrcode-ai.com/en-SG/barcode-scanner",
    "QR_GEN": "https://qrcode-ai.com/en-SG/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/en-SG/barcode-generator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/en-SG/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/en-SG/barcode-generator/code-128"
  },
  "fi-FI": {
    "QR_SCAN": "https://qrcode-ai.com/fi-FI/qr-koodinlukija",
    "BAR_SCAN": "https://qrcode-ai.com/fi-FI/viivakoodinlukija",
    "QR_GEN": "https://qrcode-ai.com/fi-FI/qr-koodi-generaattori",
    "BAR_GEN": "https://qrcode-ai.com/fi-FI/viivakoodigeneraattori",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/fi-FI/qr-koodi-generaattori/linkki",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/fi-FI/viivakoodigeneraattori/code-128"
  },
  "he-IL": {
    "QR_SCAN": "https://qrcode-ai.com/he-IL/sorek-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/he-IL/sorek-barkod",
    "QR_GEN": "https://qrcode-ai.com/he-IL/%D7%99%D7%A6%D7%99%D7%A8%D7%AA-%D7%A7%D7%95%D7%93-qr",
    "BAR_GEN": "https://qrcode-ai.com/he-IL/yetsirat-barkod-lamutsar",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/he-IL/%D7%99%D7%A6%D7%99%D7%A8%D7%AA-%D7%A7%D7%95%D7%93-qr/%D7%A7%D7%99%D7%A9%D7%95%D7%A8",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/he-IL/yetsirat-barkod-lamutsar/code-128"
  },
  "hi-IN": {
    "QR_SCAN": "https://qrcode-ai.com/hi-IN/%E0%A4%95%E0%A5%8D%E0%A4%AF%E0%A5%82%E0%A4%86%E0%A4%B0-%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0",
    "BAR_SCAN": "https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%B8%E0%A5%8D%E0%A4%95%E0%A5%88%E0%A4%A8%E0%A4%B0",
    "QR_GEN": "https://qrcode-ai.com/hi-IN/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%9C%E0%A4%A8%E0%A4%B0%E0%A5%87%E0%A4%9F%E0%A4%B0",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/hi-IN/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/hi-IN/%E0%A4%AC%E0%A4%BE%E0%A4%B0%E0%A4%95%E0%A5%8B%E0%A4%A1-%E0%A4%9C%E0%A4%A8%E0%A4%B0%E0%A5%87%E0%A4%9F%E0%A4%B0/code-128"
  },
  "hu-HU": {
    "QR_SCAN": "https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-olvas%C3%B3",
    "BAR_SCAN": "https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-olvas%C3%B3",
    "QR_GEN": "https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-gener%C3%A1tor",
    "BAR_GEN": "https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-gener%C3%A1tor",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/hu-HU/qr-k%C3%B3d-gener%C3%A1tor/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/hu-HU/vonalk%C3%B3d-gener%C3%A1tor/code-128"
  },
  "id-ID": {
    "QR_SCAN": "https://qrcode-ai.com/id-ID/scan-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/id-ID/scan-barcode",
    "QR_GEN": "https://qrcode-ai.com/id-ID/buat-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/id-ID/generator-barcode-batang",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/id-ID/buat-qr-code/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/id-ID/generator-barcode-batang/code-128"
  },
  "is-IS": {
    "QR_SCAN": "https://qrcode-ai.com/is-IS/qr-k%C3%B3%C3%B0askanni",
    "BAR_SCAN": "https://qrcode-ai.com/is-IS/strikamerkjaskanni",
    "QR_GEN": "https://qrcode-ai.com/is-IS/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/is-IS/b%C3%BAa-til-strikamerki",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/is-IS/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/is-IS/b%C3%BAa-til-strikamerki/code-128"
  },
  "lt-LT": {
    "QR_SCAN": "https://qrcode-ai.com/lt-LT/qr-kodo-skaitytuvas",
    "BAR_SCAN": "https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1ninio-kodo-skaitytuvas",
    "QR_GEN": "https://qrcode-ai.com/lt-LT/sukurti-qr-kod%C4%85",
    "BAR_GEN": "https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1nini%C5%B3-kod%C5%B3-generatorius",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/lt-LT/sukurti-qr-kod%C4%85/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/lt-LT/br%C5%ABk%C5%A1nini%C5%B3-kod%C5%B3-generatorius/code-128"
  },
  "ms-MY": {
    "QR_SCAN": "https://qrcode-ai.com/ms-MY/pengimbas-kod-qr",
    "BAR_SCAN": "https://qrcode-ai.com/ms-MY/pengimbas-kod-bar",
    "QR_GEN": "https://qrcode-ai.com/ms-MY/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/ms-MY/penjana-kod-bar",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ms-MY/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ms-MY/penjana-kod-bar/code-128"
  },
  "no-NO": {
    "QR_SCAN": "https://qrcode-ai.com/no-NO/qr-kodeskanner",
    "BAR_SCAN": "https://qrcode-ai.com/no-NO/strekkodeleser",
    "QR_GEN": "https://qrcode-ai.com/no-NO/lag-qr-kode",
    "BAR_GEN": "https://qrcode-ai.com/no-NO/strekkodegenerator",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/no-NO/lag-qr-kode/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/no-NO/strekkodegenerator/code-128"
  },
  "pt-PT": {
    "QR_SCAN": "https://qrcode-ai.com/pt-PT/leitor-qr-code",
    "BAR_SCAN": "https://qrcode-ai.com/pt-PT/leitor-c%C3%B3digo-barras",
    "QR_GEN": "https://qrcode-ai.com/pt-PT/criar-qr-code",
    "BAR_GEN": "https://qrcode-ai.com/pt-PT/gerador-c%C3%B3digo-barras",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/pt-PT/criar-qr-code/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/pt-PT/gerador-c%C3%B3digo-barras/code-128"
  },
  "ro-RO": {
    "QR_SCAN": "https://qrcode-ai.com/ro-RO/scanare-cod-qr",
    "BAR_SCAN": "https://qrcode-ai.com/ro-RO/cititor-cod-de-bare",
    "QR_GEN": "https://qrcode-ai.com/ro-RO/creare-cod-qr",
    "BAR_GEN": "https://qrcode-ai.com/ro-RO/generator-de-coduri-de-bare",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ro-RO/creare-cod-qr/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ro-RO/generator-de-coduri-de-bare/code-128"
  },
  "ru-KZ": {
    "QR_SCAN": "https://qrcode-ai.com/ru-KZ/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D0%B0",
    "BAR_SCAN": "https://qrcode-ai.com/ru-KZ/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2",
    "QR_GEN": "https://qrcode-ai.com/ru-KZ/%D1%81%D0%BE%D0%B7%D0%B4%D0%B0%D1%82%D1%8C-qr-%D0%BA%D0%BE%D0%B4",
    "BAR_GEN": "https://qrcode-ai.com/ru-KZ/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ru-KZ/%D1%81%D0%BE%D0%B7%D0%B4%D0%B0%D1%82%D1%8C-qr-%D0%BA%D0%BE%D0%B4/%D1%81%D1%81%D1%8B%D0%BB%D0%BA%D0%B0",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ru-KZ/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D0%BE%D0%B2/code-128"
  },
  "sk-SK": {
    "QR_SCAN": "https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-qr-k%C3%B3dov",
    "BAR_SCAN": "https://qrcode-ai.com/sk-SK/%C4%8D%C3%ADta%C4%8Dka-%C4%8Diarov%C3%BDch-k%C3%B3dov",
    "QR_GEN": "https://qrcode-ai.com/sk-SK/vytvorte-qr-k%C3%B3d",
    "BAR_GEN": "https://qrcode-ai.com/sk-SK/gener%C3%A1tor-%C4%8Diarov%C3%BDch-k%C3%B3dov",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/sk-SK/vytvorte-qr-k%C3%B3d/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/sk-SK/gener%C3%A1tor-%C4%8Diarov%C3%BDch-k%C3%B3dov/code-128"
  },
  "sl-SI": {
    "QR_SCAN": "https://qrcode-ai.com/sl-SI/bralnik-qr-kod",
    "BAR_SCAN": "https://qrcode-ai.com/sl-SI/bralnik-%C4%8Drtnih-kod",
    "QR_GEN": "https://qrcode-ai.com/sl-SI/ustvarite-qr-kodo",
    "BAR_GEN": "https://qrcode-ai.com/sl-SI/generator-%C4%8Drtnih-kod",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/sl-SI/ustvarite-qr-kodo/url",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/sl-SI/generator-%C4%8Drtnih-kod/code-128"
  },
  "sr-RS": {
    "QR_SCAN": "https://qrcode-ai.com/sr-RS/skener-qr-koda",
    "BAR_SCAN": "https://qrcode-ai.com/sr-RS/barkod-skener",
    "QR_GEN": "https://qrcode-ai.com/sr-RS/napravite-qr-kod",
    "BAR_GEN": "https://qrcode-ai.com/sr-RS/generator-barkodova",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/sr-RS/napravite-qr-kod/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/sr-RS/generator-barkodova/code-128"
  },
  "ta-IN": {
    "QR_SCAN": "https://qrcode-ai.com/ta-IN/qr-%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D",
    "BAR_SCAN": "https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%B8%E0%AF%8D%E0%AE%95%E0%AF%87%E0%AE%A9%E0%AE%B0%E0%AF%8D",
    "QR_GEN": "https://qrcode-ai.com/ta-IN/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%9C%E0%AF%86%E0%AE%A9%E0%AE%B0%E0%AF%87%E0%AE%9F%E0%AF%8D%E0%AE%9F%E0%AE%B0%E0%AF%8D",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/ta-IN/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/ta-IN/%E0%AE%AA%E0%AE%BE%E0%AE%B0%E0%AF%8D%E0%AE%95%E0%AF%8B%E0%AE%9F%E0%AF%81-%E0%AE%9C%E0%AF%86%E0%AE%A9%E0%AE%B0%E0%AF%87%E0%AE%9F%E0%AF%8D%E0%AE%9F%E0%AE%B0%E0%AF%8D/code-128"
  },
  "th-TH": {
    "QR_SCAN": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%84%E0%B8%B4%E0%B8%A7%E0%B8%AD%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94",
    "BAR_SCAN": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B9%81%E0%B8%81%E0%B8%99%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94",
    "QR_GEN": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87-QR-Code",
    "BAR_GEN": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87-QR-Code/%E0%B8%A5%E0%B8%B4%E0%B8%87%E0%B8%81%E0%B9%8C",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/th-TH/%E0%B8%AA%E0%B8%A3%E0%B9%89%E0%B8%B2%E0%B8%87%E0%B8%9A%E0%B8%B2%E0%B8%A3%E0%B9%8C%E0%B9%82%E0%B8%84%E0%B9%89%E0%B8%94/code-128"
  },
  "uk-UA": {
    "QR_SCAN": "https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-qr-%D0%BA%D0%BE%D0%B4%D1%96%D0%B2",
    "BAR_SCAN": "https://qrcode-ai.com/uk-UA/%D1%81%D0%BA%D0%B0%D0%BD%D0%B5%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2",
    "QR_GEN": "https://qrcode-ai.com/uk-UA/%D1%81%D1%82%D0%B2%D0%BE%D1%80%D0%B8%D1%82%D0%B8-qr-%D0%BA%D0%BE%D0%B4",
    "BAR_GEN": "https://qrcode-ai.com/uk-UA/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/uk-UA/%D1%81%D1%82%D0%B2%D0%BE%D1%80%D0%B8%D1%82%D0%B8-qr-%D0%BA%D0%BE%D0%B4/%D0%BF%D0%BE%D1%81%D0%B8%D0%BB%D0%B0%D0%BD%D0%BD%D1%8F",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/uk-UA/%D0%B3%D0%B5%D0%BD%D0%B5%D1%80%D0%B0%D1%82%D0%BE%D1%80-%D1%88%D1%82%D1%80%D0%B8%D1%85%D0%BA%D0%BE%D0%B4%D1%96%D0%B2/code-128"
  },
  "vi-VN": {
    "QR_SCAN": "https://qrcode-ai.com/vi-VN/quet-ma-qr",
    "BAR_SCAN": "https://qrcode-ai.com/vi-VN/quet-ma-vach",
    "QR_GEN": "https://qrcode-ai.com/vi-VN/tao-ma-qr",
    "BAR_GEN": "https://qrcode-ai.com/vi-VN/tao-ma-vach",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/vi-VN/tao-ma-qr/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/vi-VN/tao-ma-vach/code-128"
  },
  "zh-HK": {
    "QR_SCAN": "https://qrcode-ai.com/zh-HK/%E4%BA%8C%E7%B6%AD%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8",
    "BAR_SCAN": "https://qrcode-ai.com/zh-HK/%E6%A2%9D%E7%A2%BC%E6%8E%83%E6%8F%8F%E5%99%A8",
    "QR_GEN": "https://qrcode-ai.com/zh-HK/qr-code-generator",
    "BAR_GEN": "https://qrcode-ai.com/zh-HK/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8",
    "QR_LINK_EXAMPLE": "https://qrcode-ai.com/zh-HK/qr-code-generator/link",
    "CODE128_EXAMPLE": "https://qrcode-ai.com/zh-HK/%E6%A2%9D%E7%A2%BC%E7%94%A2%E7%94%9F%E5%99%A8/code-128"
  }
};
