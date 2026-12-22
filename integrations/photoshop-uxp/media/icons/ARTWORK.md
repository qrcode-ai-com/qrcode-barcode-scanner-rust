# QR Code AI palm artwork

The Marketplace uses the white mark on the same gradient as the Chrome and Edge 0.1.5 icons. Keep the approved PNG exports unchanged, including the transparent corners. Run `npm run listing -- --icons-only` to copy them independently of the screenshot previews.

The panel header displays the same 96 px gradient PNG at 40 logical pixels. The build copies it directly to `icons/palm.png`.

Photoshop menu icons use the alpha channel of the official monochrome `mark.svg`. The two masks below leave two logical pixels of padding on each side. The build tints them light gray on dark themes and dark gray on light themes. Keeping the masks here makes the normal build independent of SVG renderers.

To regenerate the masks after a mark change, run these commands from this directory. The checked-in files use librsvg 2.62.3.

```sh
rsvg-convert -w 19 -h 19 --left 2 --top 2 --page-width 23 --page-height 23 mark.svg -o mask-23.png
rsvg-convert -w 38 -h 38 --left 4 --top 4 --page-width 46 --page-height 46 mark.svg -o mask-46.png
```
