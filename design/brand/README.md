# Offscroll brand kit

Open `index.html` for the guide: logo, colour, type, voice, store text and every picture.

| Folder | Content |
| --- | --- |
| `logo/` | SVG and PNG, stacked, horizontal and mark, on paper, on ink, black and white. `-small` is the cut for small sizes |
| `fonts/` | Offscroll Brush (ours) and Alegreya Sans (Open Font License) |
| `key-art/`, `steam/`, `social/`, `video/` | Finished pictures, named with their size in pixels. Not in git: build them first, the guide shows them |
| `src/` | Sources |

Everything is generated, so edit the sources and rebuild:

```
node src/build.mjs                 # everything
node src/build.mjs logos           # logo files
node src/build.mjs art=steam       # only pictures whose path contains "steam"
```

It needs `rsvg-convert`, `magick`, `potrace` and `chromium`. The font step (`font`) also needs a Python with `fonttools`: `PYTHON=/path/to/venv/bin/python node src/build.mjs font`.

The fighters are drawn by the prototype in `../living-ink/`, so its changes show up here at the next build.
