"""Copy the actual legacy authored art to the native runtime resource set."""
from pathlib import Path
from urllib.parse import unquote
import re
root=Path(__file__).resolve().parents[2]
html=(root/'web/f.html').read_text()
css=(root/'web/f-style.css').read_text()
out=root/'runtime/assets/track'
out.mkdir(exist_ok=True)
for cls,name in [('civic-dash-skin','dash'),('civic-rim','rim')]:
    svg=re.search(r'<svg class="'+cls+r'"[^>]*>.*?</svg>',html,re.S).group(0)
    svg=svg.replace('<svg ','<svg xmlns="http://www.w3.org/2000/svg" ',1)
    (out/(name+'.svg')).write_text(svg)
svg=re.search(r'<svg id="tree-island"[^>]*>.*?</svg>',html,re.S).group(0).replace('<svg ','<svg xmlns="http://www.w3.org/2000/svg" ',1)
(out/'island.svg').write_text(svg)
scenery=re.search(r'\[data-screen=race\] \.track-parallax \{.*?\}',css,re.S).group()
for name,encoded in zip(['stands','horizon'],re.findall(r'url\("data:image/svg\+xml,([^"]+)"\)',scenery)):
    # M15 stands.svg is independently authored; never overwrite it with the historical strip.
    if name != 'stands':
        (out/(name+'.svg')).write_text(unquote(encoded))
for name,id in [('stone','stone'),('road','road')]:
    for encoded in re.findall(r'url\("data:image/svg\+xml,([^"]+)"\)',css):
        svg=unquote(encoded)
        if f"id='{id}'" in svg and (name=='road' and "width='480'" in svg or name=='stone'):
            (out/(name+'.svg')).write_text(svg);break

