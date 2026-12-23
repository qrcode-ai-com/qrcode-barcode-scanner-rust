QR Code AI scan service
=======================

Reads the QR codes and barcodes in image files with the open-source QR Code AI scanner engine,
through a scan service that you run.

The connection asks for the base URL of that service, such as `https://scan.example.com`. The
service is `distribution/http` of https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust:
`POST /scan` reads an image, `GET /healthz` answers once the engine is loaded. It has no
authentication of its own, so put it on a network or behind a gateway you control.

Scan an Image sends a file from an earlier module and returns the scanner report: the number of
codes, each code's format, text and exact bytes, the scores, the hints and the trace. Make an API
Call sends any other request to the same service.

The guides show a scenario step by step, for [QR codes](https://qrcode-ai.com/en-US/qr-code-scanner/integrations/make)
and for [barcodes](https://qrcode-ai.com/en-US/barcode-scanner/integrations/make).

To test the module with a value you know, make an image with the
[QR code generator](https://qrcode-ai.com/en-US/qr-code-generator) or the
[barcode generator](https://qrcode-ai.com/en-US/barcode-generator). When a scenario finds no code, open
the same file in the online [QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner) or
[barcode scanner](https://qrcode-ai.com/en-US/barcode-scanner), or point a phone at the print with the
[QR code scanner app](https://qrcode-ai.com/en-US/qr-code-scanner/app) or the
[barcode scanner app](https://qrcode-ai.com/en-US/barcode-scanner/app). They are all made by
[QR Code AI](https://qrcode-ai.com/en-US).
