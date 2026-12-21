"""Generate centred, discrete wheel, rotor, and caliper SVG sprite layers."""
from pathlib import Path
import sys
directory=Path(sys.argv[1])
directory.mkdir(parents=True,exist_ok=True)
def layer(name,content):
    (directory/(name+'.svg')).write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">'+content+'</svg>\n')
def wheel(name, count, face, light):
    # The area between spokes is empty rather than filled with brake pixels.
    spokes=''.join(f'<path transform="rotate({i*360/count} 64 64)" d="M58 63 L55 27 L63 19 L71 22 L70 51 L68 65 Z" fill="{face}" stroke="#262a34" stroke-width="2"/><path transform="rotate({i*360/count} 64 64)" d="M63 24 L62 51" stroke="{light}" stroke-width="2" opacity=".72"/>' for i in range(count))
    bolts=''.join(f'<circle transform="rotate({i*90} 64 64)" cx="64" cy="54" r="2.7" fill="#c5d0d8"/>' for i in range(4))
    layer(name,'<circle cx="64" cy="64" r="60" stroke="#070a12" stroke-width="7" fill="none"/>'
          '<circle cx="64" cy="64" r="53" stroke="#232937" stroke-width="11" fill="none"/>'
          '<circle cx="64" cy="64" r="47" stroke="#596777" stroke-width="6" fill="none"/>'
          '<circle cx="64" cy="64" r="43" stroke="'+face+'" stroke-width="4" fill="none"/>'
          +spokes+'<circle cx="64" cy="64" r="16" fill="#596570" stroke="#1c2632" stroke-width="3"/>'
          +bolts+'<circle cx="64" cy="64" r="5" fill="#9eafbd"/>')
wheel('wheel-stock',6,'#a7b7c5','#e3eaee')
wheel('wheel-modified',5,'#a98854','#e1c591')
slots=''.join(f'<path transform="rotate({i*60} 64 64)" d="M62 35 L70 29" stroke="#465360" stroke-width="3" stroke-linecap="round"/>' for i in range(6))
layer('rotor','<circle cx="64" cy="64" r="38" fill="#7b8997" stroke="#3e4854" stroke-width="3"/><circle cx="64" cy="64" r="32" fill="none" stroke="#c1cbd5" stroke-width="1.4"/><circle cx="64" cy="64" r="22" fill="#414d58"/>'+slots)
layer('caliper','<path d="M83 30 Q96 29 101 43 L103 52 L96 57 L87 53 L87 44 L81 39 Z" fill="#e36e49" stroke="#68282d" stroke-width="3"/><path d="M89 35 Q97 35 99 44" stroke="#ffb276" stroke-width="2" fill="none"/>')
