"""Check native-canvas screenshots for mouse/keyboard focus parity.
Samples empty areas of both actual menu actions, never font glyphs.
"""
from pathlib import Path
from PIL import Image
import sys
p=Path(sys.argv[1])
def value(name,y):
    im=Image.open(p/(name+'.png')).convert('RGB')
    a=[im.getpixel((x,y)) for x in range(440,490,5)]
    return sum(sum(px)/3 for px in a)/len(a)
for name in ('neutral','mouse-hover','mouse-exit','key-first','key-second','key-to-mouse'):
    print(name, value(name,686),value(name,750))
a,b=value('neutral',686),value('neutral',750)
assert value('mouse-hover',686)>a+50
assert abs(value('mouse-exit',686)-a)<3
assert value('key-first',686)>a+50
assert value('key-second',750)>b+50
assert abs(value('key-second',686)-a)<3
assert abs(value('key-to-mouse',750)-b)<3
