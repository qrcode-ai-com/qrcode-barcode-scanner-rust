# 06 · Hints — the feedback loop

`report.hints` is the machine-actionable bridge of the
*generate → scan → act → regenerate* loop. Stable order; internally
tagged (`"hint"` discriminator). Parse leniently — new hints may appear.

A hint names a **cause measured on the picture**: how large the squares are,
how far apart the two tones lie, what covers the squares (§ What the picture
shows). It is never deduced from the stress axes of the score: a cell says
that a symbol fails, not why. A weak score without a hint means that none of
these causes was found: often a small code in a large picture, whose squares
are large and whose score falls with the frame (04-score.md § Frame
sensitivity).

| `hint` | Fields | Fires when | Action for the generator/UI |
|---|---|---|---|
| `fix_finder_pattern` | `corner` (0=TL · 1=TR · 2=BL) | a finder's 1:1:3:1:1 integrity < 0.5 (also caps score ≤40), on squares that are not small: too small to be sampled, a whole corner reads broken | clear art off that corner |
| `restore_quiet_zone` | — | the ≥2-module border isn't clean (caps score ≤60), unless `surface.quiet_zone` finds 2 clear modules on every side: the light falls unevenly, and no mark is there | add margin around the symbol |
| `increase_contrast` | — | the two tones of the symbol lie less than 80 grey levels apart, on squares that are not small | darken modules / lighten background |
| `enlarge_modules` | — | a square of the symbol, or its narrowest bars, are under 2.75 pixels of the picture | bigger render or lower QR version |
| `reduce_art_texture` | — | what is drawn, or lies, over the squares costs the code, on squares that are not small and tones that are not close: the PUBLISHED UEC grade is d/f, **or** 30 % of the squares or more hold no single tone | make the logo, the image or the pattern over the squares smaller, lighter or simpler |
| `raise_error_correction` | `current` (`"l"`/`"m"`/`"q"`) | the PUBLISHED UEC grade is d/f, on squares that are not small and tones that are not close, when EC < H | regenerate at a higher EC level |
| `low_correction_margin` | `errors`, `capacity` | the PUBLISHED UEC margin = 0 (04-score.md § Synthetic UEC), not the acceptance margin of 07-pipeline.md: the worst RS block's errors spent all its parity — or, with `rescue` among the engines, its errors-only count reached it | **distrust signal**: the decode may be a miscorrection; verify content out-of-band / regenerate |
| `alpha_background_dependent` | `placement` (`light_only` · `dark_only` · `mixed` · `none`) | a transparent design's placement envelope is narrower than `any` (01-report § Alpha) | pin a background layer in the artwork, or constrain placement to `alpha.envelope.safe_luma` |
| `add_background_plate` | `color` (`white` · `black`) | rides with `alpha_background_dependent` when the design was read over white or over black: a color it was read over, the one that contrasts most with its content when it was read over both | the canonical remedy: add an opaque plate (rounded rectangle + quiet-zone margin) behind the symbol: robust everywhere, transparent look preserved around it |

## What the picture shows

Measured on the picture as given, at the first occurrence of the first
detection (01-report.md § Occurrences), before any resize. What its geometry
does not allow to measure drives no hint.

- **The size of a square.** On the outline of a QR Code, its shortest side
  over its modules per side, said by its reader or counted on the picture. On
  the finder centres a reader gives instead of an outline, the width of their
  cores over 3. On any other symbology, the
  width of the narrowest elements: a quarter of those a line crosses are at most
  as wide. The median of the lines of one direction counts, then the direction
  with the narrower elements. Greys within a sixteenth of the range around the
  middle tone cut no element, so noise does not split a wide bar.
- **The gap between the two tones.** Along the same lines (seven rows and
  seven columns of an outline, a scan line and its neighbours), the median
  grey of the elements on each side of the middle tone of the line. The gap is
  the median over the lines, in grey levels from 0 to 255. On a linear code it is
  the largest of its five lines, because the line of a reader can run along the
  edge of the bars.
- **The squares that hold no single tone.** On a QR Code whose squares are 8
  pixels or more and whose function patterns are found on its grid, the share
  of squares where two places of the central half lie more than half the gap
  apart. A solid mark over a few squares does not count here: the correction
  margin measures it.

The size is read first, then the tones, then what is drawn: small squares mix
the two tones, and close tones hide what lies over the squares.

The margin counts the squares that read wrong and not what hides them: a stain,
a tear or a glare over as many squares as a large logo drives the same hint.

### Thresholds

The three numbers come from drawn codes with a single defect. Each was chosen
on one draw and checked on another.

- **2.75 pixels.** Codes of twelve formats, a third of them QR Codes, bare,
  under five conditions: as drawn, turned and soft, in greys with noise, as a
  JPEG, turned with a lean and a shade. It is the smallest size, by quarters of
  a pixel, from which the `full`, `fast` and `frame` profiles each read at least
  98 % of them, over the next half pixel and over the one after. The formats
  differ: a QR Code reads from 2 pixels, an Aztec code asks for 4 or 5.
- **80 grey levels.** The same rule by steps of ten levels, on codes whose
  squares are 3 pixels or more.
- **30 % of the squares.** The smallest share, by steps of five points, from
  which at least three drawn QR Codes in four lose five points or more of
  their score to the drawing.

They say where a cause starts to cost, not where a code stops to read.

## Consumer patterns

- **Verify-UI badge logic**: any of the first five hints → "improve your
  design" guidance with the specific fix. `low_correction_margin` →
  "decodes, but unreliable — regenerate" (treat as failure, not success).
- `low_correction_margin` carries the worst block's `errors` and its
  parity `capacity`; with `rescue` among the engines, `errors` is the
  errors-only count of the stream — a distrust marker, not errors
  corrected. Its absence is no proof on version 1, v2-L and v3-L: an
  errors-only decode at the acceptance limit there reads a UEC margin
  above 0 and raises no hint. On those symbols the hint comes from a
  rescued read (never on v1-L) or, on v1-M and v2-L, from a word past the
  reserve that another read of its content admitted (04-score.md
  § Synthetic UEC).
- **Agent loop** (Nika): feed `hints` straight back into the generation
  prompt; the hints were designed to be actionable without image analysis.
- The score hints (the first seven rows) appear only when a score
  judgment completed: never with `score: null` — the `frame` profile, every
  axis skipped, a judgment the budget interrupted (`trace.budget_exhausted:
  true`) or a contained fault. The two alpha hints ride with the placement
  envelope (Full profile, transparent inputs), which runs whether or not the
  score did, except after a contained fault of the score computation: the
  envelope is then absent, and so are both alpha hints.
- A skipped `uec` check (04-score.md § Skipping checks) withholds what the
  margin drives — `low_correction_margin`, `raise_error_correction` and the
  margin path of `reduce_art_texture` — while the measured margin still caps
  the score value.
- From score_contract 6 the published margin is the widest one a verified
  sampling of the symbol reads (04-score.md § The correction margin). The
  margin-driven hints follow it, and a QR Code only the rxing port read
  can raise them.
