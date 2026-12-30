# Changelog

All notable changes to this workspace. Every surface versions together — the Rust
crate + CLI, the npm node + wasm packages, the Python wheel, and the
Kotlin/Android · Swift/iOS · Flutter bindings.

## Unreleased

### Added

- **A barcode is read at every angle.** The readers follow the rows and the
  columns of a picture. A barcode that lies on a slant was therefore not read
  past a turn that depends on the height of its bars, however sharp the picture:
  from 40 degrees for a tall one, from 15 for a low one. The scanner now looks
  for bars that lie on a slant, and reads them along their own direction. There
  is no option to set. For a caller:
  - of 1,368 sharp drawn barcodes, EAN-13, EAN-8, UPC-A, UPC-E, Code 128 and ITF
    at every five degrees, with bars 20, 40 and 69 modules high, `fast` read 811
    and now reads 1,363. Of 1,260 blurred ones, half of them noisy too, it read
    633 and now reads 1,170;
  - it does so for EAN-13, EAN-8, UPC-A, UPC-E, Code 128, Code 39, Code 93,
    Codabar, ITF and Telepen, and not for the DataBar family, which is read as
    far as before;
  - `full`, `fast` and `frame` do it when the picture gave nothing at its full
    size. `full` and `fast` also do it beside the codes that they have read.
    `frame` does not: with a camera, a barcode on a slant beside another code
    waits for a picture without that code;
  - it ends nothing. The stages and the looks that come after it run as they did,
    so a code that only they read is still read beside a barcode on a slant;
  - the place of the code is the one in your picture, on its slant. The line
    given for a barcode that was read before can lie at another height of its
    bars;
  - a number read this way passes the same checks as any other, and two more. One
    read in a part of the bars of another symbol is refused, and so is an EAN, a
    UPC or a Code 128 that does not agree with the light of its bars. An ITF has
    no check digit: its line crosses all of its bars, and a second size of the
    place gives the same number. A part of it that a row of the picture reads gives
    way to the whole number, and a short ITF printed under a long one does not:
    the light between the two tells them apart;
  - there is an end to it: the parts read hold 1,048,576 pixels between them at
    most. A scan whose budget ends before that says so in
    `trace.budget_exhausted`;
  - some barcodes stay out of its reach (spec/07 property 13): light bars on a
    dark ground; bars that bend, on a crumpled bag or around a bottle; bars
    lower than some 20 pixels; and many small labels on one slant, close
    together;
  - the reads count with the `direct` stage in the trace. A code read before can
    gain a copy.
- **A QR Code printed to the edge of a dark ground is read.** A QR Code needs a
  light margin, four modules wide, and many printed ones have none: a code on a
  black card or a dark label, its outer squares melted into the ground. The
  scanner did not see those squares, and said that the picture held no code. It
  now finds them by the light ring inside them. There is no option to set. For a
  caller:
  - of 366 drawn codes without a margin, on grounds from black to dark gray, even,
    shaded or grainy, turned, seen from the side and blurred, `frame` read 69 and
    now reads 306, `fast` 74 and 333, `full` 189 and 360. No other text came out;
  - what was read before is still read: a scan goes on as if it had not seen such
    a code, for as long as it did, then adds it after the other QR Codes. They
    come before the barcodes of the picture, as always. A transparent picture is
    still laid on the ground that gives its code a margin, and judged there;
  - the score says how a code reads without this, as before. Such a code has a
    low one, down to 0 on a black ground, because another reader may not read
    it. Where the missing margin can be measured, `quiet_zone_ok` is false and the
    hint `restore_quiet_zone` comes with it;
  - a code that was read already, by the reader that says nothing of its
    structure, can now be read by the other one too. It then has a `structural`,
    a `uec` and an `iso15415` where they were null, and what they show can lower
    its score, as it does for any other code: 60 at most where the margin is
    missing or too thin. No other score moves;
  - the outline of the code is the one of its modules, as for any other.
- **The `full` profile reads small codes in large photographs.** A picture of
  more than 2,048 pixels a side is made smaller before the readers see it, and a
  small code in a photograph of 12 megapixels could lose its modules there. The
  scanner now goes back to the pixels of the picture where the smaller image
  shows a corner pattern or bars that nothing read. There is no option to set.
  For a caller:
  - of 220 photographs larger than that, without a time budget, `full` read 405
    codes and now reads 417. No code that it read is lost, and 1,019 large
    photographs without a code still give none;
  - it does so last of all, in the time that its budget has left. A scan whose
    budget ends before that says so in `trace.budget_exhausted`;
  - `fast` and `frame` do not, and read the same codes as before. A
    `ScanProfile::Custom` does when it sets `deep` and `direct`;
  - there is an end to it: the parts read hold 1,048,576 pixels between them at
    most, and a picture of more than 4,096 pixels a side is read at 4,096. These
    parts, and those of a barcode on a slant, are the only images larger than
    2,048 pixels a side that the readers see;
  - some codes stay out of its reach (spec/07 property 12): a Data Matrix, an
    Aztec or a MaxiCode symbol too small for the smaller image; a QR Code of
    version 14 or more, 73 modules a side and up, which it rarely reads; a small
    light QR Code on a dark ground beside a code that was read; and a large sheet
    of small codes close together, which is one part with too many pixels;
  - like the rest of the scanner, it can give a piece of an ITF barcode where it
    does not read the whole one: the reader checks no digit that would tell them
    apart;
  - the reads count with the `direct` stage in the trace, and the places are
    those of the original picture. A code read before can gain one or more
    copies, a place where it had none, or a second reader.
- **A Data Matrix on a bottle or a tube is read when it turns aside.** On a
  round pack its sides bend and its modules narrow to one end, and the reader
  laid a straight grid over it. When that grid reads nothing, it now follows the
  bent sides and the modules of the two timing sides, in every profile. The
  pinned decoder draws such symbols in its tests, 10 to 32 modules a side, on 15
  to 60 degrees of a cylinder and turned 30 to 60 degrees aside: upright, all of
  them read, and leaning towards the camera, more than three out of four. The
  damaged ones it draws give their text or nothing. A flat symbol is read as
  before.

### Changed

- **`versions.pipeline` is 8: the scanner does not read as the one before.**
  The entry on small codes in large photographs changes the `full` profile only,
  the one on a lamp beside a QR Code changes `full` and `fast`, and the others of
  this version change every one. The fields of the report keep their names and
  their meaning, and the score its contract, 6. A program that compares
  `versions.pipeline` with 7 has to accept 8, and
  `spec/scan-report.schema.json` asks for 8: check a report you stored with the
  schema of the version that wrote it.

- **A QR Code right beside a lamp or its reflection reads more often.** The
  scanner tells the ink from the paper by the light of the row around a pixel. A
  lamp, its reflection or a window in that row says that the paper beside it is
  dark, and a corner pattern of the code is lost. The second look, which came
  with 0.16.0, holds a pixel to the few around it. That is not enough where the
  modules are so small that the lamp is among those few, nor where one module is
  wider than they are. Where something in the picture is more than a third
  lighter than the paper of a corner pattern that the first look left in no
  code, the second look now goes on: it cuts the light a little above that
  paper, and looks once more. For a caller:
  - on 5,724 pictures `full` reads ten more QR Codes, on eight photographs, and
    `fast` eleven more, on nine. None is lost and no text is wrong;
  - it takes the time that the budget has left, like the second look, and counts
    the same pixels: a picture where nothing is that much lighter than its paper
    takes no more time. `frame` takes no second look, as before;
  - `full` looks for a blurred code last, in a scan that has read nothing: one
    that now reads the code beside the lamp ends there, as after any code read;
  - a lamp that falls on the code itself, and leaves no paper there, still hides
    it.
- **A scan takes less time and gives the same report.** The readers of linear
  barcodes read an image, its quarter turn and both in negative: the scanner
  turned the same image up to three times for them, and once is enough. It no
  longer walks a row of fewer than 14 bars and spaces, where no reader finds or
  keeps anything. It makes an image smaller, closes its gaps and warps the
  images behind the score a whole row at a time. For a caller:
  - on 5,675 pictures and in the three profiles, without a time budget, every
    report is the same but for its times: texts, places, engines, stages and
    scores. The memory a scan takes at most is about the same;
  - they take 17 % less time in all in `full`, one scan at a time on one core.
    The 505 of them where nothing is read take 19 % less;
  - under a time budget, a scan gets further before the budget ends, as on a
    faster machine: `frame` and `fast` can read codes they had no time for. Such
    a scan can also end later than before, because an attempt that has begun
    can go on past the budget (spec/02);
  - there is no option to set and no new field.
- **The decoder is `qrcode-ai-rxing` 0.10.6.** Besides the bent Data Matrix and
  the small Micro QR, it asks more of an EAN or UPC number: the guards in the
  middle and at the end must start where the digit before them ends, and be as
  wide as its modules say. It used to take the next ones on the row, so a row that
  left a turned barcode by a corner could join two halves of two barcodes. In
  return it reads a last guard that blur has closed into one bar, or that a speck
  has cut, by its place: it still ends three modules after the last digit, with
  light after it. A guard is closed by blur only where the spaces beside it are
  thinner than they should be, and five modules of light come after it: a wide bar
  of a sharp ITF-14, a little turned, is not the end of an EAN-13. For a caller:
  - on drawn pages of two labels a little turned, `fast` and `full` read many
    more right numbers than they lose, and `fast` gives fewer wrong texts;
  - a number is lost when its bars are at the limit of blur, or because the
    scanner looks at the rest of the picture around the first barcode it reads:
    when that barcode now has its true place, the rest is cut elsewhere.

### Fixed

- **A copy of a QR Code on a label of another colour is counted.** A reader cuts
  dark from light by the light around a pixel. Beside white paper, the margin of a
  green, a red or a grey label comes out as dark as the code on it, and no reader
  finds that code. A picture with the same QR Code on a white label and on a green
  one therefore gave one copy, and said nothing of the other. Another QR Code on
  the green label was missed in the same silence. The scanner now finds the corner
  patterns and the timing pattern of such a code by the light of its own label,
  and reads it (spec/07 property 14). There is no option to set. For a caller:
  - of 10,304 drawn sheets of two or eight labels, with QR Codes of versions 1 to
    7 and modules of 3 to 12 pixels, `fast` and `full` now count every label. They
    did on 6,356 and 6,360 of them. Two codes that differ by one character stay two;
  - each copy has its own place and its own `surface`. There is no limit to the
    number of colours on one picture, and a light code on a coloured label, on dark
    paper, is counted too;
  - `frame` does not read such a code. It says that one shows;
  - `trace.saturation.occurrences` is now also `true` when a QR Code shows beside
    those read and is not one of them, in every profile, or when a page has more
    to compare than the scan compares. The number of copies is then the least
    there can be. Code that takes the flag for a full report must allow for this;
  - of 3,204 pictures, `fast` and `full` read one more code on one, and give the
    same texts and copies on the others. The flag turns to `true` on 3 of them in
    `fast` and `full` and on 7 in `frame`: a QR Code that was not read is on each;
  - some codes stay out of its reach, and the report does not say so: a barcode or a
    Data Matrix on such a label; a QR Code with a corner out of sight; one of
    modules under two pixels, or under four near a diagonal; one that is blurred by
    some four tenths of a module or more, or under strong grain; one less than 40
    grey levels from its label. Of 644 drawn sheets with modules of 3 pixels turned
    by 43 degrees, 215 still lack a copy;
  - a picture where nothing is read is not asked, and `versions.pipeline` is 8.
- **The smallest Micro QR is read when it is damaged, and is no longer seen where
  there is none.** Version M1 holds five digits at most. The last of its data was
  taken for the wrong half of a byte, so a symbol of four or five digits was lost
  as soon as one of its modules was wrong. Its check codewords only detect an
  error, and one was corrected all the same: the corner of a blurred QR Code could
  then come back as a few digits, or as an empty text, and the scan ended there
  without the QR Code. A corrected M1 is now read only when its zeros, its format,
  its timing pattern and its finder pattern are where they should be. For a caller:
  - of 12,000 drawn M1, turned, blurred, noisy or stained, `full` read 7,184 and
    now reads 7,365, with a wrong or an empty text for 14 and no longer 99. `fast`
    goes from 6,104 to 6,310, and from 33 such texts to 7;
  - nothing changes on 5,724 pictures of other codes, in `full` and in `fast`.
- **The outline of a QR code lies on the code.** The scanner reads a black and
  white picture, a smaller one when yours is large, and the `quad` of a copy was
  as far off as a pixel of that one is wide. It is now laid on your own picture,
  by the edges of the finder patterns, the timing lines and the alignment
  patterns. For a caller:
  - on 8,933 drawn codes, sharp and blurred, at every size and turn, the farthest
    corner was 0.18 modules from its place for half of them and is 0.01. It was
    farther than a quarter of a module for 2,830, and is for 70;
  - the codes read, their texts, `corners` and the number of copies are the same:
    on 2,607 pictures and in the three profiles none moved;
  - what is measured on that outline can differ: the `surface` and the
    `red_ratio` of a copy, the margin that the score takes from it, and the hints
    that follow from these. Of these 2,607 pictures, 42 change their score and 15
    their hints. `quiet_zone[].seen` is told to the nearest tenth of a module, and
    was cut to the tenth below. A code that touches the edge of the picture keeps
    the space of the two sides that meet that edge, which could be told as 0;
  - a code that bends, one whose finder patterns are drawn round, and one where
    something hides the alignment pattern near its last corner keep the outline
    that their reader measured. So does a version 1, which has no such pattern,
    when the two sides beside that corner do not say where it is. So do the last
    copies of a page that holds hundreds of small codes, or some thirty to fifty of
    the largest;
  - the codes read first get their outline whatever the budget: about five of any
    size, and up to some thirty small ones. So a camera frame with a few codes is
    not said to be cut for it. When a page holds more and the budget ends, the
    others keep the outline of their reader, and `trace.budget_exhausted` says so;
  - there is no option to set and no new field.
- **`quiet_zone` stops at a thin line.** A line beside a QR code, thinner than
  about half a module, could go unseen: `clear` was then told as if nothing stood
  there, or left out. The space is now read by the rows of your own pixels as
  well. For a caller:
  - of 315 drawn pictures with one line beside the code, from a twelfth of a
    module wide to a whole one and from 1 to 3.4 modules away, `clear` gave the
    place of the line for 86, was left out for 85 and said 4 for 144. It gives the
    place of all 315 now, to half a module;
  - on 2,607 pictures read with `full`, 126 sides that had no `clear` have one, and
    53 are said clear less far than before: up to a line, a frame, a text, or the
    dots and the picture that a design draws around its code. None is said clear
    farther, and no other value of the reports moved;
  - a line as thin as a pixel that lies across two of them, each half as dark, may
    still be missed. So may one that stands out less than twice as far as the grain
    of the picture.
- **A turned ITF barcode no longer comes back as a part of its number.** An ITF
  has no check digit that the reader can hold it to, so a part of one can pass
  for a whole one. The scanner now reads a turned one along its bars, in every
  profile, and refuses a shorter number that lies on the very digits of a longer
  one. Of 228 drawn ones, at every five degrees, `fast` gave a part for 19 and
  now gives none. A short ITF printed beside a long one or under it is still
  read.
- **A small Code 128 no longer comes back as other characters.** Under two
  pixels a module, or where the bars are printed wide or thin, a row of a Code
  128 can give other characters whose check character is right, and the rows
  beside it can say them again. The scanner now asks the light of the row, as
  it does for an EAN-13 or a UPC-A: when other characters, with a right check
  character too, explain it at least twice as well, the read is refused and the
  scanner goes on to the next rows. It never gives those other characters in
  place of the ones a row reads. For a caller:
  - of 200,000 small drawn Code 128, blurred, noisy, a little turned, 234 now
    give a wrong text, and 1,254 did. No symbol that was read right is lost;
  - on 8,000 drawn pages of labels, `full` gives 5 wrong texts and gave 8;
  - there is no option to set and no new field, and `versions.pipeline` is 8.
- **A small EAN or UPC barcode gives the number of another product far less
  often.** In a picture made smaller for the readers, where a bar takes one
  pixel or two, a reader could take several digits of an EAN-13 for others, or
  its right half read from the end for the left half of another number, with a
  check digit that is right. The light of the row already refused a number when
  another one explained it twice as well. It now does so when the other one is a
  little better and the bars are clearly those of a symbol, it asks the row from
  its two ends, and it holds a number read on a black and white copy of the
  picture to the light of the picture itself (spec/07 § Acceptance). The other
  number is not published. For a caller:
  - of 256,000 drawn pages of two labels one above the other, a little turned,
    `fast` gives 277 wrong texts and 0.16.0 gave 2,367, the entry above counted
    too. No number that was read right is lost, and on two pages another wrong
    text takes the place of the first. On 16,000 of them `full` gives 20 wrong
    texts and gave 148;
  - no rule proves a number right: bars of little more than one pixel a module
    can still be read as another one;
  - there is no option to set and no new field, and `versions.pipeline` is 8.

- **A label with a hidden corner gives the number printed on it.** The left half
  of one EAN-13 in ten has the bars of a whole UPC-E whose first digit is 1.
  Where a price tag, a finger or a tear hides the right half of some rows, these
  rows gave that UPC-E: beside the EAN-13 when the other rows gave it, and in
  its place when the scan stopped there. Such a UPC-E is now followed up and
  down along its bars, and refused when others stand beside it (spec/07
  § Acceptance). The scan then goes on to the EAN-13. For a caller:
  - of 2,917 drawn labels with a hidden right corner, 2,157 gave the UPC-E in
    `full` and one does now. 2,521 gave the EAN-13 and 2,751 do now. No EAN-13
    that was read is lost;
  - of 1,000 drawn UPC-E whose first digit is 1, turned up to 20 degrees, 943
    are read, before and after;
  - its digits, printed under the bars or five modules away from them, change
    nothing: of 2,000 such drawings the same 1,680 are read. With a digit nearer
    than that beside the bars, where GS1 asks for light, 803 are read of 823;
  - such a UPC-E with other bars less than six modules past its last one, on the
    rows above or below, is no longer read;
  - where every row of the label is hidden so, nothing in the picture says that
    the UPC-E is half of another number, and it is still given;
  - there is no option to set and no new field, and `versions.pipeline` is 8.

## 0.16.0 — 2026-12-28

### Added

- **Each copy of a QR code says what the picture shows there.** The new
  optional field `occurrences[].surface` holds three things that the report
  left out. `light_on_dark` says the polarity of every copy it describes, also
  when the engine that read the symbol does not (`meta.inverted` is then
  `null`). `dark_reflectance` and `light_reflectance` are the linear light of
  its two tones, from 0 to 1. `quiet_zone` reads the space beside each of the
  four sides to four modules: `clear` is how far out it keeps the tone of the
  ground, and `seen` how far out it lies in the picture, so a picture cut at
  the edge of the code no longer looks like a picture with a light margin. A
  place is dark or light by the tones that the code has beside it, so light
  that falls unevenly makes no mark, and `clear` is absent where a shadow may
  be what darkens the space.
  They are numbers without a grade, and no detection, score or grade reads
  them. The key is absent for the other symbologies, a geometry that is
  not a `quad`, a transparent picture, and an outline on which the finders and
  the timing lines of the symbol are not found (spec/01 § Occurrences). The
  TypeScript, Python and Flutter types follow (`Occurrence.surface`).
- **The Ruby gem has its own release tag.** `gem-vX.Y.Z` publishes the gem of a
  released engine to rubygems.org, on a commit whose engine sources are the ones
  of the tag `vX.Y.Z`. Its page gives `gem install qrcode-barcode-scanner`, and
  the first push names the account that owns the gem, as rubygems.org asks.
- **Rust: `Scanner::open` hands over the picture the scanner opened.** A program
  that also needs the pixels, to show the picture with the places of its codes
  or to read it again at another size, opened the file a second time, and
  without the checks of the scanner. `open` makes them once and refuses what a
  scan refuses, with the same codes. The new `OpenedImage` gives the size, the
  pixels in RGBA (`to_rgba8`) and the orientation the file asks for, which
  nothing applies. `ImageInput::opened` scans it, as often as wanted and from
  several threads, with the report of the bytes. A scan of bytes is as before.
- **The `full` profile reads a QR Code with one of its three corner patterns
  covered, torn off or outside the picture.** These squares are what a QR Code
  is found by, and a sticker or a reflection over one of them lost the code.
  The scanner now works out the place of the third from the two others. There
  is no option to set. For a caller:
  - of 40 codes drawn with a sticker over 15 to 100 % of one square, `full`
    read 9 and now reads 40. On 964 photographs without a time budget, it reads
    6 codes more;
  - the scanner looks for these codes last of all, after the second look in
    uneven light, in the time its budget has left, so nothing else waits for
    it. A scan whose budget ends before that says so in
    `trace.budget_exhausted`. A scan that finds no such code gives the
    detections and the score it gave;
  - `fast` and `frame` do not look for them, and give the reports they gave. A
    `ScanProfile::Custom` does when it sets `deep`;
  - such a code is held to more than the others: to both its timing patterns,
    to the copy of its format that the hidden square leaves whole, from version
    7 on to its version information, and to its error correction (spec/07
    property 10). 100 pictures and 480 drawings without a readable QR Code gave
    no text more than before;
  - `engines` names `qr_grid`. The `corners` are those of the whole code, the
    hidden one included, which can lie outside the picture;
  - its score is low, often 0: the stress tests ask what a reader that needs
    the three squares would read.
    `fix_finder_pattern` comes when more than half of the modules of a square
    are wrong, which a sticker does not always do.
- **The Flutter package works with Swift Package Manager on iOS.** Flutter 3.44 and
  later take it as a Swift package that holds the library already built: the Mac that
  builds needs neither CocoaPods nor Rust for it, and Flutter no longer names it among
  the plugins that do not support Swift Package Manager. An app has nothing to change.
  With an earlier Flutter, or with Swift Package Manager turned off, it is a CocoaPods
  pod as before, and the minimum stays Flutter 3.35.3. The download from pub.dev grows
  from 2.6 MB to about 8 MB.
- **An EAN or UPC barcode cropped to its bars reads.** The readers ask for
  light before the first bar and past the last, and a picture cut out around
  the bars holds none. The scanner now adds that light itself, in the three
  profiles. There is no option to set. For a caller:
  - an EAN-13 and a UPC-A read with an edge of the picture at both ends, an
    EAN-8 and a UPC-E with an edge at one end and their light margin at the
    other. Of 319 barcodes on photographs, cut out at the bars by a program,
    none read before and 198 read now. Cut at the left side alone, 229 read,
    where 12 did;
  - a barcode that the picture cuts, even by one bar, is not read in its
    place, and does not become the number of another product: the light is
    added only around as many bars as a whole barcode has;
  - an EAN-8 or a UPC-E cut at both ends is not read, since a longer barcode
    cut at both ends can have the same bars. Nor is a UPC-E of number system
    1 without both margins, for the left half of an EAN-13 has its bars;
  - a cropped barcode is looked for in the picture as a whole. In a picture
    that also holds a code of another kind, it needs its margins as before.
    A printed barcode still needs them too: other readers ask for them.
- **The `full` profile reads QR Codes that were too small or too blurred.** The
  readers cut a picture in black and white before they look for a code, and a
  code whose modules take a pixel or two, or which is out of focus, does not
  survive the cut. When nothing at all is read, `full` now looks once more at
  the light itself. There is no option to set. For a caller:
  - of 588 codes drawn small, fine or blurred, `full` read 356 and now reads
    484. It reads a code in 681 of 785 photographs, where it did in 645, without
    a time budget. No code that it read is lost. On 11,000 pages without a QR
    Code and on 2,500 codes too damaged to be read it gives nothing more than
    before;
  - the scanner looks for these codes last of all, and only when it has read
    nothing: a blurred code beside one that reads stays unread. It takes the
    time that its budget has left, and a scan whose budget ends before that
    says so in `trace.budget_exhausted`;
  - `fast` and `frame` do not look for them, and give the reports they gave. A
    `ScanProfile::Custom` does when it sets `deep`;
  - there is an end to it: modules under one pixel and a half begin to be lost,
    and so do codes whose light runs over more than about 0.6 of a module. A
    light code on a dark ground and one on a strongly bent surface are not
    looked for this way (spec/07 property 11);
  - `engines` names `qr_grid`, and the reads count with the `direct` stage in
    the trace;
  - its score is 0 nearly always: the score says how much more a code can take
    before a phone fails, and this one is past that.

### Changed

- **A report names the scanner's own reader of QR Codes `qr_grid`, no longer
  `rqrr`. A program that looks for `"rqrr"` in `engines`, or for
  `EngineKind::Rqrr`, finds nothing any more: it has to look for `"qr_grid"`,
  or `EngineKind::QrGrid`.** `rqrr` was the name of the library that read
  these grids before. The same holds for the `reader` of an occurrence and for
  the list of `capabilities()`. For a caller:
  - a report written by 0.15 or an older version still says `rqrr`. The types
    keep that value and still read such a report; no new report is written
    with it. To check an old report with a schema, take the schema of the
    version that wrote it, as before: this one asks for `versions.pipeline` 7;
  - in Rust, `EngineKind::Rqrr` is marked deprecated, so that the compiler
    names each place to change. The feature `engine-rqrr` is now
    `engine-qr-grid`; the old name still builds the same reader;
  - in TypeScript, `EngineKind` gains `"qr_grid"`: a check that every value is
    handled asks for it. In Flutter, `EngineKind` gains `qrGrid`, and an older
    package gives `unknown` for it;
  - the `rqrr` library is no longer among the dependencies of the scanner.
- **The scanner reads the grid of a QR Code itself, from the pixels to the
  text.** It read the grid before, but the `rqrr` library decided which
  grids were codes. For a caller:
  - a QR Code with an FNC1 mark (GS1), Hanzi characters or a structured
    append header is now read by both readers, and its `engines` name both.
    Its score can rise, since the stress tests count what either one reads;
  - a grid gives a read only when its error correction and its text verify.
    It is read as it lies, and mirrored only when that way does not verify.
    A grid whose format information is more than three bits away from any
    format, or whose words need more corrections than the code allows, gives
    none. Nor does one that verifies as it lies without a text the standard
    defines, and holds something else mirrored. The other reader and the
    rescue still look at it;
  - a grid that the library corrected further than the code allows held back
    the same text read by the other reader, until something confirmed it.
    Such a grid is no longer a read and holds nothing back: that text can now
    be given. None was met in the 2,605 pictures of the comparison;
  - a grid whose text is not one the standard defines refuses the same text
    from the other reader in every pass, no longer in the first ones alone;
  - `trace` counts change with it, and `versions.pipeline` is 7: a program
    that compares it with 6 has to accept 7, and
    `spec/scan-report.schema.json` asks for 7.
- **The search for the grids of QR Codes ends with the scan.** The time
  budget and the cancellation are now asked inside that search too, as they
  are between the regions the other reader looks at. The grids found until
  then are read, and `trace.budget_exhausted` says that the scan was cut
  (spec/02 § Budget semantics). A scan without a budget gives what it gave.
- **One second past the budget of a scan, the general engine reads nothing
  more**, whatever is left of the picture. It is asked before each region
  and before each of its readers. What was read until then is kept, and
  `trace.budget_exhausted` says that the scan was cut.
- **The package pages lead further.** Twelve short films show the scanner at work
  on the pages of the command line, Go, PHP, Python, napari, JupyterLab, the browser
  package, the agents, GitHub Actions, the Firefox add-on, VS Code, Obsidian, Joomla,
  ComfyUI, WordPress and n8n, with captions in 40 languages. Each package page names
  the packages for the other languages, and says where to report a problem.
- **The HTTP service, the Node-RED node, the Rust crate and the .NET, PHP and Node.js
  packages have their films too.** A container answers with the text of delivery photos,
  a flow turns a lamp green when the code of a box is on the list, one scan is shown
  slowly from the inside, short C# programs read a shelf of instruments and add up
  invoices, a few lines of PHP read words that a piano can play, and a Node.js server
  goes on answering while it reads a photo. The captions are in 40 languages.
- **The license lines speak to the reader of a package.** They say what covers the
  package and what covers the engine in it, without the paths of a checkout.
- **The Python site, the notebooks and the two demos show a film too.** Each one is
  in the language of its page. The two demos load the player after a click only.
- **The pages of Nix, of the container and of the Apify Actor show a film too.** It shows
  the `qrscan` command reading five codes in one photo, and each page says how its own
  install differs from the one in the film.
- **Commands and code read in their order on the Arabic and Hebrew film pages.** On five
  of them, `npm install`, `npx -y`, `pip install`, `uses:` or the options of `docker run`
  stood on the wrong side of the name they come with, and the last signs of a line of Rust
  stood before it.
- **The agent plugin 0.3.11 installs in DeepSeek Harness.** `dsh plugin add` finds
  the bundle and shows the skill. The plugin has its own version and its own
  repository.
- **A QR Code printed on a bottle, a bag or a shirt reads.** One perspective
  puts the modules of a flat code at their places, and those of a bent one
  beside them. Where the grid of a code does not read, the scanner now
  follows its modules one by one from the three corner patterns, by the edges
  around each. Where the three patterns do not stand as those of a flat code
  do, the timing patterns between them lead from one to the others. A read
  found so must keep a part of the error correction unspent, like any read
  that stands alone. A code that reads flat, with either engine, is not
  followed, unless rxing's read of it leaves no such part and is refused. Nor
  is a code of more than 57 modules a side whose modules take less than three
  pixels. A code read so has no `corners`, which frame a flat grid:
  `occurrences` says where it is. The stress tests of a score follow no
  surface, and its correction margin counts no error met on one, so a score
  keeps its meaning. It can still fall for a styled code read before without a
  place in the picture: the code now has one, so its margin is measured. The
  deep attempts of the full profile follow no surface either.
- **A QR Code beside a reflection, a shadow or a strong light reads more
  often.** The scanner tells the ink from the paper by the light of the row
  around a pixel. Where the light changes within a code, that paints paper
  black or ink white, and one of the three corner patterns is lost. When a
  corner pattern belongs to no code read, the scanner now looks at the same
  picture again and holds each pixel to the few around it. A picture whose
  corner patterns are all in codes read gets no second look. What it reads
  must keep a part of the error correction unspent. It is the last thing a
  scan does, in the time its budget has left, so nothing else waits for it.
  A scan whose budget ends before it says so in `trace.budget_exhausted`.
  `fast` and `full` take this second look. `frame` does not: the next picture
  of the camera is one.
- **The Flutter package leaves out what no app uses.** The package on pub.dev carried
  the macOS, Linux and Windows build files of Flutter's plugin template, and two
  sample C functions that every iOS build compiled. A check keeps them out.

### Fixed

- **A hint names what the picture shows, and no longer guesses it from the
  score.** The hints came from the stress tests, which say that a code fails
  and not why. A code with large squares in a large page was told to enlarge
  them, and a code whose logo spends the correction at level H was told
  nothing. The scanner now measures the squares, the two tones and what is
  drawn over the code, on the picture as given. Every score, grade and axis
  stays as it was. For a caller:
  - `enlarge_modules` comes when a square, or the narrowest bar, is under 2.75
    pixels of the picture, whatever the score;
  - `increase_contrast` comes when fewer than 80 grey levels lie between the
    two tones;
  - `reduce_art_texture` comes when a logo, an image or a pattern leaves a
    correction margin graded `d` or `f`, at every level, or when it marks 30 %
    of the squares or more;
  - `raise_error_correction` comes with that same margin only, no longer with
    every score under 70;
  - `restore_quiet_zone` is not given when the space beside the code is clear
    and the light uneven, and `fix_finder_pattern` when the squares are too
    small to be sampled. The score keeps its two caps;
  - a weak score can come without a hint: none of these causes was found,
    often because a small code lies in a large picture;
  - a gate that asks for no hint at all refuses more codes than before: most
    codes with a large logo now have one. The rules and how the three numbers
    were chosen are in spec/06.
- **`add_background_plate` names a colour the design was read over.** It could
  name white for white squares beside a dark drawing.
- **MCP server: scans sent together wait their turn.** An agent that sent six
  pictures at once got two answers and four `QRSMCP_BUSY` errors, and had to
  guess that it should send them again. Two scans still run at a time in one
  process; up to 32 more now wait and start in the order they came, and
  `QRSMCP_BUSY` is the answer only past that. A waiting call holds no decoded
  picture, does not use its `budgetMs`, and leaves the queue as soon as it is
  cancelled. `qrscan://limits` gives the new limit as `waiting`.
- **The digits inside a UPC-A that the picture cuts are no longer read as an
  EAN-8.** Eight digits in the middle of a UPC-A can have the right check digit
  of an EAN-8, and its widest spaces were taken for light margins. An EAN-8 or a
  UPC-E whose bars go on to the edge of the picture is now refused, and so is one
  that has other bars nearer than a margin at one end and a margin at neither.
  One that has no margin at one end needs clearer bars than before. An EAN-8 or a
  UPC-E is no longer read where it is printed closer than six modules to other
  bars on both sides, or on one side when no light margin parts those bars from
  the edge of the picture.
- **`score.structural.quiet_zone_ok` reads its ring beside the symbol under
  two pixels a module too.** The ring was read half a pixel off, which is half
  a module at one pixel a module: its inner row took a part of its light from
  the symbol itself. A code with four light modules around it could answer
  `false`, and one with a single light module on a dark ground `true`. From
  two pixels a module on, the ring stays where it was.
- **Long GS1 element strings and Digital Link URIs are read in time proportional to
  their length**, and so are the Digital Link URIs that `digital_link_of` writes. The
  elements, the issues, their order and the URIs are those of 0.15.0.
- **A damaged QR Code of version 21 is corrected as far as its code allows.**
  The table of versions put the last alignment patterns of that size (101
  modules a side) two modules off, so the scanner's own reader and its rescue
  read some codewords beside their place, and spent the correction on them: at
  level L they read one wrong codeword a block, where the code corrects 14.
  The other 39 versions are now checked against the same rule.
- **The scanner's own reader reads large QR Codes and sheets of labels.** From
  the seven modules of a corner pattern it guessed where the far side of the
  code was, and missed it when the code was large and its modules small: of
  the versions 2 to 40, drawn at six pixels a module and seen on the reduced
  picture a scan looks at first, it lost 18, all from version 16 on. On a
  sheet of codes it took the corners of different codes together. It now
  follows the alignment patterns from one to the next, and reads all 39. Of a
  sheet of 361 drawn labels it reads 361, where it read three. The other reader
  read most of the large codes already. For a caller, more reports name both
  readers and give the `corners`, and with them the structure and the ISO/IEC
  15415 grades of the score. The same code can then have another score:
  - it rises when the stress tests, which count what either reader reads,
    are passed more often;
  - **it falls to 60 when the white margin around the code is missing.** The
    margin is measured from the corners that this reader gives. A code that
    only the other reader read had no measured margin, and its score did not
    know that it was missing. It is now measured, the score is held at 60,
    and the hint `restore_quiet_zone` says what to do (spec/04);
  - it falls by up to 10 points when one or two of the perspective tests are
    lost. This was seen on 5 of the 87 pictures of one scene, a poster whose
    code has round modules. Far more reports pass more of these tests than
    before: 119, against 9 that pass fewer.
- **The score of a code drawn with dots starts from a sturdier picture.** When
  a code only reads after a treatment of the picture, the stress tests of the
  score go through the first treatment that reads it. The strongest contrast
  came before the treatments that fill the gaps between dots, and few tests
  pass after it: a code could score 31 that now scores 83. That contrast is now
  tried last. The codes read are the same. Of 3,564 pictures, this change
  alone raises four scores in the `full` profile and lowers none. Of 1,080
  plain codes drawn with dots of many sizes, it raises 143 and lowers 13, by
  23 points at most.
- **A scan that stops no longer wears out the browser module.** When a reader
  fails inside the WebAssembly module, the call throws, most often
  `RuntimeError: unreachable`. What it had taken stayed taken, and with time
  the module read nothing more until the page was loaded again. The next call
  now runs on a fresh instance of the module that is already compiled. The
  caller keeps the same `scanner` and the same functions, and nothing is
  fetched or compiled again. The error is the one thrown before, and the
  reports and the time of the other scans do not change. Every entry of the
  npm package has it: `/auto`, `/node`, `/scan` and the root.
- **A small code beside a large barcode is read, and no longer left out.** A
  scan looks first at a reduced copy of the picture. When that copy gave a
  barcode, a Data Matrix or another code that is not a QR Code, the scan
  stopped there, and a small QR Code or a narrow barcode beside it, too fine
  for the copy, went unreported. The scan now looks at the full picture
  first, without reading it: when it sees the corner patterns of a QR Code
  or the bars of a barcode beside the codes it has, it reads the full
  picture once, for every kind of code, in the `fast` and `full` profiles,
  within the time limit. `frame` does not change: a camera has its next
  picture for a second look. A picture that holds one code stops as early as
  before, unless something else in it looks like fine bars: the crimped end of
  a tube, the binding of a notebook. The trace shows a `direct` stage after
  `pyramid` when the full picture was read. Some neighbors are still left out
  when nothing else shows beside the codes read: a small Data Matrix, Aztec or
  PDF417, some QR Codes of modules under two pixels wide, and a barcode under
  about 40 pixels high (spec/07, property 2).
- **The JupyterLab extension 0.1.8 asks for JupyterLab 4.0.0 or later**, as its
  `package.json` always did. The built files of 0.1.7 asked for 4.6.6, the JupyterLab
  that the builder knows: the browser console of an older one said "Unsatisfied
  version", and the scan worked all the same.
- **The edit panel of the Node-RED node has a clean title.** It read `Edit qr
  &amp; barcode scan node`, because the editor escapes an `&` twice. The node is now
  named "qr and barcode scan" in English and "QR- und Barcode-Scan" in German.
- **The PHP README says what a scan started by cron needs**: the full path of `qrscan`,
  and that of `php` in the official Docker image. The `PATH` of cron often leaves
  `/usr/local/bin` out.
- **The pages no longer promise to read every code of a picture.** No reader can
  promise that. The READMEs, the package and store pages and their translations now
  speak of the QR codes and barcodes of a picture. The help of `qrscan` says the same.
- **The Dify pages say which address a self-hosted Dify needs.** Without
  `INTERNAL_FILES_URL` or `FILES_URL`, the plugin gets a picture without an address and
  answers `Invalid file URL`, then `Request URL is missing an 'http://' or 'https://'
  protocol`. In Docker, one line in `docker/.env` is enough.

## 0.15.0 — 2026-12-26

### Added

- **A small copy of the picture is read for QR codes.** A scan that has found
  no QR code or other matrix code ends with one more look, at a copy of 224
  pixels a side at most. That small, the texture drawn over an artistic code
  is gone and the code stays. The `frame` profile, which looks at a picture
  at two sizes only, now reads 157 of 172 artistic pictures, against 44, and
  323 of 380 simulated photographs, against 306. The `full` profile already
  read most of them: 171, against 168, and 370, against 369. Of 487 real
  photographs that hold a code, `frame` reads 398, against 393, and `full`
  431, against 428.
  - A picture whose QR code was read keeps its report, its score and its
    time. Of the pictures measured without a budget, 2,744 in `frame` and
    2,115 in `full`, none lost a code and none gained a wrong one.
  - The others cost about 2 ms more, 11 at most in that measure. A count of
    pixels bounds the look and the budget does not: a scan whose time has
    run out still takes it.
  - Barcodes are not looked for in the copy: a number that only so small a
    copy gives is too often wrong. A QR code beside a barcode can now be
    added to it, and is then the first detection.
  - `trace.stages` names the look `small`. It follows the `pyramid` option,
    and does not run when `formats` lists no QR code (spec/07 property 9).
- **A picture that holds several QR codes gives more of them.** The `full` and
  `fast` profiles look at the picture once more, around the QR codes they
  have read: a small code beside a large one was often missed. Of 536 real
  photographs, 38 give more than before: `full` reads 684 codes, against
  641, and finds 937 of the 1,232 places drawn by hand, against 768. `fast`
  gains as many without a budget, and 33 codes within its 800 ms.
  - Of the 2,261 pictures measured, none lost a code or a place, none gained
    a wrong one, and those that hold no code still give none. Two codes with
    the same text beside each other are two places of one content; the same
    code read twice stays one place.
  - The look takes about 25 ms of processor time in the scans that make it,
    4 in 10 here. A real photograph with one code takes 4 % more time than
    before, one with several 14 %. A code alone on a plain background costs
    nothing more. The time budget and the cancellation hold there as
    elsewhere.
  - `frame`, the profile of a camera, does not make it: its reports and its
    time are those of before. For a small code beside a large one, choose
    `fast` or `full`.
  - The order of the report is the same: QR codes first, then the earliest
    read, and the score judges the first one. A code that only the look reads
    comes after the QR codes already read. On one photograph of the 38, the
    small size had read a code before the others, without the proof that the
    scanner asks for: the look gives it, and that code now comes first.
  - For a code read only at a small size, the report can now give its outline
    and its version. `trace.stages` counts the look as a transform of `direct`
    (spec/07 property 2).
- **Each copy of a code in a colour picture has its `red_ratio`.** The new
  optional field of `occurrences[]` is the red light the dark part of the copy
  sends back over the red light its light part does, estimated from the red
  channel of the picture in linear light: `0` for black on white, `0.631` for
  `#d00000` on white, over `1` when the dark part holds more red. The score
  and its contrast are measured in grey, where a red code looks dark, and
  nothing in the report said so. It is a number alone: the scanner states no
  limit, and no detection, score, grade or hint reads it. It is an estimate
  from a picture and not a measure of ink: a deep red ink can look dark on a
  screen. The key is absent for a grey picture, a transparent one, a copy
  whose geometry is neither a `quad` nor a `segment`, and pixels too few or
  too even to compare (spec/01 § Occurrences). The TypeScript, Python and
  Flutter types follow (`Occurrence.redRatio` in Dart).
- **`qrscan --plain` prints one line for each code**: its format, a tab and
  its text. `qrscan photo.jpg --plain` answers at once, without another
  program, and `cut`, `grep` or a loop take the lines as they are. A text
  cannot end its line or act on the terminal: a line break, a tab, a terminal
  sequence and the characters that hide or turn a text are shown escaped
  (spec/03 § CLI `--plain` lines). Nothing is scored, so the whole time budget
  goes to the codes. The JSON report stays the default.
- **`qrscan --help` ends with a first scan that works in an empty folder**: the
  command that downloads a photo, the one that reads it, and its five lines.

### Changed

- **`versions.pipeline` is 6: this version does not read as the one before.** The
  entries of this section say what changes: the second line that more linear
  codes need, the second look around the QR codes already read, and the small copy.
  One picture can give more codes than with 0.14.2, or fewer. The fields of the
  report keep their names and their meaning, and the score its contract, 6. A
  program that compares `versions.pipeline` with 5 has to accept 6, and
  `spec/scan-report.schema.json` asks for 6: check a report you stored with the
  schema of the version that wrote it.
- **A file that is no picture is named, with what to do about it.** An empty
  file, a PDF, a HEIC photo, an SVG drawing, a web page saved as a picture and
  a picture in a format that is not read (AVIF, TIFF, BMP) each have their
  sentence, by their content and not by their name. It is the message of
  `QRS-001` in the library, so Node.js, Python, the browser and the mobile
  bindings show it too. The code, its place and the exit code do not change.
  `qrscan` also says so for a folder, a web address and a missing file.
- **The JSON of `qrscan` writes as `\u` escapes the characters that act on a
  terminal or on the reader's eye**: U+007F to U+009F, the line separators, the
  marks that turn a text and the characters that show nothing. A program that
  reads the JSON gets the same text as before. The other packages return a
  report and print nothing: they do not change.
- **`qrscan --pretty` uses the words of the report.** A format is `qr_code`,
  the name `--formats` takes, and no longer `QrCode`. The fields of a Wi-Fi
  code, a contact or a GS1 code have a line each. A picture without a code is
  `no code found`, since barcodes are read too.
- **A scan ends closer to its time.** The time budget and the cancellation
  are now looked at inside a reading of the picture, and no longer only
  between two. What was read until then is kept, and
  `trace.budget_exhausted` says that the scan was cut (spec/02 § Budget
  semantics). What it costs: a scan bounded to 80 ms, the `frame` profile,
  may lose a code it took longer than that to read; and on a page of many
  codes, a scan whose time runs out gives fewer of them than before, how
  many depending on the speed of the machine. On pages of 2,048 pixels a
  side, in a scan late from its start: 13 of the 16 codes given before, on a
  sheet of 361 QR Codes; 6 of the 16, on a sheet of 36 EAN-13. A scan
  without a budget gives what it gave.
- **A linear code is published once a second line of its bars agrees with
  it.** The rule held UPC-E, EAN-8, EAN-13 and UPC-A; it now holds ITF,
  Codabar, Code 128 and Telepen too, and a Code 39 of up to four characters or
  a Code 93 of one. Digits read out of the grain of an empty page, a part of a
  turned ITF and characters no bar draws are no longer given as a code. A read
  the rule refuses no longer ends the scan of its image either: the scanner
  goes on to the next rows, so a false read does not hide the code another row
  reads (spec/07 § Acceptance, rule 3). Light bars on a dark ground are held
  to lines of light bars, whatever else the picture shows.
- **An EAN-13, a UPC-A, an EAN-8 or a UPC-E that the light of its own row
  contradicts is refused.** Bars printed or photographed a little wide make a
  1 read as a 7 and a 2 as an 8, and two or three such changes can leave the
  check digit right: every row then says the same wrong product number. The
  scanner compares the light of each module with the number read, and refuses
  the number when another one explains it clearly better.
- **What it costs: some codes read before are no longer read.** An ITF, a
  Codabar, a Code 128 or a Telepen whose bars are five modules tall or less
  has no second line, and is not given. On 8,000 drawn pages that hold 11,930
  codes, 66 of the 8,135 codes read before are no longer read (0.8 %), 45 of
  them under two and a half pixels a module, and ITF first; 226 others are
  newly read, and codes nobody drew go from 142 to 8. On 3,000 drawn pages
  without a code they go from 74 to 0. On 4,000 pages of light bars on a dark
  ground, the `fast` profile loses 43 of 3,862 codes (1.1 %) and newly reads
  164, and codes nobody drew go from 88 to 4. On 598 photographs of products,
  no code that is there is lost, and four EAN-13 are newly read.
- **The documentation says how a picture becomes gray.** Raw RGBA pixels and a
  picture with transparency use BT.601 weights, an opaque picture file uses BT.709
  weights, so the report of pixels you decoded yourself can differ from the report
  of the file. The specification named BT.601 for both. No code changed.
- **The notebook opens on Binder again.** Binder copied the whole repository to its
  builder, more than 1 GB, and gave up without a message. A session now holds the
  notebooks alone, 6 MB, and is ready in 35 to 78 seconds. The links open the tag
  `demos-v0.14.2-r2`, and a check keeps the session small.
- **The notebooks try a download again.** A sample picture that a busy server
  refuses is asked a second and a third time, in the eight notebooks.
- **The first commands of each page work in an empty folder.** The pages of Rust,
  .NET, Go, PHP, Flutter and Python name the project or the virtual environment to
  make first, the packages an example needs and the file a program goes in. Go and
  PHP show how a Linux server takes `qrscan` from the release. No command carries a
  comment any more: the shell of a Mac handed it to `npm`, `pip` or `cargo`, which
  refused it. A check keeps it so.
- **The browser examples answer when no code is read.** They wait for the module if a
  visitor chooses a picture first, and show the message of a file the scanner refuses.
- **The Deno example runs on the day of a release.** Deno waits 24 hours before it takes
  a new version, and the example named that version: it now uses the one that
  `deno add` picked.
- **The pages say how to read a photo of an iPhone.** Node.js, Python and the command
  line each name the tool that turns a HEIC file into one the scanner opens.
- **Every package that holds the engine carries `THIRD-PARTY.md`**: the notices of
  the reader code derived from rxing, rqrr and quirc. The command-line crate, the
  Node.js packages and the Python wheel gain the file that the other packages
  already ship, and the package inspections refuse an archive without it.
- **The source archive is fifteen times lighter**: 21 MB instead of 322 MB. It leaves out
  the photographs of the package pages, which nothing in the program or its tests reads.
  Nix, conda, Termux, FreeBSD, MSYS2 and the Fedora build download that archive.
- **Every type of the JavaScript packages says what it holds**: its unit or range,
  and when it is absent. An editor shows it as you type. No type, name or
  behavior changes.
- **The JSR package is published by a workflow of this repository, with a
  signature**, and its page names no version: Deno refuses by default an exact
  version on the day it comes out.
- **A retail mode sends an item whose Digital Link has a fault in its address
  alone.** A trailing slash, a sign that the URI must percent-encode, an
  invalid escape, an illegal character, a host that no domain name writes or a
  legacy form read by the option left the whole link out of its pack, although its GTIN, its
  lot and its dates were read and checked: a till lost the product for a sign
  in the address. Such a link now joins its pack. Its payload still has
  `conformant: false` and names each issue. A link whose GS1 data has an issue
  stays out, and so does a link in a symbology that carries none, or a
  compressed one, whose GTIN has no check digit.
- **Packages that hold the engine declare `MIT AND Apache-2.0 AND ISC`**, not
  `MIT AND Apache-2.0`. MIT covers the project's source, Apache-2.0 the GS1
  Barcode Syntax Dictionary and the reader code derived from rxing, and ISC the
  parts of the QR code search derived from quirc. The Flutter `LICENSE` gains the
  ISC text, and the Ruby gems list the three identifiers. The crate `qrcode-ai-gs1`,
  which holds none of the reader code, stays `MIT AND Apache-2.0`.
- **The decoder is `qrcode-ai-rxing` 0.10.2.** It compares each finder
  pattern of a QR code with the ones near it and no longer with all of them.
  The reports are the same: 7,815 were compared.

### Fixed

- **A Telepen code beside other bars is read.** With other bars on its left,
  on the same rows, its reader stopped, whatever the code held: 0.14.2 lost
  the Telepen and, with it, the other barcodes and the Data Matrix codes of
  the picture. In WebAssembly, where a reader that stops ends the scan
  (spec/07 property 4), the call ended with an error. The mistake was in the
  decoder.
- **A Data Matrix or MaxiCode that makes no sense no longer stops its reader.**
  Codewords that no symbol holds, or a ring too small to be a MaxiCode, count
  as no code, and the scan goes on. In WebAssembly the call ended with an
  error. These mistakes were in the decoder too.
- **`qrscan` no longer panics when its output is closed or full.**
  `qrscan photo.jpg | head -1` ended with a Rust panic and exit code 101. It is
  now silent, and the exit code is the one of the scan. An answer that cannot
  be written for another reason, such as a full disk, is one sentence on stderr
  and exit code 2. An error keeps its exit code when nobody reads its message.
- **A reader that fails no longer hides the codes of the others.** When the
  reader of one symbology fails on a picture, what the other readers found
  there is kept. The failure is counted in `trace.engine_panics`, as before.
- **The bars of a GS1 DataBar are no longer read as a UPC-E or an EAN-8.**
  They can give eight digits with a right check digit, on every row and at
  every size: the number of another product. The light of the row says that
  no such symbol is there, and the read is refused (spec/07 § Acceptance,
  rule 3). An EAN-13 that the picture cuts just past its middle guard is no
  longer read as the UPC-E of another product either.
- **An amount payable asks for its GTIN, whatever its form.** (393n), with a
  currency, and (395n), per unit of measure, now list `requires (01)` in
  `requisites` when the symbol holds no (01), as (392n) did. GS1 General
  Specifications 26.0 state the same companions for the three (4.13.2, Table
  4-5); the GS1 Barcode Syntax Dictionary 2026-01-27 states the (01) of (392n)
  alone. The symbol stays conformant: another symbol on the item may carry
  the GTIN.
- **A web address that ends in a year is a web address.**
  `https://example.com/401/2024`, `/8004/2024` and `/8010/2024` were read as
  GS1 Digital Links of a consignment, an asset and a component. GS1 Digital
  Link URI Syntax 1.7.0 asks the key of a path for four digits and at least
  one more character (§6.1.1), so they are now a plain `url`, and
  `digital_link_refusal` says why. `/401/20245` and `/8004/2024-q3` are read
  as before. A `gs1` element string whose first key is four digits, such as
  `(8010)0200`, no longer gets a `digital_link` that would read back as a
  plain address.
- **A made-to-order number beside an ordinary GTIN is an issue.** A variation
  number (242) goes only with the GTIN of a made-to-order trade item, whose
  first digit is 9 (GS1 General Specifications 26.0, 4.13.2, Table 4-5;
  3.5.7). `(01)09520123456788(242)123` was conformant without a word: its
  payload now has one issue that names the GTIN, `conformant` is `false`, and
  no `digital_link` is given. `(01)99520123456781(242)123` is conformant as
  before, and (242) alone still lists its missing GTIN in `requisites`.
- **A UPC-E number kept for a company's own use is no GTIN.** `00100052` and
  `00799997` were given a Digital Link and joined a retail pack. GS1 keeps
  these numbers for use inside one company (GS1 General Specifications 26.0,
  2.1.11.3 and the test of 7.10), so their payload now has
  `restricted_circulation: "company"` and no `digital_link`, and a retail
  mode sets them aside. They stay conformant. `01234565` is a GTIN as before,
  and so are the same twelve digits in a UPC-A, `001000000052`. The new
  `qrcode_ai_gs1::upce_prefix_range` reads the 8 digits of a UPC-E.
- **A Digital Link that writes a sign as it is where it must be
  percent-encoded has an issue.** `!`, `&`, `'`, `(`, `)`, `*`, `+`, `,`, `/`,
  `:`, `;`, `=` and `?` in the value of an AI are written as an escape (GS1
  Digital Link URI Syntax 1.7.0, 4.2). `/01/09520123456788/10/A+B` was
  conformant: it now has one issue that names the sign and its escape, `%2B`,
  and `conformant` is `false`. The values, `element_string` and `canonical`,
  the address to print, do not change, and a retail mode sends the item as
  before (see below).

## 0.14.2 — 2026-12-24

### Changed

- **Every package page scans a photograph** (23 December 2026). The page of each
  package on crates.io, npm, PyPI, NuGet, pub.dev, Packagist, pkg.go.dev, JitPack,
  RubyGems, JSR, Wasmer and the Swift Package Index scans one of two pictures of
  `docs/assets/scenes/`: a parcel, whose label holds a QR code and the barcode
  `STOCK-4827`, or a market table with five codes. The black test code they
  linked before stays in `fixtures/`, for the tests alone.
- **Each page leads to the tool a reader needs next**: the online QR code and
  barcode scanners, the generators, the phone apps, the guides for that package and
  the home page of QR Code AI. A check compares every address with the pages the
  site has, and refuses a link to another language than the one of the text.
- **The crate documentation runs.** The front page of docs.rs and each function of
  `options` hold an example that the tests compile and run.
- **The guides, the gallery and the tutorial show everyday objects**: a faded
  poster, a carton, a gift card, a badge, a sticker, a logo too large for its code.
  Each picture stands beside the report the scanner returns for it.
- **The front page of the repository reads in 39 languages.** Each has photographs of
  its own country, with its products, its prices and its words, and leads to the pages
  of QR Code AI in that language. Every package page names the other languages.
- **The two online demos speak the same 39 languages**: the page that scans in the
  browser and the Streamlit app, from right to left in Arabic and in Hebrew.
- **The WordPress plugin speaks 38 languages** from its version 0.1.6, on the page and in
  the editor. Its banners and its screenshots follow 42 languages and regions.
- **The pages of earlier versions change too.** They load their pictures from `main`,
  where every one of those names now holds a photograph.
- **The Flutter example opens on the market photo** and lists its five codes on one
  card, with the outline of each code drawn on the picture.

### Fixed

- **A page full of QR finder patterns no longer holds a scan.** The search for the
  grids of QR codes had no bound of its own, so a small picture drawn for it could
  keep a scan busy for a minute and more, whatever its budget, and take gigabytes
  of memory. The search now ends after a number of looks that the size of the image
  sets, the same on every machine, keeps the grids it has found, and holds its
  memory. See [GHSA-rg3w-85hq-vm23](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories/GHSA-rg3w-85hq-vm23).
- **A small file no longer unfolds into a large amount of memory before its size is
  known.** A PNG whose colour profile unfolds opens without the profile, and a WebP
  whose picture is not the size of its page is refused before the picture is read
  (`QRS-001`). What a decoder may hold now follows from the file and from the pixels
  it states, whatever the limits of the caller.
- **A damaged picture no longer stops the caller.** A PNG whose palette ends inside a
  colour, and an animated WebP whose picture is not the size of its frame, made their
  decoder panic: a Node.js process ended inside its own `try`. Both are refused with
  `QRS-001`, and any other panic of a picture decoder now gives the same answer, except
  in a build whose panics abort, WebAssembly among them. For this entry and the one
  above, see [GHSA-p2mx-g8r3-f2x6](https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/security/advisories/GHSA-p2mx-g8r3-f2x6).
- **Opening a picture holds up to 12 bytes a pixel, where it held up to 18.** The
  decoded picture is let go before the planes the readers use are made.

The reports and the scores of ordinary pictures are those of 0.14.1.

## 0.14.1 — 2026-12-22

### Changed

- **The package pages start with what a reader came for** (21 December 2026).
  Each README on crates.io, npm, PyPI, NuGet, pub.dev, Packagist, pkg.go.dev,
  JitPack and the Swift Package Index now opens with a description that says
  QR codes and barcodes, the install command, one example to paste and the
  exact lines it prints. The Ask AI block stands after that example instead of
  above the description, and its prompt opens with a question about that
  package. Format tables list GS1 DataBar Limited, read since 0.13.0, and the
  titles no longer name old versions.
- **The browser README fits on npm.** npm cuts a README after 65,536
  characters, which hid the end of this one. It is now less than half of
  that, and shows a page that loads the module from a CDN with
  `<script type="module">`: `auto.js` is a module, so a classic
  `<script src>` tag cannot run it. The loader options and the error codes
  moved to the web API guide (`docs/api/wasm.mdx`).
- **Descriptions and keywords name barcodes.** The crates, both npm packages,
  the Python, .NET and Flutter packages described QR codes alone or left out
  the formats people search for. PyPI also gets its operating systems, a link
  to this changelog, to the issues and to the barcode guide.
- **A CDN address always names an exact version.** jsDelivr, UNPKG and esm.sh
  cache each file on its own, so an address without a version can answer with
  the script of one release and the `.wasm` file of another. A 0.12 script
  stops with a `LinkError` on the `.wasm` of 0.13.0 or 0.14.0. The guides say
  so, and a test refuses such an address in this repository.
- **The Artifact Hub and GitHub Action pages open with a scan**: the command or
  the workflow, a test label, and the lines it prints.

### Fixed

- **`qrscan --pretty` prints every code of the image.** It printed the first
  one only, so a barcode next to a QR code was missing from the terminal while
  the JSON report held both. The score still judges the first code, and each
  other code follows in a block of its own. An image with one code prints
  the same lines as before.
- **The security policy names the release it supports.** `SECURITY.md` still
  said 0.12. Fixes go to the latest minor release, and the release fan-out now
  checks and moves the version the policy names.
- **The Android README installs the current release.** It taught 0.11.0 and a
  workaround that later releases do not need. One dependency line from
  JitPack is enough.
- **Pages and guides say what is published today** (22 December 2026). The
  Swift package is 0.14.0 in every guide. The repository README names the
  stores that list the scanner and the ones that do not yet, links the Python
  documentation site, and gives the new address of the Hugging Face Space.
  The remaining format lists name GS1 DataBar Limited. PyPI's Documentation
  link opens the documentation site. The Flutter guide records the scans of the
  package pub.dev serves, on an Android emulator and an iPhone simulator. The
  guides install the Android library from JitPack instead of building it from
  source. The migration guide says where each package is now.
- **The .NET package has an icon on nuget.org**, and its inspection requires
  it.
- **The Flutter package's changelog names 0.14.0**, whose entry was missing;
  release preparation now dates its next entry with the version.

## 0.14.0 — 2026-12-14

### Added

- **Retail transmit modes (opt-in).** A new option, `retail` (`--retail` on
  the CLI, `ScanConfig.retail` in Rust), takes `mode1` or `mode2` (and
  `mode3`, below), the GS1 retail scanning modes, and adds a `retail` block
  to the report: the image's conformant GS1 symbols grouped into one pack
  per GTIN-14, each
  with the data a point-of-sale scanner in that mode transmits. Mode 1 sends
  the GTIN, at the length of the item's EAN/UPC symbol when it has one, else
  as 14 digits; mode 2 sends the element string of the item's QR Code or
  Data Matrix, else of its symbol with the most elements (a Digital Link is
  converted; an EAN/UPC or ITF-14 source sends its digits). Every detection
  stays in `detections`, and packs name their members by index. Within a
  pack, an attribute that two symbols state with different values is listed
  in `conflicts` (stable wording); two GTINs in one image are two packs and
  set `gtin_conflict` (GS1 General Specifications 4.15.1). The default,
  `off`, leaves every report as it was, byte for byte, and an unknown mode
  is `QRS-006` (spec/02 § Retail transmit mode, spec/01 § Retail). The JSON
  Schema, both TypeScript declarations, the Flutter types
  (`ScanReport.retail`) and the Python stub describe the block. In Rust, `ScanReport` and
  `ScanConfig` (both `#[non_exhaustive]`) gain the field, with the new
  `RetailMode`, `RetailReport`, `RetailPack` and `TransmitSyntax` types.
- **Retail mode 3.** `retail` also takes `mode3`, the third GS1 retail
  scanning mode (2D Barcodes at Retail POS Implementation Guideline 7.5.2):
  every symbol of an item is sent, each after the item's 8-digit label
  identification. Each pack gains `label`, its 1-based rank in the block
  zero-filled (`00000001`), and `transmissions`, one `{source, syntax,
  data}` per member in member order, each the data mode 2 would send of it
  as a source; the pack's own `source`, `syntax` and `data` are mode 2's
  choice, the one set of data a host keeps for the item. A label is a rank
  within one report, the same for the same image, not an identifier that
  holds across images. Modes 1 and 2 write neither key. Every surface that
  takes `mode1` and `mode2` takes `mode3` (the CLI's pretty view prints
  each symbol sent), and an unknown mode's `QRS-006` now lists it. The
  `/camera` retail window takes it too, with labels that count the items
  of one camera session (below).
- **Retail blocks set Restricted Circulation Numbers aside.** An EAN-13,
  EAN-8, UPC-A or UPC-E symbol whose digits are an RCN joins no pack and
  never sets `gtin_conflict`, since an RCN is no GTIN: it is listed in the
  block's new `restricted_circulation`, in detection order, with its
  detection index, its scope and the digits a host receives at the
  symbol's length (and, in mode 3, its label after the packs'). An item
  marked with an RCN linear symbol and a GTIN 2D symbol, as a retailer may
  mark it while it moves to GTINs, is one pack and one number set aside;
  two RCNs alone are no pack and no conflict. The key is absent when there
  is none, so a block without an RCN keeps its bytes. The JSON Schema
  (`RetailTransmission`, `RetailRestricted`, `RetailLabel`), both
  TypeScript declarations, the Flutter types and the Python stub describe
  both changes; in Rust the crate exports `RetailTransmission` and
  `RetailRestricted`.
- **Retail packs complete a wide image, at a cost, only under the option.**
  With `retail` set to `mode1` or `mode2`, a GS1 Data Matrix that the
  downscaled pyramid reads now gets the input-resolution pass of the other
  symbologies that a QR Code already gets, so a narrow linear symbol beside
  it (a GS1 DataBar, for one) is read and joins its pack instead of being
  lost to the downscale (spec/07 property 2). That pass roughly multiplied
  by eight the time of a 1280×720 frame holding a single EAN-13: a host
  that asks for packs pays it on each image whose pyramid reads a GS1 Data
  Matrix. `off`, the default, walks as before. A pyramid that reads no QR
  Code and no GS1 Data Matrix still ends the walk, with the option too.
- **`qrcode-ai-gs1` classifies the GS1 Prefix of a GTIN.**
  `gs1_prefix_range(gtin)` reads 8, 12, 13 or 14 digits and answers a
  `Gs1PrefixRange` after GS1 General Specifications 26.0: Table 1-4 for the
  GS1 Prefix of the 13-digit form (a 14-digit value is read after its
  indicator digit), Table 1-5 for the GS1-8 Prefix of a GTIN-8, also when it
  is zero-filled to 12, 13 or 14 digits. `is_restricted_circulation` tells a
  Restricted Circulation Number (§1.2.2.2.1, GS1 Prefixes 02, 04, 20 to 29
  and 0000000, GS1-8 Prefixes 000 to 099 and 200 to 299) from a GTIN. Nothing
  the scanner reports changes.
- **An EAN/UPC symbol names its Restricted Circulation Number.** A `gs1`
  payload of an EAN-13, EAN-8, UPC-A or UPC-E symbol whose digits are a
  Restricted Circulation Number (GS1 General Specifications 1.2.2.2.1) gains
  `restricted_circulation`, `region` (GS1 Prefixes 02 and 20 to 29) or
  `company` (GS1 Prefixes 04 and 0000000, GS1-8 Prefixes 000 to 099 and 200
  to 299). These four symbols are the only ones that may carry one, so the
  payload stays conformant, with the same `elements` and `gtin` as before;
  it no longer has a `digital_link`, since no AI may carry an RCN. Any other
  payload, and an EAN/UPC symbol that carries a GTIN, serializes as before
  (spec/05). The JSON Schema, both TypeScript declarations (the new
  `RestrictedCirculation` type) and the Flutter types
  (`PayloadGs1.restrictedCirculation`) describe it; in Rust, `Payload::Gs1`
  gains the field and the crate exports `RestrictedCirculation`. `qrcode-ai-gs1` adds
  `parse_ean_upc`, which reads an EAN/UPC symbol's digits as `parse_gtin`
  does without that one issue.
- **`qrcode-ai-gs1` writes element strings.** `element_string_of` writes a
  set of elements as a reader transmits them, with a GS after each value of
  no predefined length that another element follows. A Digital Link URI's
  `element_string` is now written by it, with the same output.
- **`qrcode-ai-gs1` says why a URI is no Digital Link.**
  `digital_link_refusal(url, legacy)` answers `None` exactly when
  `parse_digital_link` reads the URI, and otherwise a `DigitalLinkRefusal`:
  no `http` or `https` scheme or no host, a path that does not end in
  `/AI/value` pairs, an AI that is no Digital Link primary key (such as
  (02), (03) or (8026)), a primary key whose value fails a check (with the
  first issue it raises, a check digit or a `pieceoftotal` for instance), or
  a form URI Syntax 1.3.0 removed, which the legacy option reads. Each reason
  displays as stable wording, and the `serde` feature serializes it, tagged
  by `reason`. What `parse_digital_link` returns does not change (#419).
- **Every binding but Flutter takes the retail mode.** Node `retail`, WASM
  `retail` (a new last positional argument, #12 of `scan_image` and #14 of
  `scan_frame`, and a named option of `scan`, `scanFrame` and the example
  worker), the Python `retail` keyword, Kotlin and Swift `retail` (UniFFI,
  with a default, so existing calls compile unchanged), Ruby `retail:` and
  .NET `ScanOptions.Retail`. Each binding hands the name to the core's
  parser: left out or `off` adds no `retail` key, and an unknown mode is
  `QRS-006` in the binding's own shape (`ScanFailed` for Kotlin, Swift,
  Ruby and .NET, `ValueError` for Python, a thrown error for Node and WASM).
  The Go and PHP packages drive `qrscan` and expose no `retail` argument of
  their own; the command takes `--retail`.
- **The camera helper groups retail packs into items.** `/camera` exports
  `createRetailWindow({ mode, windowMs, onItem, clock })`, which reads the
  `retail` block of each report a camera session pushes and sends each item
  once to `onItem` as `{ gtin, data, syntax, source, at, conflicts }`, so a
  frame holding only an item's QR Code and a later frame holding only its
  EAN-13 make one item. A new GTIN opens an item: mode 1 sends it at once,
  mode 2 holds it until a QR Code or a Data Matrix of that GTIN arrives or
  `windowMs` (400 by default) has passed, then sends the best pack seen, a
  QR Code or a Data Matrix first, then the most elements. An item ends once
  its GTIN has gone unseen for `windowMs`; two GTINs are two items, in pack
  order, and an item carries the conflicts of its packs. `flush()` sends the
  held items, `reset()` drops them, and a report without `retail` or in the
  other mode throws a TypeError. Mode 3 groups and times items as mode 2
  and adds `label`, the item's rank among the items the window sent since
  it was created or reset (`00000001`), and `transmissions`, every symbol
  sent for the item in its frames, once each. A Restricted Circulation
  Number the block sets aside is an item of its own, sent as 0.13.0 sent it
  (its 14 digits in `gtin`, its digits at the symbol's length in `data`)
  with the additive `restricted_circulation` scope, unless a frame shows it
  beside a QR Code or Data Matrix pack: the 2D symbol wins and the number
  is not sent (2D Barcodes at Retail POS 6.2.2). Pure JavaScript, tested on
  a fake clock without a WASM build (`camera-retail.unit.test.mjs`, run by
  `scripts/build-wasm.sh`).
- **`ScannerBuilder::budget_ms` sets the budget alone.** `budget_ms(None)`
  keeps the chosen profile and removes only its deadline, so a fixture
  suite can run the `Full` ladder and get the same report on every machine
  without restating the whole configuration; `budget_ms(Some(ms))` bounds
  each scan instead. The override applies to the profile the builder holds
  when it builds, whichever call comes first, and a budget above
  `ScanConfig::MAX_BUDGET_MS` is still `QRS-006` (#420).
- **`qrcode-ai-gs1` exposes the vendored dictionary release.**
  `DICTIONARY_RELEASE` is now a `pub const` at the crate root (the upstream
  tag on `gs1/gs1-syntax-dictionary`, formatted `YYYY-MM-DD`). A consumer
  that cites the version its build decided with reads it from the crate
  instead of hardcoding `"2026-01-27"`: the next time the dictionary is
  vendored, the reader moves with the crate's pin without a repository-wide
  sweep for the previous tag. The error strings the crate writes already
  carry the release; this is the first way to read it without parsing one
  (#430).
- **`FNC1_MISSING_HEADER` names the no-FNC1 sniff's issue.** The scanner
  exports the stable sentence that opens the no-FNC1 sniff's issue in
  every symbology (spec/05). The carrier's criterion follows it in
  parentheses, so a consumer that decides "the scanner says FNC1 is missing
  in first position" matches the issue's start,
  `issue.starts_with(FNC1_MISSING_HEADER)`, instead of duplicating the
  sentence. Nothing a report serializes changes (#431).
- **`LINKED_COMPOSITE_NOT_READ` names the linked-composite issue.** The
  scanner exports the stable issue of a GS1 `DataBar` whose linkage flag
  says a 2D component carries the rest of its message (ISO/IEC 24723;
  linkage flag, ISO/IEC 24724). The issue is that sentence and nothing
  else, so a consumer matches it whole, `issue == LINKED_COMPOSITE_NOT_READ`.
  Nothing a report serializes changes (#435).
- **`Symbology::name` and `RetailMode::name` are `const fn`.** The wire
  names (`qr_code`, `ean13`, …; `off`, `mode1`, `mode2`, `mode3`) can be
  chained into a consumer's own constants, so both sides stay in step:
  `const QR_CODE: &str = Symbology::QrCode.name();`. The strings and every
  caller of `name()` are unchanged (#432, #434).

### Changed

- **No AI may carry a Restricted Circulation Number.** GS1 General
  Specifications 1.2.2.2.1 permits an RCN in EAN-8, EAN-13, UPC-A and UPC-E
  symbols only. A GTIN-keyed AI, (01), (02), (03) and the GTIN part of (8006)
  and (8026), whose GS1 Prefix after the indicator digit is that of an RCN
  (Tables 1-4 and 1-5) is now an issue, `"AI (01) value '02012345000001' is
  a Restricted Circulation Number for use within a geographic region, not a
  GTIN: no AI may carry one (GenSpecs 1.2.2.2.1)"` (stable wording), so a GS1
  DataBar, an ITF-14, an FNC1 element string or a Digital Link URI that
  carries one is no longer conformant and has no `digital_link`, or no
  `element_string` and `canonical`. The GS1 Syntax Engine does not check
  GS1 Prefix ranges: this departs from it, and its test GTIN
  `12312312312333` (GS1 Prefix 23 after the indicator digit) is such a
  number. The ported reference vectors use `19523123123336` instead.
  Retail packs take only conformant symbols, so such a symbol no longer
  joins one.

- **A Digital Link query string may separate its parameters with `;`.**
  URI Syntax 1.7.0 §4.11 makes `&` and `;` the two query string delimiters,
  and `qrcode-ai-gs1` now splits on both, so
  `?17=271231;3103=000500` reads (17) and (3103) with no issue, where 0.13.0
  read one value `271231;3103=000500` and reported a length error on (17).
  This departs from the GS1 Syntax Engine, which splits on `&` alone. A `;`
  inside a value is written `%3B`, as `canonical` already wrote it; a bare
  one now ends the value. `canonical` keeps `&` (#417).

- **The Flutter package's `LICENSE` holds the MIT text, then the Apache-2.0
  text.** pana, the analyzer pub.dev runs on an upload, reads licenses from
  that one file and finds both in it; this takes effect from the next
  pub.dev upload of `qr_barcode_scanner`, since a published version does not
  change (the 0.13.0 page keeps `license:mit` alone).

- **The decoder is qrcode-ai-rxing 0.10.1: faster Reed-Solomon decoding, and
  a corrected block must be a codeword.** 0.10.1 adds two changes proposed
  to rxing and nothing else
  ([rxing-core/rxing#144](https://github.com/rxing-core/rxing/pull/144) and
  [#145](https://github.com/rxing-core/rxing/pull/145)). Reed-Solomon
  decoding takes the same decisions with less work: the field product
  without a division, a Chien search over the block's own positions only,
  and the Euclidean algorithm on reused buffers. A refused block, the common
  case when a reader tries many candidate grids, now takes between a fifth
  (version 1-M, 26 codewords) and two fifths (148 codewords, 30 of them for
  error correction) of its former decoding time. Beyond the correction capacity, a
  block whose corrections leave it outside the code is now refused, where
  0.10.0 could accept it unchanged with no correction at all; the engine's
  own errors-and-erasures rescue already refused such a block. The reports
  of 3,534 images (the repository's, 1,400 synthetic designs and a private
  pack), in the full profile and with the editor's setting, are the same,
  byte for byte, with 0.10.0 and 0.10.1.

### Fixed

- **The UniFFI static library builds to the same bytes, without the
  generator.** The library behind the Swift, Kotlin, .NET and Ruby packages
  linked UniFFI's binding generator (uniffi_bindgen, clap, askama, goblin...),
  which none of its code calls and which UniFFI 0.32.2 does not compile to the
  same bytes twice: its `#[derive(Node)]` emits code in `HashSet` order (UniFFI
  0.33.0 fixes that upstream). The generator now comes with the UniFFI crate's
  default feature `bindgen`, which only its `uniffi-bindgen` and
  `uniffi-bindgen-swift` bins need, and every library that ships is built with
  `--no-default-features --lib`. Two cold builds now give the same `.a` byte
  for byte, and the iOS device library falls from 49.5 MiB to 32.5 MiB; the
  shared libraries keep their size, since their linker already dropped the
  unused code. The generated Swift, Kotlin and Ruby are unchanged. The Swift
  package keeps engine v0.13.0, built as before, until the next engine release
  moves its pin (RELEASING.md § UniFFI library).
- **The locks move serde to 1.0.230.** serde, serde_core and serde_derive
  1.0.229, which the five lockfiles of 0.13.0 pin, were yanked from
  crates.io. Each lock root now pins 1.0.230; nothing else in the
  dependency graph changes.
- **`THIRD-PARTY.md` is checked out with LF on every platform.** It ships
  byte for byte beside `LICENSE`, the Apache-2.0 text and the GS1 notice,
  in the CLI archives, the NuGet package and the browser package, but
  `.gitattributes` did not pin it to LF, so a Windows checkout wrote it with
  CRLF and the Windows install check of the 0.13.0 NuGet package compared
  the package's LF bytes with that CRLF copy. The published files were
  correct. The attribute now pins it, and `package-inspect.py licenses`
  covers it.

## 0.13.0 — 2026-12-08

### Added

- **Each detection states its symbology identifier.** A new optional key,
  `content.symbology_identifier`, holds the ISO/IEC 15424 identifier of the
  symbol as read: `]Q3` for a GS1 QR Code, `]C1` for GS1-128, `]d2` for a
  GS1 Data Matrix, `]E0` for an EAN-13 (spec/01 § `symbology_identifier`,
  with the table for every symbology). It names the symbology and the
  options of its transmission, which carries no ECI escape sequence, as
  zxing-cpp reports it by default; the ECI designators stay in
  `content.eci`. The QR family takes it from the FNC1 position the scanner
  observed (`]Q0` for a Model 1 symbol); Data Matrix, Code 128 and Aztec
  Code from the FNC1 position read from the symbol; ITF is `]I1` for a
  valid ITF-14; MaxiCode is `]U1` in modes 2 and 3, `]U0` in modes 4 and 5,
  and has none in mode 6.
  The key is absent when the identifier is unknown, and it is not part of
  the content identity: deduplication, reconciliation and the score's
  cell matching ignore it. The JSON Schema, both TypeScript declarations
  (`symbology_identifier?: string`), the Flutter `DecodedContent`
  (`symbologyIdentifier`), the Python stub and the camera overlay's
  `DetectionReadout.symbologyIdentifier` carry it. In Rust,
  `DecodedContent` (`#[non_exhaustive]`) gains the field. Known
  differences from zxing-cpp 3.1.1: a Code 39 symbol is always `]A0` (the
  scanner validates no check character and reads no full ASCII), a DMRE
  Data Matrix keeps the square symbol's modifiers, and an EAN/UPC add-on is
  not read, so `]E3` never appears. `raw` keeps the decoding engine's form
  where it differs from the transmission the identifier names: a DataBar
  is the GTIN without the AI (01) the transmission starts with, a DataBar
  Expanded is in bracketed form, UPC-A and UPC-E are not expanded to the 13
  digits of the EAN-13 form, and Codabar has no start and stop characters.

- **GS1 Digital Link URI Syntax 1.7.0, and the conversion both ways.** A
  Digital Link is recognised as the reference GS1 Syntax Engine walks it:
  the path is read from its end as `/AI/value` pairs and the rightmost of
  the 16 primary keys whose value passes its checks roots it, on any host
  and under any path stem (spec/05 § GS1 Digital Link). The keys, the order
  of their qualifiers and the AIs permitted as data attributes come from
  the dictionary's `dlpkey` and `?` attributes. Values are percent-decoded
  before they are checked, query parameters are separated by `&` (a `;`
  belongs to its value, as in the reference engine), and parameters that
  are no AI are listed in a new key, `ignored`. Offline conversion: a
  `gs1_digital_link` payload gains `element_string` (what a reader
  transmits for the URI) and `canonical` (the URI on
  `https://id.gs1.org`, its data attributes in the lexical order of their
  AIs), and a `gs1` payload gains `digital_link`, the URI of its element
  string on `https://id.gs1.org`; each key is absent when the GS1 data has
  an issue. A compressed URI whose final segment is an SGTIN-96 EPC binary
  string (`eh…` or `ex…`, GS1 Digital Link compression of EPC binary
  strings) is decompressed offline to `/01/…/21/…` and marked
  `compressed`, an issue of its form, with or without a trailing slash.
  The compressed form carries no check digit, so an ordinary word such as
  `/exMAGAZINEARCHIVES` can decode to a GTIN: its keys are unverified,
  nothing is derived from them (`gtin` is `null`, no `requisites`,
  `element_string` or `canonical`), and its issue says to verify them. The filter value every Tag Data Standard version reserves (5)
  leaves a plain `url`; filter 3, reserved today, is still read, since
  earlier versions assigned it and the standard's SGTIN-96 example uses it.
  Any other compressed segment is a plain `url`, and the scanner never
  fetches anything. A new option,
  `ScanConfig::gs1_digital_link_legacy` (CLI `--gs1-digital-link-legacy`),
  off by default, also reads a GTIN of 8, 12 or 13 digits and the
  convenience alphas (`/gtin/`), each with an issue. The JSON Schema, both
  TypeScript declarations and the Flutter `PayloadGs1` (`digitalLink`) and
  `PayloadGs1DigitalLink` (`elementString`, `canonical`, `ignored`,
  `compressed`) carry the new keys. In Rust, `Payload::Gs1` gains
  `digital_link` and `Payload::Gs1DigitalLink` gains `element_string`,
  `canonical`, `ignored` and `compressed`: a pattern that names every field
  needs them or `..`. The test vectors of the GS1 Syntax Engine's Digital
  Link unit tests are rewritten in the scanner's tests (Apache-2.0, see
  THIRD-PARTY.md).

- **The GS1 layer is a crate of its own, `qrcode-ai-gs1`.** The
  element-string parser, the AI table generated from the GS1 Barcode Syntax
  Dictionary with its linters and association rules, the check digits, the
  UPC-E expansion and the GS1 Digital Link reader and writer moved, with
  their tests and the vendored dictionary, from the core into
  `crates/qrcode-ai-gs1/`. The crate needs neither the scanner nor an image
  nor a decoder; its README shows an element string read into its elements
  and a Digital Link converted both ways. Its public API is
  `parse_element_string`, `parse_gtin`, `check_digit_ok`, `check_digit_of`,
  `expand_upce_to_upca`, `parse_digital_link`, `digital_link_of`,
  `Gs1Element`, and `Gs1Data` and `DigitalLink` (both `#[non_exhaustive]`);
  its `serde` feature, which the core's `serde` feature turns on, derives
  `Serialize` and `Deserialize` for `Gs1Element`. No API break: the core
  depends on the crate pinned exactly to its own version,
  `qrcode_barcode_scanner::Gs1Element` is the same type, re-exported, and
  the JSON reports do not change. The crate is `MIT AND Apache-2.0` and
  carries `LICENSE`, `LICENSE-APACHE-2.0` and the GS1 `NOTICE`; crates.io
  receives it before the core (RELEASING.md). GS1 is a registered trademark
  of GS1 AISBL; the crate is not an official GS1 product.

- **GS1 DataBar Limited is read.** The decoder's new reader (below) gives
  the scanner a twentieth symbology, `data_bar_limited`: a GTIN-14 whose
  indicator digit is 0 or 1 (ISO/IEC 24724). It is routed like GS1 DataBar:
  `content.text` and `raw` are the 14 digits, the identifier is `]e0`, the
  payload is `gs1` with AI (01) and its check digit verified, and a read
  waits for an independent confirmation like the other DataBar symbols. Its
  place is a `segment` on the row it was read: the outer edges of its first
  and last bars. `formats` accepts it, and `capabilities()` lists it last,
  after `telepen`, so no other symbology moves in that list or in a format
  set. The JSON Schema, both TypeScript declarations, the Flutter
  `Symbology` (`dataBarLimited`) and the camera overlay (`GS1 DataBar
  Limited`, a 1D barcode) carry it. In Rust, `Symbology`
  (`#[non_exhaustive]`) gains `DataBarLimited`. A consumer that matches the
  wire names exhaustively needs the new value; one that reads unknown
  values leniently, as the contract asks (spec/01), keeps working. The
  scanner does not read the 2D composite component of a DataBar Limited
  symbol.

### Changed

- **The decoder is qrcode-ai-rxing 0.10.0, and the minimum Rust is 1.95.**
  The engine's rxing reader moves from rxing 0.9.4 to `qrcode-ai-rxing`
  0.10.0, our fork of [rxing](https://github.com/rxing-core/rxing) by its
  authors (Apache-2.0), published under that package name: rxing's main
  branch (0.10.0) with a GS1 DataBar Limited reader, the DataBar linkage flag
  taken off the GTIN, tied PDF417 values decided in a fixed order and a
  `wasm_support` without chrono. It also brings rxing 0.10's own changes,
  among them a new Aztec detector, an updated port of the zxing-cpp QR Code
  reader and character-set fixes. No pinned image of the external corpus
  reads worse, and one more artistic gallery image decodes (57 of 161, from
  56); the GS1 QR Code golden passes the last glare step, which takes its
  score from 85 to 88; the rescue stress grid reads more cells exactly, with
  no wrong output (640 from 632 uncapped, 644 from 638 capped, 351 from 348
  with both engines). The decoder's library is still `rxing`. A manifest
  that keeps the decoder's overflow checks names the package:
  `[profile.release.package.qrcode-ai-rxing]` (the CLI crate and the
  bindings do). chrono and its time-zone crates leave every build, and with
  them the advisory exception for chrono in `deny.toml`. The workspace
  lockfile still lists chrono, without compiling it: the fork's
  `wasm_support` names the weak feature `chrono?/wasmbind`, and Cargo records
  an optional dependency that a weak feature names. The fork declares
  Rust 1.95, so the workspace, the CLI, the GS1 crate and every binding
  declare `rust-version = "1.95"` (from 1.88), `ci › msrv` checks 1.95, and
  the JitPack AAR builds with 1.95.0.
- **Packages that ship the engine are `MIT AND Apache-2.0`.** The engine
  now holds the GS1 Barcode Syntax Dictionary (Apache-2.0) and the code
  generated or rewritten from it, beside the reader code derived from rxing.
  The packages built from this source that hold the engine declare
  `MIT AND Apache-2.0` in their registry's form: the crates, the `qrscan`
  archives, the Node.js addon and its platform packages, the WebAssembly
  package, the Python wheel and sdist, the Flutter package, the Android AAR
  and its POM, the iOS xcframework, the Ruby gems (which list `MIT` and
  `Apache-2.0`, one identifier per entry) and the .NET package. Each carries
  `LICENSE-APACHE-2.0` and the GS1 `NOTICE` beside `LICENSE` (on crates.io the
  GS1 crate carries the `NOTICE`, and the core, which depends on it, the
  Apache-2.0 text), and the package inspections refuse one without them. Project-authored source stays MIT,
  the Go and PHP wrappers, which hold no engine, stay MIT, and published
  versions keep the terms they shipped with (LICENSING.md).
- **Digital Link reading follows URI Syntax 1.7.0.** What a consumer sees
  change on `gs1_digital_link` payloads:
  - a URL whose primary key value fails its checks (a wrong check digit, a
    wrong length) is a plain `url`: `/01/` and fourteen digits with a bad
    check digit is not a Digital Link, and neither is a blog path such as
    `/2024/01/…`;
  - element values are percent-decoded (`/254/32a%2Fb` is `32a/b`), and
    `+` is a space in the query string;
  - every association rule applies to the URI's elements, so an attribute
    the key excludes is an issue (`/01/…?02=…`), and an AI stated twice is
    an issue whatever its values;
  - a key qualifier the key does not take, or takes in another place, is
    an issue in the path (`/00/…/10/LOT`, which was conformant) and in the
    query string (`/01/…?10=LOT`); an AI the dictionary does not permit as
    a data attribute is an issue in the query string;
  - an all-numeric query key outside the dictionary has a new wording,
    `query parameter '4399' has an all-numeric key, so it names an AI, and
    AI (4399) is not defined in the GS1 Barcode Syntax Dictionary
    2026-01-27 (DL URI Syntax 1.7.0 §4.10.1)`, and the qualifier order
    issue names what the key takes, citing DL URI Syntax 1.7.0;
  - a trailing slash, an illegal URI character and an illegal host
    character are issues of the URI's form;
  - a payment slip key (415) without its payment reference (8020) in the
    path is an issue, not a requisite;
  - a path whose segments after the key are not `/AI/value` pairs, or
    with an empty segment between the key and its value, is a plain `url`:
    `/01/<gtin>/foo` and `/01/<gtin>/10` were non-conformant Digital
    Links, `/01//<gtin>` was a conformant one;
  - the host ends at the first `/`, `?` or `#`, so
    `https://example.com?u=/01/<gtin>` and `https://example.com#/01/<gtin>`
    are plain `url`s;
  - a query parameter whose key is all digits and that has no `=` (`?17`)
    is an AI with an empty value, an issue (it was skipped);
  - a `%` that two hexadecimal digits do not follow (`/10/A%4gB`) is an
    issue of the URI's form, the value kept as written.

- **GS1 element strings are checked against the GS1 Barcode Syntax
  Dictionary.** The hand-written validator of a retail AI subset is
  replaced by a parser driven by the dictionary of GS1 AISBL, release
  2026-01-27 (541 AIs, Apache-2.0, vendored with its licence and a notice
  in `crates/qrcode-ai-scanner/third_party/gs1-syntax-dictionary/`), with
  the linters of the GS1 Barcode Syntax Tests and its association rules, as
  the GS1 Syntax Engine checks them (spec/05 § GS1 syntax). `conformant` is
  still `true` exactly when `issues` is empty. What a consumer sees change:
  - an AI the dictionary does not define is an error and is left out of
    `elements` (AIs 418 and 3170 were accepted);
  - dates follow the dictionary's linters: 31 February is an error, day 00
    stays allowed where the AI allows it (`yymmd0`), no century rule;
  - every AI is checked, not only the former subset, with its length,
    character set, components, linters and implied decimal positions;
  - a digital signature (8030) must be a canonical base64url encoding
    (RFC 4648 §5, `=` padding optional), as the reference linter checks it
    since commit 022da73 of the dictionary repository, after the release:
    one or two `=` complete the final group of four characters, a final
    group of one character is an issue (`the CSET 64 data has a length
    that no encoding produces`), and so are unused bits set in the last
    character (`the final CSET 64 character has unused bits that are not
    zero`, RFC 4648 §3.5). A signature that a lenient encoder wrote with
    those bits set decodes to the same octets, but it is not conformant;
  - associations within one symbol are issues: AIs that must not appear
    together, repeated AIs with different values, a serial beside a
    digital signature (8030);
  - the requirements of the trade item (GS1 General Specifications
    4.13.2) are listed in a new field, `requisites`, on the `gs1` and
    `gs1_digital_link` payloads, and leave `conformant` alone: another
    symbol on the same item may meet them. A lot or a date with no key, a
    count (37) without its SSCC (the second GS1-128 of a split logistic
    label), a GTIN with indicator digit 9 without its measure (an ITF-14
    or DataBar included) stay conformant, each with its requisite. The key
    is absent when the list is empty, so reports without one keep their
    bytes; the TypeScript declarations (`requisites?: string[]`), the JSON
    Schema, the Flutter `PayloadGs1`/`PayloadGs1DigitalLink` classes
    (`requisites`, empty by default) and the camera overlay's
    `DetectionReadout.requisites` carry it. In Rust, `Payload::Gs1` and
    `Payload::Gs1DigitalLink` gain the field: a pattern that names every
    field needs `requisites` or `..`;
  - two separators in a row are an error, and data that starts with a
    separator gets an issue;
  - issue wording: every issue names the AI as `AI (nn)`, the value, the
    problem and the rule, with GS1 General Specifications Release 26.0
    section numbers and the GS1 Barcode Syntax Tests linter. For example
    `AI 01: check digit invalid for '…' (GenSpecs 7.2.7)` is now
    `AI (01) value '…': the numeric check digit is incorrect (GenSpecs
    7.9.1; GS1 Barcode Syntax Tests: csum)`, and `AI 17: invalid YYMMDD
    date '…' (GenSpecs 3.4)` names the month or the day (`yymmd0`);
  - the no-FNC1 sniff requires data with no issue and no requisite:
    GS1-shaped text with no key it qualifies stays `text`.

  A Digital Link's values go through the same checks, as do its
  association rules (see the entry above).

- **Aztec Code reports an FNC1 in first position.** An Aztec symbol whose
  data starts with FNC1 (FLG(0), ISO/IEC 24778) now carries `fnc1: first`,
  and the FNC1 is no longer in `text` and `raw` as a leading GS (rxing
  0.9.4 writes it so and states `]z0`; zxing-cpp states `]z1`). Its data is
  read as GS1 element strings and is not conformant, with one issue first:
  Aztec Code is not a GS1 data carrier (GS1 General Specifications 5.1.1).
  The same applies to FNC1 data in any symbology that is no GS1 carrier.
  A GS character that an Aztec symbol carries as data is unchanged
  (spec/01 § `fnc1`, spec/05 § Symbology-aware routing).

- **A GS1 Digital Link outside QR Code and Data Matrix is not conformant.**
  A Digital Link URI read from any other symbology (Aztec Code, PDF417,
  Code 128, rMQR, …) keeps its `gs1_digital_link` payload, its elements and
  its `element_string` and `canonical`, but `conformant` is now `false`,
  with one issue first: `{name} is not a GS1 Digital Link carrier: a GS1
  Digital Link URI is read from it, but GS1 applications expect one in a QR
  Code or a Data Matrix (GenSpecs 5.1.1, 5.9, 5.10)` (stable wording; GS1
  General Specifications 5.1.1, 5.9, 5.10). QR Code and Data Matrix are
  unchanged (spec/05 § GS1 Digital Link).

- **The FNC1-missing issue cites the symbology's criterion.** The sentence
  of the no-FNC1 sniff is unchanged; its parenthesis is now the
  symbology's. A QR Code keeps `(ISO 18004 §7.4.9; regenerate with GS1 mode
  enabled)`. Other symbologies may not report an FNC1, so their issue
  advises nothing: a Data Matrix cites `GenSpecs 5.6`, Code 128
  `GenSpecs 5.4`, a GS1 linear symbology `GenSpecs 5.1.1`, and a symbology
  that is no GS1 data carrier its exclusion and name, e.g. `(GenSpecs 5.1.1;
  Aztec Code is not a GS1 data carrier)` (spec/05 § The GS1 situations a
  consumer must distinguish).

- **GS1 DataBar and ITF-14 payloads are `gs1`.** These symbologies carry
  GS1 data by definition, and their payload was `{"kind":"text"}`:
  - a GS1 DataBar (Omnidirectional, Truncated, Stacked, Stacked
    Omnidirectional) is now its GTIN-14, AI 01, like EAN/UPC (GS1 General
    Specifications 5.5.4.1);
  - a DataBar Expanded whose text is in bracketed form
    (`(01)09506000134352(10)ABC123`) is now the element string the brackets
    denote, with every element validated; any other DataBar Expanded text
    is classified as before;
  - an ITF of exactly 14 digits with a valid check digit is now an ITF-14
    GTIN; any other ITF text, a 14-digit one with a wrong check digit
    included, stays `text`.

  `content` is unchanged for all of them (spec/05 § Symbology-aware
  routing). A consumer that read the GTIN of these symbols from `text` reads
  it from `payload.gtin` or `payload.elements`.

- **A score judgment no longer decodes the same image twice.** A stress cell
  often hands a reader an image the judgment already read: on a crisp design
  the binarization of a contrast cell is, byte for byte, the binarization of
  the base the calibration read, and two neighbouring contrast cells binarize
  alike. Such a pass now gives back what the same reader answered on that
  image for the same symbology and content, with the decoder panics it caught
  and the time it took, instead of decoding again: the verdicts,
  `trace.engine_panics` and the order of the next passes are those the pass
  would have given (spec/04 § Composite value). A judgment keeps for this the
  first two images it reads and the last one besides, at most 768 KiB of
  images, three of the 512 px stress base. In wasm, the memory of a scan of five
  artistic QR codes peaked at most 0.31 MiB higher in the setting of an
  editor and 0.75 MiB higher in the full profile; two of them did not peak
  higher. In the setting of an editor, with and without `formats`, the
  median wasm scan of four of them took 4 to 11 % less time than on the
  previous build (31 interleaved rounds); the fifth did not change beyond
  the noise. Measured with and without `formats: ["qr_code"]` (full
  profile, no budget, and the setting of an editor), against the previous
  build: the reports of 1,400 synthetic QR codes, of the 221 images of this
  repository and of 1,832 private renders are the same, durations aside,
  except the score of the PDF417 fixture, which rxing's tie-break can vary
  from scan to scan on either build (spec/04).

- **Browser package: rounding no longer calls the math library.**
  WebAssembly has no instruction that rounds half away from zero, so
  `f64::round` is a call to a general library routine there, and rqrr makes
  two for every module it samples on a candidate grid (`Perspective::map`).
  The module now links its own `round`
  (`crates/qrcode-ai-scanner-wasm/src/round.rs`), built from `trunc`, `abs`
  and `copysign`, which are single instructions: it returns the same bits as
  `f64::round` for every input (two unit tests compare them on edge values
  and on 200,000 seeded values, and `test.mjs` reads the linked symbol). The
  same change is proposed to rqrr itself (WanzenBug/rqrr#60). No report
  changes.
  - Reports with timings removed, against the previous build, in the full
    profile without budget and in the setting of an editor with
    `formats: ["qr_code"]`: the same for 1,400 synthetic QR codes, the 228
    images of this repository and 1,832 private renders.
  - Median wasm scan time in Node, in the setting of an editor, against the
    previous build (21 interleaved rounds on a loaded machine, so read these
    as ratios): two QR codes with rounded modules took 21 to 28 % less time,
    with and without `formats`; two engraved ones 5 % less, and 9 % less
    with `formats`; a heart logo did not change beyond the noise.
  - `round` appears among the module's raw WebAssembly exports, like
    `memcmp`. It is not part of the package's API. Native builds round with
    their platform's instruction or library and are unchanged.

- **Browser package: built with wasm-bindgen 0.2.130, wasm-pack 0.15.1 and
  Binaryen 134.** The release build moves from wasm-bindgen 0.2.126, wasm-pack
  0.13.1 and Binaryen 130, so the module and its JavaScript glue are new
  bytes. The exports, the loaders and the feature floor do not change, and
  the module is still validated against the floor after `wasm-opt`.
  - The generated declarations of `scan_image` and `scan_frame` type their
    byte argument as `Uint8Array | number[]`, which the glue already
    accepted.
  - `wasm-opt -O3` now runs Binaryen's constraint analysis pass (part of
    `-O3` since Binaryen 133); the flags the build passes are the same.
  - The browser extension's rebuild of the v0.12.3 module keeps the tools
    of that release.

- **Python package: CPython 3.9 or later, built with PyO3 0.30.** PyO3
  0.30 no longer supports Python 3.8, so the package's floor moves with it:
  `requires-python` is `>=3.9` and the extension is built for the stable ABI
  of 3.9 (`abi3-py39`), so the wheels are tagged `cp39-abi3`. pip on Python
  3.8 keeps installing 0.12.3, the last release whose wheels declare 3.8.
  pythonize moves to 0.30, the release for PyO3 0.30. The module's functions,
  arguments, return values and errors do not change; the binding's source
  is unchanged, since it uses none of the APIs PyO3 0.30 removes or
  deprecates. PyO3 0.30.1 and pythonize 0.30.0 declare Rust 1.85, under the
  1.95 floor.

- **Mobile, Ruby and .NET bindings: built with UniFFI 0.32.2.** The UniFFI
  crate moves from 0.31.2, and the C# generator of the .NET package from
  uniffi-bindgen-cs 0.11.1 to 0.12.1, its release for UniFFI 0.32. The
  exported functions take owned byte buffers, so UniFFI 0.32's change to
  borrowed byte arguments (a direct `ByteBuffer` in Kotlin) does not apply:
  the Kotlin, Swift, Ruby and C# calls keep their signatures. The method
  checksums change, so a binding and its native library must come from the
  same build, as they already do. `uniffi-bindgen generate --config` now
  reads a global config file, so `bindings/ruby/uniffi.toml` states its
  setting under `[defaults.bindings.ruby]`; the generated Ruby still loads
  the gem's own library. The unmaintained `basic-toml` (RUSTSEC-2026-0374)
  stays in the UniFFI tree: Askama, UniFFI's template engine, still parses
  its config with it in its latest release, 0.16.1.

### Fixed

- **An FNC1 in second position is recognised in Data Matrix, Code 128 and
  Aztec Code, and an FNC1 that is not one is transmitted as GS.** The
  position is read from the symbol's codewords or corrected bits, as
  zxing-cpp reads it: an FNC1 right after one letter or one pair of digits
  (the application indicator) is `fnc1: "second"` and is not transmitted;
  any other FNC1 after data is the byte 0x1D (spec/01 § `fnc1`). What
  changes:
  - a Code 128 Code C digit pair followed by FNC1 (`37`, FNC1, `ABC123`)
    is now `second`; the key was absent;
  - a Code 128 FNC1 after one character that is no letter (a digit, a
    punctuation mark, a control character, a character extended by FNC4)
    was dropped and the content marked `second`; it is now a GS with the
    key absent: `5` GS `ABC123`;
  - an Aztec Code FNC1 after one letter or two digits is now `second`,
    without the GS the decoding engine wrote; an Aztec read whose FNC1
    position the scanner could check carries `fnc1` absent as an
    observation rather than as unknown;
  - a Data Matrix FNC1 after a digit pair is now `second` (the key was
    absent);
  - a Data Matrix FNC1 after a single digit or a punctuation mark (`5`,
    FNC1, `ABC123`) was dropped and the content marked `second`; it is now
    `5` GS `ABC123` with the key absent;
  - a later Data Matrix FNC1 is the GS the decoding engine writes, but
    the engine's identifier counted the characters before it: with
    four, the GS included (`ABC`, FNC1, `123`), the content was marked
    `first` and parsed as a GS1 element string, with five `second`; the
    key is now absent;
  - a Data Matrix FNC1 after reader programming, an upper shift or a 05/06
    macro header was dropped; it is now the GS zxing-cpp transmits;
  - a Data Matrix FNC1 right after the one in first position was dropped;
    it is now a GS before the data.

  Contents that change bytes or FNC1 position are new contents: a cache
  keyed on the content identity sees them once more.

- **GS1-128 keeps the separator after a variable-length element.** A
  Code 128 symbol's FNC1 characters now reach `content.text` and
  `content.raw` as ISO/IEC 15417 transmits them: an FNC1 in first position
  or right after an application indicator (one letter, or one Code C digit
  pair) is not transmitted (the identifier says it), and every other one is
  the byte 0x1D (GS). The GS1-128
  symbol `(01)09506000134352(10)ABC123(21)SER42` was read as
  `010950600013435210ABC12321SER42`, which ran the serial number into the
  lot number: a conformant payload of two elements, lot `ABC12321SER42`. It
  is now `010950600013435210ABC123` GS `21SER42`, three elements. With the
  lot first, `(10)ABC123(01)09506000134352(21)SER42`, the lot swallowed the
  GTIN and the serial number (one non-conformant element, no `gtin`); the
  payload now has its three elements and its GTIN (spec/01 § `fnc1`). The
  walk, the score cells and a restricted `formats` pass all read the same
  bytes. Code 128 symbols without FNC1 are unchanged; one that is not GS1
  but holds an FNC1 elsewhere than in first or second position gains that
  GS byte too, as zxing-cpp reads it.

- **A GS1 DataBar printed with a composite component is detected.** A
  DataBar whose linkage flag announces a 2D component (ISO/IEC 24724) came
  back from rxing 0.9.4 with 15 digits, the flag first and a check digit
  over all of them, and the read was refused: the symbol was not detected
  at all. The decoder, now `qrcode-ai-rxing` 0.10.0 (Changed, above), takes
  the flag off and writes the GTIN-14, which the scanner publishes with a
  `gs1` payload like any other DataBar. The decoder does not report the
  flag, so the payload cannot say that a 2D component carries the rest of
  the message, and that component is still not read. When a decoder states
  the flag (rxing 0.9.4's 15 digits), the payload is not conformant and
  carries the stable issue `linked composite component not read: the
  element string continues in the 2D component (ISO/IEC 24723; linkage
  flag, ISO/IEC 24724)` (spec/05 § Symbology-aware routing, spec/07
  property 6).

- **Flutter: the iOS pod has the package's version.** The podspec spelled
  `0.4.0`, so an app's `Podfile.lock` listed the pod at that version whatever
  the package's. `bindings/flutter/ios/qr_barcode_scanner.podspec` now reads
  the version from the package's `pubspec.yaml` when CocoaPods evaluates it.
  `flutter.yml` › build-ios and the iOS job of `flutter-qualification.yml`
  check the version that the example's `Podfile.lock` records, and the staging
  self-test refuses a version spelled in the podspec. The podspec is not part
  of the crate hash that names the precompiled libraries.

## 0.12.3 — 2026-12-02

### Changed

- **Browser package: the example worker takes the scan options by name.**
  `examples/scanner.worker.js` reads the options of a scan request as fields
  beside its pixels (`profile`, `formats`, `budgetMs`, `retryBudgetMs`,
  `maxDimension`, `maxPixels`, the score options and the transparency options)
  and calls the named `scan` and `scanFrame`. An application that reuses the
  worker can then read QR codes only, or give the second scan its own budget,
  without writing a second worker. A request without options behaves as
  before, and the two example pages are unchanged. A field of a scan request
  that is neither a request field nor an option is now refused as a malformed
  request (`error.phase` is `'request'`, and the message lists the options),
  where the worker of 0.12.2 ignored it; so is an option of the wrong type.
  `examples/README.md` lists the requests.
- **The decoder dependencies move to rxing 0.9.4 and image 0.25.10.** The
  core crate requires `rxing = "=0.9.4"` where it required `=0.9.3`, and the
  five lockfiles hold image 0.25.10 with moxcms 0.8.1 (the Flutter and fuzz
  lockfiles already did). rxing 0.9.4 brings its upstream corrections since
  0.9.3: Code 128 (spaces in a forced code set B, texts over 80 characters,
  function codes in the checksum), the two-digit EAN add-on, Codabar start
  and stop characters, a MaxiCode detector that looped on an image narrower
  than 13 px, ECI values in PDF417 and Data Matrix, the GS1 application
  identifiers of DataBar Expanded, Telepen digit pairs, and the character set
  its QR reader guesses for byte-mode text. The readers this crate copied
  from rxing 0.9.3 (`src/engine/multi_reader.rs`,
  `src/engine/databar_expanded.rs`) are unchanged. Measured against the
  previous dependencies, full profile, no budget: the reports of the 221
  images of this repository are the same, durations aside, and scanning them
  one at a time takes the same time (37 to 39 s on one machine for either).
  No read is gained or lost on those images, so this is an upkeep of the
  dependencies, not an improvement of the reads.
- **The lockfiles hold pin-project-lite 0.2.19.** pin-project-lite 0.2.19,
  published on 2 December 2026, fixes its macro's parsing, which accepted
  code that breaks the drop guarantee. Every earlier 0.2 version except 0.2.5
  and 0.2.6 was then yanked, among them the 0.2.17 that four lockfiles held
  and the 0.2.13 of the Flutter one. It is reached through futures-util; no
  crate of this repository calls its macro. Each lockfile changes by this one
  package.
- **rxing reads no part of an image that is one value, and an attempt leaves
  out the passes that read no QR-family symbol where nothing else can be
  read.** The recursion of the `rxing` pass, which reads again left of, above,
  right of and below each read, no longer reads a crop whose pixels all have
  one value: a plain area holds no edge, and every reader the pass can reach is
  pinned to read nothing there, and not to panic, on planes from 1×1 to
  2048×2048. This holds with and without `formats`. An attempt that reads a
  QR-family symbology and other ones now runs `rqrr` first; when every pixel
  outside the QR-family symbols known in the attempt image, each grown by one
  of its modules, has one value, the attempt leaves out the DataBar Expanded
  reader's own pass and, after a pyramid read, the complementary pass for the
  other symbologies (spec/07, property 8). The general pass, where every
  reader of the stage runs, always reads the whole image, so every QR-family
  read is the one before. One case only gains reads: the general pass and the
  DataBar Expanded pass run under one panic guard, so where that reader would
  have panicked, the attempt now keeps the `rxing` reads the panic discarded
  (not seen on any set). What is given up: a symbol of another family drawn
  entirely inside a QR code or within one module of its edge, or under a
  located grid that is no QR code, that only a left-out pass would read. A
  scan with `formats` leaves a pass out only when its list holds a QR-family
  symbology and another one: the complementary pass, and with
  `data_bar_expanded` listed, its own pass. A list without a QR-family
  symbology leaves its pass out only on an attempt image of one value, where
  it reads nothing anyway. Not done: restricting the general pass to the QR
  family, which saves more on a QR code alone. On 2,806 such attempts it read
  the same QR-family symbols, but the recursion opens crops around the reads
  of the other families, and a QR code read only in such a crop would be lost,
  so it is not exact. Measured with and without `formats: ["qr_code"]`, full
  profile, no budget, against the previous build: the reports of 1,400
  synthetic QR codes, of the 221 images of this repository (also with
  `formats` listing `qr_code`, `ean13` and `data_bar_expanded`) and of 1,832
  private renders are the same, durations aside, and the score of the PDF417
  fixture that rxing's tie-break varies from scan to scan on either build
  (spec/04). Times are ratios of interleaved runs, one image at a time, on a
  machine that was not quiet, with the setting of an editor (full profile,
  budget 1500 ms, three score axes and three checks skipped). Of the images
  timed, QR codes drawn with rounded or engraved modules around a square
  centre scan without `formats` in 4.7 to 7.5 ms native, against 45 ms before
  and 3.8 to 4.5 ms for `qr_code` alone, and in 45 to 92 ms in wasm, against
  88 to 138 ms and 41 to 91 ms; rounded modules around a donut centre in 23 ms
  native (62 before, 4.3 for `qr_code`) and 115 ms in wasm (159, 91).
  Engraved and heart-shaped modules around a donut centre take the time they
  took, within 4 % either way, and stay 2.3 and 17 times slower than a scan
  for `qr_code`. A scan with `formats: ["qr_code"]` takes the time it took,
  and the images the set runs found slowest, timed again one at a time, take
  the time they took.

### Fixed

- **A UPC-E read out of the modules of a QR code is no longer reported.** On a
  QR code drawn with heart-shaped or round modules, the rxing reader can find
  the eight digits of a UPC-E along one row or column of the modules, and
  finds them there at every size of the image: the independent confirmation of
  0.10.0 let them through. A scan without `formats` then reported a UPC-E
  beside the QR Code, or the UPC-E alone when the finder patterns kept the QR
  readers silent until a later stage, the scan having stopped on it. A UPC-E
  read is now kept only when its digits read again on a second line: beside
  the line it was read on, between three and eight modules away on either
  side, or on that line turned six degrees either way about its middle. The
  bars of a printed symbol are tens of modules tall and read on the lines
  across them, where digits found in the modules of a QR code hold on one
  line, or on the two sides of the same modules. Refused, the read settles nothing and the
  scan goes on to the QR Code; `trace.stages[].detections_found` still counts
  it. A scan whose `formats` leave UPC-E out never made such a read. Measured
  on 1,400 synthetic QR codes with heart-shaped modules (700 payloads, each
  with square and with ring finder patterns): 33 reports held a UPC-E, 18 of
  them without the QR Code; none does now, and no QR Code read changed. The
  reports of the 221 images of this repository are unchanged, durations aside.
  Trade-off: an upright UPC-E with very short bars is no longer read. Measured
  on clean renders at 4, 8 and 12 px per module: read at mid-height, bars five
  modules tall or less are refused and six are read; read at the edge of its
  bars, a symbol off the middle row of its image, three or less are refused
  and four are read. From six modules up, every render read before is still
  read: bars of 6, 12, 20, 40 and 69 modules, turned 0 to 25 degrees, in the
  middle of the image and off its middle row, upside down and on their side.
  The second lines are decodes of UPC-E alone over strips of the image, at
  most four per UPC-E read; like the confirmation decodes they have no budget
  and stop at a cancellation. Not covered: EAN-8 and EAN-13 settle on their first read and are not
  held to this rule; 12 of the same 1,400 reports hold one read out of the
  modules, 7 of them without the QR Code. The next entry covers them.
- **An EAN-8, EAN-13 or UPC-A read out of the modules of a QR code is no
  longer reported.** The rxing reader also finds the digits of an EAN-8 or an
  EAN-13 along one row of a QR code drawn with heart-shaped or round modules,
  at every size of the image. An EAN needs no independent confirmation, so the
  read settled the scan: the report held an EAN beside the QR Code, or the EAN
  alone when the finder patterns kept the QR readers silent until a later
  stage. EAN-8, EAN-13 and UPC-A reads are now held to the second scan line of
  UPC-E: the module comes from the 64 modules between the two points rxing
  reports for an EAN-8, 92 for an EAN-13 or a UPC-A, and the bands beside the
  line start three modules from it, as for a UPC-E. Three modules is a
  measured choice, not a bound: a start at the symbol's modules over its bars
  (67/22 and 95/30 modules) refused the same reads and lost 36 of the real
  renders below where three modules lose 29. Measured on the same 1,400
  synthetic QR codes, full profile, no budget: the 12 reports that held an EAN
  hold none, the 7 that lost the QR Code hold it with the score, stages and
  payload a scan for `qr_code` alone gives, and the 5 others keep their QR
  Code with its score unchanged. With `formats: ["qr_code"]` no report
  changes. The reports of the 221 images of this repository are unchanged,
  durations aside, with and without `formats`. A UPC-A turned about ten
  degrees, which the previous build read as an EAN-8 of other digits, is no
  longer misread (18 of 658 renders). **What you lose:** a UPC-E, EAN-8,
  EAN-13 or UPC-A whose bars are shorter than N modules, read on one line
  only, is no longer reported. Measured on clean upright renders against the
  previous build: when the line that reads the symbol crosses the middle of
  its bars, N = 6 (N = 7 for an EAN-8, EAN-13 or UPC-A drawn at 1.5 px per
  module); when it crosses the bars at their edge (the symbol off the middle
  row of its image), N = 4. That is 29 of 658 renders of each EAN-8, EAN-13
  and UPC-A: bars 1 to 12, 20, 40 and 69 modules tall, turned 0 to 25 degrees,
  in the middle of the image and off its middle row, upside down and on their
  side, at 1.5 to 12 px per module; every other render the previous build read
  is still read. A UPC-E keeps the N of the entry above, measured at 4 to 12
  px per module. A printed retail symbol has bars tens of modules tall.
  Blurred, compressed or noisy captures were not measured. The second lines
  cost at most four decodes of the read's symbology over strips of the image
  per read, without a budget, like those of a UPC-E; a refused read no longer
  ends the walk, which goes on through the later stages.
- **Flutter: the package builds for Android with Gradle 9 (Flutter 3.50).**
  Flutter 3.50 refuses an Android build below AGP 9.1.1 and Gradle 9.3.1, and
  Gradle 9 removed `Project.exec()`, which the vendored cargokit called to
  start its build tool: up to 0.12.2, an app on Gradle 9 stopped on the task
  `cargokitCargoBuildQrcode_ai_scanner<Variant>` with
  `Could not find method exec()`. `bindings/flutter/cargokit/gradle/plugin.gradle`
  now runs both commands through an injected `ExecOperations` service. The
  cargokit fork that flutter_rust_bridge maintains made the same change in
  June 2026, but flutter_rust_bridge does not update a cargokit copy already
  vendored into a package, and this copy dates from flutter_rust_bridge
  2.12.0 (`bindings/flutter/cargokit/README`). Apps on AGP 8 with Gradle 8
  build as before. With AGP 9, the app keeps `android.newDsl=false`, which
  Flutter 3.50's template sets and `flutter build` adds when it is missing.
  `flutter.yml` › build-android now runs on pull requests too, in two legs:
  the example on Flutter 3.47.9 with AGP 8.11.1 and Gradle 8.14.3, and a new
  app from the template of Flutter 3.50.1 on AGP 9.3.1 and Gradle 9.5.0.

## 0.12.2 — 2026-11-27

### Changed

- **A scan no longer reads the same image twice.** Several attempts of one
  scan can hand the readers the same bytes: stretching the contrast of an
  image that already spans black to white changes nothing, and a grey picture
  stored as RGB has three channels equal to its luma. Such an attempt now
  takes the result of the first read. Reports are unchanged, durations aside:
  the attempt is still counted, traced and confirmed as before. Measured with
  the native CLI on 98 QR codes drawn with hollow modules, read as QR Code
  only without a budget, CPU time falls by about a fifth where the scan
  reaches its enhance stage; ordinary designs, which stop earlier, move by
  about 2 %.

- **A scan spends less time in three pixel loops.** The count of pixels per
  value behind the Otsu threshold, the four pixels read under each bilinear
  sample of a stress image, and the adaptive threshold that prepares an image
  for the rqrr reader, which the scanner now computes itself and hands over as
  a bitmap, do the same arithmetic in fewer cycles. Reports are unchanged,
  durations aside. Measured natively on an Apple M3 Pro, default profile, no
  budget, in CPU cycles: about 12 % fewer on 16 ordinary QR designs, 5 to 8 %
  fewer on 12 fixtures of this repository (clean, degraded, artistic, linear
  and Data Matrix) and 3 to 6 % fewer on 13 QR codes drawn with hollow
  modules. The WebAssembly module, measured in Node on the same fixtures,
  stays within the noise of the measure for this change.

### Fixed

- **Browser package: its types under Node's module resolution.** With
  TypeScript's `moduleResolution: node16` or `nodenext`, the declarations of the
  root entry, `./camera` and `./camera-overlay` imported sibling files without
  their file extension. TypeScript reports that inside the package, where
  `skipLibCheck` hides it, and then types everything the import brought as
  `any`: the reports of `scan_image` and `scan_frame` and the result of
  `capabilities` (from the root module and from the module `loadScanner()`
  resolves to), and the detections, reports and tracker snapshots of the two
  camera modules. The named `scan` and `scanFrame` of `./auto`, `./node` and
  `./scan` kept their types, and a bundler's resolution (Vite, webpack,
  `moduleResolution: bundler`) was never affected. Nothing changes at run time.

## 0.12.1 — 2026-11-26

### Added

- **`formats`: a scan can look for the symbologies you name and no other.**
  A product that only handles QR codes no longer pays for the readers of
  eighteen other symbologies: no reader of an unlisted symbology runs, and the
  stages that exist only for unlisted symbologies are not planned. The names
  are the ones a report uses (`qr_code`, `ean13`, `code128`, …). Left out or
  empty, every symbology is read, as before.
  - Surfaces: Rust `ScanConfig::formats` (with `ScanConfig::formats_from_names`,
    `Symbology::ALL`, `Symbology::name` and `Symbology::from_name`), CLI
    `--formats qr_code,ean13`, Node `formats`, the browser package (`formats`
    in the named options below, or the last positional argument of
    `scan_image` and `scan_frame`), Python `formats=`, Kotlin and Swift
    `formats`, Ruby `formats:` and .NET `ScanOptions.Formats`. The Flutter
    package does not take it yet.
  - The report says what was looked for: `trace.formats` lists the
    symbologies in the engine's order. The key is absent from an unrestricted
    scan, so existing reports do not change.
  - An unknown name is refused with `QRS-006` before the image is read (the
    CLI exits 2 and prints the code on stderr). A typo never widens the scan
    back to every symbology.
  - Two results differ from an unrestricted scan, and both are stated in
    `spec/02-profiles.md` § Formats. A code that shares its rows with a symbol
    of an unlisted symbology can need that neighbor listed too
    (`fixtures/symbology/ean13-addon5-code128.png` read for `code128` alone
    returns nothing; with `ean13` listed both are read). A UPC-A symbol read
    with `ean13` listed and `upc_a` not is reported as the EAN-13 it also is,
    with its leading zero.
- **Browser package: `scan` and `scanFrame` with named options.** The scanner
  that `/auto` and the new `/node` entry load carries
  `scan(bytes, { profile, budgetMs, formats, scoreSkipAxes, … })` and
  `scanFrame(frame, options)` beside the positional `scan_image` and
  `scan_frame`, which are unchanged. An unknown option throws a `TypeError`
  that names it. `retryBudgetMs` reruns once a scan the time budget cut, and
  `isFinal(report)` is `false` only for a cut report. `./scan` exports
  `bindScanner(module)` for a module you initialized yourself.
- **Browser package: a Node entry.** `import { loadScanner } from
  "@qrcode-ai-com/qrcode-barcode-scanner-wasm/node"` reads the package's own
  WASM from disk and resolves to the same scanner as `/auto`:
  server-side rendering, tests and scripts need no bundler and no `fetch`.

### Changed

- **`versions.score_contract` 5 → 6: the correction margin of a QR code is
  measured in the image, whatever read the symbol.** A consumer that pins the
  contract number must accept 6, and some scores move. This release changes
  the contract in a patch version because the change corrects a measurement
  that depended on the export size of the same design.
  - Up to contract 5 the margin (`score.uec`, its cap on `score.value` and the
    `low_correction_margin` hint) was counted on the one sampling a decoder
    happened to return. One design exported at twelve sizes could report
    several margins, and a symbol that only the rxing port read reported none.
  - The symbol is now sampled again at the corners that located it, with
    three samplers and two thresholds. Only a sampling that error-corrects to
    exactly the decoded payload counts, and the widest such margin stands.
    When the first verified sampling still shows errors, the sampling grid is
    registered on the corrected codewords and measured once more. The margin
    never gets narrower than the one contract 5 reported.
  - A symbol that only the rxing port read gains `score.uec`, and with it
    `meta.version`, `meta.ec_level`, `meta.mask` and `meta.modules`. Its
    `corners` stay `null`: no geometry is invented. A margin can lower its
    score where real damage was not counted before:
    `fixtures/artistic/github-orb-code39-regression.png` goes from 88 to 73
    and `fixtures/artistic/builder-template-hearts-web-1024.png` from 82 to
    73, both at 8 errors of 22.
  - A clean symbol whose former sampling was a fraction of a module off no
    longer pays a margin cap it did not earn: the pair
    `fixtures/degraded/quiet-ring-phase-1015.png` and `-1023.png` goes from
    85 and 70 to 100 and 88, both frames at 0 errors of 16. The difference
    that remains is their perspective cells.
  - Decoded contents, the stress axes of a QR code and the structural
    checks are unchanged. The ISO 15415 card reads the same margin: its
    `unused_error_correction` parameter follows the wider margin, and so does
    `iso15415.overall` where that parameter decided it. A symbol only the
    rescue path read, and every symbology other than QR, is measured as
    before. A symbol no sampling verifies keeps `score.uec: null`, which
    means not measured.
- **Contract 6 also judges a linear barcode at its own width.** The stress
  cells of a judgment run on one base image of the frame, and that base had
  a longest side of 512 px for every symbology. A wide barcode then kept
  under two pixels per bar before any stress: no contrast cell read, the
  score fell to a few points and the judgment asked for contrast.
  - The base of a linear symbology (EAN-13, EAN-8, UPC-A, UPC-E, Code 128,
    Code 39, Code 93, Codabar, ITF, DataBar, DataBar Expanded, Telepen) now
    keeps the pixel count of that 512 px square instead of its side: its
    longest side is `512 × √(long side ÷ short side)`, at most 2048 px and
    never more than the frame's own. The cost of a judgment stays bounded
    by the same number of pixels.
  - The resolution cells are the same shares of that base, and `failed_at`
    names the side the cell ran at (`"518px"` on a 1037 px base, where a
    512 px base says `"256px"`).
  - `fixtures/symbology/ean13-addon5-code128.png` (1037 × 205) goes from 4
    to 66 and no longer carries `increase_contrast`,
    `fixtures/symbology/telepen.png` from 63 to 76,
    `fixtures/symbology/code93-bwipp-checked.png` from 61 to 74 and
    `fixtures/symbology/databar-expanded-bwipp-regression.png` from 51
    to 61.
  - A linear symbol in a frame whose longest side is at most 512 px, and
    every matrix or stacked symbology (PDF417 included), is judged as
    before. A linear symbol in a larger frame that is close to square has a
    base a few percent wider than before and can move by one resolution
    cell in either direction.
- **The stress probes of a judgment run in the order of their expected
  cost.** A stress cell passes when any binarization of its image reads under
  any reader, so the order changes how long a cell takes and never whether it
  passes. Each judgment remembers which pair read its last cells and how long
  each took, and tries the cheapest expected pair first. On the 82 images of
  `fixtures/` a full unbudgeted scan, with the margin measurement above, took
  25 % less wall time in total and its median went from 162 ms to 110 ms on
  the development machine; the order moved no axis result.
- **Browser package: `/auto` no longer keeps a failure the next call could
  fix.** A failed import of the loader, a failed request for the WASM, an
  HTTP error status and a failed read of the response body are not cached:
  the callers already waiting share the one rejection, and the next
  `loadScanner()` starts a fresh attempt. `ScannerInitError.retryable` is
  `true` for those four cases. Every other failure stays cached, no timer
  runs and nothing is retried on its own. `/auto` now also requests
  `scan.js`, one more file beside the loader.
- **Browser package: a full scan of a styled QR code takes about a third of
  the time.** rxing 0.9.3, which 0.11.0 adopted, compares its Reed-Solomon
  field (two tables, 16 KiB) on every polynomial operation, and
  `wasm32-unknown-unknown` links a comparison that walks one byte per step:
  since 0.11.0 the `direct` and `enhance` stages took about three times
  longer in the browser module than in 0.10.0. The module now links its own
  `memcmp` and `bcmp` (`crates/qrcode-ai-scanner-wasm/src/mem.rs`): a range
  compared with itself is equal without being read, and two ranges are
  compared eight bytes per step. No report changes.
  - Measured on 98 styled QR designs of a private set, one thread, CPU time
    of a `full` scan with its score (three axes and three checks skipped):
    a median of 2 399 ms with 0.12.0, 870 ms with this module and 503 ms
    with `formats: ["qr_code"]`; the slowest scan went from 11.2 s to 2.2 s.
    0.9.0, the last release measured before rxing 0.9.3, took a median of
    1 177 ms.
  - `memcmp` and `bcmp` appear among the module's raw WebAssembly exports,
    because a linked symbol is one. They are not part of the package's API.
  - Native builds (the CLI, the Node addon, Python, the mobile bindings) link
    their platform's comparison, where the same field comparison was about a
    quarter of one profiled scan. They are unchanged.
## 0.12.0 — 2026-11-22

### Added

- Prebuilt CLI archives for `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`,
  static executables checked natively and inside Alpine on both
  architectures. The allocator configuration is unchanged; these targets do not add
  platform support to the separate language packages.
- Flutter: `scan` and `scanFrame` take an optional `budgetMs`, with the
  semantics of `budget_ms` in the other bindings (`0` is unbounded, a value
  above 4294967295 is `QRS-006`). A negative value throws a `RangeError`.
- Flutter: the package ships `rust/cargokit.yaml` with an Ed25519 public key.
  An app's build can then download a precompiled native library from the
  engine's release `precompiled_<crate hash>` and use it only when its
  signature verifies against that key; otherwise it compiles the Rust core as
  before. `flutter-precompiled.yml` builds the libraries unsigned on the tag,
  and the owner signs and publishes them from his own machine.

### Changed

- Project-authored scanner source, SDKs, adapters and maintained documentation
  now use the MIT License, with attribution to Thibaut Mélen & Nicolas Cella,
  QR Code AI and SuperNovae Studio. Third-party licenses and notices are
  retained. Published archives keep their version-specific license; this
  source change does not republish 0.11.0, MCP 0.3.1 or skill/bundle 0.2.0.

- **Kotlin and Swift: an error case carries one message and nothing else.**
  This breaks code that read the value of a case. `ScanBindingError` now
  crosses the binding as its case and its message, the text Rust prints:
  `scan failed: … [QRS-001]`, `unknown profile: turbo`. Up to 0.11.0 a case
  also held its value as a separate unnamed field (`v1` in Kotlin), and the
  generated message repeated that name, as in `v1=unsupported or corrupt
  image`. Read the message and match the case; the `[QRS-xxx]` code is in the
  message, as before. The Rust enum is unchanged. UniFFI's Ruby generator
  wrote an invalid file for the former shape, so the mobile workflow now
  generates the Ruby file and has Ruby parse it.
- The `homepage` field of each package manifest names that package's guide on
  qrcode-ai.com instead of the site's home page: the two crates, the Node,
  browser and Python packages and the Flutter package. A registry shows the
  new address from this version on.
- Flutter: the package is named `qr_barcode_scanner`, as its own changelog
  records, and its README states NDK r28 as the floor. Built with NDK r27 the
  Android libraries are aligned to 4 KB memory pages, not 16 KB.
- Flutter: the pubspec `repository`, the podspec `homepage` and the Rust
  crate's `repository` name `qrcode-ai-com/qrcode-barcode-scanner-rust`, the
  repository's current address.
- The `repository` of the two crates, the Node, browser and Python packages
  and the UniFFI crate names `qrcode-ai-com/qrcode-barcode-scanner-rust`, the
  repository's address since its rename on 18 November 2026. npm compares that
  field with the repository that built a package before it accepts its
  provenance. The prebuilt CLI archives name the same address in
  `build-info.json`, `SOURCE.md` and their README.
- Flutter: `flutter_rust_bridge` moves from 2.12.0 to 2.13.0, in the Dart
  runtime, the Rust crate and the generated bindings. Its Dart package
  requires Dart 3.9.2, so the package declares Dart `>=3.9.2` and Flutter
  `>=3.35.3`.

### Fixed

- **Kotlin on Android: the one-line Gradle dependency works.** With 0.11.0 it
  compiled, then the first scan failed with `UnsatisfiedLinkError`. The
  published Gradle module metadata named JNA without its Android AAR, and
  Gradle reads that file in preference to the POM. The module metadata is no
  longer published, so a consumer reads the POM, which names the AAR. The
  Kotlin README keeps the extra lines that 0.11.0 needs.
- Kotlin on Android: a minified build no longer stops in R8 with
  `Missing class java.awt.Component`. The rules shipped in the AAR carry
  `-dontwarn java.awt.*`.
- Kotlin on Android: JNA moves from 5.13.0 to 5.17.0, the first version whose
  x86_64 library is aligned for 16 KB memory pages.
- Flutter: debug builds of the Rust core are optimized. The package's crate is
  built as its own Cargo root and did not inherit the workspace's development
  settings, so simulators and emulators, which run Flutter only in debug mode,
  scanned with an unoptimized core and overran the default budgets on the iOS
  simulator. `bindings/flutter/rust/Cargo.toml` gives Cargo's dev profile
  opt-level 3 without debug assertions; overflow checks stay on and there is
  no LTO.
- Swift: the release xcframework carries a plain module map, the module the
  generated Swift imports. UniFFI's `--xcframework` flag wrote a framework
  module, whose headers SwiftPM does not find for a static-library slice.

### CI

- `kotlin-publication.yml` publishes the AAR to a directory on the runner and
  installs it with the one-line dependency on an emulator, as a debug build
  and as a minified one, with 4 KB and with 16 KB memory pages.
- The Flutter publish job names its Flutter and Dart versions and installs
  from a tracked `pubspec.lock`.
- `flutter-qualification.yml` runs the example's integration tests on an
  Android emulator and an iPhone simulator, with no Cargo profile variable
  and without the toolchain action's `CARGO_INCREMENTAL`, and reports the
  time of each scan of the mixed QR/Code 128 fixture.
- `distribution/releases/` records each public release in one manifest: its
  tag, its commit and the hash of every public file, read from the public
  addresses. `scripts/release-fanout.py` keeps every mention of a release
  version and every pinned hash of this repository equal to what it follows,
  and ci fails on one that is not classified.

## 0.11.0 — 2026-10-31

### Package names

- From 0.11.0 the packages carry the QR Code & Barcode Scanner family names,
  one per registry. Each new name is versioned from its first release under
  that name, 0.11.0:
  - Rust library: `qrcode-ai-scanner` becomes `qrcode-barcode-scanner` on
    crates.io, imported as `qrcode_barcode_scanner`.
  - Command line: `qrcode-ai-scanner-cli` becomes `qrcode-barcode-scanner-cli`
    on crates.io. Both crates install the `qrscan` command, so uninstall the
    former one first.
  - Node: `@supernovae-st/qrcode-ai-scanner` and its six platform packages
    become `@qrcode-ai-com/qrcode-barcode-scanner` and
    `@qrcode-ai-com/qrcode-barcode-scanner-<suffix>` on npm, with the same six
    suffixes. The addon file is `qrcode-barcode-scanner.<suffix>.node`.
  - Browser: `@supernovae-st/qrcode-ai-scanner-wasm` becomes
    `@qrcode-ai-com/qrcode-barcode-scanner-wasm` on npm. Its module files are
    `qrcode-barcode-scanner.js`, `qrcode-barcode-scanner.d.ts` and
    `qrcode-barcode-scanner_bg.wasm`, and the `compatible/` paths are gone
    (browser upgrade note, under Changed).
  - Python: `qrcode-ai-scanner`, last released as 0.9.0, becomes
    `qrcode-barcode-scanner` on PyPI, imported as `qrcode_barcode_scanner`.
  - The `qrscan` archives, new on the GitHub release, are named
    `qrcode-barcode-scanner-cli-0.11.0-*` (under Added).
- Nothing from 0.11.0 on is published under a former name, and there are no
  alias or wrapper packages. Releases up to 0.10.x stay installable under
  their former names and are not modified.
- The rename itself changes no wire value: the JSON report and its
  `versions`, the schema `$id`, the `[QRS-xxx]` codes, the exit codes, the
  `qrscan` flags, the option names and values and the binding function names
  stay as they were.
- The Kotlin binding's Maven coordinate follows the repository: group
  `com.github.qrcode-ai-com`, artifact `qrcode-barcode-scanner`. The UniFFI,
  Kotlin, Swift and Android module names, the repository directories and the
  never-published Cargo packages `qrcode-ai-scanner-node`,
  `qrcode-ai-scanner-wasm`, `qrcode-ai-scanner-uniffi` and
  `qrcode-ai-scanner-fuzz` keep their earlier spelling. The Python binding's
  Cargo package becomes `qrcode-barcode-scanner-py`; it names the CycloneDX
  SBOM file and its root component in each wheel. The Flutter package's
  pub.dev name and first release are recorded in
  `bindings/flutter/CHANGELOG.md` when it is published there.
- The MCP adapter, the agent skill and the container images keep their
  published names and versions; their next releases take names from the new
  family. No 0.11 image goes to Docker Hub.
- The first version under each new npm name is uploaded by the repository
  owner from the tag run's inspected tarballs, as RELEASING.md describes, so
  npm 0.11.0 carries no npm provenance; later versions are published by CI
  with provenance.
- The migration guide maps each former name to its new one and gives the steps
  for each runtime:
  <https://github.com/qrcode-ai-com/qrcode-barcode-scanner/blob/main/docs/guides/migrate-to-qrcode-barcode-scanner.mdx>

### Fixed

- The perspective warp's sine and cosine, the glare model's exponential and
  one distance in the ISO 15415 grading are computed in f64 and rounded once
  to f32. Computed in f32, they could differ between platform math libraries
  and move a stress axis or a score.
- The native Node addon for Windows (`win32-x64-msvc`) links the C runtime
  statically, as `node.exe` does, so it imports no Visual C++ runtime DLL.
  0.10.0's addon imported `VCRUNTIME140.dll`, which a Windows install without
  the Visual C++ Redistributable lacks; GitHub's Windows runners carry it, so
  the consumer jobs could not see the difference.
  `scripts/native-floor.py` reads each release addon's bytes (ELF needed
  libraries and symbol versions, Mach-O load commands and minimum OS, PE
  imports and delay imports). It refuses an addon that needs more than Node
  18 needs on its platform: glibc 2.28, macOS 10.15 on x64 and 11 on arm64,
  no Visual C++ runtime DLL, and no library outside the operating system,
  including one a Mach-O addon loads lazily, weakly, upward or as a
  re-export. `npm-publish` runs it on the packed release set and again on
  the tarballs about to be uploaded. On every pull request CI runs its
  self-test: planted binaries, then the command line on npm tarballs (a
  release set, the same set with a win32 addon importing `VCRUNTIME140.dll`,
  five of six targets, a target twice, no addon).
- A QR code found in the downscaled pyramid no longer suppresses a readable
  neighboring barcode or small matrix code. One budgeted non-QR read at input resolution
  completes QR pyramid results before the early return.
  Regression coverage retains `STOCK-4827` beside a QR in fast, frame and full
  profiles, including the existing browser WASM checks, and adds native exact
  QR/Data Matrix coverage in both placements. Detection identity and QR quality
  scoring remain unchanged. This completion is pipeline 4's change; the release
  publishes pipeline 5 with occurrences (below).
- Equal printed copies of one linear content are no longer collapsed into one
  read. The scanner's copy of rxing 0.9.3's multiple-barcode reader
  (`src/engine/multi_reader.rs`, Apache-2.0 notices kept, `THIRD-PARTY.md`)
  decides duplicates by kind of symbol and by the image's pixels instead of
  point count, normalizes every read's points into the image's frame, reads a
  node again past a read without points, uses one fixed reader order and a
  fresh reader state for each read. All three rxing entry points use it: the
  unrestricted, family and single-format passes; the local DataBar Expanded
  reader; and the rMQR-only pass of score cells and envelope probes.
- The S5 rescue keeps identically damaged twins at different places as
  separate candidates and rescues each place, instead of stopping at the
  first recovered stream.
- An unparsed QR Code read that stands, by its other places or on a parse
  made elsewhere, publishes no copy where a refusal of its content was
  placed: a copy proved malformed is never an occurrence.
- The DataBar Expanded reader clears the rows of its upright pass before the
  rotated pass, so it never assembles a symbol from rows of two frames.
- Preserved the console candidate's Code 93 checksum rejection, small DataBar
  decoding and guarded DataBar Expanded recovery. The consolidated rxing 0.9.3
  adapter retains the local Expanded reader with its Apache-2.0 notices, valid
  positive fixtures and illegal finder-sequence negative vector.
- The complementary non-QR pass masks only measured regions of already admitted
  QR symbols on its cloned plane. This avoids the false Code 39 `J` read from an
  artistic QR's module texture while retaining genuine Code 39 symbols,
  including a one-character `J` alone and beside a QR. Ordinary Code 39 admission
  and scoring on the original image remain unchanged.
- Node and WASM read `budget_ms`, `max_dimension` and `max_pixels` the same
  way (`spec/02-profiles.md` § Option domains). Reproduced on the installed
  0.10.1 packages: Node's integer conversions wrapped `budgetMs: 4294967297`
  to a 1 ms budget, ran `budgetMs: 0.5` unbounded, turned `maxDimension: -1`
  into no size cap and refused every image on `maxPixels: NaN` or `Infinity`;
  WASM ran `budget_ms: 1e300` without a practical bound, also lifted the size
  cap on `max_dimension: -1`, and replaced `max_pixels: 0` or `NaN` by the
  default cap and `Infinity` by none. Both now take doubles through one
  mapping. One table of cases (`scripts/option-domains.mjs`: unset, zero,
  negative, fractional, non-finite, cap-boundary and out-of-range values,
  every refused value also beside an unreadable input) runs on both
  workspace builds and, in the packed Node consumers, on every scan path of
  both installed packages; its self-test refuses those 0.10.1 conversions
  and ten neighbouring defects.
- Node `scan`: a signal aborted while the scan is queued rejects with an
  `AbortError` DOMException, the class a signal already aborted at the call
  gets; the addon's rejection was a plain `Error` named `AbortError`. One
  `AbortSignal` may serve several scans: napi stopped an abort at the
  signal's first task that had completed, so a signal reused after a
  completed scan did not cancel the scans queued behind it. Each scan now
  hands the addon a signal of its own; one listener links them to the
  caller's signal and is removed once the last scan sharing it settles, and
  the caller's `signal.onabort` is no longer replaced. A running scan is
  still not interrupted and settles as if not aborted: its report, or its
  own `[QRS-xxx]` fault. A `signal` that is not an `AbortSignal` rejects
  with `TypeError: options.signal must be an AbortSignal` instead of being
  ignored; `null` still means no signal.
- The core crate's README and rustdoc, the `alpha_palette` field doc and the
  UniFFI `ScanFailed` and `scan` docs name `QRS-006`, an option outside its
  domain. `spec/02-profiles.md` § Option domains gives Rust
  `ScanConfig.budget_ms` its own row: `None` is unbounded and `Some(0)` a
  zero-millisecond budget, while the CLI and the bindings keep `0` =
  unbounded.
- A zero `max_dimension` or `max_pixels` is an option error (`QRS-006`) on
  every surface, no longer a `QRS-002`/`QRS-003` that blamed every image.
- Python `__all__` names each public name once: 0.10 listed `scan` and
  `scan_frame` twice, since PyO3 already appends every added function.

### Added

- `QRS-006` InvalidOption: an option outside its domain, refused before the
  input is read, so it is reported beside unreadable bytes too.
  `ScanConfig::MAX_BUDGET_MS`, `ScanConfig::validate`, `Limits::validate` and
  the `options` module (the JavaScript number mapping both JS packages use)
  are public. The scan deadline uses checked arithmetic: an unrepresentable
  deadline would be `QRS-006`, never a panic or an unbounded scan. The
  suspected native overflow did not reproduce: `Instant + u64::MAX ms` is
  representable on the native clocks, and a test keeps that observation.
- **Occurrences** (`versions.pipeline` 4 → 5). Every detection carries
  `occurrences`: where each physical copy of its content was measured, 1 to
  16, earliest observed first. Two printed copies of one content are one
  detection with two occurrences, never two detections. Each geometry is what a
  reader measured, never completed: `quad` (validated outer corners, clockwise;
  for the QR family the first is the symbol's origin corner in every rotation,
  mirrored or not), `segment` (a linear reader's scan-line points), `partial`
  or `unavailable`, with the `reader` that measured it. rqrr's quads are
  corrected for its pixel-anchor bias, exact at the quarter turns; `corners`,
  `meta` and the score keep their meaning. Copies are grouped by geometry and,
  for linear symbols, by the pixels between scan lines; a pair that cannot be
  decided is never split into an invented copy and is flagged. Rules:
  `spec/01-report.md` § Occurrences.
- `trace.saturation` reports the capacities a scan reached, whatever the budget:
  reads past a walk's capacity or refusal records that failed closed,
  contents past the 16 published detections, incomplete occurrences. A set flag
  means what was left out is unknown, not absent. Both new keys are absent from
  older reports; the JSON Schema, TypeScript, Dart and type-parity gate cover
  them.
- **Camera capture and tracking** (`/camera`, browser package).
  `createDetectionTracker()` follows each measured copy of a code from frame to
  frame: a spatial track per occurrence, with content, occurrence and track
  identities kept apart, and a content track for a read without a position,
  which claims none. Association is deterministic and one-to-one, and
  ambiguity is explicit: a contested track expires with reason `ambiguous` and
  names its successors, and a read without a position that could belong to
  several tracks of one content is reported as `unresolved`, naming them,
  instead of being given to one. Geometry is withheld after `staleMs` and
  identities expire after `reacquireMs`, by time, through one deadline timer. A
  `ScanReport` proves a code absent only through its trace (no budget cut, no
  read or detection saturation, and for one copy of a code still read, no
  occurrence saturation); a bare array of detections never does unless the
  caller passes `{ complete: true }`. Decoded results are kept apart from
  tracks. `update()`, `snapshot()`, `advance()`, `reset()` and `clear()` each
  return a new `TrackerSnapshot` object, whose detections are the engine's
  objects, by reference; a successful `forget(id)` returns `true` and sends its
  snapshot to `onChange`.
  `projectVideoGeometry()` maps a track's geometry into a centered `contain`,
  `cover` or `fill` view and reports `inView`. `createCameraScanner()` captures
  through `requestVideoFrameCallback` where it exists, with its timestamps,
  keeps one decode in flight across sessions, reports its states and a
  `stalled` flag, fails with a `CameraScannerError` code that keeps the native
  cause, aborts a decode after `decodeTimeoutMs` and replaces a hung decoder
  through the optional `recover`, switches devices with `setConstraints()`,
  and, given `tracker`, updates it before `onResult` and resets it whenever a
  session ends. `stop()`, a hidden page and `pagehide` release the camera and
  discard late permission answers and results; importing the module requests
  no camera.
  Since earlier 0.11 development builds: `holdMs` is removed (passing it throws
  a TypeError naming `staleMs` and `reacquireMs`), a frame's `timestamp` is now
  `observedAt`, `update()` returns a snapshot and takes `{ now, complete }`, and
  a bare array no longer proves absence.
- WASM `scan_frame` takes `scan_image`'s other options after `budget_ms`
  (positional #6 to #12): `max_dimension`, `max_pixels`, `score_skip_axes`,
  `score_skip_checks`, `alpha_background`, `alpha_palette` and `score_preset`,
  with the same domains and errors. Calls with five arguments are unchanged;
  a transparent frame flattens over `alpha_background` before luma.
- **Capabilities**: the readers compiled into a build — its report
  `versions`, the decode `engines` (`rxing`; `rqrr` and `rescue`) and the
  `symbologies` they can return, all of them with rxing and `qr_code` alone in
  an rqrr-only build. Rust `Capabilities::current()`, WASM, Node and Python
  `capabilities()` (typed `Capabilities` in TypeScript and the stub), UniFFI
  `capabilities()` as a JSON string, and `qrscan --capabilities`. It says
  which readers are included, not that an image decodes; never part of a
  report. Flutter does not expose it in this release. Rules:
  `spec/01-report.md` § Capabilities. CI also builds the core with one
  engine (rqrr only, rxing only), as a dependency without default features
  gets it, lints each build and runs its capabilities tests.
- **Camera overlay and readout** (`/camera-overlay`, browser package, no
  framework). `createCameraOverlay()` draws from tracker snapshots: one rounded
  four-corner outline per valid measured quad, a line for a scan line and
  points for partial evidence, never an invented rectangle. Dimming and blur
  of the rest of the view keep sharp cutouts over precise quads; they switch
  on after `dwellMs` of steady eligibility and stay off for at least
  `cooldownMs` after switching off, and `focus: 'off'` disables them. It
  follows the video's `object-fit` (`contain`, `cover`, `fill`, `none`,
  `scale-down`), `object-position` and mirroring, with explicit alignment
  states that hide the markers rather than misplace them. It adds stable
  per-track colors and numbers, an accessible rail (one radio group, keyboard
  and digit shortcuts, a status announcer that leaves decoded content out by
  default) and an exact readout: 19 symbology labels, the family, the payload
  kind, the complete content with invisible characters shown by name, ECI,
  FNC1 and the exact bytes, GS1 fields, and the encoded URL with an Open
  button and a destination slot that starts unchecked and checks only through
  a `/destination` verifier the application passes, from a user action.
  Labels (`DEFAULT_LABELS`), colors (`--qr-scanner-*` properties) and the
  stylesheet (`styleNonce`, or `styles: 'none'` with `CAMERA_OVERLAY_CSS`) are
  replaceable. Optional thumbnails crop the scanned frame, and the page copies
  a frame only when `wantsFrameImage()` asks. Pure helpers are exported:
  `describeDetection`, `segmentText`, `symbologyFamily`, `parseObjectPosition`,
  `overlayMediaRect`, `projectOverlayPoint`, `projectOverlayGeometry`,
  `quadOutline` and `quadRegion`. Since earlier 0.11 development builds:
  `update(snapshot)` takes one tracker snapshot instead of tracks and a frame,
  ignores one older than the last applied and does nothing after `destroy()`;
  default names are `Code N` for every symbology; the readout replaces the
  pill, and Open is a button; `select()` returns a boolean; and
  `--qr-scanner-highlight` colors only `colors: 'mono'`, each track otherwise
  taking its own color.
- **URL destination checks** (optional, JavaScript only). The browser
  package's `/destination` entry (no imports; browsers, module workers, Node
  and SSR) decides with `destinationCandidate()` whether the `url` of a `url`,
  `gs1_digital_link` or `me_card` payload, or a given string, is a checkable
  http(s) URL: `http://` or `https://` at its first character, a WHATWG URL
  without credentials, at most 16384 UTF-16 code units, and no control,
  separator (space included), format, default-ignorable or lone surrogate code
  point. Nothing is trimmed or repaired; an ineligible value names its
  `reason` and is never requested, and an eligible one keeps the exact
  `encodedUrl` apart from its canonical `requestUrl`. Importing, scanning and
  creating a verifier or a transport send nothing. A request leaves only from
  `verifier.resolve()`, `resolveDestination()` or a transport's `resolve()`,
  through a transport the application supplies: browser `fetch` in an explicit
  `network` or `fixture` `scope` (no credentials, referrer or cache;
  `transport_unsupported` on server runtimes), an application endpoint (same
  origin by default), prepared `simulated` results, or a custom transport
  whose every observation is validated. `createDestinationVerifier()` keeps
  one frozen 18-key snapshot per encoded URL (state and reason, transport
  label and provenance, `requestSent`, final URL, status, observed redirect
  steps, times), joins repeated checks and bounds its attempts, queue and
  entries; `createDestinationSelection()` never shows a late result under
  another code. `/destination-node` (Node only, tested on Node 22 and 24; its
  export has a `node` condition alone) adds `createNodeTransport()`, which
  follows redirects itself and checks every hop: http(s) only, WHATWG Fetch
  bad ports refused and only ports 80 and 443 by default, special-use names
  refused, every DNS answer vetted through a cancelable per-attempt resolver,
  public addresses only with configurable NAT64 prefixes and denied ranges, a
  post-connect address check, proxy settings ignored, certificate checks
  always on, bodies never read. Its `createDestinationEndpoint()` serves the
  endpoint transport from the application's own origin and merges name
  failures into `name_unusable` by default. `/camera-overlay` reads
  eligibility through `destinationCandidate()` and checks a destination only
  through a verifier the application passes it, from a user action. A result
  is an observation of one request chain, never a safety verdict: it names its
  transport and provenance and reports every URL as text. `destination.js`,
  `destination-node.js` and their declarations ship in the package, whose npm
  description names the optional checks. Decoding, the Rust core and the WASM
  module make no network calls. Usage and operator duties: `docs/api/wasm.mdx`
  and `docs/concepts/security.mdx`.
- **Examples in the browser package** (`examples/`, with their README). They
  run from the installed package folder, with no bundler or download: the
  pages through a static server on localhost, `ssr.mjs` with Node.
  `headless.html` and `headless.js` scan an image the user chooses or drops in
  a module worker on the device, show every decoded value as text and never
  open a link, name the package version, the WASM module's SHA-256 and the
  loaded module's version, and tell a complete result, a list cut by a
  capacity, a valid empty result, and input, configuration and loading errors
  apart. `camera.html` and `camera.js` wire the camera controller, the tracker
  and the overlay as an application would: the camera opens only when the user
  asks, a frame is copied only when the overlay wants a thumbnail, a hung frame
  replaces the worker, Open is off, and destination checks stay off until the
  user turns them on. `ssr.mjs` imports the camera, overlay and destination
  modules in Node, with each DOM, camera and network global it lists replaced
  by a trap. `scanner.worker.js`, which each page starts as its own module
  worker, owns one scanner and answers `load`, `scan_image` and `scan_frame`
  requests by `id`, so one page can serve image scanning and camera frames
  from one WASM module and one initialization. The packed browser job checks that sharing on its own test
  page: an image scan and camera frames make one `.wasm` request and one
  instantiation, and only a `recover` instantiates again. It also runs both
  example pages from the installed archive in Playwright's Chromium and
  Firefox, and in CI in a Chromium with WebAssembly SIMD disabled too; finds,
  from a broader policy, the Content-Security-Policy that `examples/README.md`
  documents and runs both pages under it; runs `ssr.mjs`; and builds that
  README's bundler forms with Vite.
- **Installed-package truth set**: `fixtures/consumer-truth.json`, 35 inputs
  with their exact contents as a multiset, primary, occurrence geometry and
  score/null association under the full profile with no budget: every
  symbology, two identical QRs beside a Code 128, an ECI 4/ECI 26 equal-text
  witness, QR with a small Data Matrix, Hanzi, GS1, EXIF orientation, a
  partial artistic read, the rescue path, refusals, a valid empty image and a
  malformed input. Twin Python and JavaScript judges
  (`scripts/consumer_truth.py`, `scripts/consumer-truth.mjs`) also require a
  final, unsaturated trace and refuse each departure in their self-tests.
  The packed Rust (library on the packaged and the latest-compatible graph,
  installed CLI), native Node, WASM and Python
  consumers run every input through the installed package and record one
  identity digest; for every pull request CI runs the Rust consumer, the
  native Node one (linux-x64-gnu) on Node 18, 20, 22 and 24 and the WASM one
  on Node 22 and 24.
  New fixtures: `symbology/upce.png`, `symbology/qr-twins-code128.png`,
  `symbology/qr-small-datamatrix.png` and `eci/eci4-eci26-equal-text.png`.
- **Load and initialization phases** of the installed packages
  (`scripts/loader-phases.mjs`), run by every packed Node consumer, each case
  in a fresh process. Native: the main package installed without its
  platform package throws `Cannot find native binding` at `require`, its
  cause naming that package, with no WASI binding standing in; on one pool
  thread, an aborted queued scan rejects with an `AbortError` DOMException,
  also through a signal reused after a completed scan, while the decodable
  fixture aborted as it runs still resolves with its report. WASM: through
  the installed `./auto`
  loader, each `ScannerInitError` code a Node realm can reach
  (`invalid_options`, `asset_network_failed`, `asset_http_failed` with its
  status, `asset_read_failed`, `binary_invalid`, `wasm_validation_failed`,
  `wasm_instantiate_failed`, `wasm_unavailable`, `wasm_features_unsupported`)
  in one attempt whose promise a second call shares, beside one load of the
  installed bytes that scans. `loader_import_failed` and `wasm_compile_failed`
  need a browser and are not claimed there. The Node API page states the
  package's scope: encoded images through `scan`/`scanSync`, no raw-frame or
  camera interface, a load failure distinct from `[QRS-xxx]` rejections.
- **Prebuilt `qrscan` archives** on the GitHub release:
  `qrcode-barcode-scanner-cli-0.11.0-<target>.tar.gz` for
  `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` (glibc 2.28 or
  later), `x86_64-apple-darwin` (macOS 10.15 or later) and
  `aarch64-apple-darwin` (macOS 11.0 or later), and
  `qrcode-barcode-scanner-cli-0.11.0-x86_64-pc-windows-msvc.zip` (C runtime
  linked statically), beside `qrcode-barcode-scanner-cli-0.11.0-source.tar.gz`,
  their corresponding source as a `git archive` of the tagged commit, and
  `qrcode-barcode-scanner-cli-0.11.0-SHA256SUMS`. Each archive holds `qrscan`,
  `LICENSE`, `LICENSING.md`, the third-party notices and license texts,
  `SOURCE.md`, `build-info.json` and a README (`distribution/cli/README.md`).
  The binaries are not code-signed or notarized: there is no Apple Developer
  ID signature, no notarization and no Authenticode signature, so macOS
  refuses a copy a browser downloaded until its quarantine attribute is
  removed, and Windows can warn of an unknown publisher; the README gives the
  steps. SHA256SUMS is an asset of the same release: it detects a damaged
  download, not a substituted release, and no GPG or minisign signature or
  build provenance attestation covers the archives. No musl, Windows on Arm
  or universal macOS archive is built.
- `.github/workflows/cli-archives.yml` builds the five archives on every pull
  request that touches their inputs and on every push to main, inspects them
  (`scripts/package-inspect.py archive`, `scripts/cli-release.py licenses`,
  `scripts/native-floor.py --policy cli`) and runs each one from its archive
  as a user would (`scripts/packed-cli-consumer.py`): on its own platform,
  and the Linux archives also in AlmaLinux 8.10 (glibc 2.28) and Debian 12
  containers, with the installed-package truth set and no engine panic
  allowed. On a `v*` tag it uploads the qualified set into the draft release
  the owner created before the tag; after publication, a `public-download`
  dispatch downloads every asset anonymously and runs the same checks.
  `scripts/check-publish-guards.py` refuses, in every publishing job, a
  release created, edited, published or deleted and an asset replaced
  (RELEASING.md § 5 to § 7, § CLI archives).

### Changed

- Pin rqrr 0.11.0 for corrected mixed-size Reed-Solomon block deinterleaving
  and truncated character-count rejection. Independently encoded regressions
  preserve exact scanner content and verify restored rqrr consensus; the
  scanner's existing strict parser continues to reject malformed prefixes.
- Build and CI compiler pins use Rust 1.99.1. The minimum supported Rust
  version remains 1.88; typed slice chunks and C buffer declarations match
  the compiler checks without suppressing warnings.
- The temporary Rust consumer names its compiler: the caller's
  `RUSTUP_TOOLCHAIN`, else `RUST_TOOLCHAIN`, else the one CI pin, exported to
  every Cargo call and checked against `rustc -vV`. Its receipt records
  `rustc -vV` and `cargo -V`, so a local rustup default no longer selects it.
- The packed Rust and Python consumers read every process output and file as
  UTF-8, not in the locale's encoding: on Windows (cp1252) the Rust consumer
  turned `中文`, `Ą` and `日本` into mojibake before judging them.
- Package metadata names the transferred source repository,
  `qrcode-ai-com/qrcode-barcode-scanner` (the `supernovae-st` addresses
  redirect): Cargo `repository`, npm `repository.url` (npm provenance requires
  it to match the building repository), Python project URLs, the pubspec,
  podspec and POM. The crates.io, npm and PyPI packages take new names and the
  JitPack coordinate follows the repository (Package names, above); the
  Flutter package is not yet published. RELEASING.md records that each new
  name gets a trusted publisher of its own (on crates.io and npm once its
  first version exists, on PyPI as a pending publisher before the first
  upload), and that the publishers of the former names are never re-bound to
  this repository.
- The native Node package's advertised floor (`engines.node >= 18`) is
  executed: its packed consumers run on Node 18, 20, 22 and 24 for every
  release target, musl included, and for linux-x64-gnu on every pull request.
  The floor itself is unchanged.
- The packed Python consumer can run on interpreters back to the advertised
  floor (`requires-python >= 3.8`, abi3-py38): its probe no longer needs
  3.9's `Path.is_relative_to`, and its venv links the interpreter like
  `python -m venv`, since a copied standalone 3.8–3.10 interpreter cannot
  find its `libpython`. CPython 3.8, 3.9 and 3.10 were run locally; the
  Python workflow's consumer rows remain 3.11 and 3.14. Its pytest suite
  keeps its 3.11 floor.
- Consolidated the automatic loader (`/auto`) and exact historical registry
  probes from the 0.10.1 branch. The historical probes remain separately named;
  they do not qualify 0.11.0 registry publication.
- The browser package ships one portable WASM module, compiled without SIMD
  for every supported engine, instead of a SIMD and a compatible module. Its
  `build-info.json` records the module's SHA-256, the features its code uses
  (bulk memory, sign extension and nontrapping float-to-int), a digest of the
  compiled sources and locks, the recipe and the tool versions. The release
  inspection refuses a second module, and bytes, inputs or features that
  disagree with that record. Measured locally on twelve 1280×720 frames
  (Node 22, V8, darwin-arm64), the portable build took 1.09× the SIMD build's
  time in `frame` and 1.03× in `fast`, with identical reports, and is about
  2 % smaller. CI runs the record's own self-test
  (`scripts/wasm_provenance.py --self-test`) on every pull request.
- Cleared open dependency advisories outside the scanner's own graph: the
  Flutter Rust lock moves tokio 1.34.0 to 1.38.2 (GHSA-rr8g-9fpq-6wmg), the
  packed Python consumer suite pins Pillow 13.0.0 with every wheel hashed
  (it needs Python 3.11, the consumer matrix's floor), and the browser test
  host and playground resolve vite 6.4.5 (GHSA-8g5g-mxqh-grgj), postcss 8.5.31
  and source-map-js 1.2.2.
  The MCP adapter's test graph moves fast-uri to 3.1.9, qs to 6.16.1 and
  body-parser to 2.4.0 (GHSA-27r3-jxmh-p828); its production tree is unchanged.
- The MCP adapter's packed gate compares the schema it ships with the schema
  of the engine release it pins (still 0.10), recorded by hash, instead of
  this checkout's specification, which now describes 0.11 reports.
- The weekly mutation suite runs in 128 shards instead of 85: on the 0.11
  candidate (4421 mutants) two shards reached the 85-minute limit. The
  measured per-mutant costs, replayed over 128 shards, put the slowest at
  58 minutes; the limit itself is unchanged.
- **Upgrade note.** A `budget_ms` above 4 294 967 295 ms (about 49.7 days) is
  refused with `QRS-006` in Rust, Python and Kotlin/Swift, which accepted any
  `u64` before: this is the range the CLI and Node already carried. Unbounded
  stays `0` in the bindings and `None` in Rust. In Node and WASM a fractional
  `max_dimension`/`max_pixels` is refused instead of truncated, and a
  negative one instead of becoming no cap or the default.
- **Upgrade note (Rust).** `Scanner::scan` runs `ScanConfig::validate` and
  `Limits::validate` before it reads the input, so a `ScanConfig` that 0.10
  scanned can now return `QRS-006`: more than 32 `alpha_palette` colors
  (`ScanConfig::MAX_ALPHA_PALETTE`; 0.10 applied no cap in the core) or a
  `pyramid_side` or `max_engine_side` of 0 (0.10 downscaled to 1 px: the S1
  pyramid image, or every engine input).
  Only direct Rust embedders are affected: the bindings and the CLI already
  refused a longer palette with their own argument error, and none of them
  exposes the two sides.
- **Upgrade note (browser).** `scanner.variant` is `"portable"`.
  `{variant: "compatible"}` loads that same module; `{variant: "simd"}` rejects
  with `invalid_options`, and `simd_unavailable` is no longer a code. The
  `compatible/*` export paths of 0.10.x (`compatible/qrcode-ai-scanner.js` and
  `compatible/qrcode-ai-scanner_bg.wasm`) were removed, together with the
  `compatible/` directory: import the package root, which loads the portable
  module, and `{variant: "compatible"}` still selects it.
- `mobile › ios-release` no longer creates the GitHub release: it uploads the
  xcframework zip and `checksum.txt` only into the owner's draft, the one
  release that carries the tag and targets the tagged commit, and
  `bindings/swift/release.sh` prints the draft-first steps instead of
  `gh release create`. The owner creates that draft before pushing the tag
  and publishes it once (RELEASING.md § 5 to § 7).

### Known limitations

- An Aztec code is read only when it lies over the center of the image the
  engine scans. Drawn alone on a white 1280×720 frame, the 138 px symbol of
  `fixtures/symbology/aztec.png` is read centered, or with the frame's center
  8 px inside one of its edges, and missed, in every profile and with no
  budget cut, with that center 16 px beyond one of its corners along each axis
  or 32 px past one of its edges, or with the code in a corner of the frame;
  `scan_image` and `scan_frame` agree. The published 0.9.0 browser package
  misses the same placements: this is not new, but a camera frame that holds
  several codes rarely centers one, so ask users to center an Aztec code.

## 0.10.1 — 2026-10-20

### Fixed

- The browser package includes a non-SIMD variant alongside the accelerated
  build. The additive `/auto` entry detects capabilities in its caller's realm,
  including workers, before selecting and downloading one binary. Initialization
  diagnostics remain separate from scan execution errors and valid empty reports.
  Existing root imports remain available; consumers opt in to automatic loading.
  Decoding, report and score contracts are unchanged.

## 0.10.0 — 2026-10-13

### Fixed

- Python source distributions carry the exact type stub and `py.typed` beside
  the relocated `pyproject.toml`, so wheels built from the sdist retain typing.
  Archive inspection rejects missing or changed project-root typing files.
- Swift xcframework archives carry `LICENSE` and `LICENSING.md` inside the
  bundle. The release helper refuses version drift; Swift and JitPack Cargo
  builds use the committed binding lockfile.
- The CLI's own packaged manifest retains rxing overflow checks for standalone
  `cargo install` builds; archive inspection rejects a missing or false guard.

### Changed

- **Exact QR content** (`versions.pipeline` 2 → 3) — a QR-family
  `content.raw` is now the original payload on every decode path: where
  the scanner can error-correct the grid a decoder read, its own parse
  decides the bytes. Declared ECIs decide `content.text`; unmarked Kanji
  and Hanzi segments read Shift_JIS or GB 18030 when that set also reads
  the surrounding bytes, UTF-8 when the whole payload is UTF-8, and
  `unknown` otherwise; Micro QR and rMQR Kanji read Shift_JIS when the
  decoder's own reading is exactly that decoding. Detections are the
  distinct contents the scanner can tell apart: every read is reconciled
  at the end of the walk by its bytes, FNC1 position, ECI declarations
  and where it lies — never by `text`. The ladder keeps going while every
  QR code found only signals an ECI it could not locate (also beside a
  retail barcode).
- **`versions.score_contract` 4 → 5** (one bump, with the margin cap
  below) — the UEC cap is measured even when `uec` is skipped, and on the
  orientation the decoder read (a clean mirrored code scores like an
  upright one), never from a stream that does not error-correct;
  `score_skip_checks` never moves `score.value` or the ISO overall. A
  judgment the wall-clock budget interrupted is absent (`score: null`,
  with `trace.budget_exhausted: true`) where 0.9 published a partial
  composite. Stress cells and alpha probes match content identity, so ECI
  and non-UTF-8 symbols score their cells. The alpha placement envelope's
  calibration honours the scan deadline: an envelope the budget cut is
  absent with `trace.budget_exhausted: true`, no longer conflated with a
  design no background decodes (0.9 ran that calibration unbounded).
- **CLI** — `--score-only` exits 3 with empty stdout when the budget
  interrupted the judgment of a decoded QR (0.9 printed a deflated value,
  exit 0); every-axis-skipped and internal-fault cases name their cause
  (exit 2). `--pretty` says why a score is missing and when the budget
  cut the scan (`budget … exhausted — not final` where no score line
  says it: the frame profile, or every stress axis skipped), prints
  `charset` and `fnc1` lines (a content with no verified text ends its
  charset line with `(raw: in the JSON report, run without --pretty)`),
  and shows controls and spoofing characters as `\u{…}`, a backslash as
  `\\` and a U+FFFD that is part of the text as `\u{fffd}`.
- **`trace.stages[].detections_found` still counts raw decoder hits** —
  hits the scanner later refuses or holds for confirmation included; a
  decode refused inside the decoder step is not a hit — an rqrr decode
  whose own grid parses malformed, an rxing read a read check refuses (a
  DataBar text that is not fourteen digits, a `]Q1` read whose bytes are
  not its text) or whose original bytes cannot be established. The reads
  of a confirmation decode are not counted either.
- **QR content without ECI** — unmarked 0x80–0x9F and binary payloads
  become one windows-1252 detection; reads only rxing made publish their
  original bytes (Micro QR `[e9]`: `[c3 a9]` utf8 → `[e9]` `é` latin1;
  Micro QR and rMQR 山田: `[e5 b1 b1 e7 94 b0]` utf8 → `[8e 52 93 63]`
  `山田` shift_jis); no byte-order-mark sniffing; Kanji with ASCII trail
  bytes (山田, テスト) read shift_jis, Hanzi gb18030, UTF-8 runs beside
  such segments `unknown`; the Kanji values 5949–5951 keep `9f fd`–`9f
  ff`, read `unknown`, one detection. FNC1, Hanzi and structured-append
  symbols one decoder cannot read gain geometry and score sections
  (`engines: ["rxing"]`); FNC1 symbols gain `content.fnc1` (GS1 Data
  Matrix including `]d5`, GS1-128); Data Matrix `]d3` / `]d6` and Code 128
  `]C2` data is AIM application data; same-text symbols with different
  bytes, declarations or FNC1 stay separate; a QR read whose declarations
  could not be observed (rare) shows non-ASCII bytes as U+FFFD
  (`unknown`). Short unmarked Latin-1 payloads (for example `© 2026`,
  `¡Hola!`), read as two detections in 0.9 through rxing's charset guess,
  are now one detection.
- **Other symbologies carry the bytes of their decoding engine's
  reading** — Data Matrix, PDF417 and Aztec `content.raw` is that
  reading's ISO/IEC 8859-1 encoding when every character fits, else its
  UTF-8: UTF-8 text such as `Café crème brûlée` or
  `https://…/日本語テスト` reads correctly and whole, mixed encodations
  keep all their data, and distinct Data Matrix symbols no longer merge.
- **ECI symbols** — one detection with the declared reading; unsupported,
  binary or undecodable declarations and unlocatable ECIs (`eci: []`)
  read `unknown`; mirrored and damaged-but-correctable symbols are
  located.
- **A melting RS margin now caps the composite** (part of
  `score_contract` 4 → 5) — a growing center logo used up the correction
  budget while every stress axis kept passing, so the score stayed flat
  until decoding failed without warning: at EC level H the
  `raise_error_correction` hint can never fire, and
  `low_correction_margin` only speaks at margin zero. The measured UEC
  margin now caps the value on a continuous slope below the healthy
  half-budget: 0.5 → 100 (no cap) · 0.25 (ISO D) → 70 · 0.0 (ISO F) → 40,
  the finder-damage floor, so a decode at the RS limit scores at most 40
  where the symbol reserves no misdecode-protection codewords. On
  version 1, v2-L and v3-L, which reserve them, the margin does not
  subtract them: an errors-only decode at the acceptance limit reads above
  0 and caps at 47 to 91 (spec/04 § Synthetic UEC). The cap applies only
  where UEC measures (decodes that carry the raw stream, the rqrr path);
  rxing-path artistic decodes report `uec: null` and keep their prior
  scores — read a null margin as unmeasured, never as healthy.
- **Releases publish from a version tag only, through trusted publishing,
  and upload exactly what they inspected** — crates.io and npm now
  publish through GitHub OIDC trusted publishing (no workflow reads a
  long-lived registry token; npm packages carry provenance attestations,
  as the PyPI wheels already did); every publishing job runs only for a
  `v*` tag, in its own GitHub environment, after checking that the tag
  names the version and that this changelog dates it. Each job reads
  back, in the job itself, the archives it uploads: the npm tarballs go
  up as packed, with no lifecycle script run; PyPI receives exactly one
  wheel per platform and the sdist; each crate upload is compared with
  its inspected archive byte for byte. Publishing jobs run only actions
  pinned by commit. A run from any other ref builds and inspects every
  archive and stops, and the npm main package goes up only once every
  platform package it pins is live. A live version on crates.io or npm,
  and every file PyPI already serves at the version, must match the
  inspected archive (PyPI may serve no other file there), every npm
  upload first checks that its operand is the very tarball inspected in
  the job, a tarball npm would read differently fails, and manifests and
  Python sources are bound to the checkout.
- **Source builds of the Python package need maturin 1.9.3 or newer** —
  the build requirement is now `maturin>=1.9.3,<2.0`, the first maturin
  that puts PEP 639 license files into source distributions.

### Added

- `content.charset` values `gb18030`, `eci` and `unknown` (`unknown` is
  the only lossy value, now and later); the optional `content.eci`
  (`[{designator, start}]`: located designators, `[]` when signalled but
  not located) and `content.fnc1` (`"first"` | `"second"`); Rust
  `EciSegment`, `Fnc1Position`, `Charset::is_lossy`, reader-only
  `Unrecognized` variants and `ScanConfig::computes_score`; Dart
  `Charset.gb18030` / `eci` / `unrecognized`, `isLossy`, `EciSegment`,
  `Fnc1Position`; `trace.budget_exhausted` (`false`: the report is final;
  absent on older reports: unknown).

### Fixed

- **Inputs larger than the engine cap keep their rescue decodes** — the
  S5 erasure rescue kept its candidate geometry in original input
  coordinates but sampled module confidence on the engine-capped plane,
  so for any input whose longest side exceeds `max_engine_side` (2048 px
  in every built-in profile) it read the wrong pixels, and a symbol only
  the rescue can recover was lost. Candidate geometry is now mapped into
  the capped sampling plane before sampling, and the reported `corners`
  stay in original input space. Transparent inputs under automatic
  background selection now follow the documented stage order: a
  successful rescue over the automatically chosen background settles the
  scan, where the opposite-background retry used to run instead (and
  report `fallback_used: true` when an engine read the other placement).
- **The Node loader enforces its own version, and loads without its
  manifest** — with `NAPI_RS_ENFORCE_VERSION_CHECK` set (and not `0`),
  the 0.9.0 loader compared every installed platform package against
  `0.8.1`, a literal napi-rs wrote when the loader was generated, and
  refused its own 0.9.0 binaries. The loader now compares against the
  package's own `package.json`, read only once the check is on: an
  installed platform package must carry this package's version, and a
  loader vendored or bundled without its `package.json` still loads
  with the check off (the default).
- **Every distributed archive carries the AGPL text** — none of the
  0.9.0 archives held a LICENSE. Both crates, the npm main, platform and
  wasm packages, the wheels and the sdist now carry the root text byte
  for byte (Python through PEP 639 `license-files`, with a
  `License-File` entry), and CI reads every archive back before
  anything publishes. The iOS xcframework carries license materials inside
  its bundle; the JitPack AAR remains a named exception.
- **rxing overflow-checks in the Python, Kotlin/Swift and Flutter
  builds** — cargo reads `[profile]` from the build root only, so the
  wheels and sdist builds, the UniFFI library and the Flutter crate
  compiled rxing without the workspace's `overflow-checks`, the guard
  that turns the crafted-image arithmetic underflow documented in 0.6.0
  into a caught panic counted in `trace.engine_panics` instead of a
  runaway allocation. Each of those build roots now restates it.
  The packaged CLI now restates it for `cargo install` as well.
- **Malformed streams are refused, whichever decoder reads them** —
  designators above 999999 or written `111xxxxx` (mirrored symbols
  included), FNC1 in both positions, out-of-range numeric or
  alphanumeric groups; a tolerant reading of the same symbol is withheld.
  The rescue reads FNC1 `%%` as `%`; the FNC1-second indicator is kept
  and never read as GS1; no more split ECI or 0x80–0x9F detections; no
  guessed charset for an unsupported ECI. The Python stub types `score`
  as `dict | None` (`NotRequired` from `typing_extensions`), and the docs
  say that reproducible scans need `budget_ms=0` / `--budget-ms 0`.
- **A plain port read whose bytes are not its text is refused** — rxing's
  zxing-cpp port reader could report a QR Code read under identifier
  `]Q1` with ASCII text whose raw bytes were another reader's shape
  (codewords, not the text). Such a read is now refused unless its bytes
  are its text, or decode to it behind a byte-order mark the way rxing
  decodes them. An empty text claims nothing of the bytes (it is how
  rxing renders a segment its decoder rejects, such as a Kanji pair
  5949–5951) and keeps the read.
- **A DataBar text is exactly fourteen digits** — a DataBar (RSS-14) read
  whose text is anything else is refused.
- **The misdecode-protection reserve of v2-L is two codewords** —
  ISO/IEC 18004:2015 Table 9 reserves two on version 2 at level L; the
  scanner reserved one.
- **The S5 rescue keeps two parity codewords unspent in every block it
  erases** — with f erasures a block keeps only npar − f checks, and a
  correction that spent them all could land on another valid codeword: a
  constructed v2-M symbol was rescued onto a different payload. A block
  corrected with erasures must now keep two parity codewords beyond the
  reserve (a wrong correction passes about once in 65 536), and the
  rescue marks at most npar − p − 2 erasures per block. Trade-off:
  rescues that spent the last parity codewords are refused too (the
  rescue-stress sweep loses 4 correct reads of 2304 in each of its
  uncapped and capped passes, 13 in its dual pass).
- **A QR Code content whose every measured correction went past the
  Annex B reserve is not published** — the scanner now measures a read's
  correction margin on its own received word wherever it error-corrects
  that word itself (the worst block's ⌊(npar − p − f)/2⌋ − e). A content
  whose every measured margin is negative is refused, with its reads of
  unknown margin: both engines sample the same damaged modules, so two
  engines agreeing on such a word are no independent evidence. A margin
  is negative in two cases: errors alone took the word past the reserve,
  which only happens on versions 1 and 2 at low EC levels, or rqrr
  decoded a grid that neither orientation error-corrects for the
  scanner's bounded decoder, which counts as negative at any version and
  EC level. One read keeping a margin of zero or more confirms the
  content. Port reads at EC level L or M are re-read on versions 1 and 2
  to measure their margin. Reads with no measured margin — every Micro
  QR and rMQR read, and any other QR Code read no parse measured — are
  published as before, and a margin of zero or more does not prove a
  correction right. Trade-off: a v1/v2 symbol so damaged
  that every read of it corrects past the reserve now reads as no
  detection (it was published, with a misdecode risk the standard's
  reserve exists to bound), and so, at any version, does a symbol whose
  only known margin is that of an rqrr decode of a grid that does not
  verify. On the ZXing blackbox QR sets this
  costs one exact read of 179: `qrcode-4/41.png`, a v2-L symbol rxing
  read with five corrections (margin −1); its `corpus-external.tsv`
  expectation moves from `match` to `blind`.
- **A content measured only on a re-derived grid meets the same margin
  rule** — a QR content whose only measured correction margin came from
  re-deriving a grid rqrr detects but cannot decode (FNC1 in either
  position, Hanzi, structured append) is now refused when that margin is
  negative, as the acceptance rules require: such an FNC1 symbol
  corrected one error past the ISO/IEC 18004 Annex B reserve (v1-M with
  five errors, v1-L with three) was published, possibly as another valid
  GTIN. A port read the re-derived grid carries is still re-read at its
  own corners for its margin (versions 1 and 2, EC level L or M), and
  one read with a margin of zero or more admits the content.
- **Barcodes the readers invent from noise need a second, independent
  read** — UPC-E, DataBar, DataBar Expanded and PDF417 at EC level 0, 1
  or none are published only once a read of the same symbology and bytes
  comes from a plane whose longest side differs by a factor of 1.25 or
  more. Right after the attempt that first reads one, the scanner
  decodes that symbology alone on the attempt's plane at three quarters
  of its size (at most one decode per content and four per scan walk).
  While the core crate admits rxing below 0.9.3, whose RSS-14 reader can
  underflow, no DataBar decode of that kind runs: a DataBar is confirmed
  only by a read the walk makes anyway. EAN-13, EAN-8, UPC-A, Code 128,
  Code 39, Code 93, Codabar, ITF and Telepen keep settling on their first
  read. In the rescue-stress sweep the 46 UPC-E and DataBar outputs rxing
  read out of QR modules are gone (wrong outputs 0 in every pass).
  Trade-off: a DataBar the walk reads at one size only is no longer
  published. Only the first three stages read symbologies outside the QR
  family, at the 512 px pyramid and at full size, so in every profile a
  DataBar in an image whose longest side is under 640 px is refused,
  until the core crate requires rxing 0.9.3 or later and its
  confirmation decode can run.
- **rMQR symbols are scored by probes that read rMQR** — the score cells
  and placement-envelope probes of a Rectangular Micro QR (rMQR) symbol
  decode in a pass restricted to rMQR, and that pass ran no reader
  (rxing 0.9.1's multi-use dispatcher has no rMQR arm), so from 0.9.0 on
  a clean rMQR scored 0 on every axis. The pass now runs the zxing-cpp
  port reader for rMQR alone.
- **Decoder panics caught inside score stress cells and
  placement-envelope probes are counted** in `trace.engine_panics`; how
  a cell is judged does not change.
- **After a contained internal fault of the score computation, the
  placement envelope is not computed** — it is reported absent, like any
  envelope that was not computed, so the fault does not read as a budget
  cut: `qrscan --score-only` exits 2 for it, not 3, unless the budget had
  already cut part of that judgment.
- **The Python and WASM bindings publish every `f32` report field as the
  decimal the JSON report prints** (`alpha.coverage` 0.612, not
  0.6119999885559082) — the core serializes those fields as the `f64`
  nearest to their shortest decimal. The JSON text keeps its digits; a
  value between 1e-6 and 1e-5, or from 1e13, is now spelled in exponent
  form (the same number).

### Upgrade notes

- TypeScript: exhaustive `Charset` switches gain three values. Dart: the
  new values shift `Charset.index` (`unknown` 3 → 5), and implementers
  need the new getters; the Flutter `scan` / `scanFrame` facade still
  runs at the profile's default budget in 0.10.0, so read
  `trace.budget_exhausted` there. Python: test `charset == 'unknown'`.
  Rust 0.9.x cannot read reports that carry the new values. Validate a
  report with the schema of the release tag its `versions.scanner`
  names. Pin `qrcode-ai-scanner~=0.10.0` and `cargo install
  qrcode-ai-scanner-cli --locked --version 0.10.0`. That `--locked`
  install builds rxing 0.9.1, the version the lockfile pins, with the
  `overflow-checks` guard declared in the packaged CLI root (see Fixed).
  Projects that gate on the score should re-measure their
  thresholds before upgrading.

### CI

- **Flutter builds consume one portable candidate** — the staging tool packs
  the current core once, validates its normalized manifest and sources, and
  vendors it inside the pub package. Host, Android, iOS and publishing jobs
  consume the same hashed archive outside the repository. The committed
  binding lockfile is preserved, and a core-content digest invalidates
  cargokit's cache when only the bundled core changes.
- **Warp boundary tests kill eight recorded mutation debts** — exact pixels
  cover the half-pixel edges and outside fill without changing production
  code. A focused before/after run establishes the eight kills from its raw
  artifacts; its failed collector was repaired separately. This focused
  evidence does not replace the complete deep gate.
- **The release tooling pins its napi CLI exactly** — the v0.9.0 npm
  publishing jobs failed partway because the unpinned napi CLI range
  (`^3.7.1`) resolved to 3.7.3, which rejects `--use-napi-cross` on macOS
  and Windows hosts and on musl targets. The flag is now set per build
  target (Linux gnu only), musl targets build through Zig and
  cargo-zigbuild (`-x`, the napi-rs template's recipe), and
  `@napi-rs/cli` is pinned at `3.7.3`.
- **npm publishing hands `npm publish` absolute tarball paths** — npm
  reads a relative `dir/file.tgz` as a GitHub repository (the wasm
  operand `npm-wasm/<file>.tgz` names `github.com/npm-wasm/…`), so both
  publishing jobs spell every operand as an absolute path, the same in
  the in-job record. An `operand-proof` job, which both need, parses
  every operand with the publishers' npm before any token exists, and
  after each upload the registry's integrity must match the inspected
  tarball.
- **No build cache is restored on a tag in the jobs whose archives are
  published** — the musl build installs Zig 0.14.1 from ziglang.org
  against its published sha256, with an empty global cache, rather than
  through `mlugg/setup-zig`, which restores the compiler from the
  Actions cache on a tag too, where a cache hit skips its signature
  check. `check-publish-guards.py` refuses a cache-capable step on tag
  runs in every job whose artifacts a publishing job downloads.
- **RELEASING.md names what older tags can still publish** — the tags
  v0.5.0 to v0.9.0 can still publish to PyPI through OIDC on a dispatch
  (the owner's option: required reviewers on the `release` environment),
  and three wheel build images are pulled by a mutable tag (an accepted
  residual; maturin-action takes a digest through its `container`
  input).
- **New: `xtask oracle`, a correctness oracle that judges contents, not
  texts** (its report says `qrscan-oracle/v2`) — a `corpus.toml` entry
  may carry its bytes and declarations (`raw_hex`, `eci`, `fnc1`; 31
  entries do, each checked against an independent reader). Such a truth
  is met by content identity: equal text over other bytes is another
  content, and a detection whose charset is `unknown`, or whose ECI was
  signalled but not located, meets it as `unread` — a rate of its own,
  never exact and never blocking. Units meet detections through a best
  matching, and the report states the rule of each truth kind. The tree
  state it records leaves out the files the run writes, and a corpus root
  it cannot walk is named as such, not by its absolute path.
- **New: `xtask bench`, a benchmark harness** (`bench/README.md`; its
  report says `qrscan-bench/v5`) — it compares the published 0.9.0 with
  this tree on latency, memory, allocations, throughput and WASM cost.
  Work is each side's share of its own reference walk, and an erroring
  reference walk counts as an error; a gated pair whose sides are not the
  declared base and candidate is refused; stopping or suspending the
  harness stops its workers, and a call that spans a stop is repeated,
  never counted; the host gate fails closed on its probes, its lock and
  its run directory. Its records name every run-time input it read
  (driver scripts, the priming fixture, every vendored image), alpha
  images, the budget flag and pairs cut at the same point, and a dry run
  pre-screens the share of A/B disagreements. The library worker records
  the candidate's `trace.budget_exhausted`; the driver scripts and the
  fixture run from copies under the run's `artifacts/`, and every image
  is hashed again after each segment, a change failing the run; a build
  stamp refuses a build outside its `--source`, and a run refuses a Node
  or WASM base whose stamp lacks that record; a cut knee bisection is a
  stated known limit; the report names its method by that label alone.
- **`corpus-report --external` and `scripts/zxing-blackbox.py` print
  ZXing's own 0° thresholds as their reference** — 157, where two
  outdated values gave 153. No verdict changes.
- **Two 0.9.x gates no longer hide failures** — the cargo-deny scan of
  the binding trees the workspace excludes (Python, UniFFI, Flutter)
  turned every failure into a warning, and under cargo-deny 0.20 even the
  usage error of its retired `check --config` form, so those dependency
  graphs went unchecked while the step stayed green. It now runs the
  pinned cargo-deny 0.20.2 in its current form, and a tool or usage error
  fails the step; findings stay report-only, per tree, in the job
  summary. The weekly mutation shards ran under `continue-on-error`,
  which read shards exiting with missed or timed-out mutants as a green
  run; each shard now records cargo-mutants' exit code, and the verdict
  job of the next entry judges them.
- **The weekly mutation suite runs in 85 shards, judged against a
  committed dispositions file** — 16 shards no longer finished within the
  job's time limit; the shard count comes from measured per-mutant costs.
  The shards are dealt round-robin: slice shards put survivor-dense code
  on a few shards (the slowest of 85 took 79.2 min of an 85-min limit,
  and the last one received no mutant). The weekly verdict fails on a
  baseline failure, an unfinished shard, or a missed or timed-out mutant
  that `.cargo/mutants-dispositions.toml` does not list as equivalent, as
  a structural timeout or as test debt. It accepts a shard cargo-mutants
  gave no mutant, and lists an equivalent that `.cargo/mutants.toml` also
  excludes as excluded and documented instead of stale. The fuzzing
  bridge's operator mutants are excluded like its replaced functions
  (nine of them had reached the verdict), no mutant is generated in the
  rqrr-only stub of `Binarized::black`, which an all-features build never
  compiles, and the two wall-clock exclusions follow their conversions to
  their current lines.
- **Twenty mutation-debt entries are killed and one bench test no longer
  races its shell** — unit tests pin the score-check names, the input
  limits at their exact values, the widest bit read, the GS1
  element-string truncation and Digital Link qualifiers, the
  stream-length check and when raw RGBA flattens; two GS1 separator
  survivors are argued equivalent, while two allocation mutants remain
  resource-behavior test debt
  (`.cargo/mutants-dispositions.toml`: 33 equivalent · 9
  timeout-structural · 21 debt); and the orphaned-worker test releases
  its shell only once the worker has taken its parent.

## 0.9.0 — 2026-07-20

### Changed

- **Transparent inputs flatten before decode** (`pipeline` 1→2,
  `score_contract` 3→4) — the engine used to read the RGB *stored under*
  the transparency (alpha was dropped at the input seam), which made the
  verdict exporter-dependent: the same visual design scored 100
  (white-under-alpha exports), 74 (canvas-style black-under-alpha) or
  "no detection" (dark modules over canvas transparency) depending on
  which tool wrote the PNG. Since this release the input composites over
  a DECLARED background before luma conversion and RGB extraction —
  every stage (ladder · score · UEC · ISO) sees the flattened image, and
  the stored under-alpha RGB can never influence the report
  (exporter-invariance is pinned by test). `auto` (the default) measures
  the design on its intended placement: dark content over white, light
  content over black, with an opposite-background retry on a
  zero-detection scan (`alpha.fallback_used`) so a mis-called mean can
  never produce a false "no detection". Opaque inputs are untouched —
  their reports stay byte-identical (the `alpha` key is omitted
  entirely, not `null`). Spec: 01-report § Alpha · 07-pipeline.

### Added

- `ScanConfig.alpha_background` on every surface, per the
  `score_skip_axes` precedent — core (`AlphaBackground` +
  `from_name`), wasm (`scan_image(..., alpha_background)`), Node
  (`alphaBackground` option, typed
  `"auto" | "white" | "black" | "none" |` hex), CLI
  (`--alpha-background`), Python (`alpha_background=` kwarg, stub
  updated), UniFFI/Kotlin/Swift (`alpha_background` arg with a typed
  `UnknownAlphaBackground` error). `#rrggbb` forces the host's real
  placement surface — the truest verdict when the embedder knows where
  the code will sit; `none` restores the drop-the-channel behavior as
  an escape hatch. Unknown values fail loud on every surface. (The
  Flutter facade parses the new block; its option arg lands with the
  facade's next options pass — it exposes neither budget nor skips
  today.)
- **The placement envelope** (`alpha.envelope`, Full profile) — the
  transparent-design question is not "does it scan" but "over which
  backgrounds does it keep scanning": five fixed neutral rungs
  (luma 0 · 64 · 128 · 192 · 255) plus one bisection probe per verdict
  boundary, each a quick decode in the primary symbol's own decode
  class. The report carries the probes (every endpoint a TESTED
  background, never interpolation), the contiguous `safe_luma` bands,
  and a `placement` verdict (`any` · `light_only` · `dark_only` ·
  `mixed` · `none`). Informational by contract: it never moves
  `score.value`. Skippable through the standard seam
  (`score_skip_checks: ["alpha_envelope"]` — `ScoreCheck` gains the
  variant on every surface).
- `Hint::AlphaBackgroundDependent { placement }` — fires when the
  envelope is narrower than `any`: pin a background layer in the
  artwork, or constrain placement to the safe bands. The generator/UI
  loop's alpha feedback.
- `report.alpha` block: `coverage` · `content_luma` · `mode` ·
  `background` (`"white"` / `"black"` / `"#rrggbb"`) · `fallback_used`
  · `envelope`. Schema, TS types, Dart mirror and the type-parity gate
  updated in lockstep; `qrscan --pretty` renders the flatten verdict
  and the envelope strip.
- `alpha_palette` on every option surface (`alphaPalette` /
  `--alpha-palette`) — the host's theme/brand colors probed by the
  envelope inside the SAME scan: per-color verdicts land in
  `alpha.envelope.palette` (request order, each at its BT.601 luma),
  instead of one full scan per candidate background. Palette colors
  never distort the neutral probes/bands/placement. Unknown colors fail
  loud (`white` · `black` · `#rrggbb` only — the flatten keywords are
  modes, not colors).
- `Hint::AddBackgroundPlate { color }` — the canonical REMEDY riding
  with the `alpha_background_dependent` diagnosis: add an opaque plate
  (rounded rectangle + quiet-zone margin) behind the symbol; `color`
  (`white` for dark content, `black` for light) maximizes contrast.
  Maps 1:1 to an editor's one-click fix.

- `score.weights_run` — the honesty integer: Σ contract weights of the
  axes that ran (100 = the full six-axis contract). A partial score now
  SAYS how much contract stands behind it; pre-0.9 reports parse
  leniently (default 0). `qrscan --pretty` renders "· 70% of contract"
  when partial.
- `score_preset` on every option surface (`scorePreset` /
  `--score-preset`): the two canonical postures by NAME — `design`
  (generated previews: skips perspective+rotation, keeps lighting) ·
  `capture` (all six). Sugar over `score_skip_axes`, mutually exclusive
  with an explicit list (rejects loudly on every surface) — N host
  integrations can no longer drift apart on hand-built lists.
- `axes[].refined_failed_at` — the knee, bisected once at Full depth:
  the tightest TESTED failing intensity ("blur 2.25", "435px", "63%").
  One extra probe per kneed ramp; the composite never reads it; absent
  when no refinement ran. The generate→scan→regenerate loop sees
  sub-cell progress instead of 2-4 point cliffs.

## 0.8.1 — 2026-07-10

### Fixed

- **The npm native package ships its loader** — `native.js`/`native.d.ts`
  are napi-generated and were gitignored; the publish job checks out fresh
  and never regenerates them, and npm silently drops missing `files`
  entries, so every fresh `npm i @supernovae-st/qrcode-ai-scanner` since
  0.5.0 failed at require time (`Cannot find module './native.js'`) — the
  per-platform binaries were fine, the 300-byte loader was the hole. Caught
  by the first true fresh-consumer smoke. The generated pair is now
  committed (stable: it derives from binaryName+targets, not code) and
  `npm pack` proves the tarball. The wasm package was never affected.

## 0.8.0 — 2026-07-10

### Changed

- **A perfect render now reaches 100** — the glare stress cell moves onto
  the DATA region (symbol centre). Its old placement (0.3w, 0.3h) saturated
  the top-left finder: a structural kill no design survives, silently
  capping every pristine render at 4/5 lighting (the universal 95/97
  ceiling — the axis measured the instrument, not the symbol; same class as
  the 0.6.0 rotation-cropping fix). Centred, the error-correction budget
  decides: absorbable on healthy symbols, lethal where a finder sits or the
  margin is thin. Pinned by real product fixtures: the builder's default
  render scores exactly 100; a pale styled template keeps real, explained
  losses.

### Added

- `AxisScore.failed_at` (wire, all surfaces) — the label of the first
  failed stress cell ("blur 2.5", "glare", "128px"…), `null` when every
  cell passed. A lost point always names its cell; panels render the
  reason, not just the count. Schema + TS + Dart types updated in lockstep
  (type-parity gate green). `AxisScore` loses `Copy` in the Rust API
  (String field) — the 0.x-breaking bump, per the 0.7.0 `ScanConfig`
  precedent.

## 0.7.2 — 2026-07-10

### Added

- `ScanConfig.score_skip_checks` on every surface — the section-level
  sibling of `score_skip_axes`, same seam, same posture: Node
  (`scoreSkipChecks` option, typed `ScoreCheck = "uec" | "iso15415"`),
  wasm (`score_skip_checks` positional arg on `scan_image`), CLI
  (`--score-skip-checks uec,iso15415`), Python (`score_skip_checks=`
  kwarg on `scan`/`scan_frame`, stub updated), UniFFI/Kotlin/Swift
  (`score_skip_checks` arg with a typed `UnknownScoreCheck` error). A
  skipped section is never computed (no UEC bitstream replay · no ISO
  parameter sweep), the wire carries `null`, and the UEC-driven hints
  (`low_correction_margin`, the thin-margin priority of
  `raise_error_correction`) structurally cannot fire. The composite
  `score.value` is axis-based and does not move — surface truth, never
  score surgery (spec/04 § skipping checks). Canonical host: the builder
  panel displays neither the margin nor the ISO parameters — it skips
  both and the report stops carrying what the product never shows.
  Unknown names fail loud on every surface. Parity pinned per surface:
  core unit (sections null · hints silent · value byte-identical ·
  UEC-skip nulls the ISO `unused_error_correction` parameter), uniffi
  unit, CLI e2e, node test.mjs, pytest.

## 0.7.1 — 2026-07-08

### Added

- `score_skip_axes` reaches every binding surface — same name, same
  semantics, per the `budget_ms` precedent: Node (`scoreSkipAxes` option
  on `scan`/`scanSync`, typed), CLI (`--score-skip-axes
  perspective,rotation`), Python (`score_skip_axes=` kwarg on
  `scan`/`scan_frame`, stub updated), UniFFI/Kotlin/Swift
  (`score_skip_axes` arg with a typed `UnknownStressAxis` error). v0.7.0
  had shipped it core + wasm only. Everywhere: unknown axis names fail
  loud (CLI exit 2, ValueError, typed FFI error) — a typo silently
  scoring all six axes would be the worst kind of drift. Parity pinned
  per surface: uniffi unit tests, CLI e2e, node test.mjs, pytest.

## 0.7.0 — 2026-07-08

### Added

- `ScanConfig.score_skip_axes` (+ wasm `scan_image(...,
  score_skip_axes)`) — integration config excluding stress axes from
  scoring. Skipped axes never run (their cells are never built — the
  builder's verify loop drops the 10 perspective/rotation cells), the
  composite renormalizes over the weights of the axes that ran, the report
  self-describes (`score.axes` carries only what ran), and axis-derived
  hints from skipped axes structurally cannot fire. Skipping all six yields
  no score at all (an axis-less value would be fiction). The canonical
  case: a generated preview has no capture geometry — builders skip
  `perspective` + `rotation`; photo-input surfaces keep the full six.
  `StressAxis::from_name` joins the string-config seam. Rust API note:
  `ScanConfig`/`ScanProfile` are `Clone`, no longer `Copy` (the skip list
  is a collection); both were already `#[non_exhaustive]`.

## 0.6.0 — 2026-07-08

### Added

- CLI `--budget-ms` — override the profile's wall-clock budget (0 =
  unbounded), same semantics as every other binding surface. The CLI was the
  last surface without the knob.
- QD-2 settled by measurement: `cargo xtask rescue-stress` (2304
  deterministic occlusion scans, no RNG, byte-identical reruns) shows the S5
  erasure rescue is refusal-safe — 82/82 rescue decodes correct, 77% refusal
  rate, zero miscorrections. The harness runs weekly in deep-checks with a
  hard zero-rescue-wrong gate. (`QRS_RESCUE_CELL=<substring>` filters the
  grid to a single cell — the repro tool that pinned the rxing OOM wrap.)
  Separately measured: the base rxing engine
  wrong-decodes ~1% at format-info-adjacent occlusion and carries no
  bitstream, so `low_correction_margin` structurally cannot flag that class
  (tracked as its own decision).

### Fixed

- **The rotation stress axis measured frame cropping, not rotation
  tolerance**: `warp::rotate` spun the image within its own canvas, so a
  full-frame symbol's corners — finder patterns included — left the frame
  from the very first 10° ramp step (a v10's corner radius is ≈0.62·w
  against the 0.5·w half-frame). A flawless symbol read `rotation 1/5`
  and its score carried a phantom −8 penalty for a rotation any phone
  handles; engines are rotation-invariant on clean symbols, so every one
  of those deaths was a probe artifact. The canvas now grows to the
  rotated bounding box (pixel-centre exact; f64 trig with a snap-epsilon
  so cardinal angles stay pure shape swaps), and out-of-source lookups
  paint true white background instead of clamp-streaking the source
  edges — the same fix makes the perspective cells' out-of-trapezoid
  corners honest. Pinned by a red→green test: a clean v10 must survive
  the full rotation ramp 5/5. Score VALUES rise for full-frame symbols
  (the old readings under-reported margin); the contract is unchanged —
  same axes, weights, ramps, caps, bands (`score_contract` stays 3, the
  UPC-E wire-value-bugfix precedent).
- **A crafted image can no longer OOM the host through rxing**: rxing 0.9.1's
  RSS-14 (1D) reader underflows a subtraction on a real occlusion cell, and
  the release-mode wrap drove a Vec that doubled itself toward a 14 GiB
  request — the root cause of the silent weekly-CI runner deaths, and an
  adversarial-image DoS candidate on the multi-format path. A
  `[profile.release.package.rxing]` `overflow-checks = true` override turns
  the wrap into the caught-and-counted panic the engine wrapper already
  records (`report.trace.engine_panics`). Proof: the pathological cell
  completes with zero ≥1 GiB allocations and the 2304-cell QD-2 grid stays
  byte-identical (rescue 82/82, wrong 0).
- `cargo add qrcode-ai-scanner` no longer serves a stale crate: crates.io was
  the forgotten fifth registry — nothing ever published to it and nothing
  gated the drift, so the README's first install surface silently served
  0.3.0 through two releases. Both 0.5.0 crates are live, and
  `crates-publish.yml` owns every future tag (existence-probe gated: re-runs
  resume instead of failing on the already-published half).
- JitPack (Kotlin/Android) v0.5.0 build died exit-127: `/opt` is not writable
  on the JitPack image and the quiet `unzip` swallowed the gradle-provisioning
  failure. Gradle now unpacks into `$HOME` with loud failure at every step,
  provisions its own Android cmdline-tools (the image ships none), and a
  native-count gate fails any AAR built without its native libraries instead
  of shipping a lying artifact. First working JitPack build lands with the
  next tag.

### Testing / CI

- cargo-deny findings in the flutter binding tree cleared: stale-lock updates
  (backtrace → 0.3.76 drops `adler` entirely, futures → 0.3.32 un-yanks) and a
  `[[licenses.clarify]]` pinning allo-isolate's real Apache-2.0 (repo LICENSE;
  metadata fix merged upstream, unreleased).
- Shard-0 harvest closed: builder limits-threading pinned (a builder that
  discards its config now fails QRS-002/003 assertions), engine panic tally
  consolidated into one `run_engine()` helper and pinned deterministically.
  cargo-mutants now runs under nextest (`test_tool` policy) so the wall-clock
  test group serialization applies to mutants baselines too.
- The full-crate mutation campaign closed: all 127 weekly-run survivors are
  now killed or individually proven equivalent — the decode ladder
  (merge/absorb identity, rescue candidate collection, stage gating), the
  warp stress synthesizers (tilt/rotate/shadow/glare geometry, hand-computed
  pixel pins), the rescue bitstream parser + the ISO Annex B protection
  table (pinned against an independent enumeration, never the code's own
  formula), and a nine-file sweep (charset, engine adapters, GF(256) log
  table, sampler, payload gates, report predicates, ISO parameters, axis
  folds, Berlekamp-Massey fold bounds — the last settled by a
  125,536-syndrome differential census). 20 exclusions are pinned in
  `.cargo/mutants.toml`, each with its argument inline — 18 argued
  equivalent, plus the wall-clock-shrink pair argued untestable (a
  machine-speed lower bound is the assertion the determinism doctrine
  forbids). The weekly deep-checks missed count is a true zero baseline,
  enforced across 16 step-timed shards.
- pub.dev publish exchanges OIDC before the Flutter toolchain lands
  (dart-lang/setup-dart pinned first — the v0.5.0 job hung 2 h on
  interactive auth) and is capped at 15 min. The FIRST publish stays a
  manual operator act by pub.dev design: automated publishing arms on an
  existing package.
- The weekly mutants runner deaths are closed as a class: disk exhaustion
  refuted by its own telemetry, the rxing 14 GiB wrap pinned (see Fixed),
  and the residual hole — two parallel test processes, each under the old
  12 GB per-process virtual cap, can together write past a 16 GB box —
  closed by bounding the aggregate instead: 6 GB ulimit ×
  `NEXTEST_TEST_THREADS=2` across 16 step-timed shards (run 28879086942 is
  the evidence trail).
- RUSTSEC-2026-0204 (crossbeam-epoch 0.9.18: invalid pointer dereference in
  the `fmt::Pointer` impl, reached here via rayon/criterion) cleared across
  all five lockfiles — workspace, fuzz, py, uniffi, flutter/rust — by
  updating to 0.9.20 the day the advisory published.
- `cargo xtask rotation-sweep` — decode-under-rotation truth on the zxing
  blackbox corpus, two tables: cardinal 0°/90°/180°/270° via exact
  index-permutation rotations (lossless by construction: a rotated column
  sitting below its 0° sibling is an engine orientation gap, never image
  damage), and arbitrary 15°/30°/45° via bilinear rotation into the grown
  canvas (interpolated — a trend line, never a gate). The external gate,
  the manifest pins and the README headline all measure at 0° only; this
  closes that blind spot as a non-gating dashboard. First cardinal table:
  170/171/170/171 of 179 — flat; the engines have no cardinal orientation
  gap on real photos.
- CLI end-to-end wire-contract tests: the shipped binary's real JSON output
  now validates against `spec/scan-report.schema.json` (jsonschema dev-dep)
  across eight decode branches — direct, upscale, EXIF-rotated, boost-rung
  artistic, morph-rung webp, retail GTIN, FNC1 element string, micro-QR —
  plus the NOT-FOUND report (empty detections is a wire shape too, exactly
  where absent-vs-null serde drift hides). The type-parity gate holds the
  TYPE surfaces identical; this is the first gate on a real binary's real
  OUTPUT, the layer where serde attributes live and where the Dart
  int/double truncation class actually bit. Cross-process determinism is
  pinned the same way: two binary runs must agree byte-for-byte modulo the
  documented wall-clock fields.
- The three stock-budget artistic integration tests now reserve every
  nextest scheduler slot (`threads-required = "num-cpus"`): the wall-clock
  group only serialized them against each other while the other ~300 tests
  starved their 4 s budget from the sibling cores — two different victims
  across three same-day runs, ~4.2–5.2 s under load vs ~1.3 s solo. Proven
  by three consecutive full-suite green runs.

## 0.5.0 — 2026-07-05

Correctness + release-trust hardening (night sweep 2026-07-05). Wire schema
unchanged (score contract v3); two wire VALUES corrected as bugfixes. First
mobile release: pub.dev + SwiftPM xcframework + JitPack all fire on this tag.

### Added

- DoS-hardening + latency knobs across the mobile/server bindings: UniFFI
  (Kotlin/Swift) `scan` / `scan_frame` gain `max_dimension` / `max_pixels`
  input caps and a `budget_ms` wall-clock override; Python gains `budget_ms`
  (its input caps landed earlier this cycle). Same names, same semantics as
  Node/WASM (`0` = unbounded — spec/02). All arguments default, so existing
  call-sites are untouched.

### Fixed

- **UPC-E `gtin`/`conformant` were wrong**: the check digit was computed over
  the compressed 8-digit form and the GTIN-14 padded from it. Now expands
  UPC-E → UPC-A first (GS1 rule), then check-digits and pads from the
  expansion.
- GS1 evidence sniffing no longer counts the *stripped leading* GS of a
  transmission artifact as element-string evidence.
- Flutter mirror: `UecReport.margin` and `StructuralReport.finderIntegrity`
  are `double` now — the previous `int` truncation read every real margin
  (0.85, 0.62…) as 0. Lands before the first pub.dev publish.

### Testing / CI

- Rescue path fuzzed at last: `fuzz_scan_full` (reaches S4 deep + S5 rescue)
  and `fuzz_rescue_bitstream` (adversarial bitstream → errors-and-erasures
  correction via a `cfg(fuzzing)` bridge). Weekly fuzz job repaired (missing
  gitignored corpus dir) and now runs all four targets.
- Corpus gains `expect = "fail"` frontier entries: 6 vendored blind-spot
  fixtures (multi-symbol collages · extreme 3D perspective · busy scenes);
  an expected-fail that starts passing fails the run loudly — capability
  gains are detected, never silent.
- Golden-value pins for `otsu_threshold` / morphology / `downscale_to`
  (the surviving-mutant cluster) + direct rqrr/rxing adapter tests + the
  UEC 0.25/0.24 grade edge.
- Mutant-harvest sweep to zero on the hot math: Berlekamp-Massey locator
  degree pinned exact on injected errors (0–3 plus a 90-pattern sweep across
  `npar` 4..=20), `windowed_extremum` clamp/identity edges, Otsu's
  negative-variance init and argmax weighting, `has_color` source-kind flag,
  and `finder_score`'s region-mean threshold. Second pass killed the
  quiet-zone / strided-window / zigzag-bounds survivors; the 13 remaining
  are individually proven equivalent and pinned in `.cargo/mutants.toml` —
  the weekly missed count is a zero-baseline signal now.
- Internal: the symbology substrate (GF(256) tables, version DB, zigzag
  walk, block deinterleave, grid sampler) moved out of `score::` into a
  dedicated `matrix/` module — the rescue path no longer imports scoring
  code. No API or behavior change (same test count green, wire identical).
- Threaded determinism pinned: one shared `Scanner` scanned from 4 OS
  threads under contention produces byte-identical reports vs a sequential
  baseline (wall-clock trace fields zeroed — the one documented
  nondeterminism). The three stock-budget artistic integration tests now run
  in a serialized nextest group, so a loaded machine no longer flakes them.
- External corpora pinned without vendoring: `corpus-external.tsv` commits
  sha256 + measured decode status for all 522 files (zxing blackbox 170/179
  @ 0°, gallery 17/27); `corpus-report --external` re-hashes + re-scans
  budget-free and exits red on regression AND capability gained. CI gains
  `pipefail` — a red exit piped through `tee` used to be swallowed.
- Type-parity gate v2: 8 enums · 15 contract structs · payload kinds ·
  hint tags, held identical across Rust ↔ TypeScript ↔ JSON-Schema ↔ Dart
  (the Dart mirror was previously ungated).
- Release trust: the version gate now covers the node package.json + flutter
  pubspec + tag==workspace (a forgotten bump used to become a silent
  non-release); the published wasm crate is now cargo-checked on every PR;
  cargo-deny enforces bans+sources on the workspace and scans the three
  excluded binding lockfiles (report-only).
- New MSRV CI job — whose first run proved the declared 1.87 floor had
  never compiled (let-chains stabilized in 1.88). **MSRV is now honestly
  1.88** across all manifests + the JitPack pin. Cargo.lock is committed
  (the workspace ships binaries and claims determinism; a floating dep
  graph contradicted both) and the workspace uses resolver 3, so re-locks
  are MSRV-aware by construction.

### Docs

- Prose truth-sync with the implementation: the erasure-rescue re-check
  rejects *inconsistent* corrections (a codeword-valued miscorrection is
  the UEC margin-0 class, flagged downstream); stress-cell probe set
  documented as direct + otsu + the baseline's deep rung (`CellProbe`);
  quiet-zone probe documented as the 2-module ring it is; the lighting
  set's no-knee-exit semantics clarified everywhere.

## 0.4.0

New binding surfaces + cross-binding consistency. The core decoding/scoring
contract is unchanged from 0.3.0 (same `ScanReport`, score contract v3).

### Bindings

- **Kotlin/Android + Swift/iOS** (UniFFI → JitPack / SwiftPM) — the same
  `ScanReport` as a JSON string. Mobile CI builds the AAR + xcframework.
- **Flutter/Dart** (flutter_rust_bridge → pub.dev) — typed `ScanReport` facade
  (sealed `Payload`/`Hint`, ISO 15415 / UEC cards), tolerant of unknown values.
- **Consistency:** every binding (py · node · wasm · uniffi · flutter) now
  surfaces the `[QRS-xxx]` wire code in errors (py + uniffi previously dropped it).
- Python: optional `max_dimension` / `max_pixels` caps on `scan` / `scan_frame`.

### Core

- UEC worst-block now tracks the lowest-margin block (not the most-errors block);
  all-clean symbols report a real capacity. Morph filter rewritten to an
  output-identical monotonic-deque pass.
- Dual-licensed: AGPL-3.0-or-later OR commercial (see `LICENSING.md`).

## 0.3.0 — 2026-06-12

Full rebuild ("Diamond-grade"): deterministic architecture, scoring contract
v3, GS1 awareness, ISO-informed grading, hardened bindings. Supersedes the
0.2.x exploration line.

### Decoding

- Deterministic decode ladder (S1 pyramid → S2 direct → S3 enhance → S4 deep
  → S5 rescue) replaces the v0.2 RNG brute force — same input, same result,
  always.
- **Every mainstream symbology** (19): the QR family (QR · Micro QR · rMQR)
  plus Data Matrix, Aztec, PDF417, MaxiCode, EAN-13/8, UPC-A/E,
  Code 128/39/93, Codabar, ITF, GS1 DataBar (+Expanded), Telepen. Every
  detection carries a required `symbology`; merge identity is
  (symbology, text); only the QR family carries geometry/UEC/ISO/rescue.
- **S5 erasure rescue** (Forney 1965 errors-and-erasures RS): grids the
  engines read but could not decode are re-decoded with low-confidence
  codewords marked as half-price erasures (`e + 2t ≤ d − p`). Measured:
  center-logo occlusion tolerance 20% → 30% radius on v5-H.
- Dual engines: rxing (ZXing lineage, robustness) + rqrr (quirc lineage —
  geometry, format metadata, raw bitstream). Cross-engine merge keyed by
  resolved text (kanji-safe), bitstream + format metadata adopted as a unit.
- 15 deep rungs: 12 empirical contrast boosts + 3 morphological closes — the
  blob/dot pixel template class no threshold/contrast transform recovers.
- Charset resolution: UTF-8 → isolated-byte Latin-1 short-circuit →
  Shift-JIS → windows-1252 (fixes "Québec" → "Qu饕ec" garbling; kanji runs
  keep the SJIS reading).
- Photometric polarity threaded end-to-end: light-on-dark symbols carry
  `meta.inverted` (measured) and their structural/ISO checks sample the
  correct polarity.
- Anti-DoS: dimension/pixel/engine-side caps, whole-scan wall-clock budget,
  decompression-bomb guard, 16-detection cap, engine panic isolation.

### Scoring (contract v3)

- Six survival-ramp stress axes (resolution · blur · contrast · perspective ·
  rotation · lighting) with structural caps (finder integrity, quiet zone).
- Synthetic UEC: ISO 15415 Unused Error Correction from the engine's own
  sampled bitstream via RS syndromes + Berlekamp-Massey — exact corrected-
  error counts, ISO grade bands. Flags real Reed-Solomon miscorrections
  (`low_correction_margin` hint at margin 0).
- ISO/IEC 15415-informed grade card (`score.iso15415`): Symbol Contrast,
  Modulation, Axial Nonuniformity, Fixed Pattern Damage, UEC — each
  `{value, grade}`, overall = lowest (the ISO rule). Parameters needing
  verifier hardware are reported absent, never faked.
- Machine-actionable hints: `raise_error_correction` · `increase_contrast` ·
  `enlarge_modules` · `fix_finder_pattern` · `restore_quiet_zone` ·
  `reduce_art_texture` · `low_correction_margin`.

### Payloads

- Typed classification: url · wifi · email · sms · tel · geo · me_card ·
  crypto (BIP-21/ERC-681) · v_card · v_event · text.
- GS1: FNC1-first symbols (`]Q3`/`]Q4`) parse as `gs1` element strings
  (GenSpecs subset: predefined lengths, check digits, CSET 82, dates) and
  GS1 Digital Link URIs (Syntax 1.6, Sunrise-2027 retail form) as
  `gs1_digital_link` — both with a `conformant` verdict and per-criterion
  `issues`. GS1 syntax in a plain QR (missing FNC1) is sniffed and flagged.

### Bindings & tooling

- Node (`@supernovae-st/qrcode-ai-scanner`): napi 3 AsyncTask on the libuv
  pool, AbortSignal, `maxDimension`/`maxPixels`/`budgetMs` options, full
  TypeScript types.
- Browser (`@supernovae-st/qrcode-ai-scanner-wasm`): `scan_image` +
  `scan_frame`, SIMD128, ~797 KB gz (all symbologies), typed `ScanReport` return, `budget_ms`
  override for UI-thread bounds.
- One canonical TS contract (`report-types.d.ts`) shared by both packages.
- CLI `qrscan`: JSON by default, `--pretty` (terminal-injection-sanitized),
  `--score-only`, exit codes 0/1/2.

### Spec & docs

- `spec/`: the normative contract (report wire format, profiles, QRS error
  catalog, score v3, payloads, hints, pipeline) + a JSON Schema and golden
  examples produced by the real binary — all CI-validated against the serde
  types (`tests/spec_golden.rs`) and cross-surface type parity
  (`scripts/check-type-parity.py`).
- `docs/`: Mintlify documentation site (quickstart, concepts, per-surface
  API reference, integration guides for the qrcode-ai.com editor and for
  agents).

### Measured accuracy (reproduce: `scripts/zxing-blackbox.py` · `scripts/batch-scan.py`)

- zxing blackbox qrcode-1…6: 170/179 exact-text match @ 0°.
- qrcode-ai.com production templates: 15/15 decoded.

## 0.2.2 — 2026-06-10

Last release of the exploration line (sync napi binding, RNG-based retry
scanner). Superseded by 0.3.0.
