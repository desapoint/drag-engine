"""Deterministic authored 3D geometry for the mobile H gate and pedal.
Run: DRAG_MOBILE_SPRITES=/tmp/sprites blender -b -t 4 -P render.py
"""
import bpy,math,os,random
from mathutils import Vector
OUT=os.environ.get("DRAG_MOBILE_SPRITES",os.path.dirname(__file__))
os.makedirs(OUT,exist_ok=True)
def setup():
 bpy.ops.wm.read_factory_settings(use_empty=True)
 s=bpy.context.scene;s.render.engine='BLENDER_WORKBENCH';s.render.resolution_x=s.render.resolution_y=600;s.render.resolution_percentage=100
 s.render.film_transparent=True;s.render.image_settings.file_format='PNG';s.render.image_settings.color_mode='RGBA'
 d=s.display.shading;d.light='FLAT';d.color_type='MATERIAL';d.show_shadows=False;d.show_cavity=False;d.show_object_outline=False;d.show_specular_highlight=False
 s.view_settings.view_transform='Standard';s.view_settings.look='None';s.view_settings.exposure=0;s.view_settings.gamma=1
 return s
def mat(n,c):
 m=bpy.data.materials.new(n);m.diffuse_color=(*c,1);return m
def assign(o,m):o.data.materials.append(m);return o
def bevel(o,w=.03,n=2):
 m=o.modifiers.new('Machined edge','BEVEL');m.width=w;m.segments=n
 m=o.modifiers.new('Weighted normals','WEIGHTED_NORMAL');m.keep_sharp=True
 return o
def box(n,loc,dim,m,b=.025,rot=None):
 bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=bpy.context.object;o.name=n;o.dimensions=dim
 bpy.ops.object.transform_apply(location=False,rotation=False,scale=True)
 if rot:o.rotation_euler=rot
 assign(o,m)
 if b:bevel(o,b)
 return o
def cyl(n,p,q,r,m,verts=32):
 p,q=Vector(p),Vector(q);v=q-p
 bpy.ops.mesh.primitive_cylinder_add(vertices=verts,radius=r,depth=v.length,location=(p+q)/2)
 o=bpy.context.object;o.name=n;o.rotation_euler=v.to_track_quat('Z','Y').to_euler();assign(o,m);return bevel(o,.012)
def sphere(n,loc,scale,m):
 bpy.ops.mesh.primitive_uv_sphere_add(segments=96,ring_count=48,location=loc);o=bpy.context.object;o.name=n;o.scale=scale;assign(o,m)
 for f in o.data.polygons:f.use_smooth=True
 return o
def mesh(n,vs,fs,m):
 me=bpy.data.meshes.new(n);me.from_pydata(vs,[],fs);me.update();o=bpy.data.objects.new(n,me);bpy.context.collection.objects.link(o);return assign(o,m)
def text_loc(label,loc,size,material,rot=None):
 bpy.ops.object.text_add(location=loc);o=bpy.context.object;o.data.body=label;o.data.align_x='CENTER';o.data.align_y='CENTER';o.data.size=size
 o.data.font=bpy.data.fonts.load('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf');o.data.extrude=.001
 if rot:o.rotation_euler=rot
 assign(o,material);bpy.ops.object.convert(target='MESH')
def render(name,target=(0.,0.,.22)):
 theta=math.radians(42);distance=7.5;target=Vector(target)
 bpy.ops.object.camera_add(location=target+Vector((0,-distance*math.sin(theta),distance*math.cos(theta))))
 c=bpy.context.object;c.rotation_euler=(target-c.location).to_track_quat('-Z','Y').to_euler();c.data.type='PERSP';c.data.lens=57;bpy.context.scene.camera=c
 light=Vector((-.5,-.65,1.)).normalized()
 for obj in [o for o in bpy.context.scene.objects if o.type=='MESH']:
  bpy.ops.object.select_all(action='DESELECT');obj.select_set(True);bpy.context.view_layer.objects.active=obj;bpy.ops.object.convert(target='MESH');o=bpy.context.object
  orig=list(o.data.materials);shades={}
  for i,m in enumerate(orig):
   for j,f in enumerate((.25,.48,.75,1.12,1.55)):
    shades[i,j]=len(o.data.materials);o.data.materials.append(mat(m.name+' band '+str(j),tuple(min(1,v*f)for v in m.diffuse_color[:3])))
  for f in o.data.polygons:
   n=(o.matrix_world.to_3x3().inverted().transposed()@f.normal).normalized();z=n.dot(light);j=0 if z<-.45 else 1 if z<0 else 2 if z<.42 else 3 if z<.8 else 4;f.material_index=shades[f.material_index,j]
 bpy.context.scene.render.filepath=os.path.join(OUT,name+'.png');bpy.ops.render.render(write_still=True)
def gate(x,y,name,style):
 setup();deep=mat('Dark base',(.018,.027,.038));plate=mat('Gunmetal',(.038,.062,.080));edge=mat('Trim',(.13,.19,.23));steel=mat('Lever',(.35,.44,.49));knob=mat('Graphite',(.025,.043,.057));cap=mat('Cap',(.10,.15,.18));inactive=mat('Letters',(.41,.49,.53));engrave=mat('Engraved markings',(.011,.020,.028))
 box('Base',(0,0,-.19),(2.18,2.19,.23),deep,.08);box('Surround',(0,0,-.115),(2.12,2.13,.12),edge,.07);box('Recess floor',(0,0,-.060),(2.02,2.03,.023),deep,0)
 top=box('Gate',(0,0,.008),(2.03,2.04,.105),plate,0)
 def cut(b):
  mod=top.modifiers.new('True slot','BOOLEAN');mod.operation='DIFFERENCE';mod.solver='EXACT';mod.object=b;bpy.context.view_layer.objects.active=top;bpy.ops.object.modifier_apply(modifier=mod.name);bpy.data.objects.remove(b,do_unlink=True)
 for xx in (-.525,0,.525):
  cut(box('Slot',(xx,0,0),(.204,1.26,.4),deep,0))
  for yy in (-.63,.63):
   bpy.ops.mesh.primitive_cylinder_add(vertices=32,radius=.102,depth=.42,location=(xx,yy,0));cut(bpy.context.object)
 cut(box('Crossbar',(0,0,0),(1.05,.204,.4),deep,0));bevel(top,.018)
 rng=random.Random(181)
 for idx,factor in enumerate((.62,.82,1.17,1.38)):
  material=mat('Powder coat '+str(idx),tuple(c*factor for c in (.038,.062,.080)));vs=[];fs=[]
  for _ in range(2000):
   gx=rng.uniform(-.985,.985);gy=rng.uniform(-.99,.99)
   if any(abs(gx-cx)<.134 and abs(gy)<.75 for cx in (-.525,0,.525))or(abs(gy)<.134 and abs(gx)<.66):continue
   r=rng.uniform(.008,.016);a=rng.uniform(0,6.283);start=len(vs)
   for i in range(3):vs.append((gx+r*math.cos(a+i*2.0944),gy+r*math.sin(a+i*2.0944),.0616))
   fs.append((start,start+1,start+2))
  mesh('Micrograin',vs,fs,material)
 pivot=Vector((0,0,-3.2));cross=Vector((x*.75,y*.75,.06));direction=(cross-pivot).normalized();tip=pivot+direction*4.42
 cyl('Fixed-pivot shaft',cross-direction*.16,tip,.057,steel)
 q=Vector((0,0,1)).rotation_difference(direction)
 def k(x,y,z):return tip+q@Vector((x,y,z))
 if style=='round':
  ball=sphere('Round knob',tip,(.345,.345,.30),knob);ball.rotation_euler=q.to_euler();capz=.307;capr=.202
  cyl('Knob cap',k(0,0,.273),k(0,0,capz),capr,cap,64)
 else:
  if style=='barrel':rings=[(.13,-.28),(.21,-.24),(.24,-.18),(.265,-.08),(.265,.22),(.235,.32),(.205,.37)];body=mat('Anodized alloy',(.12,.18,.22));capr=.205
  else:rings=[(.14,-.32),(.18,-.27),(.23,-.18),(.29,-.03),(.31,.10),(.29,.24),(.23,.34),(.19,.37)];body=mat('Graphite pear',(.035,.053,.068));capr=.19
  n=64;vs=[tuple(k(r*math.cos(i*2*math.pi/n),r*math.sin(i*2*math.pi/n),z))for r,z in rings for i in range(n)]
  fs=[tuple(reversed(range(n)))]+[(j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i) for j in range(len(rings)-1)for i in range(n)]+[tuple((len(rings)-1)*n+i for i in range(n))]
  mesh('Revolved knob',vs,fs,body);capz=.393;cyl('Knob cap',k(0,0,.367),k(0,0,capz),capr,cap,64)
 z=capz+.002
 for xx in (-.078,0,.078):box('Engraved leg',k(xx,0,z),(.009,.125,.002),engrave,0,q.to_euler())
 box('Engraved crossbar',k(0,0,z),(.156,.009,.002),engrave,0,q.to_euler())
 for xx,yy,lab in [(-.078,.092,'1'),(0,.092,'3'),(.078,.092,'5'),(-.078,-.092,'2'),(0,-.092,'4'),(.078,-.092,'R')]:text_loc(lab,k(xx,yy,z+.002),.044,engrave,q.to_euler())
 for xx,yy,lab in [(-.30,.69,'1'),(.23,.69,'3'),(.77,.69,'5'),(-.30,-.69,'2'),(.23,-.69,'4'),(.77,-.69,'R')]:text_loc(lab,(xx,yy,.073),.27,inactive)
 render(name)
def pedal(pct,style,name):
 setup();black=mat('Cast charcoal',(.046,.064,.078));rub=mat('Rubber',(.075,.095,.109));steel=mat('Alloy',(.42,.52,.58));silver=mat('Chrome face',(.38,.49,.58));glint=mat('Chrome reflection',(.76,.83,.87));reflect=mat('Dark reflection',(.18,.25,.31))
 if style=='floor':
  box('Rail',(0,0,.06),(1.06,2.25,.12),black,.075);box('Heel bracket',(0,-.91,.15),(.85,.34,.23),rub,.055)
  pivot=Vector((0,-.78,.29));angle=math.radians(30-19*pct);shape=[(-.30,.03),(.30,.03),(.32,1.66),(.24,1.93),(-.22,1.93),(-.32,1.72)];ribs=[.21+i*.217 for i in range(8)];face=silver
  cyl('Hinge',pivot+Vector((-.46,0,0)),pivot+Vector((.46,0,0)),.105,steel)
  for xx in (-.37,.37):box('Bearing',(xx,-.78,.21),(.16,.37,.3),black,.035)
 else:
  pivot=Vector((0,.88,1.43));angle=math.radians(27+20*pct);box('Upper mount',(0,.88,1.38),(.85,.34,.24),black,.05);cyl('Upper hinge',pivot+Vector((-.39,0,0)),pivot+Vector((.39,0,0)),.088,steel)
  for xx in (-.29,.29):cyl('Screw',(xx,.88,1.50),(xx,.88,1.53),.048,steel,12)
  shape=[(-.28,-1.91),(.28,-1.91),(.32,-1.69),(.30,-.62),(.22,-.45),(-.23,-.45),(-.30,-.62),(-.32,-1.69)];ribs=[-1.74+i*.18 for i in range(7)];face=steel
 def t(x,y,z):return pivot+Vector((x,y*math.cos(angle)-z*math.sin(angle),y*math.sin(angle)+z*math.cos(angle)))
 n=len(shape);vs=[tuple(t(x,y,z))for z in (-.025,.105)for x,y in shape];fs=[tuple(reversed(range(n))),tuple(range(n,2*n))]+[(i,(i+1)%n,(i+1)%n+n,i+n)for i in range(n)]
 bevel(mesh('Pedal face',vs,fs,face),.035,3)
 for yy in ribs:box('Grip',t(0,yy,.122),(.46,.083,.037),rub,.022,(angle,0,0))
 if style=='floor':
  for xx,material,ww in [(-.255,glint,.048),(.252,reflect,.044)]:box('Polished side',t(xx,.92,.122),(ww,1.63,.024),material,.009,(angle,0,0))
  cyl('Actuator',(0,.75,.12),t(0,1.39,-.05),.055,black)
 else:
  cyl('Upper arm',pivot,t(0,-.95,-.08),.081,steel);cyl('Return link',(0,.88,1.2),t(0,-.68,-.06),.047,black)
 render(name,(0,0,.53))
poses=[(x,y)for x in (-.7,0,.7)for y in (-.84,-.42,0,.42,.84)]+[(-.35,0),(.35,0)]
for style in ('round','barrel','pear'):
 for n,(x,y) in enumerate(poses):gate(x,y,f'{style}-{n:02d}',style)
for style in ('floor','suspended'):
 for i in range(5):pedal(i/4,style,f'{style}-{i}')
