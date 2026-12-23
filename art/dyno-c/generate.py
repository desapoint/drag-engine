from pathlib import Path
import numpy as np, math, base64, random, json
from PIL import Image
import xml.etree.ElementTree as ET
W,H=1920,1080
ROOT=Path(__file__).resolve().parents[2]/'web'/'civic-sprite'
OUT=Path(__file__).parent
INK='#18252c'; model=[]; parts=[]; faces=[]
# A mild perspective projection (vanishing point x=960); pitch reveals the
# top of the dyno deck without yawing the side-profile vehicle sprite.
def project(p):
 x,y,z=p; q=1/(1+y*.044); return (960+x*180*q, 780-(z*180+y*42)*q)
def fmt(p): return f'{p[0]:.2f},{p[1]:.2f}'
def poly(points,fill,stroke=INK,sw=1.5):
 parts.append(f'<polygon points="{" ".join(fmt(p) for p in points)}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"/>')
def P(points,fill,stroke=INK,sw=1.5):poly([project(p) for p in points],fill,stroke,sw)
def line(points,stroke,sw=2,opacity=1):
 parts.append(f'<polyline points="{" ".join(fmt(project(p)) for p in points)}" fill="none" stroke="{stroke}" stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round" opacity="{opacity}"/>')
def col(c,f):
 s=c.lstrip('#');v=[int(s[i:i+2],16) for i in (0,2,4)]
 return '#'+''.join(f'{min(255,max(0,round(a*f))):02x}' for a in v)
def add_mesh(name,v,fs,color,outline=True):
 v=np.array(v,dtype=float); model.append((name,v.tolist(),[list(x) for x in fs],color))
 # Mesh faces shaded from face normals, with five discrete lighting bands.
 for f in fs:
  a=v[list(f)];n=np.cross(a[1]-a[0],a[2]-a[0]);ln=np.linalg.norm(n)
  if ln<1e-9: continue
  n=n/ln
  # Camera direction is predominantly transverse, with a small downward view.
  camera=np.array([0.,-1/.044,42/180/.044]);view=camera-np.mean(a,axis=0);view/=np.linalg.norm(view)
  if np.dot(n,view)<=0.005:continue
  lum=max(0,np.dot(n,[-.35,-.45,.82])); factor=[.68,.78,.91,1.05,1.18][min(4,int(lum*5))]
  depth=np.mean(a[:,1]-.26*a[:,2])
  faces.append((depth,a.tolist(),col(color,factor),INK if outline else 'none',1.35))
def flush():
 for _,v,c,o,w in sorted(faces,key=lambda x:-x[0]):P(v,c,o,w)
 faces.clear()
def box(name,c,d,color):
 x,y,z=c;a,b,h=[k/2 for k in d];v=[(x+i*a,y+j*b,z+k*h) for k in [-1,1] for j in [-1,1] for i in [-1,1]]
 fs=[(0,2,3,1),(4,5,7,6),(0,1,5,4),(2,6,7,3),(0,4,6,2),(1,3,7,5)]
 add_mesh(name,v,fs,color)
def extrude(name,profile,y0,y1,color):
 # 3D extrusion in transverse direction of a CCW x,z contour.
 n=len(profile);v=[(x,y,z) for y in [y0,y1] for x,z in profile]
 fs=[tuple(range(n)),tuple(reversed(range(n,2*n)))]
 fs.extend((i+n,(i+1)%n+n,(i+1)%n,i) for i in range(n))
 add_mesh(name,v,fs,color)
def bevel_box(name,c,d,color,b=.027):
 x,y,z=c;a,h=d[0]/2,d[2]/2;b=min(b,a*.4,h*.4)
 profile=[(x-a+b,z-h),(x+a-b,z-h),(x+a,z-h+b),(x+a,z+h-b),(x+a-b,z+h),(x-a+b,z+h),(x-a,z+h-b),(x-a,z-h+b)]
 extrude(name,profile,y-d[1]/2,y+d[1]/2,color)
def dot3(p,r,c,stroke='none',sw=1):
 a,b=project(p);parts.append(f'<circle cx="{a:.2f}" cy="{b:.2f}" r="{r}" fill="{c}" stroke="{stroke}" stroke-width="{sw}"/>')
def cylinder(name,x,y0,y1,z,r,color,n=32):
 # Extrusion along depth/axle axis Y. Near cap faces the camera.
 v=[(x+r*math.cos(2*math.pi*i/n),y,z+r*math.sin(2*math.pi*i/n)) for y in [y0,y1] for i in range(n)]
 fs=[tuple(range(n)),tuple(reversed(range(n,2*n)))]
 # winding check: at theta=0 outward x+
 fs += [(i+n,(i+1)%n+n,(i+1)%n,i) for i in range(n)]
 add_mesh(name,v,fs,color)
def sphere_shadow(x,y,rx,ry,alpha=.38):
 a,b=project((x,y,0));parts.append(f'<ellipse cx="{a:.2f}" cy="{b:.2f}" rx="{rx:.2f}" ry="{ry:.2f}" fill="#111b21" opacity="{alpha}" filter="url(#soft)"/>')
def rect(x,y,w,h,fill,stroke='none',sw=1,rx=0):
 parts.append(f'<rect x="{x:.2f}" y="{y:.2f}" width="{w:.2f}" height="{h:.2f}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" rx="{rx}"/>')
def plane(x0,x1,y0,y1,z,c,sw=1.7):
 P([(x0,y0,z),(x1,y0,z),(x1,y1,z),(x0,y1,z)],c,INK,sw)
def wall_rect(x0,x1,z0,z1,y,c,stroke=INK,sw=1.4):P([(x0,y,z0),(x1,y,z0),(x1,y,z1),(x0,y,z1)],c,stroke,sw)
def svg_image(path,x,y,w,h):
 mime='image/png' if path.suffix=='.png' else 'image/svg+xml';data=base64.b64encode(path.read_bytes()).decode()
 parts.append(f'<image x="{x:.3f}" y="{y:.3f}" width="{w:.3f}" height="{h:.3f}" preserveAspectRatio="none" href="data:{mime};base64,{data}"/>')
def garage():
 rect(0,0,W,H,'#202c34')
 # Back and side wall planes; perforated beams and panels drawn in world units.
 P([(-6,4,0),(6,4,0),(6,4,4.7),(-6,4,4.7)],'#46565c')
 P([(-6,-5,0),(-6,4,0),(-6,4,4.7),(-6,-5,4.7)],'#34444b')
 P([(6,4,0),(6,-5,0),(6,-5,4.7),(6,4,4.7)],'#2c3b43')
 P([(-6,-5,0),(6,-5,0),(6,4,0),(-6,4,0)],'url(#floor)','none')
 for z in [.15,.35,.72,1.09,1.46,1.83,2.20,2.57,2.94,3.31,3.68,4.05,4.42]:
  line([(-6,3.98,z),(6,3.98,z)],'#26383e',1.4,.55)
  for x in np.arange(-5.8+(int(z*6)%2)*.45,6,.95):
   line([(x,3.98,z),(x,3.98,z+.36)],'#2c3d42',1.3,.43)
 # Quiet grain and blemishes on concrete before fixtures are applied.
 rng=random.Random(137);grain=[]
 for i in range(3700):
  x=rng.uniform(-5.9,5.9);z=rng.uniform(.1,4.35);a,b=project((x,3.975,z))
  grain.append(f'M{a:.2f} {b:.2f}l{rng.uniform(.4,1.8):.2f} .1')
 parts.append(f'<path d="{"".join(grain)}" stroke="#9ca8a5" stroke-width=".65" opacity=".13" fill="none"/>')
 # Deep shutter surround and steel posts, full-width segmented bay door.
 wall_rect(-3.72,3.72,.12,3.95,3.94,'#1b282f')
 wall_rect(-3.55,3.55,.22,3.74,3.90,'#65747a')
 wall_rect(-3.43,3.43,.27,3.65,3.87,'#3c505a')
 # Five wide sectional-door panels. The four glass cutouts belong
 # entirely to the same top panel, centered vertically between its seams.
 panel_base=.28;panel_h=.672
 for j in range(5):
  z=panel_base+j*panel_h
  wall_rect(-3.40,3.40,z,z+panel_h-.018,3.86,'#4b5b65' if j%2==0 else '#465862','#283840',1.4)
  wall_rect(-3.375,3.375,z+.045,z+panel_h-.070,3.845,'#4b5e66','#34474f',1.2)
  line([(-3.38,3.84,z+panel_h-.065),(3.38,3.84,z+panel_h-.065)],'#839196',1.7,.45)
  line([(-3.35,3.838,z+.042),(3.35,3.838,z+.042)],'#26383f',2.,.60)
  for xx in [-2.13,0.,2.13]:
   wall_rect(xx-.035,xx+.035,z+.017,z+.062,3.831,'#708087','#33454d',1.)
 top_z=panel_base+4*panel_h;center_z=top_z+panel_h/2;wh=.38
 assert top_z+.045<center_z-wh/2<center_z+wh/2<top_z+panel_h-.070
 for x in [-2.45,-.82,.82,2.45]:
  wall_rect(x-.65,x+.65,center_z-wh/2,center_z+wh/2,3.84,'#273740','#92a2a4',2.6)
  wall_rect(x-.58,x+.58,center_z-wh/2+.055,center_z+wh/2-.055,3.83,'#3a505a','#192a31',1.2)
  line([(x-.44,3.82,center_z-.10),(x+.05,3.82,center_z+.075)],'#abb4ad',2.0,.32)
 # side columns and upper structural members
 for x in [-5.72,-3.73,3.73,5.72]:
  box('steel wall column',(x,3.62,2.0),(.23,.30,4.0),'#3c5059')
 for z in [3.93,4.18]:
  box('roof horizontal beam',(0,3.51,z),(11.6,.34,.19),'#33464f')
 for x in [-5.4,-2.1,2.1,5.4]:
  box('ceiling I beam',(x,1.0,4.16),(.17,4.9,.23),'#3e4f56')
 flush()
 # fixed floor seams and steel drain
 for y in [-4,-2.8,-1.2,.4,2.1,3.95]:
  line([(-6,y,.004),(6,y,.004)],'#25343b',1.3,.67)
 for x in [-5,-2.5,0,2.5,5]:
  line([(x,-5,.008),(x,4,.008)],'#24343b',1.3,.46)
 # Wall equipment: cabinets, tool wall, louvers and conduit; 3D boxes.
 sphere_shadow(-4.9,2.5,110,17,.45)
 sphere_shadow(4.8,2.55,95,15,.48)
 box('left workbench',(-4.76,3.20,.94),(1.46,.67,.11),'#61757b')
 for x in [-5.38,-4.18]:
  box('bench leg',(x,3.20,.45),(.095,.45,.83),'#37494e')
 bevel_box('rolled sheet steel tool cabinet',(-5.16,2.69,.52),(.86,.63,.88),'#61717a',.035)
 for xx in [-5.48,-4.84]:
  for yy in [2.43,2.94]:box('cabinet caster bracket',(xx,yy,.09),(.13,.12,.12),'#414e54');cylinder('cabinet caster',xx,yy-.04,yy+.04,.047,.05,'#273940',20)
 box('left pegboard',(-4.80,3.70,1.74),(1.49,.10,1.12),'#3b4d52')
 box('shelf upper',(-5.27,3.39,2.72),(1.10,.62,.10),'#46565b')
 for j,w in enumerate([.23,.28,.31]):
  box('storage case',(-5.6+j*.30,3.43,2.90),(w,.32,.26),'#5c6154')
 bevel_box('mobile dyno console cabinet',(4.82,2.9,.56),(.86,.60,.99),'#60747e',.045)
 for xx in [4.49,5.15]:
  for yy in [2.64,3.15]:box('console caster fork',(xx,yy,.10),(.13,.13,.12),'#485a64');cylinder('console caster',xx,yy-.04,yy+.04,.047,.05,'#273940',20)
 box('workstation neck',(4.82,2.9,1.23),(.12,.17,.38),'#35474e')
 bevel_box('dyno monitor bezel',(4.82,2.83,1.54),(.94,.19,.61),'#4a5b64',.033)
 bevel_box('control tablet',(4.82,2.58,1.065),(.72,.23,.11),'#4a5e66',.022)
 bevel_box('HVAC galvanized folded housing',(4.80,3.48,3.22),(1.45,.63,.70),'#687a81',.045)
 bevel_box('HVAC exhaust duct',(5.07,3.49,3.91),(.48,.48,.76),'#62757d',.025)
 for zz in [3.63,3.92,4.18]:box('HVAC flanged seam',(5.07,3.49,zz),(.54,.54,.045),'#7b8b8e')
 box('HVAC mounting lower bracket',(4.80,3.59,2.84),(1.06,.20,.09),'#435860')
 box('terminal breaker',(5.46,3.70,1.54),(.30,.20,.68),'#54666c')
 flush()
 # Folded drawer panels with recessed handles, edge seam and lock.
 for j in range(5):
  z=.18+j*.142
  wall_rect(-5.53,-4.80,z,z+.125,2.365,'#405461','#263640',1.45)
  wall_rect(-5.51,-4.82,z+.087,z+.119,2.36,'#657981','#33454d',.7)
  wall_rect(-5.43,-4.90,z+.061,z+.085,2.352,'#223740','#71868b',.85)
  line([(-5.42,2.348,z+.081),(-4.91,2.348,z+.081)],'#afbab9',1.5)
 dot3((-4.85,2.349,.89),3.1,'#b5bebc','#24373d',1)
 # Service console: actual control area, vents, lower access panel.
 wall_rect(4.45,5.19,.19,.86,2.595,'#3b4e59','#20323a',1.8)
 wall_rect(4.48,5.16,.55,.82,2.59,'#526873','#253841',1.3)
 for j in range(5):
  z=.27+j*.043
  line([(4.51,2.584,z),(5.12,2.584,z)],'#233741',2.8)
  line([(4.51,2.583,z+.008),(5.12,2.583,z+.008)],'#87979a',.9,.68)
 for xx in [4.51,5.13]:
  for zz in [.22,.81]:dot3((xx,2.579,zz),2.4,'#93a5a8','#263940',1)
 wall_rect(4.41,5.23,1.29,1.79,2.73,'#142830','#819397',2)
 wall_rect(4.46,5.18,1.35,1.73,2.72,'#1b343e','#263d46',1)
 for xx in np.linspace(4.52,5.11,5):line([(xx,2.716,1.38),(xx,2.716,1.70)],'#43606a',.8,.6)
 for zz in np.linspace(1.41,1.66,5):line([(4.49,2.716,zz),(5.15,2.716,zz)],'#43606a',.8,.6)
 line([(4.50,2.71,1.39),(4.66,2.71,1.48),(4.78,2.71,1.46),(4.94,2.71,1.62),(5.13,2.71,1.67)],'#b9cf8f',2.3)
 line([(4.50,2.708,1.47),(4.68,2.708,1.59),(4.83,2.708,1.63),(4.99,2.708,1.60),(5.13,2.708,1.55)],'#9ed0df',1.8)
 # small hardware keys and status LEDs on console shelf, not UI text
 for xx in [4.54,4.62,4.70,4.78,4.86,4.94]:
  wall_rect(xx-.026,xx+.026,1.02,1.052,2.455,'#263b43','#8e9fa0',.7)
 dot3((5.06,2.45,1.036),4.1,'#e2ab64','#172b33',1.1)
 dot3((5.14,2.45,1.036),3.5,'#b5d697','#172b33',1.1)
 # HVAC vent face with individual three-dimensional slats, fasteners,
 # duct flanges and subtle sheet metal highlights.
 wall_rect(4.10,5.50,2.92,3.49,3.15,'#364a54','#253941',1.7)
 for j in range(7):
  zz=2.965+j*.071
  wall_rect(4.16,5.44,zz,zz+.045,3.141,'#21353f','#31464f',.8)
  P([(4.16,3.14,zz+.044),(5.44,3.14,zz+.044),(5.44,3.10,zz+.028),(4.16,3.10,zz+.028)],'#84969b','#30434c',.7)
 for xx in [4.13,5.46]:
  for zz in [2.94,3.47]:dot3((xx,3.135,zz),2.7,'#9eafae','#31454c',.8)
 # Breaker box and cables routed in a tray, not jagged free-floating pipes.
 wall_rect(5.35,5.56,1.27,1.79,3.59,'#526973','#354b53',1.3)
 for zz in [1.34,1.46,1.58]:wall_rect(5.40,5.51,zz,zz+.066,3.58,'#233741','#94a4a5',.9)
 dot3((5.45,3.575,1.73),3.1,'#b7d69e','#283e44',.8)
 for x in [5.36,5.52]:
  line([(x,3.66,1.20),(x,3.66,.68),(x-.02,3.65,.48),(x-.09,3.65,.36),(4.94,3.65,.36)],'#14252c',4.4)
 # Perforated steel tool board. Use actual projected 3D tool shapes,
 # not ambiguous Y-shaped strokes.
 for xx in np.arange(-5.48,-4.12,.085):
  for zz in np.arange(1.24,2.23,.084):dot3((xx,3.642,zz),1.4,'#1d3039')
 # Forged tools are unified extruded profiles, with machined
 # through-holes and open jaws. No disjoint decorative prongs.
 def ring(name,cx,cz,outer,inner,y0,y1,color,n=20):
  v=[(cx+rad*math.cos(2*math.pi*i/n),yy,cz+rad*math.sin(2*math.pi*i/n)) for yy in [y0,y1] for rad in [outer,inner] for i in range(n)]
  fs=[]
  for i in range(n):
   j=(i+1)%n
   fs.extend([(i,j,n+j,n+i),(2*n+i,3*n+i,3*n+j,2*n+j),(2*n+i,2*n+j,j,i),(n+i,n+j,3*n+j,3*n+i)])
  add_mesh(name,v,fs,color,outline=False)
 def wrench(xx,top,ln,head):
  y0,y1=3.552,3.613
  R=head*.5;sw=head*.20;bottom=top-ln+R*.70;neck=top-head*.68
  # concave but connected open-end outline: the jaws extend from a single
  # forged head and meet a tapered handle, with flat opposing inner faces.
  profile=[(xx-sw,bottom+R*.64),(xx+sw,bottom+R*.64),(xx+sw,neck-head*.15),
   (xx+R*.74,neck),(xx+R,top-head*.25),(xx+R*.82,top),
   (xx+R*.40,top),(xx+R*.36,top-head*.28),
   (xx-R*.36,top-head*.28),(xx-R*.40,top),
   (xx-R*.82,top),(xx-R,top-head*.25),(xx-R*.74,neck),
   (xx-sw,neck-head*.15)]
  extrude('single-piece forged combination wrench',profile,y0,y1,'#a6b4b6')
  ring('closed box-end machined through ring',xx,bottom,R*.80,R*.48,y0,y1,'#9eafb0',20)
  # narrower forged inset flat along the handle for depth and texture
  wall_rect(xx-sw*.55,xx+sw*.55,bottom+R*.78,neck-head*.20,y0-.002,'#87999d','#95a8ac',.55)
 for j,(xx,ln,sz) in enumerate([(-5.37,.44,.135),(-5.17,.40,.125),(-4.98,.36,.115),(-4.79,.32,.107),(-4.62,.28,.098)]):wrench(xx,2.14,ln,sz)
 # Ratchet: pear-shaped head with drive selector and tapered grip.
 xx=-4.34;top=2.14;y0=3.546;y1=3.611
 profile=[(xx-.035,1.60),(xx+.035,1.60),(xx+.038,1.99),(xx+.067,2.015),(xx+.069,2.086),(xx+.036,2.127),(xx-.036,2.127),(xx-.069,2.086),(xx-.067,2.015),(xx-.038,1.99)]
 extrude('forged pear-head ratchet',profile,y0,y1,'#a5b5b7')
 cylinder('ratchet black selector',xx,y0-.012,y0,2.070,.040,'#455861',20)
 bevel_box('ratchet rubber handle',(xx,3.58,1.73),(.077,.077,.26),'#354b57',.022)
 # Proper-sized screwdriver shafts, handles with molded fluting.
 for xx,c,top in [(-5.31,'#a87948',1.59),(-5.09,'#58738b',1.59),(-4.89,'#9b6945',1.57)]:
  bevel_box('screwdriver molded grip',(xx,3.58,top-.075),(.075,.072,.15),c,.022)
  bevel_box('screwdriver steel blade',(xx,3.58,top-.220),(.021,.027,.15),'#a7b7b8',.005)
  for sg in [-1,1]:line([(xx+sg*.012,3.54,top-.028),(xx+sg*.012,3.54,top-.128)],'#445c65',.8,.65)
 # Horizontal socket rail and end-on sockets.
 bevel_box('socket rail',(-4.50,3.58,1.26),(.52,.10,.038),'#526976',.008)
 for j in range(5):
  xx=-4.70+j*.102;ring('chrome socket',xx,1.30,.043,.022,3.515,3.59,'#a0b2b5',16)
 flush()
 # Two cabinet handles and assorted tools on the worktop.
 box('tool case',(-4.99,3.07,1.075),(.35,.29,.13),'#485d63')
 box('oil bottle',(-4.35,3.11,1.12),(.14,.17,.25),'#976c43')
 box('oil bottle top',(-4.35,3.11,1.27),(.075,.09,.035),'#47595b')
 box('tool lamp',(-4.78,3.50,2.33),(1.17,.29,.09),'#526770')
 flush()
 line([(-5.30,3.36,2.28),(-4.26,3.36,2.28)],'#d1d9cf',2.4)
 # fluorescent fixtures made from rectangular meshes, soft pool underneath.
 for x in [-2.43,2.43]:
  box('fluorescent housing',(x,2.15,3.68),(2.55,.29,.10),'#46565d')
  flush()
  P([(x-1.19,2.00,3.62),(x+1.19,2.00,3.62),(x+1.19,2.29,3.62),(x-1.19,2.29,3.62)],'#c8d5d0','#5b6b70',1.1)
  a,b=project((x,1.995,3.61))
  parts.append(f'<ellipse cx="{a}" cy="{b+4}" rx="195" ry="12" fill="#e1ebe1" opacity=".32" filter="url(#lampglow)"/>')
  line([(x-1.14,1.995,3.61),(x+1.14,1.995,3.61)],'#f7eee0',4.3)
  a,b=project((x,3.85,3.25));parts.append(f'<ellipse cx="{a}" cy="{b}" rx="210" ry="95" fill="url(#lightpool)" opacity=".17"/>')
 # baked broad vignette in SVG, no AI art
 # Narrow floor light reflections aligned with overhead strips.
 for x in [-2.43,2.43]:
  a,b=project((x,2.1,.007));parts.append(f'<ellipse cx="{a}" cy="{b}" rx="220" ry="19" fill="#a1b8b3" opacity=".15" filter="url(#soft)"/>')
 rect(0,0,W,H,'url(#vignette)')
def ramp_platform(hub):
 # Recessed flush installation with cover panels. Real shaft slot only on rollers.
 x0,x1=-3.60,3.60;y0,y1=-1.90,1.57;z=.018
 plane(x0,x1,y0,y1,z,'#43565d',2.7)
 # discrete seams follow depth projection
 for x in [-2.45,-1.25,0,1.2,2.4]:
  line([(x,y0,z+.002),(x,y1,z+.002)],'#293940',1.5)
 # repeated diamond plate dashes projected from real surface
 for j in range(17):
  y=y0+.1+j*.19
  for i in range(32):
   x=x0+.14+i*.225
   line([(x,y,z+.004),(x+.045,y+.035,z+.004)],'#93a0a0',1.15,.27)
 # narrow hazard striped front fascia on recessed platform
 for i in range(27):
  x=x0+i*(x1-x0)/27
  P([(x,y0,z+.01),(x+.14,y0,z+.01),(x+.23,y0+.085,z+.01),(x+.09,y0+.085,z+.01)],'#ad9c52','none')
 line([(x0,y0,z+.012),(x1,y0,z+.012)],'#788589',1.7)
 # painted boundaries receding with floor
 for x in [-3.93,3.93]:
  line([(x,-2.17,.01),(x,1.83,.01)],'#9d945e',3.0,.75)
 line([(-3.93,-2.17,.01),(3.93,-2.17,.01)],'#9d945e',3.0,.75)
 # drain near front, recessed in floor
 plane(-5.3,5.3,-2.75,-2.60,.003,'#26373e',1.3)
 for x in np.arange(-5.27,5.28,.10):line([(x,-2.73,.005),(x+.023,-2.62,.005)],'#607278',1.3,.6)
# Existing Civic sprite metadata. Side elevation maps original pivots onto
# the near axle plane; both wheel/rotor/caliper assets remain independent.
yn=-.76;ground_z=.018
near_scale=180/(1+yn*.044)
def configure(long=False):
 global M,L,unit,s,body_l,by,axles,body_asset,driven,non_driven
 if long:
  M={'width':1100,'height':370,'axles':[185,870],'axleY':[284,284],'radii':[78,78]}
  L=5.05;body_asset=OUT/'long-sedan.svg';driven=0
 else:
  M=json.loads((ROOT/'manifest.json').read_text());L=4.35;body_asset=ROOT/'body.png';driven=1
 non_driven=1-driven
 unit=L/M['width'];s=near_scale*unit;bottom=max(y+r for y,r in zip(M['axleY'],M['radii']))
 body_l=project((-L/2,yn,ground_z))[0];by=project((0,yn,ground_z))[1]-bottom*s
 axles=[(-L/2+x*unit,(bottom-y)*unit,r*unit) for x,y,r in zip(M['axles'],M['axleY'],M['radii'])]
configure()
def axle_screen(i):
 x,z,r=axles[i];return project((x,yn,z+ground_z))
def chock_mesh(x,y,z,r,sign):
 # A compact molded rubber wedge, bottom exactly on steel deck.
 # Contact ramp follows lower tire envelope, with no teeth/flanges below deck.
 xz=[(.24,0),(.39,.075),(.57,.175),(.72,.30),(.98,.30),(1.09,.045),(1.13,.0)]
 profile=[(x+sign*u*r,z+h*r) for u,h in xz]
 if sign<0:profile.reverse()
 # contour was clockwise in x/z, so flip for outward near-facing cap.
 profile.reverse()
 extrude('molded wheel chock',profile,y-.15,y+.15,'#4e6269')
 # Small independent broad base, flush with deck (not a below-floor lip).
 box('rubber chock foot',(x+sign*.70*r,y,z+.012),(.95*r,.31,.024),'#36474e')
 return [(x+sign*.77*r,y-.153,z+.14*r),(x+sign*.99*r,y-.153,z+.14*r)]
def rollers(axle):
 x,z,r=axle;z+=ground_z;rr=r*.193/.285;sep=max(rr+.009,.77*r);cz=z-math.sqrt((r+rr)**2-sep**2)
 l=x-sep-rr-.045;u=x+sep+rr+.045
 # Real split roller pairs beneath each driven tire. A common dynamometer
 # links both sides underground; only each tire-width drum pair is exposed.
 # This corrects the steep treadmill-like depth of the former full-width pair.
 for index,cy in enumerate([.76,yn]):
  cap_near,cap_far=cy-.24,cy+.24
  slot_near,slot_far=cap_near-.31,cap_far+.075
  plane(l,u,slot_near,slot_far,.026,'#202d34',1.8)
  slot_points=[project((xx,yy,.026)) for xx,yy in [(l,slot_near),(u,slot_near),(u,slot_far),(l,slot_far)]]
  pid=f'pit-well-{index}'
  parts.append(f'<defs><clipPath id="{pid}"><polygon points="{" ".join(fmt(p) for p in slot_points)}"/></clipPath></defs><g clip-path="url(#{pid})">')
  plane(l+.02,u-.02,slot_near+.02,slot_far-.02,-.34,'#27383d',1.1)
  parts.append('</g>')
  cid=f'roller-pit-{index}';bottom=project((x,slot_near,.03))[1]
  parts.append(f'<defs><clipPath id="{cid}"><rect width="{W}" height="{bottom:.2f}"/></clipPath></defs><g clip-path="url(#{cid})">')
  for dx in [-sep,sep]:
   xx=x+dx
   cylinder('individual steel roller drum',xx,cap_near,cap_far,cz,rr,'#71848b',48)
   cylinder('machined near face',xx,cap_near-.015,cap_near-.001,cz,rr*.955,'#98a7aa',48)
   cylinder('inner machined face',xx,cap_near-.028,cap_near-.016,cz,rr*.795,'#526972',48)
   cylinder('bearing',xx,cap_near-.048,cap_near-.029,cz,rr*.27,'#87989c',28)
  flush()
  for dx in [-sep,sep]:
   xx=x+dx
   for j in range(12):
    aa=2*math.pi*j/12
    if math.sin(aa)<.05:continue
    px=xx+rr*math.cos(aa);pz=cz+rr*math.sin(aa)
    line([(px,cap_near+.003,pz),(px,cap_far-.003,pz)],'#364a54',1.4,.7)
   for j in range(6):
    aa=2*math.pi*j/6;px=xx+.51*rr*math.cos(aa);pz=cz+.51*rr*math.sin(aa)
    dot3((px,cap_near-.031,pz),2.4,'#283942','#a4b2b1',.8)
  parts.append('</g>')
  P([(l,slot_near-.045,.027),(u,slot_near-.045,.027),(u,slot_near,.027),(l,slot_near,.027)],'#52656e',INK,1.1)
  line([(l,slot_near,.029),(u,slot_near,.029)],'#93a1a3',1.8)
 assert abs(math.hypot(sep,z-cz)-(r+rr))<1e-9
 return {'axis_x':x,'tire_radius':r,'roller_radius':rr,'roller_center_z':cz,'roller_separation':2*sep,'visible_drum_length_m':.48,'tangency_error':abs(math.hypot(sep,z-cz)-(r+rr))}
def hub_module(axle,side):
 # Near/far module stays on axis, centered at axle X, with transverse coupling.
 x,z,r=axle;z+=ground_z
 if side<0:
  far=-1.12;near=-1.82;start=yn-.045
  cylinder('hub adaptor flange',x,-.915,start,z,r*.34,'#a1abb0',32)
  cylinder('hub shaft',x,far,-.915,z,r*.22,'#798b93',32)
  cylinder('coupler bearing',x,-1.20,far,z,r*.42,'#69808a',32)
  sphere_shadow(x,-1.62,95,19,.50)
  bevel_box('hub module recessed base',(x,-1.47,.071),(.76,.73,.10),'#455861',.018)
  bevel_box('hub power absorber',(x,-1.45,.275),(.69,.67,.43),'#59737f',.045)
  bevel_box('upper bearing mount',(x,-1.36,.49),(.50,.47,.14),'#697f88',.029)
  cylinder('adapter protective ring',x,-1.21,-1.12,z,r*.38,'#8e9da0',32)
  for xx in [x-.29,x+.29]:
   for yy in [-1.75,-1.18]:box('module leveling foot',(xx,yy,.035),(.12,.12,.06),'#4b5e64')
  flush()
  # Front sheet steel vent inset and precise grille
  wall_rect(x-.265,x+.265,.15,.395,-1.790,'#3e525e','#25373f',1.7)
  wall_rect(x-.245,x+.245,.170,.375,-1.794,'#344b57','#6d838c',.9)
  for j in range(6):
   zz=.17+j*.036;line([(x-.21,-1.797,zz),(x+.21,-1.797,zz)],'#1b2c35',3.5)
   line([(x-.21,-1.799,zz+.006),(x+.21,-1.799,zz+.006)],'#85989e',1.05,.65)
  for xx in [x-.29,x+.29]:
   for zz in [.105,.45]:
    a,b=project((xx,-1.77,zz));parts.append(f'<circle cx="{a}" cy="{b}" r="3.2" fill="#192c33" stroke="#899b9e" stroke-width="1.0"/>')
  # Recessed service label and LED strip on the metal side/front panel.
  wall_rect(x-.20,x+.20,.414,.451,-1.797,'#3a4e5a','#253944',.9)
  for xx in [x-.12,x-.06,x]:
   dot3((xx,-1.801,.434),1.9,'#c6d9a0','#263a43',.6)
  wall_rect(x+.075,x+.17,.423,.443,-1.801,'#aa9d62','none',.6)
  # Top carrying handles are small fully modeled loops.
  for xx in [x-.18,x+.18]:
   line([(xx-.055,-1.46,.53),(xx-.055,-1.46,.59),(xx+.055,-1.46,.59),(xx+.055,-1.46,.53)],'#263942',5)
  # Module cabling omitted from this view until an actual routed connection is modeled.
 else:
  cylinder('far hub shaft',x,.81,1.21,z,r*.23,'#74878e',28)
  box('far hub power absorber',(x,1.47,.275),(.63,.63,.43),'#5b7078')
  box('far module base',(x,1.47,.071),(.76,.73,.10),'#495c63')
  flush()
def straps(pitch=0,heave=0):
 # Port of runtime/src/dyno_ui.rs strap_points: fixed deck anchor + attachment
 # transformed by same body pivot, 9-point elastic catenary approximation.
 # Body pitch is the original screen-space rotation; no sign inversion.
 for side in [0,1]:
  x,z,r=axles[side];sgn=-1 if side==0 else 1
  anchor=(sgn*2.93,-1.57,.035)
  end0=(x+sgn*(1.53 if side==0 else 1.72)*r,yn-.045,z-.24*r+ground_z)
  a=np.array(project(anchor)); n=np.array(project(end0))
  pivot=np.array((body_l+M["width"]*.4984*s,by+M["height"]*.6162*s));d=n-pivot;C=math.cos(pitch);S=math.sin(pitch)
  b=pivot+np.array([d[0]*C-d[1]*S,d[0]*S+d[1]*C+heave*s])
  baseline=np.linalg.norm(n-a);length=np.linalg.norm(b-a)
  sag=min(14*s,max(0,(baseline*1.004)**2-length**2)**.5*.43)
  points=[a+(b-a)*t+np.array([0,4*sag*t*(1-t)]) for t in np.linspace(0,1,9)]
  box('bolted tether floor eye base',(anchor[0],anchor[1],.035),(.19,.13,.027),'#75868a');flush()
  # fixed anchor eye, dark contact shadow, actual woven strap width
  parts.append(f'<ellipse cx="{a[0]}" cy="{a[1]}" rx="11" ry="5.8" fill="#1f2d34" stroke="#8b9b9e" stroke-width="2.6"/>')
  pstr=' '.join(fmt(t) for t in points)
  parts.append(f'<polyline points="{pstr}" stroke="#1a292f" stroke-width="12" fill="none" stroke-linecap="round" stroke-linejoin="round"/>')
  parts.append(f'<polyline points="{pstr}" stroke="#c8ab59" stroke-width="8" fill="none" stroke-linecap="round" stroke-linejoin="round"/>')
  parts.append(f'<polyline points="{pstr}" stroke="#e8cc79" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" stroke-dasharray="3 5" opacity=".85"/>')
  # ratchet mesh-like layered hardware aligned with local webbing tangent.
  k=3;mid=points[k];v=points[k+1]-points[k-1];ang=math.degrees(math.atan2(v[1],v[0]))
  parts.append(f'<g transform="translate({mid[0]},{mid[1]}) rotate({ang})"><rect x="-16" y="-7" width="32" height="14" rx="3" fill="#27383e" stroke="#1b272e" stroke-width="2"/><rect x="-12" y="-4.5" width="23" height="9" rx="2" fill="#a5b2b1"/><path d="M-10 -3L7 -3L10 0L7 3L-10 3Z" fill="#60767d"/><circle cx="-11" cy="0" r="2.3" fill="#263b43"/><circle cx="11" cy="0" r="2.3" fill="#263b43"/></g>')
  parts.append(f'<circle cx="{b[0]}" cy="{b[1]}" r="5" fill="#2a3c42" stroke="#8f9e9f" stroke-width="1.8"/>')
def car(hub,pitch=0,heave=0):
 # Original body-local wheel-arch liner stays behind separate mechanical
 # layers and follows the same suspension pose as the sprung shell.
 pivot=(body_l+M["width"]*.4984*s,by+M["height"]*.6162*s)
 parts.append(f'<g transform="translate(0 {heave*s}) rotate({math.degrees(pitch)} {pivot[0]} {pivot[1]})">')
 if body_asset.suffix=='.png':
  svg_image(ROOT/'underlay.svg',body_l,by,M['width']*s,M['height']*s)
 else:
  for i in range(2):
   cx,cy=axle_screen(i);sr=axles[i][2]*near_scale
   parts.append(f'<path d="M{cx-sr*1.06:.2f} {cy+sr*.14:.2f} A{sr*1.06:.2f} {sr*1.06:.2f} 0 1 1 {cx+sr*1.06:.2f} {cy+sr*.14:.2f}Z" fill="#222e36"/>')
 parts.append('</g>')
 # Rotor, caliper and road wheel are independently composited.
 for i,(x,z,r) in enumerate(axles):
  if hub and i==driven:
   cx,cy=axle_screen(i);sr=r*near_scale
   parts.append(f'<ellipse cx="{cx}" cy="{cy-3}" rx="{sr*.88}" ry="{sr*.95}" fill="#18262d"/>')
   rect(cx-10,cy-sr*.77,20,sr*.5,'#35464d',INK,2,5)
   for j in range(5):rect(cx-13,cy-sr*.73+j*9,26,3.5,'#67767a',INK,1,1)
  cx,cy=axle_screen(i);sr=r*near_scale
  svg_image(ROOT/'rotor.svg',cx-sr,cy-sr,2*sr,2*sr)
  svg_image(ROOT/'caliper.svg',cx-sr,cy-sr,2*sr,2*sr)
  if not(hub and i==driven):svg_image(ROOT/'wheel-stock.svg',cx-sr,cy-sr,2*sr,2*sr)
 # body image rotation uses original pivot and same pitch/heave as strap
 pivot=(body_l+M["width"]*.4984*s,by+M["height"]*.6162*s)
 parts.append(f'<g transform="translate(0 {heave*s}) rotate({math.degrees(pitch)} {pivot[0]} {pivot[1]})">')
 svg_image(body_asset,body_l,by,M['width']*s,M['height']*s)
 parts.append('</g>')
def output(mode,pitch=0,heave=0,long=False):
 global model,parts,faces
 configure(long);model=[];parts=[];faces=[]
 parts.append(f'''<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{W}" height="{H}" viewBox="0 0 {W} {H}">
 <defs><linearGradient id="floor" x1="0" y1="0" x2="0.15" y2="1"><stop stop-color="#526268"/><stop offset="0.7" stop-color="#394b53"/><stop offset="1" stop-color="#283840"/></linearGradient>
 <radialGradient id="vignette"><stop offset=".45" stop-color="#0d1720" stop-opacity="0"/><stop offset="1" stop-color="#0c1620" stop-opacity=".32"/></radialGradient>
 <radialGradient id="lightpool"><stop stop-color="#f1e4cb" stop-opacity=".7"/><stop offset="1" stop-color="#d5e3dc" stop-opacity="0"/></radialGradient><filter id="lampglow" x="-30%" y="-90%" width="160%" height="280%"><feGaussianBlur stdDeviation="7"/></filter><filter id="soft" x="-40%" y="-60%" width="180%" height="220%"><feGaussianBlur stdDeviation="8"/></filter>
 </defs>''')
 garage();ramp_platform(mode=='hub')
 # Soft localized tire contact shadow parallel to deck.
 for xx,zz,rr in axles:
  a,b=project((xx,yn,ground_z));parts.append(f'<ellipse cx="{a}" cy="{b}" rx="40" ry="11" fill="#16242b" opacity=".49" filter="url(#soft)"/>')
 # subtle procedural material stipple, no bitmap source; fixed random seed.
 rng=random.Random(19);p=[]
 for i in range(2500):
  x=rng.uniform(-5.3,5.3);y=rng.uniform(-3.8,3.3)
  a,b=project((x,y,.029));p.append(f'M{a:.2f} {b:.2f}l{rng.uniform(.3,1.8):.2f} .18')
 parts.append(f'<path d="{"".join(p)}" stroke="#a5b0af" stroke-width=".8" opacity=".13" fill="none"/>')
 sphere_shadow(0,0,395,30,.48)
 info=None
 if mode=='roller':info=rollers(axles[driven])
 else:hub_module(axles[driven],1)
 # Wedge chocks at non-driven rear tires, same deck projection.
 gr=[]
 for y in [yn,.76]:
  for sign in [-1,1]:
   gr.append(chock_mesh(axles[non_driven][0],y,ground_z,axles[non_driven][2],sign))
 flush()
 for g in gr:line(g,'#988d5c',3)
 if mode=='roller':straps(pitch,heave)
 car(mode=='hub',pitch,heave)
 if mode=='hub':hub_module(axles[driven],-1)
 parts.append('</svg>')
 name=('C-roller-loaded' if pitch else 'C-roller') if mode=='roller' else 'C-hub'
 if long:name+='-long-RWD'
 (OUT/f'{name}.svg').write_text(''.join(parts))
 (OUT/f'{name}-geometry.json').write_text(json.dumps({'projection':'perspective side elevation','objects':len(model),'meshes':model,'roller_tangency':info},indent=1))
 # OBJ geometry source accompanying the preview, no image generated equipment.
 with open(OUT/f'{name}.obj','w') as f:
  f.write('# procedural 3D workshop and dynamometer mesh\n');off=1
  for k,(name,v,fs,c) in enumerate(model):
   f.write(f'o {k}_{name.replace(" ","_")}\n')
   for x,y,z in v:f.write(f'v {x:.6f} {y:.6f} {z:.6f}\n')
   for ff in fs:f.write('f '+' '.join(str(i+off) for i in ff)+'\n')
   off+=len(v)
 return info
if __name__=='__main__':
 print(output('roller'));output('hub');output('roller',-.02,-4);print(output('roller',long=True));output('hub',long=True)
