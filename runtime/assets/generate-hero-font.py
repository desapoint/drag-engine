"""Rebuild the embedded title-only wide display face from the OFL source.
Requires fonttools, never used at game runtime. Same named asset on Web/native.
Derived family is intentionally named Drag Hero, not Barlow.
"""
from pathlib import Path
from fontTools.ttLib import TTFont
from fontTools.subset import Options, Subsetter
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
base = Path(__file__).parent
font = TTFont(base / 'title.ttf')
options = Options()
options.hinting = False
options.layout_features = []
subsetter = Subsetter(options=options)
subsetter.populate(text='DRAGENGINE NOUVELLE SAUVEGARDES')
subsetter.subset(font)
glyphset = font.getGlyphSet()
factor = 1.18
new = {}
for name in font.getGlyphOrder():
    record = DecomposingRecordingPen(glyphset)
    glyphset[name].draw(record)
    pen = TTGlyphPen(None)
    record.replay(TransformPen(pen,(factor,0,0,1,0,0)))
    new[name] = pen.glyph()
for name,glyph in new.items():
    font['glyf'][name] = glyph
    width,bearing = font['hmtx'].metrics[name]
    font['hmtx'].metrics[name] = (round(width*factor),round(bearing*factor))
font['hhea'].advanceWidthMax = max(v[0] for v in font['hmtx'].metrics.values())
font['OS/2'].xAvgCharWidth = round(font['OS/2'].xAvgCharWidth*factor)
for rec in font['name'].names:
    if rec.nameID in (1,4,6,16):
        rec.string = {1:'Drag Hero',4:'Drag Hero Wide Italic',6:'DragHero-WideItalic',16:'Drag Hero'}[rec.nameID].encode(rec.getEncoding())
    elif rec.nameID in (2,17):
        rec.string = 'Wide Italic'.encode(rec.getEncoding())
font.save(base / 'hero.ttf')
