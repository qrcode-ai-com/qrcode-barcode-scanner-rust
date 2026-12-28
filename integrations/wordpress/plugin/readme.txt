=== QR Code AI – QR & Barcode Scanner ===
Contributors: qrcodeai
Tags: qr code, barcode, scanner, reader, scan
Requires at least: 6.6
Tested up to: 7.2
Requires PHP: 7.4
Stable tag: 0.1.9
License: MIT
License URI: https://opensource.org/licenses/MIT

QR code scanner and barcode reader for your site. Visitors read a code from a photo or an image in their browser: nothing is uploaded.

== Description ==

Add a QR code scanner and barcode scanner to any page of your site. A visitor takes a photo or chooses an image, and the page shows what each code says: the link in a QR code, the number under a product barcode, the stock reference on a label. The picture stays in view with each code marked on it, and one button copies the exact text.

This film adds the scanner to a page, where a visitor reads the code of an image. It lasts 34 seconds and has captions in 40 languages.

https://www.youtube.com/watch?v=v5ir2bSVHMo

The buttons take the colour and the corners of your theme's own buttons, on a light or a dark page. When a text would be hard to read on them, the scanner uses its own colours.

Use it as a QR code reader or a barcode reader when:

* a customer wants to see where a QR code leads before opening it;
* you want to check a label, a poster or a package before you print it;
* your team needs the text of a barcode, such as `STOCK-4827`, without typing it.

There is no account, no API key and no limit on the number of scans. The image stays on the visitor's device, and a link found in a code is never opened by itself.

The plugin is made by [QR Code AI](https://qrcode-ai.com/en-US), which creates and reads QR codes and barcodes.

= In the language of your site =

The scanner, its messages and the block settings follow the language of your WordPress site, in 38 languages: English, French, German, Spanish, Portuguese, Italian, Dutch, Catalan, Danish, Swedish, Norwegian, Finnish, Icelandic, Polish, Czech, Slovak, Slovenian, Hungarian, Romanian, Bulgarian, Serbian, Greek, Lithuanian, Ukrainian, Russian, Turkish, Hebrew, Arabic, Hindi, Tamil, Thai, Vietnamese, Indonesian, Malay, Chinese, Korean, Japanese and Afrikaans.

German comes with du and with Sie, Spanish with the words of Spain and of Latin America, Portuguese with the ones of Brazil and of Portugal, Chinese in its simplified and its traditional script. Arabic and Hebrew pages read from right to left, and a link found in a code keeps its own direction.

A site in another language shows the English texts until volunteers complete its translation on [translate.wordpress.org](https://translate.wordpress.org/projects/wp-plugins/qr-code-ai-qr-barcode-scanner/). A translation from there always comes first.

= Use it on a page =

* **Block.** In the editor, add the **QR Code AI – QR & Barcode Scanner** block, then publish the page.
* **Shortcode.** Anywhere a shortcode works, write `[qrcode_barcode_scanner]`.

The block settings, and the shortcode, choose three things:

* the reading mode offered first: thorough (`profile="full"`), fast (`profile="fast"`) or quickest (`profile="frame"`). Visitors can change it under the results;
* a section with the full technical report (`report="yes"`);
* a credit line with links to QR Code AI, to its pages in the language of your site (`credit="yes"`). It is off unless you turn it on.

= Check it with a code you know =

Make a [QR code from a link](https://qrcode-ai.com/en-US/qr-code-generator/link) and a [Code 128 barcode](https://qrcode-ai.com/en-US/barcode-generator/code-128), then compare what the page shows with what you typed. The [QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) also makes Wi-Fi and contact codes, and the [barcode generator](https://qrcode-ai.com/en-US/barcode-generator) makes retail labels such as EAN-13.

= Codes it reads =

* QR Code, Micro QR Code and rMQR Code
* Retail barcodes: EAN-13, EAN-8, UPC-A and UPC-E
* Stock and shipping barcodes: Code 128, Code 39, Code 93, Codabar, ITF, GS1 DataBar, GS1 DataBar Limited, GS1 DataBar Expanded and Telepen
* Data Matrix, Aztec, PDF417 and MaxiCode

An image can hold several codes of different kinds: all of them are listed.

= Guides, and scanning outside WordPress =

Step by step guides for this plugin: [QR codes on a WordPress page](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/wordpress) and [barcodes on a WordPress page](https://qrcode-ai.com/en-US/barcode-scanner/integrations/wordpress).

This plugin reads photos and images, not a live camera. To scan a QR code or a barcode with a live camera, open the [online QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or the [online barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or install the free iPhone and Android app for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/app) and [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/app). The plugin works without any of them.

= Privacy =

The image is read by code served from your own site and is forgotten when the page closes. The plugin makes no request to another server, sets no cookie, stores nothing in your database and collects no data.

= Source and licenses =

The plugin and its engine are open source. The [source of the plugin and its build script](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/main/integrations/wordpress) are public. The editor script in `build/` is compiled from `src/`, which is in the plugin.

The file `qrcode-barcode-scanner_bg.wasm` is compiled from the [engine source at version 0.16.0](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/tree/v0.16.0) by [this script](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/v0.16.0/scripts/build-wasm.sh), and copied unchanged from the npm package `@qrcode-ai-com/qrcode-barcode-scanner-wasm`.

The plugin's own code is under the MIT License. The engine is under MIT AND Apache-2.0 AND ISC. `LICENSE-NOTES.txt` lists each part.

== Installation ==

1. In **Plugins › Add New Plugin**, search for **QR Code AI**, then choose **Install Now** and **Activate**.
2. Edit a page and add the **QR Code AI – QR & Barcode Scanner** block.
3. Publish the page, open it on your phone and take a photo of a code.

== Frequently Asked Questions ==

= Is the image sent to my site or to anyone else? =

No. The visitor's browser reads the file. Nothing is sent to your server or to any other server.

= Which images can it read? =

PNG, JPEG, WebP and GIF. A photo taken with the camera button of a phone is a JPEG. Another type, such as HEIC, AVIF or BMP, is refused with a message that names the four types.

= Does it work as a barcode reader on a phone? =

Yes. On a phone, **Take a photo** opens the camera, and the page reads the QR code or the barcode in the photo. There is no app to install.

= The scanner finds no code. What can I do? =

Take the photo closer and in good light, with the whole code and its white margin in view. Then try the thorough reading mode under the result: it reads the same image again.

= Does it slow down my pages? =

The page loads a small script and a stylesheet. The engine, about 2.7 MB before compression, is downloaded only when a visitor reaches for the scanner. It works in the background, so the page stays responsive.

= Does it work with a Content Security Policy? =

Yes, if the policy allows WebAssembly: add `'wasm-unsafe-eval'` to `script-src`. Without it, the scanner says that WebAssembly is not allowed on this site. WordPress itself sets no such policy.

= What stays behind when I delete it? =

Nothing. It creates no option, no table and no file.

== Screenshots ==

1. A parcel label read on a shop's page: the picture with its QR code and its barcode marked, then the link and the stock reference, each with its copy button.
2. The block in the editor, drawn as visitors see it, with its settings.
3. The code of a cafe's menu card, read on a phone.

== Changelog ==

= 0.1.9 =
* The scanner engine is now 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars, and so does a QR code with a covered corner.
* More small and blurred QR codes are found.

= 0.1.8 =
* The keyboard enters the full report in every browser, Safari included, and a screen reader says its title.
* The scanner engine is now 0.15.0. A picture with several QR codes gives more of them, and fewer barcodes that are not there are shown.

= 0.1.7 =
* The scanner engine is now 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory.

= 0.1.6 =
* The scanner speaks 31 more languages, 38 with English: from Afrikaans and Arabic to Ukrainian and Vietnamese, on the page and in the editor. Portuguese now has the words of Portugal too.
* Numbers of codes are counted as each language counts them.

= 0.1.5 =
* The scanner speaks the language of your site: French, German, Spanish, Brazilian Portuguese, Italian and Japanese, on the page and in the editor.
* The links of the credit line open the pages of QR Code AI in that language. The line also links the home page and the free phone app.
* The scanner engine is now 0.14.1. It reads the same codes as before.

= 0.1.4 =
* First public release: the scanner block and the `[qrcode_barcode_scanner]` shortcode, with the scanner engine 0.14.0.

== Upgrade Notice ==

= 0.1.9 =
The scanner engine is now 0.16.0 and reads barcodes cut at their bars, and more small and blurred QR codes.

= 0.1.8 =
The keyboard and screen readers now reach the full report in every browser.
The scanner engine is now 0.15.0 and finds more of the QR codes in one picture.

= 0.1.7 =
Security update: a crafted picture could hold a scan or exhaust the memory. The scanner engine is now 0.14.2.

= 0.1.6 =
The scanner now speaks 38 languages, with the words and the numbers each of them uses.

= 0.1.5 =
The scanner now speaks the language of your site: French, German, Spanish, Brazilian Portuguese, Italian and Japanese join English.

= 0.1.4 =
First public release.
