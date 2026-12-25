"""Author the dark workshop in a single calibrated side-on perspective.
The car, its shadow, and UI are separately drawn by the Rust runtime.
No car/dyno hardware or text is baked into this reusable scene.
"""
from pathlib import Path
from math import sin, cos, tau
o=[]
def add(s): o.append(s)
def rect(x,y,w,h,c,stroke='#18242b',rx=0):
    add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{c}" stroke="{stroke}" stroke-width="1.4"/>')
def poly(pts,c,stroke='#18242b'):
    add(f'<polygon points="{" ".join(f"{x},{y}" for x,y in pts)}" fill="{c}" stroke="{stroke}" stroke-width="1.4" stroke-linejoin="round"/>')
def line(x,y,X,Y,c,w=1.5):
    add(f'<path d="M{x} {y}L{X} {Y}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round"/>')
def ellipse(x,y,rx,ry,c,stroke='#121d24',sw=1.5):
    add(f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{c}" stroke="{stroke}" stroke-width="{sw}"/>')
add('''<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="624" viewBox="0 0 1440 624">
<defs>
 <linearGradient id="wall" x2="0" y2="1"><stop stop-color="#293840"/><stop offset="1" stop-color="#3b474b"/></linearGradient>
 <linearGradient id="floor" x2=".1" y2="1"><stop stop-color="#4d5353"/><stop offset=".7" stop-color="#313a40"/><stop offset="1" stop-color="#162632"/></linearGradient>
 <linearGradient id="door" x2="0" y2="1"><stop stop-color="#202d34"/><stop offset="1" stop-color="#3a474c"/></linearGradient>
 <linearGradient id="v" x2="0" y2="1"><stop stop-color="#0d1d29" stop-opacity=".77"/><stop offset=".24" stop-color="#0d1d29" stop-opacity=".27"/><stop offset=".57" stop-color="#0d1d29" stop-opacity=".08"/><stop offset="1" stop-color="#162632" stop-opacity=".3"/></linearGradient>
 <radialGradient id="titleShade"><stop stop-color="#0d1d29" stop-opacity=".47"/><stop offset="1" stop-color="#0d1d29" stop-opacity="0"/></radialGradient>
 <radialGradient id="warm"><stop stop-color="#d6a46a" stop-opacity=".18"/><stop offset="1" stop-color="#d6a46a" stop-opacity="0"/></radialGradient>
 <pattern id="peg" width="11" height="11" patternUnits="userSpaceOnUse"><circle cx="5.5" cy="5.5" r="1.1" fill="#263238"/></pattern>
</defs>''')
rect(0,0,1440,624,'#202b33','none')
poly([(80,0),(1360,0),(1360,355),(80,355)],'url(#wall)')
poly([(0,0),(80,0),(80,355),(0,407)],'#26343b')
poly([(1360,0),(1440,0),(1440,407),(1360,355)],'#26343b')
poly([(0,407),(80,355),(1360,355),(1440,407),(1440,624),(0,624)],'url(#floor)','none')
# Slab joints converge toward the same vanishing point.
for x in range(-400,2000,180):
    line(720+(x-720)*.55,355,x,624,'#354148',1.2)
for y in [400,482,598]: line(0,y,1440,y,'#39454a',1)
# Roll-up door with recess, track and coherent panel seams.
rect(333,28,774,334,'#202c32')
rect(345,35,750,324,'#263339')
rect(358,44,724,304,'url(#door)')
for y in range(70,345,46):
    line(361,y,1079,y,'#1b2930',2.2)
    line(361,y+3,1079,y+3,'#596366',1)
rect(361,50,718,6,'#7b583e','none')
rect(353,338,734,12,'#252d31')
for x in [322,1107]:
    rect(x,12,17,360,'#202c32')
    rect(x+4,22,6,307,'#ad794b','none',1)
    rect(x+5,22,2,307,'#d0a16b','none',1)
    add(f'<ellipse cx="{x+8}" cy="177" rx="82" ry="258" fill="url(#warm)"/>')
# Left welded steel tire rack, shelf depth consistent with tool chest.
for x in [145,315]: 
    poly([(x,64),(x+12,58),(x+12,379),(x,385)],'#34444a')
    rect(x,65,7,320,'#1c2b33')
def shelf(y):
    poly([(145,y),(322,y),(335,y-10),(158,y-10)],'#566268')
    rect(145,y,177,8,'#2f4047')
# Wheels are circular radial constructions projected together with their tread.
def wheel(x,y,r,angle,alloy):
    add(f'<g transform="translate({x} {y}) rotate({angle}) scale(.79 1)">')
    ellipse(8,0,r,r,'#141d23')
    poly([(-r,0),(-r+3,-r*.45),(8-r,-r*.58),(8+r*.12,-r),(8+r*.75,-r*.68),(8+r,r*.1),(r,r*.12)],'#28333a','none')
    ellipse(0,0,r,r,'#202a2f')
    ellipse(0,0,r*.91,r*.91,'#2d363a','#425054',1)
    for i in range(20):
        t=i*tau/20
        line(cos(t)*r*.92,sin(t)*r*.92,cos(t+.026)*r*.99,sin(t+.026)*r*.99,'#4a5355',1)
    ellipse(0,0,r*.72,r*.72,'#657276' if alloy else '#454e51')
    ellipse(0,0,r*.61,r*.61,'#1c292f')
    n=5 if alloy else 8
    for i in range(n):
        t=i*tau/n
        if alloy:
            pts=[(cos(t-.13)*r*.18,sin(t-.13)*r*.18),(cos(t-.15)*r*.64,sin(t-.15)*r*.64),(cos(t+.12)*r*.64,sin(t+.12)*r*.64),(cos(t+.19)*r*.18,sin(t+.19)*r*.18)]
            poly(pts,'#899394','#37484c')
            line(cos(t-.07)*r*.23,sin(t-.07)*r*.23,cos(t-.10)*r*.61,sin(t-.10)*r*.61,'#a9b1ae',1.2)
        else:
            ellipse(cos(t)*r*.47,sin(t)*r*.47,r*.10,r*.10,'#202b31')
    ellipse(0,0,r*.23,r*.23,'#738084' if alloy else '#4d595d')
    for i in range(5):
        t=i*tau/5
        ellipse(cos(t)*r*.135,sin(t)*r*.135,r*.035,r*.035,'#b2b7b5','none',0)
    ellipse(0,0,r*.08,r*.08,'#29363a')
    add('</g>')
# Two visibly different wheel types, spaced so neither intersects the other.
wheel(204,200,45,-5,True);wheel(281,200,45,4,False);shelf(245)
wheel(198,309,42,-5,False);wheel(278,309,42,4,True);shelf(352)
for x in [145,315]:rect(x-2,68,9,317,'#17272f')
# Upper storage cases sit on their own shelf rather than floating.
for x,w in [(161,68),(234,68)]:
    rect(x,70,w,68,'#36434a',rx=3)
    rect(x+6,78,w-12,52,'#29373e',rx=2)
    rect(x+w*.32,72,w*.36,5,'#626d70','none',2)
shelf(140)
# Right dark pegboard, tool chest and overhead cabinet.
rect(1128,39,157,58,'#29373f',rx=4)
rect(1136,45,70,45,'#344147',rx=2);rect(1211,45,65,45,'#344147',rx=2)
line(1200,66,1200,80,'#758184',2.5);line(1217,66,1217,80,'#758184',2.5)
rect(1131,110,158,183,'#25333a',rx=3)
rect(1137,116,146,171,'#405057')
rect(1137,116,146,171,'url(#peg)','none')
# Recognizable tool outlines in a restrained cel-shaded finish.
def wrench(x,y,length,angle):
    add(f'<g transform="translate({x} {y}) rotate({angle})">')
    add(f'<path d="M-8,-8 L-3,-3 L3,-3 L8,-8 L9,-2 L6,6 L2,9 L3,{length-12} C13,{length-5} 9,{length+7} 0,{length+7} C-9,{length+7} -13,{length-5} -3,{length-12} L-2,9 L-6,6 L-9,-2 Z" fill="#869397" stroke="#253137" stroke-width="1.5"/>')
    ellipse(0,length-2,4.5,4.5,'#3b494e','#a0aaab',1)
    line(-1,12,-1,length-13,'#bac0bc',1.4);add('</g>')
wrench(1154,137,63,-7);wrench(1176,138,82,4);wrench(1197,135,54,-4)
# ratchet head, socket selector and handle
add('<g transform="translate(1222 145) rotate(4)">')
ellipse(0,0,10,12,'#879496');ellipse(0,0,5,5,'#37464a')
rect(-3,9,6,65,'#849094',rx=2);rect(-6,54,12,45,'#765044',rx=4)
line(-1,13,-1,51,'#aeb5b3',1.3);add('</g>')
# handled screwdrivers and pliers
for x,y,h in [(1244,137,50),(1263,144,42)]:
    rect(x-2,y,4,h,'#9ba5a4','none',1);rect(x-5,y+h-4,10,24,'#9a6543',rx=3)
    line(x-2,y+h+1,x-2,y+h+15,'#bd8860',1.4)
add('<g transform="translate(1258 246) rotate(-8)">')
poly([(-5,-22),(-9,-11),(-4,0),(-9,17),(-4,21),(0,5),(4,21),(9,17),(4,0),(9,-11),(5,-22),(1,-12),(0,-4),(-1,-12)],'#829094')
ellipse(0,0,3.1,3.1,'#39474b');line(-6,8,-11,27,'#986146',6);line(6,8,11,27,'#986146',6);add('</g>')
# Socket rail across lower board.
rect(1143,266,82,10,'#243239',rx=2)
for i,h in enumerate([10,12,14,16,18,20]):
    x=1148+i*12
    rect(x,266-h,8,h,'#7c898d',rx=1);line(x+2,266-h+2,x+2,263,'#acb2af',1)
# Red rolling tool chest: depth on top, drawers front-facing and on-axis.
poly([(1128,305),(1284,305),(1300,294),(1144,294)],'#788083')
rect(1128,305,156,66,'#754635')
poly([(1284,305),(1300,294),(1300,357),(1284,371)],'#543427')
rect(1128,305,156,7,'#586469')
for y in [317,330,343,356]:
    rect(1135,y,142,11,'#8c5140',rx=1);line(1160,y+4,1252,y+4,'#a7a7a0',1.6)
for x in [1140,1269]:
    rect(x-4,370,8,5,'#252f34','none');ellipse(x,378,6,7,'#161f24')
add('<rect x="0" y="0" width="1440" height="624" fill="url(#v)"/>')
add('<ellipse cx="165" cy="130" rx="275" ry="177" fill="url(#titleShade)"/>')
add('</svg>')
Path(__file__).resolve().parents[2].joinpath('runtime/assets/garage/performance-shop.svg').write_text('\n'.join(o)+'\n')
