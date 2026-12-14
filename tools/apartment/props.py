# A wrapped-cloth speaker with recessed controls and a live diffuser.
part("DeskSpeaker")
speaker=V((-1.088,.78,-2.747))
lathe(speaker,[(0,.001),(0,.078),(.007,.088),(.022,.095),(.041,.094)],black,48)
lathe(speaker,[(.022,.094),(.031,.099),(.055,.105),(.109,.108),(.158,.103),
               (.178,.097),(.185,.091),(.189,.079)],"grille.365265",64)
lathe(speaker,[(.185,.08),(.191,.09),(.198,.088),(.201,.074),(.202,.001)],petrol,56)
ring(speaker+V((0,.027,0)),.097,.0025,gold)
ring(speaker+V((0,.181,0)),.092,.0018,black,56)
ring(speaker+V((0,.198,0)),.084,.0019,gold,56)
box(speaker+V((0,.062,.105)),(.048,.014,.003),petrol,.0014)
face_text("A O I",speaker+V((0,.062,.107)),.033,.0078,stitch)
for x,z in ((-.043,0),(.043,0),(0,0),(0,.044)):
    q=speaker+V((x,.202,z))
    lathe(q,[(0,.015),(.003,.014),(.0035,.001)],ink,18)
    if x:
        box(q+V((0,.004,0)),(.014,.001,.002),ivory)
        if x>0: box(q+V((0,.004,0)),(.002,.001,.014),ivory)
    elif z:
        ring(q+V((0,.004,0)),.006,.001,rose,20)
        tube([q+V((a,.004,a)) for a in (-.006,.006)],.00085,rose,6)
    else:
        geometry([q+V((a,.004,b)) for a,b in ((-.004,-.007),(-.004,.007),(.007,0))],[(0,1,2)],ivory)
for side in (-1,1):
    for i in range(3):
        at=speaker+V(((i-1)*.012,.202,-.042+side*.007))
        lathe(at,[(0,.002),(.001,.002),(.001,.0001)],black,12)
part("SpeakerRing")
ring(speaker+V((0,.187,0)),.09,.0041,"glow.8de4c8",64)
for i in range(3):
    bulb(speaker+V(((i-1)*.015,.113,.108)),(.003,.003,.0015),"glow.99fff0",10,6)

# Fine diamond mesh basket, folded upper rim and pressed base.
part("Wastebasket")
binbase=V((.817,0,-2.526))
lathe(binbase,[(.004,.0002),(.003,.112),(.007,.123),(.03,.126),(.031,.116),(.013,.113),(.013,.0001)],black,44)
lathe(binbase,[(.024,.122),(.367,.151)],"mesh.405665",64)
for y,r,rad in ((.018,.123,.006),(.359,.15,.004),(.374,.152,.009)):
    ring(binbase+V((0,y,0)),r,rad,black,56)
for i in range(6):
    d=V((sin(tau*i/6),0,cos(tau*i/6)))
    tube([binbase+V((0,.019,0))+.123*d,binbase+V((0,.371,0))+.151*d],.0021,blue,6)
    bulb(binbase+V((0,.359,0))+.15*d,(.004,.004,.004),silver,10,6)
ring(binbase+V((0,.368,0)),.152,.0016,silver,64)

# Compact glass brewer. Grip centre (0,.106,.121), outlet (0,.195,-.114).
# Both datums are used by the companion's hand solver and the pouring shader.
part("Pot")
graphite="enamel.273346"
brass="metal.daa273"
glaze="glass.b6ebf0"
lathe((0,0,0),[(0,.001),(0,.049),(.002,.055),(.007,.059),(.023,.059),
               (.027,.057),(.028,.052),(.028,.001)],graphite,56)
lathe((0,0,0),[(.023,.053),(.028,.057),(.036,.058),(.158,.055),(.177,.054),
               (.181,.052),(.181,.050),(.176,.051),(.033,.055),(.028,.052)],glaze,64)
for y,r,rad,mat in ((.006,.058,.0013,black),(.021,.059,.0013,brass),(.027,.056,.0013,silver),
                    (.171,.054,.0018,brass),(.176,.054,.0017,silver),(.185,.055,.0013,brass)):
    ring((0,y,0),r,rad,mat,48)
# The shader deforms the top rings of the liquid against gravity.
lathe((0,0,0),[(.028,.001),(.028,.052),(.031,.0535)]+
      [(.15,.0525*(1-i/12)) for i in range(13)],"brew.903b1e",48)
lathe((0,0,0),[(.174,.001),(.174,.054),(.177,.056),(.185,.056),
               (.189,.053),(.191,.035),(.192,.001)],graphite,52)
lathe((0,0,0),[(.191,.019),(.196,.017),(.204,.018),(.208,.014),(.208,.001)],walnut,32)
ring((0,.199,0),.0175,.001,brass)
for k in range(5):
    x=.005*(k-2)
    tube([(x,.19,-.036),(x,.192,-.036)],.00145,black,8)
# Insulated D handle with a straight 24 mm round grip and metal ferrules.
for side in [-1,1]:
    def hp(y,z):
        return (0,.106+y*side,z)
    tube([hp(.068,.045),hp(.068,.085),hp(.067,.105),hp(.064,.114),
          hp(.058,.119),hp(.05,.121)],[.012,.011,.011,.011,.0115,.012],graphite,24)
    tube([hp(.05,.121),hp(.046,.121)],.0123,brass,24)
tube([(0,.058,.121),(0,.154,.121)],.012,graphite,28)
for y in (.075,.089,.103,.117,.131):
    ring((0,y,.121),.0119,.00045,"solid.47596c",24)
# Narrow rising spout, inset dark bore and rolled lip.
tube([(0,.148,-.045),(0,.155,-.066),(0,.179,-.083),(0,.19,-.095),(0,.195,-.114)],
     [.022,.018,.012,.010,.009],silver,28)
tube([(0,.1941,-.111),(0,.195,-.114)],.0097,brass,28)
tube([(0,.195,-.114),(0,.1952,-.11465)],.0072,ink,24)
for s in [-1,1]:
    for j in range(9):
        y=.049+.012*j
        w=.008 if j%2==0 else .004
        r=.058-.003*(y-.036)/.122
        tube([(s*r,y,-w*.5),(s*r,y,w*.5)],.00058,ivory,6)
    box((s*.059,.014,0),(.001,.002,.013),aqua,.00035)
part("Stream")
tube([(0,-i/16,0) for i in range(17)],.0038,"liquid.8f4327",9)

# Low fired-stoneware bowl with four scallops in the rim, not a solid cylinder.
part("Ashtray")
dish=[(.001,.001),(.001,.047),(.003,.055),(.018,.062),(.03,.062),
      (.032,.059),(.032,.054),(.029,.052),(.017,.046),(.009,.04),(.008,.001)]
def ash_bowl(u,v):
    y,r=dish[round(v*(len(dish)-1))]
    a=tau*u
    notch=max(0,cos(a*4))**25
    return (r*cos(a),y-notch*max(0,y-.021),r*sin(a))
grid(96,len(dish)-1,ash_bowl,"ceramic.416375",True)
ring((0,.017,0),.062,.0012,gold)
ring((0,.01,0),.04,.0012,silver)
ring((0,.009,0),.029,.0007,gold,56)
for j in range(8):
    a=tau*j/8
    d=V((cos(a),0,sin(a)))
    tube([d*r+V((0,.0088,0)) for r in (.012,.023)],.0008,stitch,7)
part("Stub")
# Same origin as the held filter. The room batches the occupied slots.
tube([(0,0,0),(0,0,-.019)],.00425,"solid.c39164",14)
tube([(0,0,-.018),(0,0,-.023)],.0041,ivory,14)
tube([(0,0,-.022),(.0006,0,-.026)],[.0042,.0038],"solid.726d71",12)
for i in range(3):
    bulb((.0028*cos(i*2),.0029*sin(i*2),-.0254),(.0018,.0016,.0014),"solid.aca298",8,5)

# Flip-top pocket lighter, local origin centred on the stamped case.
part("Lighter")
box((0,-.006,0),(.039,.042,.016),silver,.005,segments=5)
box((0,-.006,.008),(.033,.034,.0013),"enamel.215569",.0006)
box((0,-.006,.0088),(.014,.014,.001),gold,.0004,R("Z",pi/4))
for q in (-1,1):
    box((q*.0145,-.006,.00882),(.00065,.032,.00036),gold)
    box((0,-.006+q*.0155,.00882),(.029,.00065,.00036),gold)
    box((q*.006,-.006,.0094),(.005,.005,.0003),petrol,0,R("Z",pi/4))
box((0,.018,0),(.031,.01,.013),black,.002)
box((.007,.023,0),(.015,.014,.014),silver,.002)
for side in (-1,1):
    for row in range(2):
        for col in range(3):
            bulb((.003+col*.004,.02+row*.005,side*.007),(.0013,.0013,.0004),ink,8,4)
tube([(-.007,.023,-.006),(-.007,.023,.006)],.0053,black,20)
for i in range(16):
    x,y=-.007+.0051*cos(i*tau/16),.023+.0051*sin(i*tau/16)
    tube([(x,y,-.0048),(x,y,.0048)],.00056,silver,5)
for i in range(5):
    tube([(-.019,.015,-.0065+i*.0026),(-.019,.015,-.004+i*.0026)],.0026,gold if i%2 else silver,12)
part("Lid")
box((0,.025,0),(.039,.019,.016),silver,.004,segments=4)
box((0,.0165,0),(.038,.0019,.0161),gold,.0008)
part("Flame")
for color,scale in (("flame.ffac55",1.),("flame.fff5bc",.55)):
    lathe((.007,.03,0),[(h*scale,r*scale) for h,r in ((0,.001),(.005,.005),(.012,.006),(.022,.003),(.031,.0001))],color,14)

# Fictional vintage band and folded paper seal; all lettering replaced by a foil sunburst.
part("Pack")
box((0,-.0138,0),(.057,.0624,.024),ivory,.0028)
box((0,.03,-.0114),(.057,.026,.0018),"solid.782f35",.0008)
for side in (-1,1):
    box((side*.0277,.03,0),(.0018,.026,.023),"solid.a9403c",.0008)
    box((side*.0262,.029,0),(.001,.024,.021),gold,.0004)
for row in (-1,1):
    for column in range(-2,3):
        if row==1 and column==0:
            continue
        x,z=column*.0098,row*.005
        top=.04+.0006*((column+row)%3)
        tube([(x,.016,z),(x,top,z)],.00425,"solid.d39857",14)
        tube([(x,top,z),(x,top+.0007,z)],.0037,ivory,14)
box((0,-.031,0),(.0572,.017,.0242),"solid.782f35",.0014)
for s in (-1,1):
    box((s*.027,-.010,.0121),(.001,.054,.0005),gold)
    box((s*.012,.011,.0124),(.03,.009,.0006),"solid.a9403c",0,R("Z",s*.36))
    box((s*.012,.006,.0126),(.033,.0015,.0006),gold,0,R("Z",s*.43))
for h in (-.039,-.022,.0167): box((0,h,.0124),(.054,.0012,.0007),gold)
for i in range(12):
    a=tau*i/12
    box((.008*cos(a),-.009+.008*sin(a),.0123),(.005,.001,.0005),walnut,0,R("Z",a))
bulb((0,-.009,.0125),(.005,.005,.001),gold,24,10)
for i in range(6):
    box((.02862,-.021+.0025*i,.0002),(.00035,.00068,.015-i*.001),walnut)
for i in range(16):
    box((-.019+.00235*i,-.028,-.0124),(.00065+.00023*(i%3),.011,.00033),ink)
for x in (-.022,.022):
    box((x,-.008,.01235),(.0008,.029,.0004),stitch)
part("PackLid")
box((0,.0308,.0119),(.0575,.027,.0019),"solid.a9403c",.0008)
box((0,.0442,0),(.0575,.0018,.025),"solid.a9403c",.0007)
box((0,.021,.013),(.055,.0012,.0007),gold)
box((-.014,.0452,0),(.016,.0009,.025),teal)
box((-.014,.0403,.013),(.016,.009,.00065),teal)
for side in (-1,1):
    box((side*.027,.0306,.013),(.001,.024,.0005),gold)
part("Stick")
tube([(0,0,0),(0,0,-.022)],.00425,"solid.d39857",16)
tube([(0,0,-.02),(0,0,-.086)],.0041,"pages.fff6df",24)
tube([(0,0,0),(0,0,.00025)],.0036,"solid.e8d4a9",20)
for z in (-.018,-.021): tube([(0,0,z),(0,0,z-.0009)],.0043,gold,16)
part("Ember")
tube([(0,0,-.084),(0,0,-.088)],.00428,"ember.ff6f3a",14)
tube([(0,0,-.087),(0,0,-.091)],[.0042,.0038],"solid.898487",14)
part("Smoke")
# A single ribbon. The emitter trail supplies a moving centre for each row.
grid(4,36,lambda u,v:((u-.5)*(.009+.065*v),.34*v,0.),"mist.d4e5ec")
part("LeftGrip")
# Left hand cradles the metal case; leave the top edge free to hinge.
wrist((-.041,-.02,.04),(-.061,-.038,.088))
bulb((-.032,-.012,.023),(.026,.043,.039),skin,18,12,R("Y",.18))
for i in range(4):
    y=.008-.016*i
    finger([(-.037,y,.002),(-.025,y,-.021),(.005,y,-.019),(.021,y,-.006),(.024,y,.006)],.0084-.0004*i)
finger([(-.042,.002,.048),(-.028,.017,.033),(-.012,.017,.018),(.002,.009,.014)],.0101)

# Filter between index and middle fingers. The thumb rests against the curled
# ring finger, away from the stick. Local +X runs toward the right wrist.
part("StickGrip")
wrist((.094,-.046,.026),(.132,-.078,.058))
bulb((.069,-.027,.016),(.05,.037,.022),skin,24,16,R("Z",-.54))
for sign,tip in ((1,-.024),(-1,-.032)):
    finger([(.047,sign*.010-.005,.005),(.022,sign*.011,.002),
            (.001,sign*.0125,0),(tip,sign*.018,-.003)],.0091)
    bulb((tip+.005,sign*.017,.003),(.006,.0044,.0016),nail,12,7)
for i in range(2):
    x,y=.047+.01*i,-.028-.015*i
    finger([(x,y,.011),(x-.025,y-.006,.005),(x-.029,y-.008,-.013),
            (x-.012,y-.007,-.021)],.0087-.0008*i)
finger([(.088,-.023,-.003),(.075,-.014,-.023),(.053,-.017,-.029),
        (.038,-.023,-.024)],.0104)

# Opposite hand holds the lower half, leaving the lid and filters exposed.
part("PackGrip")
wrist((-.046,-.034,.028),(-.073,-.064,.065))
bulb((-.044,-.018,.012),(.021,.042,.032),skin,22,14,R("X",-.26))
for i in range(4):
    y=.008-.015*i
    finger([(-.042,y,.002),(-.035,y,-.014),(-.012,y,-.021),
            (.014-i*.004,y,-.019),(.028-i*.004,y,-.011)],.0082-.00044*i)
finger([(-.049,-.015,.031),(-.033,.001,.031),(-.019,.009,.023),
        (-.002,.007,.021)],.0101)
bulb((-.008,.009,.028),(.006,.004,.0014),nail,10,6)
