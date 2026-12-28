# Changelog

What each version of the JupyterLab extension `jupyterlab-qrcode-barcode-scanner` changed. The dates
are those of the releases on PyPI; the newest entry carries the date it was prepared.

## 0.1.9 (28 December 2026)

- Bundles the scanner engine 0.16.0. An EAN-13 or UPC-A barcode now reads in a picture cut at its bars. A QR code on a bottle or a bag, or half in the shade, reads more often.
- The `full` profile also reads a QR code with a covered corner, and more small or blurred ones.
- After a scan that stops, the next one works. The panel no longer asks you to reload the page.

## 0.1.8 (27 December 2026)

- The browser console of a JupyterLab older than 4.6.6 no longer says "Unsatisfied version" for this extension. Version 0.1.7 worked there, but its built files asked for the JupyterLab they were built with. They now ask for JupyterLab 4.0.0 or later, as `package.json` always did.

## 0.1.7 (26 December 2026)

- The keyboard enters the engine's full report in every browser, Safari included, and a screen reader says its name.
- Bundles the scanner engine 0.15.0. An image with several QR codes gives more of them, and fewer barcodes that are not there are listed.
- A PDF, a HEIC photo or a web page saved as `.png` is named in the panel, with what to do about it.

## 0.1.6 (24 December 2026)

- Bundles the scanner engine 0.14.2. It is a security update: a crafted picture could hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.5 (23 December 2026)

- In Jupyter Notebook 7 the panel opens over the file list. Before, the menu entry opened nothing.
- The PyPI page links the guide and this changelog.

## 0.1.4 (22 December 2026)

- For a file it cannot read, the panel now answers in sentences and gives the error code once. Before,
  the code came twice and the reason was a fragment.
- Bundles the engine 0.14.1 instead of 0.14.0.

## 0.1.3 (22 December 2026)

- Names each format as people write it, such as `Code 128`.
- Bundles the engine 0.14.0.

## 0.1.2 (11 December 2026)

- Bundles the engine 0.13.0, the first one published under `MIT AND Apache-2.0`.

## 0.1.1 (5 December 2026)

- Bundles the engine 0.12.3.

## 0.1.0 (24 November 2026)

- First version, on the engine 0.12.0, published under MIT.
