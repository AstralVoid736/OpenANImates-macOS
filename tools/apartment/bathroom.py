# Compact wet room. The higher paper band is independently recolourable;
# the splash zone and skirting stay glazed.
part("BathShell")
bath="bath.e2e1ed"
porcelain="ceramic.fff7ec"
for y,h,m in ((.659,1.318,"tile.c4dad8"),(1.347,.059,ivory),(2.188,1.624,bath)):
    box((6.565,y,5.8),(.07,h,2.4),m)
    for z in (4.625,6.965): box((5.292,y,z),(2.49,h,.07),m)
    for a,b in ((4.589,4.92),(6.,6.991)):
        box((4.054,y,(a+b)*.5),(.012,h,b-a),m)
box((4.034,2.615,5.46),(.052,.77,1.08),bath)
box((5.3,-.03,5.82),(2.6,.06,2.36),"tile.ece8d9")

# Careful contact profiles. Heights and semiaxes are in metres.
def vessel(x,z,rows,mat,exponent=.64,segments=72):
    def point(u,v):
        row=rows[round(v*(len(rows)-1))]
        y,w,d=row[:3]
        offset=row[3] if len(row)>3 else 0
        return (x+w*signed_pow(cos(tau*u),exponent),y,z+offset+d*signed_pow(sin(tau*u),exponent))
    grid(segments,len(rows)-1,point,mat,True)

def welt(x,y,z,w,d,r,mat,e=.64):
    tube([(x+w*signed_pow(cos(tau*i/96),e),y,z+d*signed_pow(sin(tau*i/96),e))
          for i in range(97)],r,mat,8)

def bottle(x,y,z,height,tone,pump=True):
    h=height
    lathe((x,y,z),[(h*a,h*b) for a,b in [(0,.011),(0,.169),(.013,.19),(.06,.206),(.593,.201),
            (.636,.188),(.685,.131),(.696,.096),(.739,.093),(.742,.01)]],tone,32)
    tube([(x,y+h*.732,z),(x,y+h*.806,z)],h*.11,gold,24)
    if pump:
        tube([(x,y+h*.797,z),(x,y+h*.928,z)],h*.044,ink,16)
        arc([(x,y+h*.925,z),(x,y+h*.957,z),(x-h*.147,y+h*.959,z),(x-h*.224,y+h*.901,z)],h*.038,ivory,14)
    else:
        tube([(x,y+h*.803,z),(x,y+h*.89,z)],h*.109,ivory,24)
    tube([(x,y+h*.18,z),(x,y+h*.526,z)],h*.206,ivory,36)
    for i,w in enumerate((.145,.089,.111)):
        box((x-.207*h,y+h*(.421-.062*i),z),(.0008,.0028,h*w),ink,.00032)

# Recessed plinth, ribbed skirt and a continuous rolled enamel rim.
part("Bath")
bx,bz=6.052,5.808
vessel(bx,bz,[(.001,.352,.829),(.014,.373,.852),(.066,.386,.878)],slate)
vessel(bx,bz,[(.041,.379,.876),(.048,.402,.899),(.078,.409,.919),(.418,.439,.948),
             (.516,.446,.957),(.54,.451,.967)],"enamel.87b8b2")
for k in range(55):
    a=1.86+k*(tau-3.72)/54
    def rib(y,w,d):
        return bx+w*signed_pow(cos(a),.64),y,bz+d*signed_pow(sin(a),.64)
    tube([rib(.085,.408,.918),rib(.105,.413,.923),rib(.484,.447,.956),rib(.512,.445,.955)],
         [.001,.006,.006,.001],"enamel.b7d9d0",8)
welt(bx,.083,bz,.411,.921,.004,gold)
welt(bx,.522,bz,.449,.961,.006,gold)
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
# Neck support, bath caddy and rolled hand towels.
cushion((bx,.591,6.664),(.201,.061,.118),"suede.7da9a9",stitch,R("X",-.45),.61)
box((6.419,1.128,6.147),(.206,.024,.684),walnut,.011)
for z in (5.879,6.415):
    arc([(6.515,1.124,z),(6.504,1.049,z),(6.384,1.061,z),(6.356,1.123,z)],.009,gold,12)
for k,(tone,h) in enumerate(((sage,.233),(rose,.193),(cream,.252))):
    bottle(6.415,1.14,5.92+k*.135,h,tone,k!=1)
for k in range(2):
    tube([(6.409,1.195+.102*k,6.297),(6.409,1.195+.102*k,6.444)],.053,["fabric.dca78a","fabric.efcb9e"][k],32)
    ring_path=[(6.409+.053*cos(tau*i/40),1.195+.102*k+.053*sin(tau*i/40),6.412) for i in range(41)]
    tube(ring_path,.003,stitch,7)

# Thermostatic tap, spout aerator, two escutcheons and a perforated rain head.
for s,col in ((-1,"enamel.5fa2cc"),(1,"enamel.e16e59")):
    z=5.22+s*.104
    for a,b,r,m in ((6.527,6.505,.05,silver),(6.51,6.401,.021,silver),(6.451,6.427,.032,gold)):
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
tube([(6.463,.814,5.22),(6.463,2.184,5.22)],.014,silver,24)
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
arc([(6.448,.804,5.273),(6.447,.323,5.394),(6.485,.434,5.618),(6.441,1.317,5.462)],.007,slate,10,36)
tube([(6.52,1.434,5.442),(6.431,1.434,5.442)],.021,gold,18)
tube([(6.441,1.309,5.462),(6.419,1.526,5.428),(6.408,1.594,5.413)],[.016,.02,.031],silver,20)
for x,r,m in ((6.408,.067,silver),(6.392,.057,porcelain)):
    bulb((x,1.609,5.415),(.018,r,r),m,32,14)
for i in range(15):
    a=tau*i/15
    bulb((6.378,1.609+.038*cos(a),5.415+.038*sin(a)),(.004,.003,.003),slate,8,4)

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
vessel(tx,4.809,[(.361,.161,.102),(.754,.209,.111),(.834,.207,.111),
        (.847,.198,.104),(.848,.001,.001)],porcelain,.32)
vessel(tx,4.809,[(.845,.207,.111),(.85,.216,.118),(.87,.216,.118),(.88,.211,.113),
        (.884,.178,.095),(.884,.001,.001)],ivory,.32)
lathe((tx,.884,4.806),[(0,.042),(.009,.042),(.012,.036),(.012,.001)],silver,32)
ring((tx,.896,4.806),.031,.0018,slate)
box((tx,.896,4.806),(.002,.003,.057),slate,.001)
vessel(tx,5.054,[(.002,.159,.246,-.076),(.023,.16,.245,-.076),(.048,.152,.246,-.079),
        (.123,.142,.235,-.083),(.177,.144,.24,-.078),(.244,.166,.251,-.062),
        (.284,.186,.268,-.026),(.348,.205,.28),(.387,.21,.293),(.401,.206,.296),
        (.413,.194,.283),(.414,.159,.242),(.403,.149,.226),(.371,.139,.212),
        (.267,.096,.142),(.247,.004,.006)],porcelain,.81)
welt(tx,.422,5.067,.177,.246,.024,ivory,.91)
vessel(tx,5.064,[(.438,.183,.264),(.441,.207,.278),(.461,.209,.282),(.473,.199,.271),
        (.477,.167,.224),(.478,.0004,.0005)],"enamel.f9f0e2",.83)
for s in (-1,1):
    tube([(tx+.09*s,.436,4.877),(tx+.09*s,.436,4.975)],.019,silver,20)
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
# Flat woven mat, narrow enough to leave the door track free.
box((5.103,.006,5.879),(.747,.012,.729),"fabric.649c9b",.005)
for i in range(4):
    for side in (-1,1):
        box((5.103,.013,5.879+side*(.29+i*.012)),(.73,.002,.005),stitch,.001)

part("Vanity")
vx=4.881
box((vx,.518,6.667),(.916,.591,.464),walnut,.016)
for y in (.378,.668):
    box((vx,y,6.424),(.886,.261,.031),sage,.012)
    for i in range(23):
        box((vx+(i-11)*.036,y,6.405),(.027,.229,.011),"enamel.90b6a8",.005)
    for s in (-1,1):
        tube([(vx+s*.081,y+.058,6.402),(vx+s*.081,y+.058,6.365)],.008,gold,12)
    tube([(vx-.104,y+.058,6.363),(vx+.104,y+.058,6.363)],.008,gold,16)
box((vx,.851,6.658),(.961,.074,.534),porcelain,.017)
vessel(vx,6.617,[(.887,.16,.11),(.889,.176,.115),(.91,.219,.146),(.96,.25,.165),
        (1.011,.256,.171),(1.025,.252,.166),(1.03,.238,.157),(1.022,.231,.15),
        (.994,.22,.141),(.941,.189,.122),(.914,.042,.034),(.914,.001,.001)],porcelain,.75)
tube([(vx,.913,6.617),(vx,.919,6.617)],.026,silver,24)
lathe((vx,.886,6.857),[(0,.032),(.018,.032),(.027,.021),(.131,.021),(.146,.016)],gold)
arc([(vx,1.021,6.857),(vx,1.203,6.857),(vx,1.162,6.693),(vx,1.082,6.693)],.016,gold,20)
tube([(vx,1.026,6.858),(vx+.067,1.058,6.848)],.008,gold,16)
for z,r,m in ((6.888,.386,gold),(6.866,.365,"mirror.b0cdcf")):
    tube([(vx,1.618,z+.014),(vx,1.618,z-.014)],r,m,72)
box((vx,2.093,6.837),(.602,.052,.098),gold,.014)
box((vx,2.091,6.781),(.558,.036,.023),"lit.fff0cc",.009)
bottle(vx+.332,.889,6.623,.199,cream)
lathe((vx-.334,.889,6.625),[(0,.041),(.008,.044),(.109,.049),(.118,.046),(.118,.042),(.02,.037)],sage)
for i,c in enumerate((rose,aqua)):
    x=vx-.34+i*.019
    tube([(x,.925,6.61),(x-.035+i*.067,1.109,6.623)],.006,c,12)
    box((x-.035+i*.067,1.114,6.614),(.015,.031,.011),ivory,.004)
# Layered linen over the heated towel rail.
for x in (4.132,4.331):
    tube([(x,1.012,6.909),(x,1.012,6.802)],.013,gold,16)
tube([(4.117,1.012,6.799),(4.351,1.012,6.799)],.012,gold,20)
def towel(u,v):
    a=pi*max(0.,min(1.,(v-.43)/.10))
    return 4.134+.197*u,.748+.264*min(1.,v/.43)+.029*sin(a)-.36*max(0.,(v-.53)/.47),6.799+.031*cos(a)+.008*sin(19*u+v)
grid(28,38,towel,"fabric.e89f82")
tube([towel(i/32,.93) for i in range(33)],.003,ivory,8)
