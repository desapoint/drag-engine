"""Rebuild unbranded reward art from procedural 3-D models.
Run: blender -b -t 4 --python render_models.py -- /tmp/drag-reward-render
Then use image tool to alpha-trim each render (uniform ~7% margins).
No geometry or physics values are used by the simulation.
"""
import bpy,math,sys,os
from mathutils import Vector
from math import sin,cos,pi
S=bpy.context.scene
OUT=sys.argv[sys.argv.index('--')+1] if '--' in sys.argv else '/tmp/drag-reward-render'
os.makedirs(OUT,exist_ok=True)
def mat(name,c):
    m=bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.diffuse_color=(*c,1);return m
steel=mat('Silver alloy',(.61,.68,.70)); bright=mat('Machined edge',(.79,.83,.82)); dark=mat('Cast steel',(.27,.34,.38)); rubber=mat('Tire carcass',(.095,.12,.14)); tread=mat('Tread compound',(.15,.18,.20)); black=mat('Recess',(.025,.04,.05)); red=mat('Red paint',(.57,.15,.10)); orange=mat('Warm enamel',(.84,.32,.15)); violet=mat('Sprint ceramic',(.44,.32,.55)); friction=mat('Friction material',(.31,.32,.32)); gold=mat('Brass connector',(.74,.54,.25)); screen=mat('Glass display',(.06,.17,.19)); aqua=mat('Trace',(.24,.71,.76)); white=mat('White markings',(.88,.89,.81))
def finish(obj,m,bevel=0):
    obj.data.materials.append(m)
    if bevel:
        mod=obj.modifiers.new("Machined edges",'BEVEL');mod.width=bevel;mod.segments=2
        mod=obj.modifiers.new("Normals",'WEIGHTED_NORMAL')
    return obj
def box(loc,dim,m,bevel=.035,rot=0):
    bpy.ops.mesh.primitive_cube_add(size=1,location=loc);o=bpy.context.object;o.dimensions=dim;bpy.ops.object.transform_apply(location=False,rotation=False,scale=True);o.rotation_euler.z=rot
    return finish(o,m,bevel)
def cyl(loc,r,dep,m,n=64,rotation=None,bevel=.018):
    bpy.ops.mesh.primitive_cylinder_add(vertices=n,radius=r,depth=dep,location=loc);o=bpy.context.object
    if rotation:o.rotation_euler=rotation
    return finish(o,m,bevel)
def mesh(v,f,m,name='Component',bevel=0):
    me=bpy.data.meshes.new(name);me.from_pydata(v,[],f);me.update();o=bpy.data.objects.new(name,me);S.collection.objects.link(o);return finish(o,m,bevel)
def poly(points,z,h,m,bevel=.018):
    n=len(points);v=[(x,y,z-h/2) for x,y in points]+[(x,y,z+h/2) for x,y in points];f=[tuple(range(n-1,-1,-1)),tuple(range(n,2*n))]+[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
    return mesh(v,f,m,bevel=bevel)
def ring(rings,m,n=96,center=(0,0,0),upright=False):
    v=[]
    for r,z in rings:
        for j in range(n):
            a=2*pi*j/n; xyz=(r*cos(a),r*sin(a),z)
            if upright:xyz=(xyz[0],xyz[2],xyz[1])
            v.append(tuple(x+c for x,c in zip(xyz,center)))
    f=[]
    for i in range(len(rings)):
        ni=(i+1)%len(rings)
        for j in range(n):f.append((i*n+j,i*n+(j+1)%n,ni*n+(j+1)%n,ni*n+j))
    return mesh(v,f,m)
def rod(a,b,r,m,n=12):
    a,b=Vector(a),Vector(b);o=cyl((a+b)/2,r,(b-a).length,m,n,bevel=0);o.rotation_euler=(b-a).to_track_quat('Z','Y').to_euler();return o
def gear(cx,cy,z,r,teeth):
    pts=[]
    for i in range(teeth):
        for off,f in [(0,.83),(.16,1),(.61,1),(.79,.83)]:
            a=(i+off)*2*pi/teeth;pts.append((cx+r*f*cos(a),cy+r*f*sin(a)))
    poly(pts,z,.29,steel,.025)
    cyl((cx,cy,z+.15),r*.61,.15,dark)
    ring([(r*.42,z+.27),(r*.65,z+.27),(r*.65,z+.21),(r*.42,z+.21)],bright,center=(cx,cy,0))
    cyl((cx,cy,z+.27),r*.33,.16,dark,n=24)
    cyl((cx,cy,z+.357),r*.19,.01,black,n=24,bevel=0)
    for j in range(6):
        a=j*pi/3;cyl((cx+r*.48*cos(a),cy+r*.48*sin(a),z+.28),r*.075,.02,black,n=12,bevel=0)
def gears():
    gear(-.55,-.28,.12,.83,15);gear(.61,.51,.25,.62,11)
    cyl((.61,.51,.64),.20,.43,steel,n=32)
def ecu(accent=orange,x=0,y=0,scale=1):
    box((x,y,.2*scale),(2*scale,1.35*scale,.4*scale),dark,.075*scale)
    box((x,y,.45*scale),(2.04*scale,1.37*scale,.16*scale),steel,.05*scale)
    for j in range(12):box((x+(-.90+j*.164)*scale,y+.36*scale,.59*scale),(.075*scale,.53*scale,.18*scale),bright,.018*scale)
    box((x,y-.20*scale,.57*scale),(1.23*scale,.44*scale,.08*scale),black,.03*scale)
    box((x+.45*scale,y-.2*scale,.618*scale),(.16*scale,.28*scale,.02*scale),accent,.01*scale)
    for x1 in [-.86,.86]:
        for y1 in [-.57,.58]:
            cyl((x+x1*scale,y+y1*scale,.55*scale),.065*scale,.06*scale,dark,n=12)
            cyl((x+x1*scale,y+y1*scale,.59*scale),.027*scale,.01*scale,black,n=6,bevel=0)
    box((x,y-.82*scale,.18*scale),(1.52*scale,.39*scale,.32*scale),black,.055*scale)
    for i in range(12):box((x+(-.63+i*.115)*scale,y-1.04*scale,.19*scale),(.047*scale,.13*scale,.06*scale),gold,.008*scale)
def tach():
    cyl((0,0,.20),1.10,.40,dark)
    ring([(1.11,.38),(1.10,.58),(.96,.58),(.96,.40)],steel)
    cyl((0,0,.49),.96,.045,black,bevel=0)
    for i in range(11):
        a=math.radians(225-i*27);r=.80
        box((r*cos(a),r*sin(a),.527),(.22,.037,.022),white if i<8 else red,.003,a)
    for i in range(41):
        if i%4==0:continue
        a=math.radians(225-i*6.75);r=.88
        box((r*cos(a),r*sin(a),.527),(.10,.021,.019),steel,.001,a)
    for i in range(12):
        a=math.radians(9-i*3.5);box((.89*cos(a),.89*sin(a),.53),(.13,.046,.016),orange,.001,a)
    angle=.70
    poly([(-.15*cos(angle)+.05*sin(angle),-.15*sin(angle)-.05*cos(angle)),(.76*cos(angle),.76*sin(angle)),(-.15*cos(angle)-.05*sin(angle),-.15*sin(angle)+.05*cos(angle))],.57,.025,orange,.004)
    cyl((0,0,.60),.11,.09,steel,n=32)
    box((0,-.49,.535),(.56,.18,.022),screen,.008)
    for i in range(3):box((-.16+i*.16,-.49,.553),(.06,.075,.013),aqua,.003)
def tire(kind):
    # annular cross-sectional mesh with bulged sidewall and visible shoulders.
    ring([(0.56,-.43),(.74,-.49),(.93,-.50),(1.05,-.44),(1.10,-.33),(1.10,.33),(1.05,.44),(.93,.50),(.74,.49),(.56,.43),(.54,.35),(.54,-.35)],rubber,128,upright=True)
    for s in [-1,1]:
        ring([(.62,s*.481),(.67,s*.489),(.67,s*.495),(.62,s*.491)],dark,96,upright=True)
        ring([(.90,s*.501),(.93,s*.497),(.93,s*.505),(.90,s*.507)],tread,96,upright=True)
    # Add individual raised tread blocks, separated by visible grooves.
    if kind==0:
        for ofs in [-.23,.23]:
            ring([(1.105,ofs-.028),(1.118,ofs-.028),(1.118,ofs+.028),(1.105,ofs+.028)],tread,128,upright=True)
        ring([(1.106,-.17),(1.117,-.17),(1.117,.17),(1.106,.17)],tread,128,upright=True)
    else:
        count=35 if kind==1 else 19
        verts=[];faces=[]
        for j in range(count):
            for k in range(4 if kind==1 else 2):
                a=2*pi*(j+(k%2)*.25)/count;half=2*pi/count*(.40 if kind==1 else .445); y=(-.34+k*.224) if kind==1 else (-.32+k*.64);half_y=.096 if kind==1 else .13
                ang=[a-half,a+half,a+half+(0.045 if k%2==0 else -.045),a-half+(0.045 if k%2==0 else -.045)]
                i=len(verts)
                for r in [1.095,1.132 if kind==1 else 1.117]:
                    for z,yy in zip(ang,[y-half_y,y-half_y,y+half_y,y+half_y]):verts.append((r*cos(z),yy,r*sin(z)))
                faces.extend([(i+4,i+5,i+6,i+7),(i,i+1,i+5,i+4),(i+1,i+2,i+6,i+5),(i+2,i+3,i+7,i+6),(i+3,i,i+4,i+7)])
        mesh(verts,faces,tread,bevel=.007)
        if kind==2: # Broad, near-slick center ribs and shallow shoulder cuts.
            for y in [-.13,.13]:ring([(1.103,y-.102),(1.124,y-.102),(1.124,y+.102),(1.103,y+.102)],tread,128,upright=True)
def pad(x,y,angle,compound=red,sprint=False):
    def transform(pts):return [(x+u*cos(angle)-v*sin(angle),y+u*sin(angle)+v*cos(angle)) for u,v in pts]
    shape=[(-.91,-.18),(-.74,-.43),(-.42,-.52),(.42,-.52),(.74,-.43),(.91,-.18),(.74,.20),(.35,.38),(-.35,.38),(-.74,.20)]
    poly(transform(shape),.10,.20,compound,.05)
    for u in [-.91,.91]:box((x+u*cos(angle),y+u*sin(angle),.10),(.23,.23,.18),compound,.025,angle)
    # paired segmented friction surfaces, visibly separate grooves.
    for j in range(3 if sprint else 2):
        count=3 if sprint else 2;u=-.69+(j+.5)*1.38/count;w=1.38/count-.035
        xs=[u-w/2+w*k/6 for k in range(7)]
        pts=[(xx,-.38+.17*(xx/.72)**2) for xx in xs]+[(xx,.26-.29*(xx/.72)**2) for xx in reversed(xs)]
        poly(transform(pts),.26,.27,friction,.04)
def pads(sprint):
    pad(-.08,-.54,-.17,violet if sprint else red,sprint);pad(.12,.54,.12,violet if sprint else red,sprint)
def rotor():
    # open vented space with real radial vanes between the two faces
    for z in [.075,.33]:
        ring([(.37,z-.065),(1.12,z-.065),(1.12,z+.065),(.37,z+.065)],steel,96)
    for i in range(26):
        a=i*2*pi/26;box((.78*cos(a),.78*sin(a),.20),(.62,.067,.15),dark,.009,a+.12)
    ring([(.20,.32),(.48,.32),(.48,.55),(.20,.69)],dark,96)
    ring([(.20,.69),(.34,.69),(.34,.64),(.20,.64)],bright,64)
    for i in range(4):
        a=i*pi/2+.3;cyl((.38*cos(a),.38*sin(a),.58),.065,.018,black,n=20,bevel=0)
    for i in range(6):
        a=i*pi/3;box((.81*cos(a),.81*sin(a),.402),(.40,.026,.008),dark,.003,a+.5)
def kit():
    box((0,0,.41),(2.15,1.20,.80),red,.085)
    box((0,0,.84),(2.18,1.23,.17),orange,.06)
    box((0,-.62,.50),(2.02,.036,.04),dark,.005)
    for x in [-.71,.71]:
        box((x,-.65,.60),(.25,.085,.27),steel,.035)
        box((x,-.70,.48),(.16,.04,.055),dark,.012)
    for x in [-.36,.36]:box((x,0,1.04),(.16,.15,.30),dark,.03)
    box((0,0,1.18),(.88,.20,.15),dark,.04)
    box((0,-.629,.31),(.45,.025,.125),white,.005)
    box((0,-.631,.31),(.13,.025,.40),white,.005)
def wrench(x=0,y=0,a=0,sc=1):
    def pts(ps):return [(x+sc*(u*cos(a)-v*sin(a)),y+sc*(u*sin(a)+v*cos(a))) for u,v in ps]
    # forged open jaw and tapered shank, no artificial cutout
    outline=[(-.18,-1),(.18,-1),(.22,.44),(.41,.65),(.44,.96),(.29,1.16),(.18,1.16),(.20,.82),(0,.65),(-.20,.82),(-.18,1.16),(-.29,1.16),(-.44,.96),(-.41,.65),(-.22,.44)]
    poly(pts(outline),.13,.18,steel,.045)
    poly(pts([(-.10,-.83),(.10,-.83),(.11,.39),(-.11,.39)]),.232,.04,bright,.018)
def screwdriver(x=0,y=0,a=0,sc=1):
    def p(v):return (x-v*sc*sin(a),y+v*sc*cos(a),.17*sc)
    rod(p(-.55),p(.75),.075*sc,steel,n=12)
    rod(p(-1.2),p(-.39),.18*sc,red,n=12)
    rod(p(-1.12),p(-.49),.204*sc,orange,n=8)
    box(p(.82),(.08*sc,.19*sc,.062*sc),dark,.008,a)
def tester(x=0,y=0,sc=1,col=aqua):
    box((x,y,.19*sc),(1.17*sc,1.78*sc,.38*sc),dark,.10*sc)
    box((x,y,.40*sc),(1.07*sc,1.67*sc,.09*sc),steel,.045*sc)
    box((x,y+.22*sc,.46*sc),(.82*sc,.85*sc,.027*sc),screen,.045*sc)
    points=[(-.32,-.08),(-.18,-.08),(-.03,.22),(.12,-.10),(.23,.29),(.33,.11)]
    for a,b in zip(points,points[1:]):rod((x+a[0]*sc,y+(a[1]+.22)*sc,.49*sc),(x+b[0]*sc,y+(b[1]+.22)*sc,.49*sc),.029*sc,col,8)
    for j in range(3):box((x+(j-1)*.27*sc,y-.47*sc,.48*sc),(.18*sc,.16*sc,.08*sc),black if j else orange,.025*sc)
    rod((x,y-.86*sc,.14*sc),(x+.14*sc,y-1.15*sc,.14*sc),.05*sc,black)
    rod((x+.14*sc,y-1.15*sc,.14*sc),(x+.48*sc,y-1.18*sc,.14*sc),.05*sc,black)
def hollow_rod(a,b,r,wall,m,n=64):
    a,b=Vector(a),Vector(b);length=(b-a).length;rot=(b-a).to_track_quat('Z','Y')
    verts=[]
    for rad,z in [(r,0),(r,length),(r-wall,length),(r-wall,0)]:
        for j in range(n):
            t=j*2*pi/n;verts.append(tuple(a+rot@Vector((rad*cos(t),rad*sin(t),z))))
    faces=[(i*n+j,i*n+(j+1)%n,((i+1)%4)*n+(j+1)%n,((i+1)%4)*n+j) for i in range(4) for j in range(n)]
    return mesh(verts,faces,m)
def turbo():
    # Scroll-shaped compressor housing, flange, and separate cast turbine.
    # The stepped spiral is a mesh, not a flat icon.
    verts=[];faces=[];N=100;M=16
    for i in range(N+1):
        a=2*pi*i/N;radius=.63;section=.13+.19*i/N
        for j in range(M):
            b=2*pi*j/M
            verts.append(((radius+section*cos(b))*cos(a),(radius+section*cos(b))*sin(a),.62+section*sin(b)))
    for i in range(N):
        for j in range(M):faces.append((i*M+j,i*M+(j+1)%M,(i+1)*M+(j+1)%M,(i+1)*M+j))
    mesh(verts,faces,steel)
    cyl((0,0,.53),.58,.25,dark)
    ring([(.48,.70),(.48,1.03),(.33,1.03),(.33,.70)],bright)
    cyl((0,0,.76),.32,.035,black)
    for i in range(9):
        a=i*2*pi/9;poly([(.07*cos(a),.07*sin(a)),(.30*cos(a+.28),.30*sin(a+.28)),(.29*cos(a+.48),.29*sin(a+.48)),(.11*cos(a+.28),.11*sin(a+.28))],.80,.06,steel,.005)
    cyl((0,0,.84),.095,.12,bright,n=12)
    hollow_rod((.65,0,.62),(.91,-.67,.62),.25,.055,steel)
    hollow_rod((.91,-.67,.62),(1.03,-.92,.62),.26,.07,bright)
    cyl((0,0,.23),.72,.42,dark)
    ring([(.70,.36),(.75,.40),(.75,.46),(.70,.43)],gold)
    hollow_rod((-.52,.30,.22),(-.94,.50,.22),.26,.055,dark)
    box((-.10,0,-.04),(1.38,1.05,.14),dark,.05)
    for x in [-.52,.52]:
        for y in [-.35,.35]:cyl((x,y,.045),.095,.03,black,16)
def blower():
    # Roots-style ribbed cast housing, intake flange, pulley and snout.
    box((0,0,.55),(2.05,1.33,.88),steel,.12)
    box((0,0,1.01),(2.2,1.42,.12),bright,.05)
    box((0,0,.10),(2.18,1.42,.18),dark,.035)
    for i in range(9):
        x=-.8+.20*i
        for y in [-.70,.70]:box((x,y,.55),(.085,.14,.66),dark,.02)
    for x in [-.85,.85]:
        for y in [-.53,.53]:cyl((x,y,1.095),.075,.07,dark,12)
    # Four walls form a real intake aperture above the housing.
    for y in [-.385,.385]:box((-.30,y,1.15),(1.12,.12,.25),dark,.035)
    for x in [-.80,.20]:box((x,0,1.15),(.12,.76,.25),dark,.035)
    box((-.30,0,1.075),(.89,.63,.02),black,.008)
    for x in [-.48,-.12]:
        rod((x,-.26,1.105),(x,.26,1.105),.16,steel,12)
    rod((1.04,0,.53),(1.67,0,.53),.23,dark,48)
    for x in [1.61,1.70,1.79,1.88]:
        rod((x-.033,0,.53),(x+.033,0,.53),.39,steel,64)
    rod((1.90,0,.53),(1.98,0,.53),.14,bright,24)
def fuel_pump():
    # Inline in-tank electric pump cartridge with inlet strainer and outlet nipple.
    cyl((0,0,.85),.37,1.35,steel)
    ring([(.38,.21),(.39,.31),(.34,.31),(.34,.21)],dark)
    ring([(.38,1.40),(.39,1.52),(.31,1.52),(.31,1.40)],bright)
    cyl((0,0,1.53),.30,.16,dark)
    rod((-.10,0,1.59),(-.10,0,1.85),.105,bright)
    for z in [1.67,1.76]:cyl((-.10,0,z),.115,.045,gold)
    box((.17,0,1.64),(.23,.24,.21),black,.025)
    for x in [.13,.22]:box((x,0,1.78),(.035,.065,.12),gold,.005)
    cyl((0,0,.12),.20,.24,dark)
    box((-.32,0,.045),(1.12,.67,.11),friction,.06)
    for i in range(8):box((-.78+i*.13,0,.10),(.018,.57,.018),steel,.002)
def fuel_injectors():
    # Four port injectors with sealed inlet, solenoid body and spray nozzle.
    for x in [-.90,-.30,.30,.90]:
        cyl((x,0,.78),.20,.68,dark,n=32)
        cyl((x,0,1.21),.126,.20,steel,n=24)
        cyl((x,0,1.34),.147,.075,black,n=32)
        cyl((x,0,.36),.113,.20,steel,n=24)
        cyl((x,0,.27),.13,.072,black,n=32)
        cyl((x,0,.17),.079,.14,bright,n=24)
        cyl((x,0,.09),.045,.04,black,n=12)
        box((x,-.24,.91),(.23,.25,.22),black,.035)
        box((x,-.38,.91),(.16,.03,.13),dark,.01)
        for a in [-.045,.045]:box((x+a,-.407,.91),(.026,.028,.06),gold,.004)
def heat_exchanger(kind):
    # Real finned core with header tanks and distinct hose fittings.
    if kind==0:
        w,h,depth=2.2,1.45,.30
    elif kind==1:
        w,h,depth=1.95,.92,.33
    else:
        w,h,depth=2.55,.90,.45
    box((0,0,h/2),(w,depth,h),dark,.03)
    for i in range(int(w/.10)):
        x=-w/2+.055+i*.10
        box((x,-depth*.54,h/2),(.038,.07,h*.90),steel,.005)
    for j in range(int(h/.12)):
        z=.07+j*.12
        box((0,-depth*.59,z),(w*.95,.026,.022),bright,.003)
    for x in [-w/2-.12,w/2+.12]:
        box((x,0,h/2),(.26,depth*1.2,h*.99),steel,.06)
        box((x,0,.05),(.38,depth*1.4,.09),dark,.025)
    if kind==0:
        box((0,0,h+.06),(w+.45,depth*1.5,.15),steel,.035)
        cyl((-.60,0,h+.18),.17,.16,dark)
        cyl((-.60,0,h+.28),.21,.08,bright)
        rod((w/2+.10,0,.30),(w/2+.10,.50,.30),.14,steel)
        rod((-w/2-.10,0,h-.26),(-w/2-.10,.50,h-.26),.14,steel)
    elif kind==1:
        for x in [-w/2-.12,w/2+.12]:
            hollow_rod((x,0,h),(x,0,h+.25),.105,.028,gold);ring([(.13,h+.22),(.13,h+.28),(.075,h+.28),(.075,h+.22)],steel,n=6,center=(x,0,0))
    else:
        for sign in [-1,1]:
            hollow_rod((sign*(w/2+.22),0,h*.55),(sign*(w/2+.61),0,h*.55),.18,.035,steel)
            hollow_rod((sign*(w/2+.56),0,h*.55),(sign*(w/2+.64),0,h*.55),.20,.05,bright)
    for x in [-w/2+.15,w/2-.15]:
        box((x,0,-.075),(.18,depth*1.45,.16),dark,.02)
def differential():
    # Generic transverse transaxle differential assembly: toothed ring, bolted
    # carrier flange, open cage with spider gears and splined output collars.
    teeth=40;n=teeth*4
    points=[]
    for j in range(teeth):
        for off,rad in [(0,.99),(.20,1.10),(.62,1.10),(.82,.99)]:
            a=(j+off)*2*pi/teeth;points.append((rad*cos(a),rad*sin(a)))
    v=[(x,y,z) for z in [-.16,.04] for x,y in points]
    v += [(.69*cos(2*pi*j/n),.69*sin(2*pi*j/n),z) for z in [-.16,.04] for j in range(n)]
    faces=[]
    for j in range(n):
        k=(j+1)%n
        faces.extend([(j,k,n+k,n+j),(n+j,n+k,3*n+k,3*n+j),(2*n+j,3*n+j,3*n+k,2*n+k),(j,2*n+j,2*n+k,k)])
    mesh(v,faces,steel,"Ring gear",.012)
    ring([(.45,-.24),(.80,-.24),(.85,-.15),(.85,.06),(.45,.06)],dark)
    ring([(.39,.62),(.61,.62),(.69,.56),(.69,.44),(.39,.44)],steel)
    # Cast bridges separated by windows: visible differential cross-pin.
    for k in range(4):
        a=k*pi/2+.3
        bridge=[]
        for j in range(9):
            q=a-.28+j*.07;bridge.append((.66*cos(q),.66*sin(q)))
        for j in range(8,-1,-1):
            q=a-.28+j*.07;bridge.append((.46*cos(q),.46*sin(q)))
        poly(bridge,.25,.60,dark,.035)
        q=a+.1
        cyl((.76*cos(q),.76*sin(q),.065),.073,.065,bright,n=6,bevel=.008)
        q+=pi/4
        cyl((.76*cos(q),.76*sin(q),.065),.073,.065,bright,n=6,bevel=.008)
    for z in [-.47,.72]:
        ring([(.20,z-.15),(.36,z-.15),(.40,z-.08),(.40,z+.08),(.34,z+.15),(.20,z+.15)],steel)
        ring([(.24,z-.08),(.41,z-.08),(.41,z+.08),(.24,z+.08)],bright)
        for j in range(18):
            q=2*pi*j/18
            box((.205*cos(q),.205*sin(q),z+.01),(.065,.040,.24),dark,.005,rot=q)
    rod((-.56,0,.26),(.56,0,.26),.09,bright,n=24)
    for side in [-1,1]:
        rod((side*.16,0,.26),(side*.40,0,.26),.17,steel,n=16)
    cyl((0,0,.12),.37,.10,bright,n=24)
    cyl((0,0,.42),.37,.10,bright,n=24)
def clear():
    bpy.ops.object.select_all(action='SELECT');bpy.ops.object.delete(use_global=False)
def render(name,target=None,view=(4.8,-7.8,6.5)):
    # fit to projected bounding box, centered with a fixed margin.
    objs=[o for o in S.objects if o.type=='MESH']
    corners=[o.matrix_world@Vector(c) for o in objs for c in o.bound_box]
    # force world transforms current
    bpy.context.view_layer.update()
    corners=[o.matrix_world@Vector(c) for o in objs for c in o.bound_box]
    center=sum(corners,Vector())/len(corners)
    direction=Vector(view).normalized();rot=(-direction).to_track_quat('-Z','Y')
    inv=rot.inverted();coords=[inv@(c-center) for c in corners]
    lo=Vector((min(p.x for p in coords),min(p.y for p in coords),0));hi=Vector((max(p.x for p in coords),max(p.y for p in coords),0))
    center+=rot@((lo+hi)/2)
    bpy.ops.object.camera_add(location=center+direction*10);cam=bpy.context.object;cam.rotation_euler=rot.to_euler();cam.data.type='ORTHO';cam.data.ortho_scale=max(hi.x-lo.x,hi.y-lo.y)*1.19;S.camera=cam
    S.render.engine='BLENDER_WORKBENCH';S.render.resolution_x=512;S.render.resolution_y=512;S.render.resolution_percentage=100
    S.render.film_transparent=True;S.render.image_settings.file_format='PNG';S.render.image_settings.color_mode='RGBA'
    shade=S.display.shading;shade.light='STUDIO';shade.studio_light='paint.sl';shade.color_type='MATERIAL';shade.show_shadows=True;shade.show_cavity=True;shade.cavity_type='BOTH';shade.curvature_ridge_factor=1.1;shade.curvature_valley_factor=1.2;shade.cavity_ridge_factor=1.1;shade.cavity_valley_factor=1.4;shade.show_object_outline=True;shade.object_outline_color=(.025,.04,.055);shade.show_specular_highlight=True
    S.display.render_aa='16';S.view_settings.view_transform='Standard'; S.view_settings.look='None';S.render.filepath=os.path.join(OUT,name+'.png')
    bpy.ops.render.render(write_still=True)
    print('DONE',name,flush=True)
jobs=[('tune-01',lambda:wrench(a=-.45)),('tune-02',lambda:(wrench(.47,.05,-.3,.82),screwdriver(-.46,-.12,.30,.88))),('tune-03',lambda:(tester(-.44,.05,.84),wrench(.60,.04,-.31,.66))),('tune-04',lambda:ecu(aqua)),('tune-05',lambda:tester(col=gold)),('tune-06',lambda:(tester(-.60,.12,.73,gold),ecu(orange,.57,-.31,.58))),('tune-07',lambda:(gear(-.40,0,.1,.68,13),wrench(.62,0,-.20,.79))),('tune-08',lambda:(tester(-.42,.05,.86,violet),screwdriver(.61,.02,-.21,.72))),('tune-09',lambda:ecu(orange)),('tune-10',tach),('tune-11',gears),('tire-launch',lambda:tire(0)),('tire-road',lambda:tire(1)),('tire-soft',lambda:tire(2)),('brake-pads',lambda:pads(False)),('brake-pads-sprint',lambda:pads(True)),('brake-vented',rotor),('rescue-kit',kit),('turbo',turbo),('supercharger',blower),('fuel-pump',fuel_pump),('fuel-injectors',fuel_injectors),('radiator',lambda:heat_exchanger(0)),('oil-cooler',lambda:heat_exchanger(1)),('intercooler',lambda:heat_exchanger(2)),('differential',differential)]
if os.environ.get('FIRST_ONLY'):jobs=[j for j in jobs if j[0]==os.environ['FIRST_ONLY']]
# Render current cards first.
jobs.sort(key=lambda j:(j[0].startswith('tune-') and int(j[0].split('-')[-1])<9,j[0]))
for name,make in jobs:
    clear();make()
    view=(4.8,-7.8,6.5) if not name.startswith('tire-') else (6,-7.5,4.0)
    render(name,view=view)
