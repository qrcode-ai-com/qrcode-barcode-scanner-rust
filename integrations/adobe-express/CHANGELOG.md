# Changelog

## 0.1.11

Prepared while Adobe reviews 0.1.10, not submitted.

- A web address with a user name or a password, such as `https://bank.example@other.example/`, is
  shown as text and is not a link: it opens the site after the `@`.
- When a link opens a host that the decoded text writes otherwise, such as letters of another
  alphabet that look like Latin ones, the panel names that host under the link.
- More invisible characters are shown by their code point, and an address that holds one is not a
  link: soft hyphens, fillers, blank braille patterns, variation selectors and tag characters.
- Each sentence with a count has the plural forms of its language: 1 code found, 2 codes found.
- Only the panel scrolls. A long decoded text and the full report take the height they need.
- The QR Code AI pages at the end of the panel open for every reader. A region without pages gets
  the ones of the same language, such as Mexico for Argentina, and a language without pages gets the
  English ones. The heading names their language.
- The QR Code AI pages at the end of the panel are now the two scanners, the two phone apps, the two
  generators, the two lists of guides and the home page: nine pages for each of the 48 regions.
- The words of the panel were read again in its 42 translations: one word for the scanner in each
  language, and the last line says in every language that no scan history is kept.
- Bundles the scanner engine 0.16.0. A picture or a page with several QR codes gives more of them, and fewer barcodes that are not there are listed. An EAN-13 or UPC-A barcode reads in a picture cut at its bars, and so does a QR code with a covered corner. More small and blurred QR codes are found. A crafted picture can no longer hold a scan or exhaust the memory ([the two advisories](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories)).

## 0.1.10

Answers Adobe's review of version 0.1.9.

- Text and pictures of the panel can no longer be selected, copied or dragged onto the design. Each
  decoded value has a Copy button, the only way to copy from the panel.
- Cancel, or the Escape key, stops a scan at once. The pages already read stay in the list.
- A progress bar runs during each scan. For several pages it counts them.
- A decoded `http` or `https` address is a link that opens in a new tab, on a click only. Its full
  address stays visible.
- Each message, warning and error has a close button. Clear results empties the list. Closing a
  message with the mouse leaves the panel where it is.
- Scan an image file states the formats and the largest file: PNG, JPG, JPEG, WebP or GIF, 32 MB.
- Each profile is described under the control and in its tooltip, and Compare the profiles shows the
  three together. Each result names its profile and the time it took.
- Scan first 20 pages renders one page at a time, so it can be canceled and no other page is
  rendered. One page that fails does not stop the others.
- After a scan of several pages, the panel says what to do when a code is missing: open its page and
  choose Scan this page. Adobe Express can draw a page that was not opened from reduced images.
- If the scanner cannot load, the panel says so and the next scan tries again, without reopening it.
- Messages say what to do next, and no longer show the engine's technical text. A scan that times
  out in Frame, the quickest profile, no longer advises Frame.
- GS1 DataBar Limited is shown by its name instead of `data_bar_limited`.
- Better contrast in the dark theme, and support for forced colors and reduced motion.
- Bundles the published `@qrcode-ai-com/qrcode-barcode-scanner-wasm` 0.14.1 module instead of
  0.14.0. It gives the same reports.
- The manifest also asks for `allow-popups-to-escape-sandbox`, so that an opened page works as
  usual, and `clipboard-write`, for the Copy buttons.

## 0.1.9

- Submitted to Adobe on 17 December 2026, with scanner 0.14.0. Not public.
