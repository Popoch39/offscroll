"""Builds OffscrollBrush.otf from the JSON of font-data.mjs. Needs fonttools."""
import json, re, sys
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen

data = json.load(open(sys.argv[1]))
glyphs, scale, side = data["glyphs"], data["scale"], data["side"]


def outline(glyph):
    pen = T2CharStringPen(glyph["width"], None)
    left, x, y, start, is_open = glyph["left"], 0, 0, (0, 0), False
    place = lambda px, py: (round((px - left) * scale + side), round((1000 - py) * scale))
    for command, body in re.findall(r"([a-zA-Z])([^a-zA-Z]*)", glyph["path"]):
        numbers = [float(n) for n in body.split()]
        if command in "Zz":
            pen.closePath()
            (x, y), is_open = start, False
            continue
        size = 6 if command in "Cc" else 2
        for i in range(0, len(numbers), size):
            points = []
            for j in range(0, size, 2):
                px, py = numbers[i + j], numbers[i + j + 1]
                points.append((px + x, py + y) if command.islower() else (px, py))
            x, y = points[-1]
            if command in "Mm" and i == 0:
                if is_open:
                    pen.closePath()
                pen.moveTo(place(x, y))
                start, is_open = (x, y), True
            elif size == 6:
                pen.curveTo(*(place(*p) for p in points))
            else:
                pen.lineTo(place(x, y))
    if is_open:
        pen.closePath()
    return pen.getCharString()


empty = T2CharStringPen(230, None).getCharString()
strings = {".notdef": empty, "space": empty, **{n: outline(g) for n, g in glyphs.items()}}
widths = {".notdef": (230, 0), "space": (230, 0), **{n: (g["width"], side) for n, g in glyphs.items()}}
cmap = {32: "space", 160: "space", 0x2019: "quotesingle", 0x2013: "hyphen", 0x2014: "hyphen"}
for name, glyph in glyphs.items():
    if glyph["code"]:
        cmap[glyph["code"]] = name
        lower = chr(glyph["code"]).lower()
        if len(lower) == 1:
            cmap[ord(lower)] = name

builder = FontBuilder(1000, isTTF=False)
builder.setupGlyphOrder(list(strings))
builder.setupCharacterMap(cmap)
builder.setupCFF("OffscrollBrush-Regular", {"FullName": "Offscroll Brush"}, strings, {})
builder.setupHorizontalMetrics(widths)
builder.setupHorizontalHeader(ascent=940, descent=-190)
builder.setupNameTable({"familyName": "Offscroll Brush", "styleName": "Regular", "uniqueFontIdentifier": "OffscrollBrush-1.0", "fullName": "Offscroll Brush", "psName": "OffscrollBrush-Regular", "version": "Version 1.0"})
builder.setupOS2(sTypoAscender=940, sTypoDescender=-190, sTypoLineGap=0, usWinAscent=940, usWinDescent=190, sCapHeight=700, sxHeight=700, usWeightClass=800, achVendID="OFSC")
builder.setupPost()

caps = [n for n in glyphs if re.fullmatch("[A-Z]", n)]
# Alternates and accented letters are spaced like their base letter.
forms = lambda base: [n for n in glyphs if n == base or (base in caps and re.fullmatch(base + r"(\.alt|grave|acute|circumflex|dieresis|cedilla)", n))]
rules = "\n".join(f"  pos [{' '.join(forms(a))}] [{' '.join(forms(b))}] {k};" for a, b, k in data["kern"])
# The second of two neighbouring capitals uses the alternate, so doubled letters never look stamped.
addOpenTypeFeaturesFromString(builder.font, f"""
languagesystem DFLT dflt;
languagesystem latn dflt;
@caps = [{" ".join(caps)}];
@alts = [{" ".join(c + ".alt" for c in caps)}];
lookup swap {{ sub @caps by @alts; }} swap;
feature calt {{ sub @caps @caps' lookup swap; }} calt;
lookup pairs useExtension {{
{rules}
}} pairs;
feature kern {{
  lookup pairs;
}} kern;
""")
builder.save(sys.argv[2] + ".otf")
builder.font.flavor = "woff"
builder.font.save(sys.argv[2] + ".woff")
