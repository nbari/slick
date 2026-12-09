"""Build the optional SSHPod TrueType font with FontTools."""

from pathlib import Path
from xml.etree import ElementTree

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.svgLib.path import parse_path


def main():
    directory = Path(__file__).resolve().parent
    source = ElementTree.parse(directory / "sshpod-hexagon.svg").getroot()
    pen = TTGlyphPen(None)
    # Fit one Monoid cell and align to the visible center of the prompt text.
    outline = TransformPen(pen, (6.25, 0, 0, -6.25, -66, 741))
    for path in source.findall("{http://www.w3.org/2000/svg}path"):
        parse_path(path.attrib["d"], outline)

    glyph_name = "sshpod.hexagon"
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder([".notdef", glyph_name])
    font.setupCharacterMap({0xF8000: glyph_name})
    font.setupGlyf({".notdef": TTGlyphPen(None).glyph(), glyph_name: pen.glyph()})
    font.setupHorizontalMetrics({".notdef": (667, 0), glyph_name: (667, 9)})
    font.setupHorizontalHeader(ascent=800, descent=-200)
    font.setupNameTable({
        "familyName": "SSHPod Icons",
        "styleName": "Regular",
        "fullName": "SSHPod Icons Regular",
        "psName": "SSHPodIcons-Regular",
        "uniqueFontIdentifier": "SSHPod Icons Regular 1.3",
        "version": "Version 1.3",
        "copyright": "Copyright (c) 2026, sshpod",
    })
    font.setupOS2(
        sTypoAscender=800, sTypoDescender=-200, usWinAscent=800, usWinDescent=200
    )
    font.setupPost(isFixedPitch=1)
    # Use a fixed timestamp so repeated builds generate the same font.
    font.setupHead(created=3881520000, modified=3881520000, fontRevision=1.3)
    font.font.recalcTimestamp = False
    font.save(directory / "SSHPodIcons.ttf")


if __name__ == "__main__":
    main()
