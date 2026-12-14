# Compact wet room. The higher paper band is independently recolourable;
# the splash zone and skirting stay glazed.
part("BathShell")
bath="bath.e2e1ed"
porcelain="enamel.fff7ec"
lagoon="enamel.477c82"
linen_white="fabric.f5e9d8"
apricot="fabric.e79d78"
for y,h,m in ((.659,1.318,"tile.d9eee7"),(1.347,.059,porcelain),(2.188,1.624,bath)):
    box((6.565,y,5.8),(.07,h,2.4),m)
    for z in (4.625,6.965): box((5.292,y,z),(2.49,h,.07),m)
    for a,b in ((4.589,4.92),(6.,6.991)):
        box((4.054,y,(a+b)*.5),(.012,h,b-a),m)
box((4.034,2.615,5.46),(.052,.77,1.08),bath)
# Continuous bullnose above the splash tiles, ending at the two door jambs.
for y,h,d,tone in ((.043,.086,.014,lagoon),(1.322,.008,.016,brass),
                   (1.348,.042,.024,porcelain),(1.374,.012,.017,celadon)):
    box((6.531-d/2,y,5.795),(d,h,2.27),tone,.004)
    for z in (4.659+d/2,6.931-d/2):
        box((5.295,y,z),(2.47,h,d),tone,.004)
    for a,b in ((4.66,4.865),(6.055,6.93)):
        box((4.059+d/2,y,(a+b)*.5),(d,h,b-a),tone,.004)
part("BathFloor")
box((5.3,-.03,5.82),(2.6,.06,2.36),"tile.ece8d9")
# The grate stays flush with every floor finish, off the sliding door path.
part("BathShell")
box((5.432,.001,6.494),(.108,.002,.108),silver,.001)
box((5.432,.002,6.494),(.096,.002,.096),slate,.001)
for i in range(-4,5):
    box((5.432+i*.01,.003,6.494),(.006,.002,.092),silver,.001)

def bottle(x,y,z,h,tone,name,pump=True,turn=0.):
    origin=V((x,y,z))
    rot=R("Y",turn)
    def at(a,b,c=0.):
        return origin+rot@V((a*h,b*h,c*h))
    lathe(origin,[(a*h,b*h) for a,b in [(0,.001),(0,.169),(.013,.19),(.06,.206),
        (.572,.206),(.619,.196),(.674,.151),(.691,.096),(.739,.093),(.742,.001)]],tone,32)
    lathe(origin,[(h*a,h*b) for a,b in ((.708,.099),(.725,.112),(.798,.112),
        (.81,.102),(.811,.01))],brass,24)
    if pump:
        tube([at(0,.801),at(0,.928)],h*.044,slate,16)
        lathe(origin,[(h*a,h*b) for a,b in ((.9,.068),(.907,.085),(.946,.089),
              (.966,.066),(.968,.001))],porcelain,20)
        arc([at(0,.926),at(-.108,.96),at(-.254,.96),at(-.267,.869)],h*.031,porcelain,10,9)
        tube([at(-.267,.87),at(-.267,.864)],h*.022,slate,10)
    else:
        tube([at(0,.803),at(0,.91),at(0,.922)],[h*.109,h*.109,h*.094],walnut,22)
    lathe(origin,[(.157*h,.207*h),(.556*h,.207*h)],ivory,32)
    for a in (.189,.523):
        ring(at(0,a),h*.207,h*.0045,brass,24)
    box(at(-.197,.358),(h*.027,h*.232,h*.246),ivory,h*.012,rot)
    legend(name,at(-.213,.358),rot@V((0,0,1)),(0,1,0),h*.213,h*.05,petrol)
    for a,w in ((.285,.116),(.26,.061)):
        box(at(-.212,a),(.0006,h*.009,h*w),bronze,0,rot)
    bulb(at(-.211,.44),(.001,h*.027,h*.027),tone,12,6,rot)

def rolled_towel(front,normal,r,length,tone):
    p=V(front)
    n=V(normal)
    up=V((0,1,0))
    right=up.cross(n)
    def at(a,radius,offset):
        return p+right*(radius*cos(a))+up*(radius*sin(a))+n*offset
    rows=[(-length,.01),(-length,.93),(-length+.009,.986),(-.052,1.),
          (-.008,1.),(-.002,.96),(0,.66),(-.002,.37),(-.006,.17),(-.006,.001)]
    def shape(u,v):
        depth,radius=rows[round(v*(len(rows)-1))]
        return at(tau*u,r*radius*(1.+.014*cos(7*tau*u)),depth)
    grid(32,len(rows)-1,shape,tone)
    # A spiral selvedge meets the loose outer turn, with two woven borders.
    tube([at(i*.17,r*(.103+.00855*i),-.003+.005*min(i/40,1.)) for i in range(104)],
         .0019,stitch,6)
    for d in (-.039,-.032):
        tube([at(i*tau/32,r*(1.+.014*cos(7*i*tau/32)),d) for i in range(33)],.0016,stitch,6)

# Porcelain lip over a two-piece celadon apron. Only the return panels
# are fluted. Keep the centre smooth and the entry side clear for sitting.
part("Bath")
bx,bz=6.052,5.808
vessel(bx,bz,[(0,.348,.817),(.013,.359,.834),(.065,.371,.859),(.067,.385,.868)],slate)
vessel(bx,bz,[(.054,.369,.853),(.054,.387,.874),(.062,.397,.893),
             (.089,.401,.901),(.116,.404,.907),(.121,.399,.905)],lagoon)
vessel(bx,bz,[(.116,.397,.905),(.125,.406,.913),(.155,.411,.921),
             (.382,.439,.948),(.485,.447,.957),(.504,.448,.958),
             (.515,.445,.959),(.53,.443,.96)],"enamel.85bdb6")
for s in (-1,1):
    for k in range(13):
        a=pi+s*(.94+.05*k)
        def rib(y,w,d):
            return bx+w*signed_pow(cos(a),.64),y,bz+d*signed_pow(sin(a),.64)
        tube([rib(.147,.41,.921),rib(.166,.414,.924),rib(.382,.441,.95),rib(.476,.448,.958),
              rib(.491,.448,.959)],[.001,.005,.005,.005,.001],"enamel.b7d9d0",7)
welt(bx,.118,bz,.404,.909,.003,brass)
welt(bx,.516,bz,.448,.96,.004,brass)
welt(bx,.525,bz,.449,.965,.006,lagoon)
vessel(bx,bz,[(.524,.448,.961),(.531,.455,.974),(.545,.461,.981),(.568,.462,.982),
             (.586,.459,.978),(.599,.449,.971),(.604,.433,.958),(.604,.389,.923),
             (.601,.376,.913),(.592,.368,.901),(.577,.362,.895),(.54,.353,.878),
             (.38,.327,.83),(.225,.302,.78),(.171,.28,.737),(.141,.263,.69),(.124,.229,.655),
             (.118,.199,.619),(.116,.055,.148),(.116,.0003,.0005)],porcelain,segments=104)
for radius,y,m in ((.041,.119,silver),(.033,.122,slate),(.027,.125,silver)):
    tube([(bx,y-.003,bz-.519),(bx,y,bz-.519)],radius,m,32)
for i in range(7):
    a=i*tau/7
    bulb((bx+.02*cos(a),.125,bz-.519+.02*sin(a)),(.003,.001,.003),ink,8,4)
# Overflow and push stopper sit on the sloping ceramic, below the seat edge.
for z,r,tone in ((4.946,.042,silver),(4.951,.035,slate),(4.956,.031,brass)):
    tube([(bx,.49,z-.018),(bx,.49,z)],r,tone,28)
for dx in (-.014,0.,.014):
    box((bx+dx,.484,4.956),(.008,.003,.0015),slate)
for s in (-1,1):
    tube([(bx+s*.118,.588,6.732),(bx+s*.118,.617,6.732)],.029,lagoon,20)
cushion((bx,.591,6.664),(.201,.061,.118),"suede.7da9a9",stitch,R("X",-.45),.61)

# Twin shelves, held off the tile on brass brackets. The guard rail is in
# front of the bottle feet; pump nozzles point into the bath.
for y in (1.128,1.598):
    box((6.419,y,6.147),(.223,.024,.684),walnut,.009)
    for z in (5.879,6.415):
        box((6.522,y-.05,z),(.018,.138,.029),brass,.005)
        arc([(6.515,y-.095,z),(6.493,y-.044,z),(6.463,y-.062,z),
             (6.351,y-.012,z)],.008,brass,10)
        tube([(6.518,y-.094,z),(6.51,y-.094,z)],.005,slate,12)
for z in (5.834,6.46):
    tube([(6.322,1.14,z),(6.322,1.188,z)],.005,brass,12)
tube([(6.322,1.188,5.818),(6.322,1.188,6.476)],.006,brass,12)
for k,(tone,h,name) in enumerate(((lagoon,.24,"SEA"),(terracotta,.195,"YUZU"),(porcelain,.25,"MILK"))):
    bottle(6.415,1.14,5.913+k*.133,h,tone,name,k!=1)
for y,tone in ((1.14,celadon),(1.205,porcelain)):
    lathe((6.41,y,6.365),[(0,.046),(.004,.064),(.049,.064),(.052,.058)],tone,26)
    lathe((6.41,y,6.365),[(.05,.065),(.062,.065),(.065,.059),(.065,.001)],ash,26)
    ring((6.41,y+.049,6.365),.064,.0018,brass,26)
for i,tone in enumerate((apricot,linen_white,teal)):
    rolled_towel((6.324,1.686,5.904+.158*i),(-1,0,0),.077,.187,tone)
rolled_towel((6.331,1.817,5.983),(-1,0,0),.077,.183,linen_white)
# A closed canister of bath salts and a short cedar scoop.
lathe((6.416,1.61,6.388),[(0,.05),(.005,.062),(.128,.062),(.14,.059),
      (.149,.048),(.156,.048)],porcelain,32)
lathe((6.416,1.61,6.388),[(.155,.054),(.169,.054),(.173,.022),
      (.19,.018),(.194,.001)],walnut,26)
ring((6.416,1.69,6.388),.062,.003,lagoon)
tube([(6.343,1.619,6.285),(6.343,1.619,6.398)],.005,ash,10)
bulb((6.343,1.619,6.421),(.015,.009,.029),ash,14,7)

# Thermostatic tap, spout aerator, two escutcheons and a perforated rain head.
for s,col in ((-1,"enamel.5fa2cc"),(1,"enamel.e16e59")):
    z=5.22+s*.104
    for a,b,r,m in ((6.532,6.525,.053,slate),(6.527,6.505,.05,silver),
                    (6.51,6.401,.021,silver),(6.451,6.427,.032,brass)):
        tube([(a,.814,z),(b,.814,z)],r,m,28)
    tube([(6.4,.814,z),(6.4,.814,z+.068*s)],.037,porcelain,32)
    tube([(6.4,.814,z+.009*s),(6.4,.814,z+.015*s)],.038,col,24)
    for k in range(17):
        v=tau*k/17
        tube([(6.4+.037*cos(v),.814+.037*sin(v),z+s*d) for d in (.024,.062)],.0016,silver,6)
tube([(6.4,.814,5.112),(6.4,.814,5.328)],.034,silver,28)
arc([(6.4,.814,5.22),(6.30,.814,5.22),(6.221,.833,5.22),(6.221,.762,5.22)],.019,silver,22)
for y,r,m in ((.756,.022,gold),(.748,.018,slate)):
    tube([(6.221,y+.014,5.22),(6.221,y,5.22)],r,m,26)
tube([(6.463,.814,5.22),(6.4,.814,5.22)],.024,silver,20)
tube([(6.463,.814,5.22),(6.463,2.184,5.22)],.014,silver,24)
for y in (.839,1.113,2.166):
    lathe((6.463,y,5.22),[(-.013,.014),(-.009,.019),(.008,.019),(.014,.014)],brass,18)
lathe((6.4,.837,5.22),[(0,.016),(.019,.016),(.023,.011),(.041,.011),
      (.047,.022),(.056,.022),(.059,.001)],brass,24)
for j in range(7):
    z=5.22+.023*(j-3)
    box((6.366,.815,z),(.002,.012 if j==3 else .006,.0025),slate)
legend("38",(6.365,.829,5.22),(0,0,1),(0,1,0),.021,.009,ink)
for y in (.959,1.96):
    tube([(6.53,y,5.22),(6.463,y,5.22)],.022,gold,20)
    tube([(6.463,y-.033,5.22),(6.463,y+.033,5.22)],.022,silver,22)
arc([(6.463,2.18,5.22),(6.463,2.392,5.22),(6.117,2.358,5.22),(6.117,2.243,5.22)],.014,silver,18)
lathe((6.117,2.24,5.22),[(-.052,.001),(-.052,.124),(-.044,.134),(-.026,.129),
                           (-.009,.078),(.007,.03),(.018,.014)],silver,56)
ring((6.117,2.194,5.22),.129,.003,gold,48)
for j in range(1,5):
    for i in range(7*j):
        a=tau*i/(7*j)
        bulb((6.117+.027*j*cos(a),2.186,5.22+.027*j*sin(a)),(.0033,.003,.0033),slate,8,4)
# A flexible hand shower hangs from its own bracket, off the player's side.
lathe((6.4,.744,5.282),[(0,.009),(.007,.013),(.028,.014),(.038,.019),
      (.052,.019)],brass,18)
arc([(6.4,.752,5.282),(6.384,.513,5.394),(6.485,.613,5.658),(6.441,1.317,5.462)],
    .007,slate,10,32)
for x,r,m in ((6.531,.038,silver),(6.508,.022,brass)):
    tube([(x,1.434,5.442),(6.482 if r>.03 else 6.431,1.434,5.442)],r,m,20)
tube([(6.441,1.309,5.462),(6.419,1.526,5.428),(6.408,1.594,5.413)],[.016,.02,.031],silver,20)
for t in (.05,.12,.87):
    a=V((6.441,1.309,5.462)).lerp(V((6.419,1.526,5.428)),t)
    tube([a,a+V((-.001,.008,-.001))],.018+.004*t,brass,18)
# Recess the nozzle plate behind the chrome lip of the handset.
tube([(6.428,1.609,5.415),(6.407,1.609,5.415),(6.384,1.609,5.415),
      (6.381,1.609,5.415)],[.027,.062,.067,.064],silver,36)
tube([(6.383,1.609,5.415),(6.38,1.609,5.415)],.058,porcelain,36)
for j in range(1,4):
    for i in range(6*j):
        a=tau*i/(6*j)+.12*j
        bulb((6.379,1.609+.016*j*cos(a),5.415+.016*j*sin(a)),(.002,.0026,.0026),slate,7,4)

part("BathWater")
# Even spacing through the middle lets short impact waves cross the whole
# bowl. Map the unit square to the same superellipse as the enamel wall.
def water_surface(u,v):
    x,z=2*u-1,2*v-1
    k=max(abs(x),abs(z))/max(.0001,(abs(x)**3.125+abs(z)**3.125)**.32)
    return bx+.340*x*k,.43,bz+.854*z*k
grid(40,100,water_surface,"water.77c8ce",True)
part("BathJet")
tube([(6.221,.748,5.22),(6.221,.677,5.22),(6.221,.43,5.22)],
     [.014,.013,.009],"water.dff8fb",14)

# Leave connected pools of open water. Each raft has a raised soft centre,
# a broken wet lip and a few larger bubbles embedded in the foam.
part("BathFoam")
suds=random.Random(632)
def froth(cx,cz,w,d,h):
    phase=suds.random()*tau
    def surface(u,v):
        a=tau*u
        r=.001+.999*v
        rim=1+.097*sin(5*a+phase)+.073*cos(8*a-phase)+.039*sin(13*a)
        x=cx+w*r*rim*cos(a)
        z=cz+d*r*rim*sin(a)
        swell=.89+.12*sin(39*x+22*z)+.10*cos(43*z-14*x)+.055*sin(91*x-51*z)
        y=.427+h*(1-r*r)**.68*swell
        return bx+x,y,bz+z
    grid(52,10,surface,"foam.f6fcff")
    for i in range(round(340*w*d)):
        u,v=suds.random(),suds.uniform(.22,.91)
        x,y,z=surface(u,v)
        r=suds.uniform(.006,.016)
        bulb((x,y-r*.33,z),(r,.91*r,r),"foam.ffffff",12,7)

for raft in (
    (-.064,-.684,.203,.151,.043),(.136,-.534,.173,.162,.055),
    (-.253,-.387,.089,.215,.033),(-.172,-.279,.13,.115,.041),
    (.254,-.149,.092,.213,.033),(.124,-.012,.12,.097,.034),
    (-.204,.129,.15,.152,.051),(-.008,.204,.174,.098,.039),
    (.233,.348,.112,.216,.047),(-.24,.488,.106,.183,.034),
    (-.064,.663,.183,.158,.04),(.129,.704,.118,.098,.024),
    (-.053,-.351,.044,.035,.012),(.087,.426,.068,.054,.019),
    (-.094,.53,.041,.067,.016),(-.116,-.076,.046,.039,.015),
):
    froth(*raft)

def duck(name,s,tone):
    # Local +Z is the beak. The hand and the buoyancy solver share this origin.
    part(name)
    def oval(p,size,m,rot=None):
        bulb(V(p)*s,V(size)*s,m,24,14,rot)
    oval((0,.027,0),(.066,.051,.082),tone)
    oval((0,.048,-.061),(.04,.023,.052),tone,R("X",.57))
    oval((0,.095,.043),(.051,.049,.048),tone)
    oval((0,.084,.093),(.032,.009,.023),"enamel.f99739",R("X",-.16))
    oval((0,.092,.093),(.034,.009,.025),"enamel.ffb241",R("X",.03))
    for sign in (-1,1):
        oval((sign*.053,.034,.002),(.022,.026,.057),"enamel.ffcd42",R("X",.23))
        oval((sign*.028,.108,.081),(.007,.009,.006),ink)
        oval((sign*.028-.001,.111,.086),(.0024,.0024,.0024),ivory)
        oval((sign*.039,.094,.073),(.008,.003,.004),"enamel.ffa767")
    oval((0,.14,.031),(.009,.013,.019),tone,R("X",.57))
duck("DuckA",1.,"enamel.ffdd54")
duck("DuckB",.71,"enamel.ffe283")

part("Toilet")
tx=5.148
# Compact close-coupled cistern. Its front stops behind both hinges.
vessel(tx,4.773,[(.374,.151,.078),(.429,.169,.086),(.515,.181,.088),
       (.768,.205,.095),(.819,.201,.096),(.831,.196,.093),(.832,.001,.001)],porcelain,.36)
vessel(tx,4.773,[(.831,.194,.092),(.835,.203,.096)],slate,.36)
vessel(tx,4.773,[(.834,.203,.096),(.84,.21,.103),(.856,.21,.103),
       (.863,.204,.099),(.866,.189,.09),(.867,.0001,.0001)],porcelain,.36)
lathe((tx,.867,4.773),[(0,.044),(.005,.046),(.01,.042),(.011,.036),(.009,.001)],brass,32)
lathe((tx,.867,4.773),[(.01,.036),(.011,.034),(.012,.001)],silver,32)
arc([(tx-.013,.879,4.742),(tx+.011,.879,4.754),(tx+.011,.879,4.792),
     (tx-.013,.879,4.804)],.0012,slate,6)
for x,r in ((tx-.016,.005),(tx+.018,.008)):
    ring((x,.8795,4.773),r,.0008,slate,14)

# Continuous S-curve from the plinth to the pan with a rolled inside edge.
vessel(tx,5.054,[(0,.154,.242,-.088),(.009,.16,.249,-.088),(.023,.16,.25,-.088),
        (.046,.151,.245,-.089),(.136,.134,.227,-.102),(.178,.135,.231,-.101),
        (.222,.154,.251,-.079),(.276,.189,.28,-.038),(.351,.206,.298,-.007),
        (.39,.21,.301,-.004),(.405,.204,.293),(.412,.197,.283),
        (.414,.163,.232,.053),(.397,.149,.213,.057),(.358,.136,.19,.059),
        (.29,.089,.13,.048),(.263,.066,.094,.035),(.262,.001,.001)],porcelain,.79)
welt(tx,.013,4.966,.16,.249,.0035,"solid.7d9299",.79)
vessel(tx,5.119,[(.417,.181,.212),(.419,.19,.22),(.435,.19,.22),
       (.442,.182,.213),(.442,.15,.181),(.434,.142,.176),(.421,.142,.176),
       (.417,.181,.212)],ivory,.82)
vessel(tx,5.119,[(.444,.002,.002),(.444,.193,.214),(.448,.201,.223),
       (.462,.201,.225),(.472,.194,.221),(.477,.163,.184),(.478,.0004,.0005)],"enamel.f9f0e2",.81)
for s in (-1,1):
    x=tx+.091*s
    tube([(x,.412,4.901),(x,.437,4.901)],.018,silver,20)
    tube([(x-.034,.44,4.901),(x+.034,.44,4.901)],.014,slate,20)
    tube([(x-.017,.44,4.901),(x+.017,.44,4.901)],.0155,silver,20)
    box((x,.447,4.929),(.035,.015,.057),silver,.005)
    bulb((tx+.151*s,.09,4.963),(.008,.015,.015),ivory,12,7)
# Shut-off valve and short supply hose, behind the left side of the pedestal.
tube([(4.892,.267,4.657),(4.892,.267,4.677)],.036,silver,20)
tube([(4.892,.267,4.669),(4.892,.267,4.761)],.013,silver,16)
tube([(4.892,.267,4.746),(4.892,.267,4.781)],.022,lagoon,20)
arc([(4.892,.267,4.711),(4.892,.424,4.73),(4.863,.522,4.76),
     (4.997,.527,4.78)],.009,silver,10)
# Covered brush cup in the return between the bath and cistern.
lathe((5.483,0,4.823),[(0,.058),(.009,.067),(.222,.074),(.237,.072),
      (.244,.068),(.245,.001)],lagoon,28)
ring((5.483,.228,4.823),.073,.0025,brass,28)
lathe((5.483,.243,4.823),[(0,.063),(.012,.06),(.02,.016),(.035,.012),
      (.202,.012),(.206,.001)],brass,22)
# Wall rosette and one bent, side-mounted arm. The spindle rests against
# the top of the hollow sleeve. No metal crosses the wound paper.
tube([(4.685,.594,4.657),(4.685,.594,4.67),(4.685,.594,4.675)],[.034,.034,.027],gold,36)
elbow=[(4.707-.022*cos(a*pi/16),.594,4.776+.022*sin(a*pi/16)) for a in range(9)]
tube([(4.685,.594,4.671),*elbow,(4.856,.594,4.798)],.008,gold,20)
tube([(4.852,.594,4.798),(4.857,.594,4.798),(4.86,.594,4.798)],[.012,.012,.009],gold,24)

def spool(rows,mat):
    def point(u,v):
        x,r=rows[round(v*(len(rows)-1))]
        return x,.584+r*cos(tau*u),4.798+r*sin(tau*u)
    grid(56,len(rows)-1,point,mat)
spool([(4.713,.018),(4.713,.020),(4.845,.020),(4.845,.018),(4.713,.018)],"solid.b38a64")
spool([(4.714,.020),(4.714,.059),(4.715,.061),(4.717,.062),
       (4.841,.062),(4.843,.061),(4.844,.059),(4.844,.020)],"solid.fffaf0")
for radius in (.028,.037,.045,.052,.057):
    spool([(4.7138,radius),(4.7138,radius+.00049)],"solid.e7dfd4")
    spool([(4.8442,radius+.00049),(4.8442,radius)],"solid.e7dfd4")

def tissue(u,v):
    return (4.716+.126*u,.586-.158*v+.002*sin(8*u)*v,
            4.8605+.002*sin(6*u)*v+.005*sin(pi*v)+.014*v**5)
grid(16,26,tissue,"solid.fffdf6",True)
for i in range(18):
    x,y,z=tissue((i+.5)/18,.68)
    box((x,y,z+.0002),(.0032,.00052,.00029),"solid.e6ded2")
# Tufted bath mat with a bound edge. Keep its long falls off the door track.
part("BathShell")
vessel(5.103,5.879,[(0,.361,.351),(.004,.373,.364),(.012,.373,.364),
       (.016,.365,.356),(.016,.0001,.0001)],"fabric.609b98",.32,64)
welt(5.103,.013,5.879,.37,.361,.003,teal,.32)
for side in (-1,1):
    for offset,w,tone in ((.24,.009,apricot),(.271,.026,linen_white),(.298,.006,linen_white)):
        box((5.103,.0166,5.879+side*offset),(.657,.0017,w),tone)
    for i in range(-13,14):
        x=5.103+i*.024
        z=5.879+side*(.35-.014*(i/13)**6)
        tube([(x,.011,z),(x,.008,z+.023*side),(x+.003*sin(i),.004,z+.039*side)],
             [.004,.005,.0035],linen_white,6)

part("Vanity")
vx=4.881
# Floating cabinet. The plumbing is boxed in above the open linen shelf.
box((vx,.517,6.902),(.904,.592,.056),walnut,.008)
for s in (-1,1):
    box((vx+.442*s,.52,6.67),(.036,.587,.481),ash,.009)
for y in (.238,.441,.802):
    box((vx,y,6.664),(.895,.034,.474),walnut,.008)
box((vx,.628,6.489),(.855,.367,.115),walnut,.006)
for y in (.541,.711):
    box((vx,y,6.422),(.859,.164,.037),celadon,.007)
    for s in (-1,1):
        box((vx+.403*s,y,6.401),(.049,.161,.014),celadon,.003)
        box((vx,y+.063*s,6.401),(.765,.035,.014),celadon,.003)
    for s in (-1,1):
        x=vx+.115*s
        tube([(x,y,6.405),(x,y,6.396),(x,y,6.384)],[.018,.017,.007],brass,16)
    arc([(vx-.115,y,6.386),(vx-.115,y,6.349),(vx+.115,y,6.349),
        (vx+.115,y,6.386)],.007,brass,12,24)
for i,tone in enumerate((teal,linen_white,apricot)):
    rolled_towel((vx-.345+.147*i,.327,6.432),(0,0,-1),.072,.327,tone)
# Wicker storage bin with inset leather pull and banded rim.
cx=vx+.222
vessel(cx,6.633,[(.255,.148,.156),(.263,.16,.17),(.392,.168,.18),
       (.403,.169,.18),(.404,.156,.168),(.266,.145,.145),(.266,.001,.001)],walnut,.34,40)
for i in range(7):
    y,w,d=.267+i*.021,.16+.00135*i,.17+.00165*i
    vessel(cx,6.633,[(y-.006,w-.002,d-.002),(y-.004,w+.003,d+.003),
           (y+.004,w+.003,d+.003),(y+.006,w-.002,d-.002)],ash,.34,40)
for s in (-1,1):
    box((cx+s*.102,.332,6.455),(.016,.143,.019),ash,.005,R("X",-.084))
box((cx,.347,6.444),(.112,.042,.012),"solid.a96042",.005)
for s in (-1,1):
    tube([(cx+s*.043,.347,6.44),(cx+s*.043,.347,6.436)],.004,brass,12)

# Ogee edge on the quartz top, porcelain bowl with a separate foot and waste.
vessel(vx,6.658,[(.813,.001,.001),(.813,.456,.241),(.818,.47,.252),
       (.827,.47,.254),(.836,.478,.264),(.849,.481,.267),(.876,.481,.267),
       (.885,.474,.261),(.888,.468,.255),(.888,.001,.001)],stone,.218,72)
box((vx,.925,6.912),(.952,.081,.036),stone,.006)
vessel(vx,6.617,[(.888,.142,.093),(.893,.149,.098),(.905,.151,.099)],lagoon,.71)
welt(vx,.896,6.617,.149,.099,.0025,brass,.71)
vessel(vx,6.617,[(.901,.149,.097),(.906,.173,.108),(.92,.204,.137),
        (.954,.239,.159),(.981,.252,.166),(1.016,.26,.172),(1.026,.256,.17),
        (1.03,.246,.162),(1.026,.233,.152),(1.019,.229,.149),(.992,.22,.141),
        (.958,.191,.122),(.935,.142,.093),(.921,.047,.046),(.92,.001,.001)],porcelain,.75)
for y,r,tone in ((.923,.034,silver),(.924,.029,slate),(.928,.024,brass)):
    tube([(vx,.918,6.617),(vx,y,6.617)],r,tone,26)
# Swivel spout, strainer, and lever with two enamel inlays.
lathe((vx,.888,6.853),[(0,.033),(.009,.034),(.014,.028),(.024,.024),
      (.128,.024),(.134,.021),(.15,.021),(.154,.016)],brass)
for y,r in ((.91,.024),(1.014,.024),(1.03,.021)):
    ring((vx,y,6.853),r,.0015,slate,24)
arc([(vx,1.038,6.853),(vx,1.22,6.853),(vx,1.224,6.659),
     (vx,1.098,6.659)],.016,brass,18,28)
lathe((vx,1.073,6.659),[(0,.012),(0,.018),(.004,.019),(.021,.019),
      (.026,.016)],silver,24)
tube([(vx,1.072,6.659),(vx,1.074,6.659)],.014,slate,18)
tube([(vx,.973,6.853),(vx+.045,.973,6.853)],.017,brass,18)
tube([(vx+.044,.973,6.853),(vx+.055,1.059,6.826)],[.01,.006],brass,16)
for s,tone in ((-1,rose),(1,aqua)):
    bulb((vx+.035+s*.005,.973,6.836),(.003,.003,.002),tone,8,5)

# The studs and solid return bridge the gap from the arched glass to the wall.
def mirror_loop(z,r):
    points=[(vx-r,1.553,z)]
    for i in range(49):
        a=pi*(1.-i/48)
        points.append((vx+r*cos(a),1.69+r*sin(a),z))
    points.append((vx+r,1.553,z))
    for i in range(49):
        a=-pi*i/48
        points.append((vx+r*cos(a),1.553+r*sin(a),z))
    return points

loops=[mirror_loop(z,r) for z,r in ((6.932,.349),(6.874,.361),(6.859,.36),
       (6.853,.355),(6.853,.342),(6.86,.337),(6.859,.329))]
for i,tone in enumerate((walnut,brass,brass,brass,bronze,slate)):
    a,b=loops[i:i+2]
    n=len(a)
    geometry(a+b,[(j,(j+1)%n,n+(j+1)%n,n+j) for j in range(n)],tone,smooth=True)
geometry(loops[-1]+[(vx,1.622,6.859)],[(j,(j+1)%n,n) for j in range(n)],"mirror.b0cdcf")
for s in (-1,1):
    x=vx+s*.239
    tube([(x,2.095,6.932),(x,2.095,6.899)],.038,brass,22)
    tube([(x,2.095,6.904),(x,2.095,6.796)],.012,brass,16)
    tube([(vx+s*.303,2.095,6.79),(vx+s*.332,2.095,6.79)],.028,brass,20)
tube([(vx-.31,2.095,6.79),(vx+.31,2.095,6.79)],.023,"lit.fff0cc",28)
box((vx,2.117,6.799),(.618,.014,.063),brass,.005)

# Glazed trays keep the toothbrushes, soap and pump clear of the bowl.
for s in (-1,1):
    vessel(vx+s*.357,6.628,[(.888,.063,.149),(.899,.073,.159),(.907,.071,.156),
           (.908,.066,.148),(.896,.059,.14),(.896,.0001,.0001)],lagoon,.44,36)
bottle(vx+.357,.896,6.691,.222,celadon,"SOAP",turn=-pi/2)
vessel(vx+.357,6.527,[(.896,.034,.046),(.902,.037,.05),(.921,.035,.049),
       (.927,.03,.044),(.928,.001,.001)],"solid.f0bd9b",.48,24)
lathe((vx-.357,.896,6.68),[(0,.037),(.008,.045),(.109,.049),(.118,.046),
      (.118,.042),(.019,.037),(.019,0)],porcelain,30)
ring((vx-.357,1.001,6.68),.048,.002,brass,28)
for s,c in ((-1,rose),(1,aqua)):
    x=vx-.357+s*.013
    end=V((x+s*.034,1.128,6.67))
    tube([(x,.916,6.68),(x+.013*s,.974,6.68),(x+.024*s,1.052,6.68),
          end],[.005,.009,.006,.0035],c,12)
    turn=R("Z",-.13*s)
    box(end,(.014,.036,.007),c,.003,turn)
    for j in range(5):
        box(end+turn@V((0,(j-2)*.006,-.007)),(.011,.005,.009),
            ivory if j%2 else celadon,.001,turn)
lathe((vx-.357,.896,6.543),[(0,.039),(.007,.042),(.048,.042),
      (.053,.039),(.055,.001)],porcelain,26)
lathe((vx-.357,.95,6.543),[(0,.043),(.013,.043),(.016,.04),(.016,.001)],walnut,26)

# Compact heated ladder, held clear of the architrave by four wall brackets.
for x in (4.132,4.353):
    for y in (.735,1.392):
        tube([(x,y,6.936),(x,y,6.899)],.025,brass,18)
        tube([(x,y,6.912),(x,y,6.809)],.009,brass,14)
    lathe((x,.68,6.81),[(0,.001),(.005,.013),(.015,.014),(.758,.014),
          (.767,.012),(.77,.001)],brass,16)
for j in range(8):
    y=.775+j*.088
    tube([(4.132,y,6.81),(4.353,y,6.81)],.009,silver,14)
tube([(4.132,1.416,6.81),(4.132,1.416,6.734),(4.353,1.416,6.734),
      (4.353,1.416,6.81)],.012,brass,16)
def towel(u,v):
    a=pi*max(0.,min(1.,(v-.39)/.12))
    fall=max(0.,(v-.51)/.49)
    rise=min(1.,v/.39)
    folds=.009*sin(18*u+.74*v)+.004*sin(35*u)
    return (4.146+.192*u+.003*sin(5*v+u),
            1.416-.359*(1-rise)+.018*sin(a)-(.517+.006*sin(9*u))*fall,
            6.734+.018*cos(a)+folds*(1.-rise+fall)+.002*cos(6*pi*u))
grid(32,50,towel,apricot)
for v,w,tone in ((.857,.012,linen_white),(.897,.036,linen_white),(.94,.009,teal)):
    grid(32,2,lambda u,t:V(towel(u,v+w*(t-.5)))-V((0,0,.0012)),tone,True)
for u in (.011,.989):
    tube([towel(u,j/50) for j in range(51)],.0018,stitch,6)
for i in range(17):
    p=V(towel((i+.5)/17,1.))
    tube([p,p+V((.001*sin(i),-.0165-.003*cos(i),-.002))],[.0024,.0018],linen_white,6)
