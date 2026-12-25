# Brand illustrations

Images for the README files of this repository, drawn in the style of the [QR Code AI](https://qrcode-ai.com/en-US) website.

Two kinds of image live here, and they do not say the same thing:

- **Editorial illustrations** (the hero, the runtimes, the destinations). They illustrate the scanner; none of them is scan output or evidence of a result.
- **Pictures of real scans** (`examples-*`, `five-codes-*`, `formats-*`, `gs1-fields-*`, `scenes-tour.webp`). Each one shows pictures of this repository, the [sample scenes](../scenes/README.md) and the [objects](../readme/README.md), and what the scanner returned for them: the format, the exact text, the measured outline, the decoded fields. The reports and the hash of each picture are in [`../readme/scene-results.json`](../readme/scene-results.json). The outline colours, the numbers and the animation are presentation, not a scanner capability. A QR code or another matrix code is outlined on its measured corners. A barcode is underlined between its two measured ends.

| File | Shown in |
| --- | --- |
| `scanner-hero-light.webp`, `scanner-hero-dark.webp` | The root README: the animated hero, with the runtimes under their logos. |
| `scanner-hero-light.gif`, `scanner-hero-dark.gif` | The same hero, for a renderer that does not take WebP. |
| `runtimes-light.png`, `runtimes-dark.png` | "Get started", and the Go and PHP READMEs: one engine in each runtime. |
| `destinations-light.png`, `destinations-dark.png` | "Get started", and the distribution guide: where the scanner is published and the directories that list it. |
| `formats-light.webp`, `formats-dark.webp` | "Supported formats": the four families of codes, each on an object. |
| `formats-light.gif`, `formats-dark.gif` | The same four families, animated and each on an object, for the package READMEs and for a renderer that does not take WebP. |
| `examples-replay-light.webp`, `examples-replay-dark.webp` | "Examples": the five codes of the market scene, then the QR code of the concert scene. The first frame shows everything. |
| `examples-gallery-light.webp`, `examples-gallery-dark.webp` | "Examples", and the examples guide: twelve codes on objects, each with its format and value. |
| `examples-mixed-light.webp`, `examples-mixed-dark.webp` | "Examples": the QR code and the Code 128 of the parcel scene, read in one scan. |
| `examples-mixed-light.png`, `examples-mixed-dark.png` | The same picture, for the package READMEs and for a renderer that does not take WebP. |
| `five-codes-light.jpg`, `five-codes-dark.jpg` | The package READMEs: the five codes of the market scene, read in one scan. The same picture as `docs/images/five-codes-*.webp`, for a registry that does not take WebP. |
| `examples-payloads-light.webp`, `examples-payloads-dark.webp` | "Examples": link, Wi-Fi, contact, event and GS1 payloads with the fields returned. |
| `gs1-fields-light.webp`, `gs1-fields-dark.webp` | The README of the crate `qrcode-ai-gs1`: a GS1 DataMatrix read, then its text split into the fields of the report. The first frame shows everything. |
| `scenes-tour.webp` | The README of the [sample scenes](../scenes/README.md): the eight photographs, each with its codes outlined and their texts. One file for both themes. |
| `examples-gallery-*.gif`, `examples-payloads-*.png` | The same two pictures, still, under the names that the README of the earlier tags shows. |
| `examples-replay-*.gif` | The animation of `examples-replay-*.webp`, 960 pixels wide, under the name that the README of the earlier tags shows. |
| `assistant-parcel.webp` | The publisher site, "With an AI agent": the parcel scene beside a question to an assistant and the two values that `scan_image` returns. A composed picture, not a capture of one assistant. |
| `assistant-parcel-de.webp`, `-es`, `-fr`, `-it`, `-ja`, `-pt-BR` | The same picture for the pages of the publisher site in these languages, with the parcel photographed for each one and the two values read in it. |
| `mark-*-light.png`, `mark-*-dark.png` | The small logos that open a table row: a language, the command line, an install channel or a directory that lists the scanner. |

The banners that open the package READMEs (Rust, Node.js, the browser, Python, the command line, Go, PHP) and the two "how it works" animations are kept in the organization's [`.github`](https://github.com/qrcode-ai-com/.github/tree/main/profile/assets) repository, so they do not weigh on a clone of the engine. A banner quotes the first lines of its README's quick start: render it again when that code changes.

The images were rendered between 18 and 20 November 2026 from the design sources of the QR Code AI website, which are kept outside this repository, and the pictures of scans on 22 December 2026. Only rendered pixels are stored here: no font file, no website source and no logo file.

Language and platform names and logos belong to their owners; here they identify a runtime, a destination or a host and imply no endorsement. The Go gopher was designed by Renée French and is licensed under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/). The PHP logo was designed by Colin Viebrock and is licensed under [Creative Commons Attribution-ShareAlike 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Rust and the Rust logo are trademarks of the Rust Foundation, Node.js is a trademark of the OpenJS Foundation, and the Python logo is a trademark of the Python Software Foundation. GitHub and its mark are trademarks of GitHub, Inc., Visual Studio Code is a trademark of Microsoft Corporation, and the names and logos of Obsidian, ComfyUI and Glama are trademarks of their owners.

A README addresses an image by its raw URL with a `?v=` value: the first twelve characters of the file's SHA-256. Replace an image and its `?v=` value together.
