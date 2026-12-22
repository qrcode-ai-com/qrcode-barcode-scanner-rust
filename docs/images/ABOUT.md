# Pictures of the documentation

| Files | Page | What they show |
| --- | --- | --- |
| `five-codes-*.webp` | Introduction, gallery | Five codes read in one scan. |
| `one-report-*.webp` | Tutorial | The report of `museum.jpg`, one field after the other. The animation plays once and stops on the full report. |
| `qr-code-parts-*.webp` | Glossary | The parts of the QR code of `museum.jpg`, placed from its measured corners. |
| `gs1-elements-*.webp` | GS1 | The elements of the GS1 Data Matrix of `skincare.jpg`. |
| `agent-*.webp` | Agents | A `scan_file` call of the MCP server 0.4.0 on `boarding.jpg`. |
| `cli-*.webp`, `node-*.webp`, `browser-*.webp`, `mobile-*.webp` | The page of each package | A call and its answer on `tool-case.jpg`, `drink.jpg`, `concert.jpg` and `cafe.jpg`. |
| `python-*.webp` | Python | The rMQR code of `sample-tube.jpg`. |
| `flutter-*.webp` | Flutter | The [capture](../../bindings/flutter/doc/screenshots/example-android.png) of the example app on an Android emulator, version 0.12.0. |
| `gallery-*.png`, `gs1-datamatrix.png` | Gallery, scoring, pipeline, GS1 | Codes from `fixtures/`. |

The photos are the [sample scenes](../assets/scenes/README.md) and the [objects](../assets/readme/README.md) of this
repository. The outlines, texts and scores come from the scanner 0.14.1 on these files, with no time limit (`budget_ms=0`);
those of the agent and Flutter pictures come from the answer and the capture they name. Each finished picture was
scanned again, and its code still reads.

The pictures of the Python site are in [`python-site/_static`](../python-site/_static), made in the same way.
