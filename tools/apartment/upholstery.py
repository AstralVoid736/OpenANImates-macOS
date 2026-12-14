# Five radial cast-aluminium spokes, paired casters on swivel pins, pneumatic column.
part("Base")
shade(0,.006,-1.65,.58,.52)
lathe((0,0,-1.65),[(.089,.053),(.137,.061),(.156,.045),(.302,.046),(.308,.032)],black)
lathe((0,0,-1.65),[(.296,.032),(.391,.03),(.391,0)],silver)
for i in range(5):
    a = i*tau/5+.3
    d = V((sin(a),0,cos(a)))
    across = V((cos(a),0,-sin(a)))
    c = V((0,0,-1.65))
    path = [c+d*(.022+.303*t)+V((0,.135-.044*t**1.5,0)) for t in (0,.28,.59,.9,1)]
    tube(path,[.034,.03,.021,.017,.018],black,16)
    tube([p+V((0,.018,0)) for p in path],.006,silver,7)
    wheel = c+d*.334+V((0,.041,0))
    tube([path[-1], wheel],.013,silver)
    for side in (-1,1):
        p = wheel+across*side*.017
        tube([p-across*.012,p+across*.012],.041,ink,28)
        tube([p-across*.013,p+across*.013],.031,black,24)
        tube([p-across*.014,p+across*.014],.023,blue,24)
        tube([p-across*.015,p+across*.015],.009,silver,16)
    shade(wheel.x,.004,wheel.z,.082,.069)
part("Seat")
box((0,.397,-1.65),(.27,.06,.32),black,.018)
box((0,.429,-1.65),(.336,.016,.345),petrol,.007)
tube([(.09,.395,-1.635),(.29,.384,-1.72)],.008,silver)
bulb((.287,.384,-1.72),(.025,.013,.047),ink)
# Saddle made from rounded, flattened rings, tapering at the knees. Piping follows the actual perimeter.
def power(x,n): return (1 if x >= 0 else -1)*abs(x)**n
def seat(u,v):
    a,b = u*tau,(v-.5)*3.138
    x = .287*power(cos(a),.59)*power(cos(b),.48)
    z = .27*power(sin(a),.63)*power(cos(b),.48)
    y = .483+.054*power(sin(b),.62)+.025*(x/.29)**2-.032*max(0,-z/.27)**4
    y+=max(0,sin(b))*(.008*exp(-((abs(x)-.236)/.028)**2)
        -.006*exp(-((abs(x)-.193)/.012)**2)+.002*sin(91*z+2*a)*abs(x/.29)**6)
    return (x,y,-1.65+z)
# The flattened superellipses leave a sizeable hole at each pole. Seal both
# ends with matching vertices so the gas lift cannot show through the fabric.
def upholstery(n,m,profile,mat):
    grid(n,m,profile,mat,True)
    for v in (0,1):
        rim = [V(profile(i/n,v)) for i in range(n)]
        if v: rim.reverse()
        centre = sum(rim,V((0,0,0)))/n
        geometry(rim+[centre],[(i,(i+1)%n,n) for i in range(n)],mat,smooth=True)
upholstery(84,30,seat,"suede.3e8185")
for v,r,col in ((.42,.0023,petrol),(.525,.0028,stitch)):
    tube([seat(i/84,v) for i in range(85)],r,col,8)
# Flexing hourglass mesh, perimeter rail and curved Y spine.
def back(u,v):
    s = u*2-1
    half = .236-.033*sin(v*pi*1.38)+.018*sin(v*pi)
    return (s*half,.558+.605*v+.021*(1-s*s),-1.397+.088*v-.076*s*s-.054*sin(v*tau))
grid(28,30,back,"net.476c78",True)
for u in (.045,.955):
    tube([back(u,i/30) for i in range(31)],.0035,teal,7)
for edge in (0,1):
    tube([back(edge,i/30) for i in range(31)],.018,black,12)
    tube([back(i/30,edge) for i in range(31)],.018,black,12)
# Bracket under the pan, then a fork behind the mesh terminating on the rails.
arc([(0,.395,-1.56),(0,.38,-1.235),(0,.385,-1.218),(0,.623,-1.218)],.029,black,14)
for side in (-1,1):
    end = V(back(0 if side<0 else 1,.53))
    mount = end+V((0,0,.026))
    arc([(0,.597,-1.218),(.056*side,.794,-1.218),
         (mount.x,.867,-1.217),mount],.019,black,12)
    tube([mount,end+V((0,0,.009))],.018,silver,14)
    tube([mount-V((0,0,.003)),mount+V((0,0,.006))],.0145,black,18)
    tube([mount+V((0,0,.006)),mount+V((0,0,.008))],.007,silver,12)
    arc([(.12*side,.412,-1.63),(.339*side,.381,-1.63),(.317*side,.48,-1.66),(.317*side,.705,-1.66)],.019,black)
    box((side*.318,.712,-1.672),(.072,.048,.29),black,.022,segments=5)
    box((side*.318,.733,-1.672),(.076,.03,.295),"suede.438087",.014)
    box((side*.318,.719,-1.672),(.074,.004,.279),silver,.0018)
    bulb((side*.34,.634,-1.663),(.007,.023,.014),silver)
# Padded lumbar cradle, pivoting mesh headrest, maker's inlay.
bulb((0,.719,-1.493),(.201,.09,.042),teal,30,14)
for side in (-1,1):
    tube([back(0 if side<0 else 1,.266),(.161*side,.719,-1.493)],.012,black)
tube([(0,.608,-1.218),(0,.87,-1.209),(0,1.115,-1.212),
      (0,1.217,-1.232),(0,1.236,-1.28)],[.025,.024,.021,.018,.018],black,14)
tube([(0,1.183,-1.213),(0,1.184,-1.299)],.014,black)
bulb((0,.858,-1.183),(.031,.035,.009),silver)
tube([(-.049,1.236,-1.29),(.049,1.236,-1.29)],.033,black)
box((0,1.274,-1.328),(.36,.159,.087),"suede.438087",.043,R("X",-.24),8)
box((0,1.27,-1.276),(.21,.072,.022),black,.01,R("X",-.24))
for i in range(3): box((-.019+.019*i,1.28,-1.26),(.008,.025,.004),gold,.001,R("Z",.36))

# Low timber bed, turned feet, padded headboard and a quilt draping over both sides.
part("Bed")
shade(-2.2,.003,.53,.98,1.6)
for s in (-1,1):
    for t in (-1,1):
        lathe((-2.2+s*.553,0,.53+t*1.012),[(0,.033),(.044,.045),(.063,.036),(.234,.052)],walnut,16)
box((-2.2,.252,.53),(1.32,.226,2.25),walnut,.036)
box((-2.2,.327,.53),(1.326,.024,2.254),ash,.009)
box((-2.2,.558,1.648),(1.33,.87,.103),ash,.048)
for s in (-1,1):
    x=-2.2+s*.657
    box((x,.197,.53),(.02,.015,2.184),ash,.006)
    box((x,.306,.53),(.018,.006,2.173),gold,.002)
    for z in (-.484,1.55):
        tube([(x,.243,z),(x+s*.008,.243,z)],.013,gold,16)
        box((x+s*.008,.243,z),(.001,.014,.002),walnut,.0004,R("X",.57))
for i in range(5):
    def bolster(u,v):
        x,y=.117*(2*u-1),.23*(2*v-1)
        edge=max((abs(x)/.117)**6,(abs(y)/.23)**10)
        d=exp(-430*(x*x+y*y))
        pucker=d*(.024+.005*cos(118*(x+y))+.004*cos(103*(x-y)))
        return (-2.68+i*.24+x,.712+y,1.525+.042*edge+pucker)
    box((-2.68+i*.24,.712,1.582),(.235,.462,.055),teal,.025)
    grid(18,30,bolster,"suede.407d80",True)
    bulb((-2.68+i*.24,.712,1.548),(.015,.015,.009),stitch,18,10)
part("BedShared")
box((-2.2,.44,.53),(1.25,.211,2.11),"fabric.fff0df",.083,segments=6)
def quilt(u,v):
    a,b = (u-.5)*2,(v-.5)*2
    edge = max(0.,abs(a)-.77)/.23
    foot = max(0.,-b-.83)/.17
    x = -2.2 + .79*a - power(edge,1.7)*.127*(1 if a>0 else -1)
    z = .225+b*.916+.082*foot**1.7 + .016*sin(a*8.)
    y = .623-.244*edge**1.55-.208*foot**1.35+.014*sin(11*a+3*b)+.008*cos(28*a-2*b)
    y += .012*sin(9*b+4*a)+.027*exp(-((b-.77)*9)**2)
    y += .019*abs(sin(pi*u*5)*sin(pi*v*6))**.68
    y -= .006*(cos(tau*5*u)**2+cos(tau*6*v)**2)*(.4+.6*cos(9*a+b)**2)
    # Diagonal compression creases fan out from the tucked lower corners.
    y += .010*sin(52*a+18*b)*exp(-((abs(a)-.74)*6)**2)
    y += .007*sin(37*b-11*a)*exp(-((b+.76)*6)**2)
    return (x,y,z)
grid(100,96,quilt,"flowers.ffffff",True)
for s in (0,1):
    tube([quilt(s,i/48) for i in range(49)],.009,ivory,7)
    tube([quilt(i/50,s) for i in range(51)],.008,ivory,7)
    def hem(u,v):
        x,y,z=quilt(s,u)
        return (x+(.5-s)*.018*v,y-.018*v,z)
    grid(96,2,hem,"fabric.d47763",s==0)
def fold(u,v):
    x,y,z = quilt(u,.86+.137*v)
    return (x,y+.018+.026*sin(pi*v),z+.009*sin(u*13.+v))
grid(100,15,fold,"fabric.f9ae87",True)
for v,rad in ((0,.009),(.14,.0025),(.2,.0014)):
    tube([fold(i/50,v) for i in range(51)],rad,ivory,6)
for k in range(2):
    def pillow(u,v):
        a,b = u*tau,(v-.5)*3.139
        x = .282*power(cos(a),.54)*power(cos(b),.53)
        z = .19*power(sin(a),.58)*power(cos(b),.53)
        edge=abs(cos(b))**3
        y = .093*sin(b)*(1-.29*exp(-34*(x*x+z*z)))
        y+=edge*(.004*sin(12*a+2*b)+.003*cos(19*a-6*b)+.002*sin(23*a+5*b))
        y-=.005*max(0.,sin(b))*exp(-((abs(x)-.21)*32)**2)
        return (-2.5+.597*k+x,.65+y+z*.285,1.332+z)
    upholstery(72,28,pillow,"fabric.fff1db")
    tube([pillow(i/72,.5) for i in range(73)],.0045,stitch,7)
    for sign in (-1,1):
        tube([pillow(i/36,.5+sign*2/28) for i in range(37)],.0014,cream,5)
# Woven rug with an inset double border and real fringe.
part("Rug")
box((-.2,.009,.42),(3.2,.018,2.43),"rug.638995",.008)
for s in (-1,1):
    tube([(-1.789,.015,.42+s*1.205),(1.389,.015,.42+s*1.205)],.0046,stitch,8)
    tube([(-.2+s*1.59,.015,-.78),(-.2+s*1.59,.015,1.62)],.0046,stitch,8)
    for i in range(72):
        x = -1.767+i*.044
        tip=.42+s*rng.uniform(1.25,1.288)
        knot=V((x,.008,.42+s*1.222))
        for j in (-1,0,1):
            tube([(x+j*.006,.009,.42+s*1.202),knot,
                  (x+.008*sin(i*7)+j*.007,.004,tip+j*.004)],[.0032,.0041,.0027],ivory,5)
