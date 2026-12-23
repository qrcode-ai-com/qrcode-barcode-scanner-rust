"""What the page shows around the scanner: its banner, the pictures, the QR Code AI links and Ask AI.

The pictures are the files README.md beside this app shows, at their absolute raw.githubusercontent.com
addresses: the browser loads them from GitHub, and the app reads no file of the repository to show them.
The Ask AI prompt and links are the README's own; the tests hold both to it.
"""
from typing import NamedTuple
from urllib.parse import quote, urlencode

REPOSITORY = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
PROFILE = "https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/"
BRAND = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/brand/"
BADGES = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/actions/"


class Picture(NamedTuple):
    light: str
    dark: str
    alt: str
    link: str | None = None

    def url(self, dark: bool) -> str:
        """The variant drawn for the page's theme."""
        return self.dark if dark else self.light


BANNER = Picture(
    PROFILE + "banner-streamlit-light.gif?v=6206958e7980", PROFILE + "banner-streamlit-dark.gif?v=4fe13a27d06a",
    "QR Code & Barcode Scanner in a Streamlit app: the Streamlit logo, the app's controls, "
    "and a QR code and a barcode being read", REPOSITORY)
STEPS = Picture(
    PROFILE + "how-python-light.gif?v=bb48f1698ce2", PROFILE + "how-python-dark.gif?v=60b4945fed7e",
    "How the Python package works, in three steps: install the package, pass an image or a camera frame "
    "to the engine inside your process, and read the report")
RETURNS = Picture(
    BRAND + "examples-mixed-light.png?v=8f49f18f6114", BRAND + "examples-mixed-dark.png?v=f17e7cda09dd",
    "A QR code and Code 128 decoded from the same image, each outlined where the engine measured it",
    REPOSITORY + "#examples")
FORMATS = Picture(
    BRAND + "formats-light.gif?v=e1461b6e7066", BRAND + "formats-dark.gif?v=5ff78a54fe52",
    "The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail "
    "barcodes such as EAN-13, and other linear barcodes such as Code 128", REPOSITORY + "#supported-formats")
RUNTIMES = Picture(
    BRAND + "runtimes-light.png?v=6dbd5a8cf5ba", BRAND + "runtimes-dark.png?v=57c63428574b",
    "One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, "
    "Go, PHP, and the qrscan command line", REPOSITORY + "#get-started")

SITE = "https://qrcode-ai.com/en-US/"
# The QR Code AI pages, in sentences: scanners, apps, generators, Python guides and the home page.
LINKS = (
    f"To scan with a camera, open the online [QR code scanner]({SITE}qr-code-scanner) or "
    f"[barcode scanner]({SITE}barcode-scanner). On a phone, take the "
    f"[QR code scanner app]({SITE}qr-code-scanner/app) or the [barcode scanner app]({SITE}barcode-scanner/app).",
    f"To test with a value you know, make a [QR code for a link]({SITE}qr-code-generator/link) or a "
    f"[Code 128 barcode]({SITE}barcode-generator/code-128) and compare it with the text read here. The "
    f"[QR code generator]({SITE}qr-code-generator) also makes codes for Wi-Fi, contacts and files, and the "
    f"[barcode generator]({SITE}barcode-generator) makes EAN and UPC.",
    f"To add this scan to your own Python program, follow the "
    f"[QR code scanner Python guide]({SITE}qr-code-scanner/sdk/python) or the "
    f"[barcode scanner Python guide]({SITE}barcode-scanner/sdk/python). The scanner and these tools are made by "
    "[QR Code AI](https://qrcode-ai.com/en-US).",
)

# Under a scan that found nothing.
NOTHING_FOUND = (
    "If you can see a code in the picture, read [why a QR code or a barcode does not scan]"
    "(https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning).")

PROMPT = (
    "How do I run this Streamlit scanner app on my machine and change it for my own images? This is about "
    "Scan images in a Streamlit app, part of the open-source QR Code & Barcode Scanner by QR Code AI. "
    "Provided README context (verify against the sources): A small Streamlit app that reads every QR code "
    "and barcode in an image. Take the sample or upload a picture, and the app lists each code beside the "
    "image, outlines it where the engine measured it, and shows the full report. The image is read on the "
    "server that runs the app, in memory, and the app stores nothing. Read the public pages below first "
    "and cite them; if a page is unavailable or a fact cannot be checked, say so. Give me the shortest "
    "example that works and the output I should see, then the limits and the license. Do not invent "
    "installation commands, benchmark results or comparisons. Answer in my language. Public sources: "
    "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/streamlit/README.md "
    "https://qrcode-ai.com/en-US/qr-code-scanner https://qrcode-ai.com/en-US/barcode-scanner "
    "https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python "
    "https://qrcode-ai.com/en-US/barcode-scanner/sdk/python https://qrcode-ai.com/en-US/qr-code-generator "
    "https://qrcode-ai.com/en-US/barcode-generator")

# (badge file, label, address, query parameter that carries the prompt): the README's nine assistants.
ASSISTANTS = (
    ("chatgpt", "ChatGPT", "https://chatgpt.com/", "q"),
    ("claude", "Claude", "https://claude.ai/new", "q"),
    ("gemini", "Gemini", "https://gemini.google.com/", None),
    ("grok", "Grok", "https://grok.com/", "q"),
    ("perplexity", "Perplexity", "https://www.perplexity.ai/", "q"),
    ("copilot", "Copilot", "https://copilot.com/", None),
    ("deepseek", "DeepSeek", "https://chat.deepseek.com/", None),
    ("meta-ai", "Meta AI", "https://www.meta.ai/", None),
    ("qwen", "Qwen", "https://qwen.ai/", None),
)
ASK_AI_NOTE = (
    "ChatGPT, Claude, Grok and Perplexity open with a question about this app. For Gemini, Copilot, DeepSeek, "
    "Meta AI and Qwen, paste the prompt below. Sign-in may be required. Check the answer against the "
    "documentation.")


def ask_ai_links(prompt: str = PROMPT) -> list[tuple[str, str]]:
    """(label, address) of each assistant, the prompt in the address where the assistant reads one."""
    return [(label, base + ("?" + urlencode({param: prompt}, quote_via=quote) if param else ""))
            for _, label, base, param in ASSISTANTS]


def ask_ai_markdown(prompt: str = PROMPT) -> str:
    """The nine assistants as the README's badges, each a link that opens the assistant."""
    return "\n".join(f"[![Ask {label}]({BADGES}{key}-v2.svg)]({url})"
                     for (key, *_), (label, url) in zip(ASSISTANTS, ask_ai_links(prompt), strict=True))
