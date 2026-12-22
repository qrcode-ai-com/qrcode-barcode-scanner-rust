---
myst:
  html_meta:
    description: Read a QR code from an image in Python, offline. Get the text, the Wi-Fi name and password as fields, and the four corners of the code in pixels.
---

# Read a QR code from an image in Python

Pass the bytes of a PNG, JPEG, WebP or GIF file to `scan()`. This sample is a Wi-Fi QR code:

```sh
python -m pip install qrcode-barcode-scanner
curl -fsSL -o wifi.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/payloads/wifi.png
```

```python
import qrcode_barcode_scanner as qr

with open("wifi.png", "rb") as image:
    report = qr.scan(image.read())

code = report["detections"][0]
print(code["content"]["text"])
```

```text
WIFI:T:WPA;S:QRCodeAI Guest;P:sunrise2027;;
```

## Get the fields, not only the text

`payload` holds what the text means. For a Wi-Fi code, that is the network name, the password and the security type:

```python
wifi = code["payload"]
print(wifi["kind"], "|", wifi["ssid"], "|", wifi["password"], "|", wifi["security"])
```

```text
wifi | QRCodeAI Guest | sunrise2027 | WPA
```

The other kinds are `url`, `email`, `sms`, `tel`, `geo`, `me_card`, `v_card`, `v_event`, `crypto`, `gs1` and `gs1_digital_link`. Plain text has the kind `text`. Treat a kind you do not know as text.

## Find where the code is

Each printed copy of a code is one entry in `occurrences`, with points in the pixels of the original image. This sample holds two copies of one QR code and a Code 128 barcode:

```sh
curl -fsSL -o twins.png \
  https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v0.14.1/fixtures/symbology/qr-twins-code128.png
```

```python
with open("twins.png", "rb") as image:
    report = qr.scan(image.read())

for code in report["detections"]:
    copies = code["occurrences"]
    print(code["symbology"], code["content"]["text"], len(copies), copies[0]["geometry"]["kind"])
```

```text
qr_code https://qrc-ai.com/occurrences 2 quad
code128 STOCK-4827 1 segment
```

A QR code gives a `quad`, its four corners clockwise. A linear barcode gives a `segment`, two points on the line that was read.

## Read only QR codes

Name the formats you expect. The other readers do not run:

```python
with open("twins.png", "rb") as image:
    report = qr.scan(image.read(), formats=["qr_code"])

print([code["symbology"] for code in report["detections"]])
```

```text
['qr_code']
```

:::{warning}
A QR code can hold any text, including a link to a harmful site. The scanner never opens a link. Show the address to a person, or check it, before your program does.
:::

## Make a test code

Create a code with a known address in the [link QR code generator](https://qrcode-ai.com/en-US/qr-code-generator/link), or a Wi-Fi or contact code in the [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator), and compare the text you typed with the text you read. The online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) gives you a second reading of the same file.
