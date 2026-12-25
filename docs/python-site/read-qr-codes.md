---
myst:
  html_meta:
    description: Read a QR code from an image in Python, offline. Get the text, the Wi-Fi name and password as fields, and the four corners of the code in pixels.
---

# Read a QR code from an image in Python

Pass the bytes of a PNG, JPEG, WebP or GIF file to `scan()`. This sample is the Wi-Fi card of a cafe.

```{image} images/photo-wifi-card.webp
:alt: An orange card with a QR code for the Wi-Fi of a cafe, standing on a sunny table beside an orange flower, a cup of coffee and a croissant
:class: photo
:width: 1200
:height: 800
```

Install the scanner and download the picture:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/readme/objects/wifi-card.jpg
```

```python
import qrcode_barcode_scanner as qr

with open("wifi-card.jpg", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

## Get the fields, not only the text

`payload` holds what the text means. For a Wi-Fi code, that is the network name, the password and the security type:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | Cafe Guest | flat-white-26 | WPA
```

You can make a card like this for your own network with the [Wi-Fi QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/wifi). A contact card works the same way.

```{image} images/photo-contact-card.webp
:alt: A name badge in a clear holder on a green wall, with the name Nina Fiore and a dark green QR code
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o contact-card.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/contact-card.jpg
```

```python
with open("contact-card.jpg", "rb") as image:
    contact = qr.scan(image.read())["detections"][0]["payload"]

print(contact["kind"], "|", contact["name"], "|", contact["tel"], "|", contact["email"])
```

```text
me_card | Fiore,Nina | +33639980077 | None
```

A field that the code does not hold is `None`, as `email` here. The longer format that phones save as a contact is a [vCard QR code](https://qrcode-ai.com/en-US/qr-code-generator/vcard): its kind is `v_card`, and `payload["raw"]` holds the whole card.

The other kinds are `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` and `gs1_digital_link`. Plain text has the kind `text`. Treat a kind you do not know as text.

## Find where the code is

```{image} images/corners-light.webp
:alt: A concert poster with its QR code outlined and its four corners numbered clockwise from the top left, beside the pixel coordinates of each corner
:class: scan only-light-scan
:width: 1280
:height: 720
:loading: lazy
```

```{image} images/corners-dark.webp
:alt: A concert poster with its QR code outlined and its four corners numbered clockwise from the top left, beside the pixel coordinates of each corner
:class: scan only-dark-scan
:width: 1280
:height: 720
:loading: lazy
```

Each printed copy of a code is one entry in `occurrences`, with points in the pixels of the original image. This sample shows a badge and a box with the same QR code, and a Code 128 barcode on the box.

```{image} images/photo-badge-and-box.webp
:alt: A violet event badge and an orange welcome box on a lilac table. Both carry the same QR code, and the box also has a Code 128 barcode
:class: photo
:width: 1200
:height: 800
:loading: lazy
```

```sh
curl -fsSL -o badge-and-box.jpg \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/samples/badge-and-box.jpg
```

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrcode-ai.com/qr-code-scanner 2 quad
code128 482700 1 segment
```

A QR code gives a `quad`, its four corners clockwise. A linear barcode gives a `segment`, two points on the line that was read.

## Read only QR codes

Name the formats you expect. The other readers do not run:

```python
with open("badge-and-box.jpg", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
A QR code can hold any text, including a link to a harmful site. The scanner never opens a link. Show the address to a person, or check it, before your program does.
:::

## When a QR code is not found

An image with no code gives an empty list, not an exception. Test for it before you take the first entry:

```python
def first_text(data):
    codes = qr.scan(data, formats=["qr_code"])["detections"]
    return codes[0]["content"]["text"] if codes else None

with open("wifi-card.jpg", "rb") as image:
    print(first_text(image.read()))
```

```text
WIFI:T:WPA;S:Cafe Guest;P:flat-white-26;;
```

When the picture does show a code, look at three things. The empty margin around it must be in the picture. The code must be sharp at the size you send. And the scan must have finished: when `report["trace"]["budget_exhausted"]` is `True`, scan again with `budget_ms=0`. The guide shows each cause on a picture, in [why a QR code or a barcode does not scan](https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning).

## Make a test code

Create a code with a known address in the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), or a phone number, a file or a calendar entry in the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), and compare the text you typed with the text you read. The online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) gives you a second reading of the same file.

A code already printed can be read with a phone: the [QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) shows the whole address before it opens anything, and the [barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app) reads the product number beside it. For that number, there is also the online [barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes one to test with.

These tools come from [QR Code AI](https://qrcode-ai.com/en-US). Its [QR code guide for Python](https://qrcode-ai.com/en-US/qr-code-scanner/sdk/python) and its [barcode guide for Python](https://qrcode-ai.com/en-US/barcode-scanner/sdk/python) give a second explanation of the first scan.
