# Changelog

Versions of the QR Barcode Scanner app for Canva. The version Canva shows in its portal is its own
number: version 4 there is 0.1.7, and 0.1.8 is prepared as version 5.

## 0.1.8 · 22 December 2026

Canva reviewed 0.1.7 and asked for more space between the results than inside them. The whole panel
was reviewed against Canva's design guidelines at the same time.

### Changed

- Each code has its own card. Cards stand 16px apart, with 8px between the lines inside one, and
  sections stand 24px apart. The number of codes, the file line and the cards read as one result.
- The result and its progress appear directly under the scan button, and scroll into view.
- When several images are scanned, the codes stand under the name of their image, and each image has
  its own full report.
- The panel states the image formats and the 32 MB limit before a scan, and that vector graphics
  (SVG) can't be scanned: Canva does not hand a selected SVG to the app.
- Messages say what to do next, without status codes.
- The engine is 0.14.1. It gave the same results as 0.14.0 on the 160 test images, in the three profiles.

### Added

- A progress bar and a **Cancel scan** button while a scan runs.
- Every error message can be closed. A failed start of the scanner can be tried again.
- A message when a scan ran out of time after it found some codes. Codes may be missing, and the
  panel did not say so before.
- A name for the group of profiles, headings for the results, and spoken status changes, for screen
  readers.

### Fixed

- A connection lost during a download was reported as an unreadable image.

## 0.1.7 · 22 December 2026

- Measurements in the full report have one decimal at most, as Canva asked. Decoded values are exact.

## 0.1.6 · 22 December 2026

- GS1 DataBar Limited is shown by its name.

## 0.1.5 · 19 December 2026

- Engine 0.14.0. Clearer empty results, and no external links in the panel.
