# A loose pear sack. Each cross-section measures half-width, front/back depth
# and heights at the front, flanks and spine. Local -Z faces the table.
pear = [
    (.497,-.469,.477,.003,.003,.003),
    (.573,-.556,.546,.034,.038,.033),
    (.623,-.607,.593,.136,.146,.146),
    (.638,-.617,.605,.249,.259,.282),
    (.617,-.591,.601,.354,.386,.428),
    (.571,-.512,.594,.411,.455,.561),
    (.515,-.379,.582,.427,.505,.690),
    (.452,-.240,.568,.404,.548,.801),
    (.398,-.112,.555,.399,.600,.907),
    (.348,-.003,.537,.433,.667,.974),
    (.307,.097,.514,.531,.754,1.022),
    (.264,.177,.483,.676,.850,1.058),
    (.222,.221,.454,.812,.942,1.079),
    (.176,.252,.425,.932,1.014,1.091),
    (.123,.278,.394,1.016,1.061,1.096),
    (.078,.299,.370,1.063,1.084,1.095),
    (.034,.318,.347,1.084,1.088,1.091),
    (.0005,.331,.332,1.086,1.086,1.086),
]

def section(v):
    f = v*(len(pear)-1)
    i = min(int(f),len(pear)-2)
    t = f-i
    rings = [pear[max(0,min(i+j,len(pear)-1))] for j in (-1,0,1,2)]
    return [b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)))
            for a,b,c,d in zip(*rings)]

for index, (x0,z0,yaw,shell) in enumerate((
        (2.244,-2.222,pi-.235,"wool.59858a"),
        (2.210,-.045,0.,"wool.cc7968"))):
    part(f"Beanbag{index}")
    origin=V((x0,0,z0))
    turn=R("Y",yaw)
    def bean(u,v):
        w,front,back,low,mid,high=section(v)
        # Put the UV split at the only join in the cover, behind the seat.
        a=tau*(u+.25)
        c,s=cos(a),sin(a)
        # Broad slack across the cover, with short tucks where the filling
        # bunches at the floor and either side of the seat.
        phase=index*2.7
        slack=.005*sin(2*a+4*v+phase)+.003*sin(3*a-8*v-phase)
        hem=.006*sin(6*a+11*v+phase)*exp(-((v-.095)/.056)**2)
        tucks=0.
        for side,level in ((-.62,.43), (pi+.53,.47)):
            dv=v-level-.015*index
            tucks+=.009*exp(42*(cos(a-side-3.8*dv)-1)-(dv/.089)**2)
        pinch=(slack+hem-tucks)*min(1,w*9)*min(1,v*17)
        x=(w+pinch)*c+.045*sin(v*4+phase)*v*v
        z=(front+back)*.5+((back-front)*.5+pinch*.76)*s
        y=mid+.5*(high-low)*s+(.5*(high+low)-mid)*s*s
        y+=.53*pinch*sin(pi*v)-.38*tucks
        return origin+turn@V((x,max(.002,y),z))
    grid(128,68,bean,shell,True)
    base=[bean(i/128,0) for i in range(128)]
    geometry(base,[tuple(range(128))],shell)
    # Close the crown in the same fabric.
    cap=[bean(i/128,1) for i in range(128)]
    geometry(cap,[tuple(reversed(range(128)))],shell)
    # One fine rear seam, widening just enough to cover the short zipper.
    seam_color=("wool.4f787c","wool.bb695b")[index]
    rows=range(1,67)
    tube([bean(0,j/68) for j in rows],
         [.0019 if 8<=j<=20 else .0009 for j in rows],seam_color,6)
    box(bean(0,9/68)+turn@V((0,0,.0015)),(.009,.024,.004),gold,.0015,turn)

# Rounded walnut coffee table with a book rack, through-tenons and turned ferrules.
part("LowTable")
cx,cz=2.225,-1.105
def slab(y,rx,rz,h,curve,mat):
    path=[]
    for i in range(4):
        for j in range(9):
            a=pi*.5*(i+j/8)
            path.append(((rx-curve)*(1 if i in (0,3) else -1)+curve*cos(a),
                         (rz-curve)*(1 if i in (0,1) else -1)+curve*sin(a)))
    ring_count=len(path)
    s=min(1.,h/.027)
    profile=[(-h, .977),(-h+.007*s,.994),(-h+.014*s,1.),(-.009*s,1.),(-.002*s,.993),(0,.978)]
    vertices=[(cx+x*r,y+v,cz+z*r) for v,r in profile for x,z in path]
    faces=[tuple(range(ring_count)),tuple(reversed(range(len(vertices)-ring_count,len(vertices))))]
    for k in range(len(profile)-1):
        for i in range(ring_count):
            a=k*ring_count+i
            b=k*ring_count+(i+1)%ring_count
            faces.append((a,a+ring_count,b+ring_count,b))
    geometry(vertices,faces,mat)
slab(.476,.427,.394,.046,.128,"wood.d69766")
slab(.439,.414,.381,.027,.116,walnut)
slab(.436,.4274,.3944,.004,.128,gold)
for u in (-1,1):
    for v in (-1,1):
        foot=V((cx+u*.323,0,cz+v*.296))
        top=V((cx+u*.265,.428,cz+v*.238))
        tube([foot,foot.lerp(top,.18),top],[.026,.028,.049],walnut,24)
        tube([foot,foot.lerp(top,.11)],[.027,.028],gold,16)
        tube([top-V((0,.025,0)),top],.05,petrol,16)
        bulb((top.x,.476,top.z),(.014,.001,.014),walnut,20,8)
        ring((top.x,.476,top.z),.015,.00095,gold,24)
    box((cx+u*.289,.139,cz),(.045,.037,.566),walnut,.008)
for i in range(7):
    box((cx,.167,cz+(i-3)*.07),(.583,.022,.051),ash,.007)
for z in (-.326,.326):
    arc([(cx-.252,.4763,cz+z),(cx-.121,.4763,cz+z*1.07),
         (cx+.21,.4763,cz+z*1.07),(cx+.254,.4763,cz+z)],.0019,walnut,6)

# Display rail, wide enough to lift out each box individually.
part("GameShelf")
box((2.742,1.793,-1.105),(.392,.057,2.035),ash,.012)
box((2.549,1.789,-1.105),(.018,.028,2.013),walnut,.006)
box((2.918,1.899,-1.105),(.025,.186,2.016),walnut,.008)
for z in (-1.939,-.271):
    box((2.921,1.659,z),(.031,.248,.057),petrol,.009)
    box((2.745,1.753,z),(.34,.026,.057),petrol,.008)
    arc([(2.911,1.567,z),(2.798,1.581,z),(2.797,1.701,z),(2.601,1.753,z)],.011,gold)
    for side in (-1,1):
        box((2.731,1.921,z+.073*side),(.246,.199,.031),walnut,.006)
    for i in range(3):
        box((2.737,1.854+.061*i,z),(.211,.059,.11),[blue,rose,petrol][i],.006)
        box((2.629,1.854+.061*i,z),(.006,.025,.082),ivory,.002)

# The two card boxes. The chess case has a working brass hinge in chess.py.
for i, (face,trim) in enumerate(((petrol,"solid.95dec9"),(rose,"solid.ffd172"))):
    part(f"Game{i}")
    box((.021,0,0),(.032,.309,.271),trim,.004)
    box((-.01,0,0),(.054,.314,.276),face,.005)
    for s in (-1,1):
        box((-.0371,s*.142,0),(.0007,.002,.249),trim)
        box((-.0372,0,s*.124),(.0007,.284,.002),trim)
        box((-.012,.1573,s*.082),(.028,.001,.03),trim)
    illustration([(-.0376,.137,-.119),(-.0376,.137,.119),
                  (-.0376,-.137,.119),(-.0376,-.137,-.119)],i,.95)
    title=("T I D E","O R I G A M I")[i]
    for s in (-1,1):
        legend(title,(-.011,0,.1384*s),(0,1,0),(-s,0,0),.18,.016,trim)
        for t in (-1,1):
            box((-.011,.127*t,.1382*s),(.041,.002,.0008),trim)
    legend(title,(-.011,.1575,0),(0,0,1),(1,0,0),.113,.012,trim)
    for s in (-1,1):
        for t in (-1,1):
            box((-.0377,.145*s,.127*t),(.001,.009,.009),gold,0,R("X",pi/4))

# Open-backed low cabinet behind the headboard. The dividers end at the shelf faces.
part("BedCabinet")
for side in (-1,1):
    for s in (-1,1):
        lathe((-2.649+side*.151,0,2.31+s*.46),[(0,.023),(.087,.033),(.121,.034)],walnut,12)
    box((-2.65,.685,2.31+side*.526),(.444,1.13,.034),walnut,.009)
for y in (.11,.485,.882,1.264):
    box((-2.65,y,2.31),(.451,.037,1.02),ash,.008)
    box((-2.423,y,2.31),(.008,.015,1.012),walnut,.003)
    for z in (1.856,2.764):
        tube([(-2.428,y,z),(-2.418,y,z)],.005,gold,12)
box((-2.65,1.297,2.31),(.493,.043,1.121),ash,.012)
box((-2.866,.688,2.31),(.017,1.129,1.022),"wood.b37051",.003)
for y,h,z in ((.2975,.338,2.236),(.6835,.36,2.515)):
    box((-2.641,y,z),(.421,h,.028),walnut,.004)
for z in (1.863,2.753):
    for i in range(5):
        tube([(-2.445,.217+i*.18,z),(-2.43,.217+i*.18,z)],.005,gold,8)

# Pick-up editions on the high ledges. Origin at the middle of the paper block.
for i,cover in enumerate((petrol,rose)):
    part(f"Book{i}")
    box((0,0,0),(.184,.254,.05),"pages.fff0d6",.002)
    for s in (-1,1):
        box((0,0,.028*s),(.193,.26,.006),cover,.002)
        for y in (-.118,.118):
            box((0,y,.031*s),(.158,.003,.001),stitch)
        box((.079,0,.031*s),(.002,.254,.0012),walnut,.0005)
        for y in (-.084,.084):
            box((.096,y,.028*s),(.006,.011,.002),gold,.0008)
    # The front is visible at pickup, the back on the inspection turn.
    cover_corners=[(-.082,.107,.0316),(.07,.107,.0316),(.07,-.066,.0316),(-.082,-.066,.0316)]
    if i==0:
        illustration(cover_corners,3,.89)
    else:
        geometry(cover_corners,[(3,2,1,0)],"poster.ffffff",[(.06,0),(.94,0),(.94,1),(.06,1)])
    face_text("SUMMER LINE" if i==0 else "THE LIGHTHOUSE",(-.006,-.091,.0318),.138,.014,ivory)
    for r in (.036,.044):
        tube([(r*sin(j*tau/44),.025+r*cos(j*tau/44),-.0313) for j in range(45)],.0014,gold,6)
    legend("01" if i==0 else "02",(0,.025,-.0316),(-1,0,0),(0,1,0),.044,.026,stitch)
    legend("S E A S I D E",(0,-.072,-.0316),(-1,0,0),(0,1,0),.115,.012,ivory)
    for j in range(3):
        box((-.092,.016,.012*j-.012),(.0006,.201,.00065),stitch)
    box((-.048,-.124,-.012),(.014,.023,.001),rose if i==0 else petrol,.0004)
    box((.093,0,0),(.012,.258,.06),cover,.005)
    for y in (-.108,-.093,.082,.104):
        box((.099,y,0),(.002,.006,.049),gold)
    box((.099,0,0),(.002,.089,.036),ivory)
    for j in range(3):
        box((.101,(j-1)*.021,0),(.002,.012,.012),cover,0,R("X",pi/4))
