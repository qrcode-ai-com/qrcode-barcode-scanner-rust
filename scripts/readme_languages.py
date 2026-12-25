"""The languages of the front page: README.md and docs/readme/README.CODE.md.

scripts/test-readme-languages.py judges those pages, and scripts/build-readme-actions.py leads to them
from the page of each package."""
# code, name in the language, language of the site. The first LINE languages, the most read, stand in the first
# line of each page; the others are in the list folded under it: Latin letters by name, then the other alphabets.
LINE = 12
LANGUAGES = (('en', 'English', None), ('fr', 'Français', 'fr-FR'), ('de', 'Deutsch', 'de-DE'),
             ('es', 'Español', 'es-ES'), ('pt-BR', 'Português (Brasil)', 'pt-BR'), ('it', 'Italiano', 'it-IT'),
             ('id', 'Bahasa Indonesia', 'id-ID'), ('ja', '日本語', 'ja-JP'), ('ko', '한국어', 'ko-KR'),
             ('zh-CN', '简体中文', 'zh-CN'), ('ru', 'Русский', 'ru-RU'), ('ar', 'العربية', 'ar-AE'),
             ('af', 'Afrikaans', 'af-ZA'), ('ms', 'Bahasa Melayu', 'ms-MY'), ('ca', 'Català', 'ca-ES'),
             ('cs', 'Čeština', 'cs-CZ'), ('da', 'Dansk', 'da-DK'), ('is', 'Íslenska', 'is-IS'),
             ('lt', 'Lietuvių', 'lt-LT'), ('hu', 'Magyar', 'hu-HU'), ('nl', 'Nederlands', 'nl-NL'),
             ('nb', 'Norsk bokmål', 'no-NO'), ('pl', 'Polski', 'pl-PL'), ('ro', 'Română', 'ro-RO'),
             ('sk', 'Slovenčina', 'sk-SK'), ('sl', 'Slovenščina', 'sl-SI'), ('sr', 'Srpski', 'sr-RS'),
             ('fi', 'Suomi', 'fi-FI'), ('sv', 'Svenska', 'sv-SE'), ('vi', 'Tiếng Việt', 'vi-VN'),
             ('tr', 'Türkçe', 'tr-TR'), ('el', 'Ελληνικά', 'el-GR'), ('bg', 'Български', 'bg-BG'),
             ('uk', 'Українська', 'uk-UA'), ('he', 'עברית', 'he-IL'), ('hi', 'हिन्दी', 'hi-IN'),
             ('ta', 'தமிழ்', 'ta-IN'), ('th', 'ไทย', 'th-TH'), ('zh-TW', '繁體中文', 'zh-TW'))
FRONT_PAGE = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust'


# The languages of that line whose own name is written in Chinese, Japanese or Korean characters.
IN_ENGLISH = {'ja': 'Japanese', 'ko': 'Korean', 'zh-CN': 'Simplified Chinese'}


def language_line(in_english=False):
    """One paragraph of Markdown links to the front page in its most read languages, for a page in English.
    IN_ENGLISH names those three in English, for a marketplace that refuses their characters in an English page."""
    listed = [f'[{IN_ENGLISH.get(code, name) if in_english else name}]({FRONT_PAGE}/blob/main/docs/readme/README.{code}.md)'
              for code, name, _ in LANGUAGES[1:LINE]]
    return ('**The scanner in your language:** ' + ' · '.join(listed)
            + f' · [{len(LANGUAGES) - LINE} more]({FRONT_PAGE}#readme)')
