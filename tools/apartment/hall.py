# Continuous south wing. A seated viewer faces +X, with the two doors to the left.
# Each partition has two skins and a real recess for the sliding leaf.
def pocket(bath):
    name="BathDoor" if bath else "StudioDoor"
    base=V((4,0,5.46) if bath else (0,0,3))
    turn=R("Y",pi/2 if bath else 0)
    def board(x,y,z,w,h,d,m,r=.004):
        box(base+turn@V((x,y,z)),(w,h,d),m,r,turn)
    part("DoorTrim")
    for s in (-1,1):
        for side in (-1,1):
            board(side*.556,1.121,.064*s,.069,2.242,.058,ash,.008)
            board(side*.531,1.107,.097*s,.009,2.214,.01,gold,.002)
        board(0,2.237,.066*s,1.184,.084,.066,walnut,.011)
        board(0,2.257,.102*s,1.19,.018,.011,ash)
    # Rebated jamb and continuous guides. The adjacent room is culled
    # when shut, so even a grazing ray must end inside the pocket.
    board(.539,1.117,0,.036,2.234,.115,walnut)
    board(0,2.228,0,1.125,.054,.12,ink)
    board(0,.004,0,1.125,.008,.155,ash,.002)
    board(0,.008,0,1.07,.004,.014,gold,.001)
    for s in (-1,1):
        board(-.576,1.115,.029*s,.034,2.23,.023,walnut,.002)
    board(-1.596,1.115,0,.03,2.23,.11,walnut)
    part(name)
    board(-.031,1.107,0,1.125,2.204,.038,walnut,.004)
    for s in (-1,1):
        board(0,1.115,.021*s,.985,2.08,.01,"wood.e1b589")
        for y,h in ((.489,.722),(1.524,1.207)):
            board(0,y,.026*s,.788,h,.009,walnut)
            board(0,y,.03*s,.754,h-.035,.008,"solid.accecd" if bath else "wood.eec292")
            if bath:
                for j in range(11):
                    board((j-5)*.064,y,.035*s,.012,h-.064,.004,ivory,.0016)
        board(.458,1.06,.029*s,.056,.218,.019,gold,.012)
        board(.458,1.06,.038*s,.041,.203,.004,ink,.01)
        board(.466,1.06,.041*s,.016,.176,.004,walnut,.002)
        board(.477,1.06,.042*s,.006,.178,.006,gold,.002)

pocket(False)
pocket(True)
part("HallFloor")
box((0,-.067,6.4),(8,.066,6.8),walnut)
for i in range(32):
    z=3+(i+.5)*.2125
    x=-4.
    while x<3.999:
        w=min(4-x,1.67 if x>-4 else (.44,.89,1.27,1.63)[i%4])
        box((x+w/2,-.019,z),(w-.001,.038,.212),rng.choice(("wood.e6ba95","wood.edc9a4","wood.e1b187","wood.eabe93")),.0017,segments=1)
        x+=w
part("Roof")
box((0,3.04,6.4),(8,.08,6.8),"plaster.fff4e5")
box((5.3,3.04,5.),(2.6,.08,4),"plaster.fff8ef")

# Paint tags carry room identity into the workbench, even on shared partitions.
part("HallShell")
hall="hall.dbe7dc"
for s in (-1,1):
    box((s*2.27,1.5,3.054),(3.46,3,.012),hall)
    box((s*2.28,.071,3.077),(3.395,.142,.036),ivory,.005)
box((0,2.615,3.034),(1.08,.77,.052),hall)
box((-3.97,1.5,6.4),(.06,3,6.8),hall)
# One continuous paper-cut landscape in three shallow oak shadow boxes.
for i in (-1,0,1):
    x=2.302+.524*i
    box((x,1.62,3.073),(.484,.793,.028),walnut,.006)
    box((x,1.62,3.087),(.456,.759,.012),"fabric.f6e4cb",.002)
    for s in (-1,1):
        box((x+s*.235,1.62,3.096),(.02,.799,.062),ash,.004)
        box((x,1.62+.389*s,3.096),(.45,.021,.062),ash,.004)
    if i==0:
        tube([(x+.036,1.737,3.093),(x+.036,1.737,3.101)],.155,"solid.e58960",48)
    for layer,tone in enumerate(("solid.d6ae86","solid.83a59c","solid.416471")):
        def hillside(u,v):
            px=x+(u-.5)*.452
            d=px-2.302
            ridge=(1.833-.48*abs(d+.332)+.014*cos(40*d)+.009*sin(73*d),
                   1.712-.29*abs(d-.506)+.038*sin(d*11+.5)+.011*cos(30*d),
                   1.41-.057*sin(6*d-.65)+.016*cos(d*19))[layer]
            return px,1.239+v*(ridge-1.239),3.105+.006*layer
        grid(44,3,hillside,tone)
    for j in range(3):
        box((x-.055+.047*j,1.307+.022*j,3.119),(.142-.017*j,.003,.002),stitch)
# Three floor-to-ceiling lights in a real opening, with separate seals,
# glazing beads, an oak reveal and gathered curtains clear of the armrests.
for lo,hi in ((-4.,-1.02),(3.48,4.)):
    box(((lo+hi)/2,1.5,9.77),(hi-lo,3,.06),hall)
box((1.23,.09,9.77),(4.5,.18,.06),hall)
box((1.23,2.85,9.77),(4.5,.30,.06),hall)
for y in (.19,2.69):
    box((1.23,y,9.737),(4.62,.092,.146),ash,.009)
    box((1.23,y,9.687),(4.606,.037,.058),ivory,.006)
for i in range(4):
    x=-1.02+1.5*i
    box((x,1.44,9.751),(.075,2.446,.108),ivory,.007)
    box((x,1.44,9.691),(.052,2.425,.017),ash,.005)
    if i==3: break
    for s in (-1,1):
        box((x+.75+.705*s,1.44,9.746),(.018,2.41,.039),ink,.004)
        box((x+.75,1.44+1.196*s,9.746),(1.4,.022,.039),ink,.004)
    quad([(x+.045,2.635,9.752),(x+1.455,2.635,9.752),
          (x+1.455,.245,9.752),(x+.045,.245,9.752)],"glass.b6deeb")
box((1.23,.178,9.697),(4.68,.056,.218),ash,.012)
tube([(-1.372,2.78,9.548),(3.83,2.78,9.548)],.018,gold,20)
for side in (-1,1):
    x=1.23+side*2.568
    tube([(x,2.78,9.746),(x,2.78,9.715)],.044,walnut,20)
    tube([(x,2.78,9.72),(x,2.78,9.548)],.012,gold,14)
    tube([(x-.014,2.78,9.548),(x+.014,2.78,9.548)],.025,walnut,18)
    bulb((x+side*.046,2.78,9.548),(.03,.033,.033),gold,18,8)
part("HallCurtains")
for side in (-1,1):
    def gather(u,v):
        a=tau*(5*u+.047*sin(v*6+u*5))
        x=1.23+side*(2.49-u*(.422+.213*v+.064*sin(v*pi*2)))
        return x,2.731-2.673*v+.012*v*cos(a),9.557+.051*sin(a)+.008*sin(2*a)-.021*v
    grid(96,39,gather,"fabric.85aea8",side>0)
    tube([gather(i/96,.977) for i in range(97)],.004,stitch,7)
    for i in range(6):
        x=1.23+side*(2.49-.422*i/5)
        tube([(x,2.78+.027*cos(j*tau/20),9.548+.027*sin(j*tau/20))
              for j in range(21)],.004,walnut,7)
        tube([(x,2.756,9.548),gather(i/5,0.)],.005,walnut,8)
part("HallShell")
box((0,.07,9.725),(7.88,.14,.034),ivory,.005)
box((-3.922,.07,6.4),(.036,.14,6.65),ivory,.005)
for a,b in [(3.,3.18),(4.5,4.92),(6.,9.77)]:
    box((3.946,1.5,(a+b)*.5),(.012,3,b-a),hall)
    box((3.923,.07,(a+b)*.5),(.037,.14,b-a),ivory,.006)
for z,w,h in ((3.84,1.32,2.39),(5.46,1.08,2.23)):
    box((3.966,(3+h)*.5,z),(.052,3-h,w),hall)
for s in (-1,1):
    for y,h,w,m in ((2.93,.137,.067,ivory),(2.85,.024,.044,ash)):
        box((0,y,6.4+3.309*s),(7.86,h,w),m,.004)
        box((3.906*s,y,6.4),(w,h,6.63),m,.004)

# A short sunken vestibule ends at the exterior door.
part("EntryFloor")
entry="entry.f8e4d1"
box((4.63,-.03,3.82),(1.26,.06,1.64),"ceramic.c6bcae")
part("EntryShell")
box((4.624,1.5,3.087),(1.37,3,.186),entry)
box((4.624,1.5,4.543),(1.37,3,.086),entry)
box((5.245,1.5,3.84),(.09,3,1.42),entry)
box((3.995,2.69,3.84),(.174,.62,1.33),entry)
for side in (-1,1):
    box((3.94,1.191,3.84+.667*side),(.067,2.382,.076),ash,.009)
    box((4.611,.065,3.84+.641*side),(1.13,.13,.039),ivory,.006)
box((3.94,2.39,3.84),(.073,.081,1.403),ash,.012)
part("Entrance")
box((5.159,1.137,3.84),(.12,2.274,1.094),walnut,.018)
box((5.076,1.117,3.84),(.064,2.231,.977),"solid.527477",.014)
for z in [3.503,3.728,3.953,4.178]:
    box((5.043,1.13,z),(.004,2.127,.211),"solid.5c8181",.0018)
for y in (.16,.904,1.899,2.089):
    box((5.038,y,3.84),(.007,.012,.893),gold,.003)
for y,r,m in [(1.485,.023,gold),(1.485,.011,black),(1.17,.029,gold),(.93,.029,gold)]:
    z=3.84 if y>1.3 else 4.231
    tube([(5.04,y,z),(5.016 if m==black else 5.024,y,z)],r,m,20)
arc([(5.028,1.034,4.23),(4.968,1.034,4.23),(4.964,1.034,4.196),(4.971,1.034,4.062)],.015,gold,16)
box((4.551,.012,3.84),(.648,.024,.94),"fabric.977356",.011)
for s in (-1,1):
    box((4.551,.025,3.84+s*.391),(.59,.004,.014),stitch,.001)
# Shallow oak key rail with rounded hooks, against the inside return.
box((4.542,1.45,3.206),(.808,.123,.048),walnut,.011)
for k in range(4):
    x=4.26+k*.188
    arc([(x,1.43,3.228),(x,1.395,3.272),(x,1.412,3.298),(x,1.469,3.282)],.008,gold)
    bulb((x,1.468,3.282),(.013,.014,.013),ash,12,8)

# The cabinet is seen end-on as soon as the bathroom door slides open.
# Return the veneer around the ends and set the doors inside a walnut reveal.
part("MediaUnit")
lacquer="enamel.477474"
bronze="metal.c79a61"
charcoal="metal.353c48"
pearl="enamel.faf1e4"
for z in (6.34,8.56):
    for x in (3.492,3.811):
        foot=V((x-.027 if x<3.6 else x+.027,.008,z+(.038 if z>7 else -.038)))
        tube([(foot.x,0,foot.z),foot],.023,ink,16)
        head=V((x,.139,z))
        tube([foot,foot.lerp(head,.06),foot.lerp(head,.27),head],
             [.024,.027,.028,.046],walnut,16)
        tube([foot.lerp(head,.05),foot.lerp(head,.23)],[.028,.029],bronze,16)
box((3.655,.113,7.45),(.393,.032,2.411),walnut,.008)
box((3.654,.139,7.45),(.514,.046,2.608),ash,.014)
box((3.654,.561,7.45),(.513,.036,2.596),walnut,.009)
box((3.654,.574,7.45),(.526,.03,2.63),ash,.013)
box((3.397,.556,7.45),(.004,.004,2.565),bronze,.001)
for z in (6.169,6.916,7.984,8.731):
    box((3.659,.3525,z),(.493,.381,.036),walnut,.007)
for side in (-1,1):
    z=7.45+side*.904
    box((3.897,.3525,z),(.018,.381,.712),walnut)
    box((3.444,.352,z),(.054,.369,.693),walnut,.005)
    box((3.416,.352,z),(.033,.355,.671),lacquer,.009)
    # A shorter tambour panel leaves a quiet open field around each pull.
    for j in range(10):
        box((3.403,.352,z+side*(.314-.038*j)),(.031,.354,.028),"wood.ce976b",.009)
    for s in (-1,1):
        box((3.397,.352+s*.153,z-side*.204),(.006,.006,.225),bronze,.002)
    at=z-side*.236
    for y in (.308,.396):
        tube([(3.405,y,at),(3.388,y,at),(3.374,y,at)],[.017,.014,.007],bronze,16)
    tube([(3.373,.287,at),(3.373,.417,at)],.009,bronze,16)
    tube([(3.373,.305,at),(3.373,.399,at)],.0097,walnut,16)
# Back panel with an open cable chase behind the upper bay.
box((3.897,.272,7.45),(.019,.22,1.032),walnut)
box((3.924,.462,7.45),(.03,.17,.248),charcoal,.006)
for side in (-1,1):
    box((3.897,.462,7.45+side*.318),(.019,.161,.395),walnut)
box((3.675,.351,7.45),(.456,.024,1.032),ash,.006)
box((3.45,.347,7.45),(.008,.003,1.012),walnut,.001)

# Shadow gap, book-matched oak backboard and two narrow banks of battens.
part("Television")
box((3.931,1.642,7.45),(.017,2.144,2.584),walnut,.005)
for side in (-1,1):
    box((3.916,1.651,7.45+.543*side),(.024,2.104,1.082),"wood.bd8a69",.006)
    for j in range(5):
        box((3.903,1.651,7.45+side*(1.111+j*.039)),(.044,2.104,.027),ash,.006)
    box((3.899,1.651,7.45+side*1.091),(.011,2.104,.006),bronze,.002)
    box((3.899,1.651+1.057*side,7.45),(.049,.01,2.582),walnut,.004)
    # Twin rails bolt the shallow electronics housing to the panel.
    box((3.878,1.515,7.45+.352*side),(.069,.78,.062),black,.008)
box((3.814,1.498,7.45),(.085,.961,1.84),charcoal,.039)
box((3.767,1.515,7.45),(.061,1.303,2.288),black,.016)
box((3.742,1.515,7.45),(.018,1.294,2.276),"metal.6f7781",.008)
box((3.737,1.515,7.45),(.014,1.289,2.269),"enamel.171d2d",.005)
# The glass and its UVs coincide with the picking plane in tv/lampa.rs.
quad([(3.729,2.145,6.33),(3.729,2.145,8.57),(3.729,.885,8.57),(3.729,.885,6.33)],"television.1e2635")
box((3.733,.869,7.45),(.017,.017,2.271),charcoal,.004)
box((3.726,.859,7.45),(.013,.003,2.238),bronze,.001)
box((3.742,.849,7.45),(.033,.021,.108),"enamel.191f30",.008)
tube([(3.727,.85,7.469),(3.723,.85,7.469)],.005,black,14)
box((3.724,.85,7.438),(.003,.0035,.022),"glow.9edbc8",.001)
for side in (-1,1):
    for k in range(12):
        box((3.766,2.167,7.45+side*(.41+.042*k)),(.014,.002,.029),charcoal,.001)
    for y in (1.019,1.94):
        tube([(3.768,y,7.45+1.143*side),(3.768,y,7.45+1.145*side)],.006,charcoal,12)

# Turned sections face the sofa (-X). A recessed cone can reverse in depth
# while the suspension and surround keep their own circular edges.
def driver(y,z,sections,tone,n=32):
    def profile(u,v):
        x,r=sections[round(v*(len(sections)-1))]
        return x,y+r*cos(u*tau),z+r*sin(u*tau)
    grid(n,len(sections)-1,profile,tone,True)

part("MediaUnit")
for side in (-1,1):
    z=7.45+side*1.026
    for dz in (-.058,.058):
        box((3.586,.595,z+dz),(.163,.012,.022),ink,.004)
    box((3.586,.726,z),(.214,.252,.183),walnut,.014)
    box((3.479,.726,z),(.017,.232,.164),charcoal,.008)
    for y,r in ((.683,.068),(.792,.032)):
        def diaphragm(rows,tone):
            driver(y,z,[(3.469+depth*r,r*radius) for depth,radius in rows],tone,36)
        diaphragm([(.04,1.),(-.048,1.),(-.094,.967),(-.097,.882)],bronze)
        diaphragm([(-.09,.887),(-.18,.83),(-.212,.76),(-.17,.69),(-.106,.64)],"solid.1b2130")
        diaphragm([(-.106,.64),(-.068,.43),(-.035,.2),(-.033,.001)],"solid.b6c5bd")
        diaphragm([(-.054,.318),(-.162,.26),(-.204,.18),(-.222,.001)],black)
    for dz in (-.068,.068):
        for y in (.626,.826):
            tube([(3.471,y,z+dz),(3.469,y,z+dz)],.0035,silver,10)

# Curved textile front with a walnut cap at either end and a top control strip.
for side in (-1,1):
    box((3.576,.595,7.45+side*.496),(.104,.012,.139),black,.004)
box((3.577,.656,7.45),(.153,.113,1.365),charcoal,.038)
box((3.554,.657,7.45),(.128,.104,1.327),"grille.434b55",.04)
for side in (-1,1):
    box((3.565,.656,7.45+side*.672),(.175,.114,.023),walnut,.011)
    box((3.565,.656,7.45+side*.66),(.163,.106,.005),bronze,.002)
box((3.577,.712,7.45),(.061,.007,.256),black,.003)
for i in range(-2,3):
    z=7.45+i*.044
    tube([(3.577,.714,z),(3.577,.718,z)],.015,charcoal,16)
    if abs(i)==2:
        box((3.577,.719,z),(.002,.001,.012),ivory)
        if i>0: box((3.577,.719,z),(.012,.001,.002),ivory)
    else:
        for j in (-1,1):
            box((3.577,.719,z+j*.003),(.011,.001,.002),silver,0,R("Y",-.49*i*j))
driver(.656,7.965,[(3.492,.033),(3.484,.034),(3.468,.031),(3.466,.029),(3.466,.0001)],bronze)
tube([(3.466,.656,7.965),(3.464,.656,7.965)],.026,charcoal,28)
box((3.463,.675,7.958),(.002,.009,.002),ivory,0,R("X",-.37))
box((3.489,.656,7.45),(.007,.033,.143),"enamel.192135",.003)
for i in range(5):
    box((3.485,.656,7.45+(i-2)*.012),(.003,.005+.004*(2-abs(i)),.004),"glow.b5ddd9",.001)
plant(3.66,.589,8.663,.51)

# Horizontal console. The pair of shells wraps a recessed graphite spine.
part("Console")
for side in (-1,1):
    box((3.612,.37,7.45+side*.176),(.231,.014,.036),black,.005)
vessel(3.606,7.45,[(.377,.001,.001),(.377,.141,.217),(.381,.162,.237),
    (.39,.173,.253),(.401,.176,.26),(.406,.174,.259),(.408,.142,.222)],pearl,.236,56)
box((3.615,.442,7.45),(.32,.08,.473),black,.022)
vessel(3.606,7.45,[(.477,.135,.213),(.477,.173,.253),(.48,.178,.261),
    (.489,.178,.262),(.493,.175,.259),(.51,.137,.216),(.512,.126,.206),
    (.512,.001,.001)],pearl,.236,56)
# Intake louvers, optical slot, power ring and two recessed connectors.
for j in range(21):
    box((3.455,.441,7.426+.011*j),(.013,.054,.005),charcoal,.002,R("Y",.38))
box((3.454,.453,7.311),(.006,.007,.137),silver,.002)
box((3.451,.453,7.311),(.003,.004,.132),"solid.111827",.001)
for i in range(2):
    z=7.32+.038*i
    box((3.455,.425,z),(.007,.012,.026),"metal.7d8a95",.003)
    box((3.451,.425,z),(.004,.008,.021),ink,.002)
    box((3.4485,.425,z),(.002,.003,.014),aqua)
driver(.428,7.27,[(3.456,.012),(3.451,.012),(3.449,.009),(3.449,.0001)],silver,20)
tube([(3.449,.428,7.27),(3.447,.428,7.27)],.008,lacquer,16)
for side in (-1,1):
    box((3.616,.443,7.45+.237*side),(.226,.046,.006),"grille.455161",.003)
box((3.541,.513,7.45),(.017,.002,.071),lacquer,.001)
arc([(3.768,.443,7.488),(3.825,.443,7.488),(3.837,.408,7.443),(3.92,.408,7.443)],.005,ink)

# Charging cradles pitch the pads towards the player. All face controls are
# placed in pad coordinates, with the grips bent down around the dock.
def gamepad(z,shell,accent):
    pivot=V((3.552,.248,z))
    pitch=R("Z",.55)
    def at(x,y,dz):
        return pivot+pitch@V((x,y,dz))
    box((3.555,.172,z),(.156,.02,.194),charcoal,.009)
    box((3.573,.194,z),(.087,.034,.116),black,.012)
    box((3.565,.213,z),(.074,.03,.099),charcoal,.01,pitch)
    box((3.476,.172,z),(.003,.004,.035),accent,.001)
    # Continuous waist across the two palm shells.
    rows=[(-.023,.008,.035),(-.021,.028,.068),(-.014,.038,.083),
          (0,.043,.09),(.013,.04,.088),(.02,.032,.082),(.021,.026,.076),(.021,.001,.002)]
    def housing(u,v):
        h,d,w=rows[round(v*(len(rows)-1))]
        x=d*signed_pow(cos(u*tau),.56)
        t=signed_pow(sin(u*tau),.56)
        return at(x-.006*(1.-t*t),h,w*t)
    grid(40,len(rows)-1,housing,shell,True)
    for s in (-1,1):
        path=[at(x,h,s*w) for x,h,w in ((-.086,-.015,.084),(-.082,-.012,.084),
               (-.07,-.009,.081),(-.04,-.006,.072),(-.01,-.005,.064),(.014,-.006,.061))]
        tube(path[:4],[.005,.012,.016,.02],accent,18)
        tube([path[3].lerp(path[2],.1),*path[3:]],[.019,.021,.024,.021],shell,18)
        box(at(.035,-.009,s*.058),(.024,.022,.036),black,.008,pitch)
        box(at(.038,.009,s*.058),(.013,.009,.038),charcoal,.004,pitch)
        # Recessed sockets and dished, rubber edged thumb caps.
        def stick(rows,mat):
            def point(u,v):
                h,r=rows[round(v*(len(rows)-1))]
                return at(-.015+r*cos(tau*u),h,s*.034+r*sin(tau*u))
            grid(20,len(rows)-1,point,mat,True)
        stick([(.019,.017),(.023,.016),(.025,.013),(.023,.008)],charcoal)
        stick([(.021,.008),(.032,.006),(.034,.012),(.038,.013),(.04,.011),(.038,.006),(.038,.0001)],ink)
        box(at(.016,.022,s*.032),(.005,.004,.011),black,.0015,pitch)
    box(at(.011,.021,0),(.032,.006,.047),charcoal,.003,pitch)
    tube([at(-.018,.02,0),at(-.018,.024,0)],.006,accent,16)
    for i in range(4):
        angle=i*pi/2
        x=.009+.012*cos(angle)
        d=.061+.012*sin(angle)
        tube([at(x,.019,d),at(x,.024,d),at(x,.027,d)],[.0057,.0056,.0048],(rose,aqua,blue,gold)[i],12)
        box(at(x,.024,-d),(.014,.007,.01),black,.002,pitch@R("Y",angle))
gamepad(7.284,pearl,lacquer)
gamepad(7.616,lacquer,pearl)

# Slim cases frame the pads. The covers use the apartment's own printed art.
part("MediaUnit")
for side,cover in ((-1,1),(1,3)):
    z=7.45+side*.383
    box((3.515,.245,z),(.025,.166,.134),ink,.004)
    illustration([(3.501,.322,z-.062),(3.501,.322,z+.062),
                  (3.501,.168,z+.062),(3.501,.168,z-.062)],cover,.805)
    for j in range(4):
        d=z+side*(.077+j*.015)
        box((3.581,.243,d),(.135,.162,.014),(petrol,rose,ivory,blue)[j],.002)
        for y in (.183,.306):
            box((3.512,y,d),(.003,.004,.011),bronze,.001)

part("HallLights")
def pendant(x,z,drop,r,style="bell"):
    lathe((x,3,z),[(-.052,0),(-.052,.052),(-.04,.07),(0,.07),(0,0)],gold)
    tube([(x,2.955,z),(x,3-drop,z)],.006,walnut,10)
    y=3-drop
    if style=="saucer":
        # Two spun shades bounce light onto the porcelain underside.
        lathe((x,y,z),[(-.188,.31),(-.21,.433),(-.203,.44),(-.187,.439),(-.158,.408),
              (-.136,.343),(-.098,.213),(-.076,.206)],lacquer,64)
        lathe((x,y,z),[(-.107,.327),(-.098,.333),(-.087,.327),(-.072,.281),
              (-.054,.151),(-.008,.072),(.031,.041),(.034,.012)],ivory,56)
        for h,a in ((-.205,.437),(-.101,.329)):
            ring((x,y+h,z),a,.004,bronze,56)
        lathe((x,y,z),[(.023,.039),(.047,.036),(.051,.021),(.109,.015),(.11,.005)],walnut,24)
        lathe((x,y,z),[(-.216,.001),(-.214,.196),(-.197,.298),(-.178,.32),(-.147,.32)],"lit.fff0d6",56)
        return
    if style=="opal":
        lathe((x,y,z),[(-.086,.226),(-.08,.258),(-.071,.264),(-.014,.264),
              (-.006,.255),(.008,.123),(.094,.082),(.135,.076)],ivory,48)
        ring((x,y-.069,z),.262,.004,bronze,48)
        lathe((x,y,z),[(-.105,.001),(-.103,.152),(-.095,.212),(-.084,.233),(-.078,.234)],"lit.f5faff",48)
        return
    lathe((x,y,z),[(-r*.53,r),(-r*.51,1.02*r),(-r*.36,.99*r),(-r*.03,.68*r),
                    (r*.21,.19*r),(r*.34,.17*r),(r*.34,0)],"enamel.f2ba82",48)
    ring((x,y-.513*r,z),r,.008,gold,56)
    bulb((x,y-.497*r,z),(.98*r,r*.21,.98*r),"lit.ffe8b6",40,12)
for spec in ((1.81,7.44,.34,.439,"saucer"),(-1.568,6.252,.63,.286),(-2.51,9.06,.37,.22),
             (4.468,3.83,.13,.173),(5.218,5.84,.18,.264,"opal"),(.09,4.423,.2,.24)):
    pendant(*spec)

for i,(x,z) in enumerate(((.84,3.088),(-.84,3.088),(4.23,3.208),(3.912,4.718))):
    at=V((x,1.14,z))
    turn=R("Y",-pi/2 if i==3 else 0)
    part("HallShell" if i!=2 else "EntryShell")
    for d,w,h,t,m in ((-.019,.142,.159,.022,ivory),(-.007,.106,.124,.006,gold),
                      (-.004,.095,.113,.005,ink)):
        box(at+turn@V((0,0,d)),(w,h,t),m,.008,turn)
    part("HallRockers")
    box(at,(.087,.105,.018),ivory,.005,turn)
    box(at+turn@V((0,.027,.009)),(.031,.005,.002),gold,.001,turn)

# Corner workbench with two trestles, a cutting mat and sample rack.
part("Workbench")
for side in (-1,1):
    x=-2.51+.742*side
    for s in (-1,1):
        tube([(x,.014,9.292+s*.311),(x,.795,9.292+s*.104)],[.039,.044],walnut,16)
        tube([(x,0,9.292+s*.313),(x,.021,9.292+s*.313)],.039,ink,16)
        tube([(x,.015,9.292+s*.311),(x,.044,9.292+s*.303)],.04,bronze,16)
    box((x,.274,9.292),(.063,.044,.489),ash,.009)
    box((x,.742,9.292),(.12,.059,.601),walnut,.009)
    for z in (9.171,9.413):
        tube([(x-.062,.744,z),(x+.062,.744,z)],.012,bronze,12)
box((-2.51,.272,9.292),(1.496,.059,.053),walnut,.007)
box((-2.51,.809,9.292),(1.866,.084,.761),ash,.018)
box((-2.51,1.368,9.662),(1.735,1.018,.081),walnut,.015)
box((-2.51,1.391,9.611),(1.647,.906,.027),"fabric.d7cab1",.008)
box((-2.44,.857,9.223),(.843,.012,.481),"solid.517d76",.005)
for i in range(15):
    box((-2.44+(i-7)*.053,.864,9.223),(.001,.001,.426),"solid.94b9a2")
for i in range(9):
    box((-2.44,.864,9.223+(i-4)*.053),(.742,.001,.001),"solid.94b9a2")
swatches=("solid.f1d2c8","solid.eddfb7","solid.cae2d5","solid.c8dcec","solid.dad2eb","solid.f1d8dc")
for j,tone in enumerate(swatches):
    x=-3.151+.254*j
    turn=R("Z",.042*cos(j*2.))
    origin=V((x,1.419,9.59))
    box(origin,(.219,.36,.014),ivory,.003,turn)
    box(origin+turn@V((0,.042,-.009)),(.194,.247,.005),tone,.002,turn)
    for i,finish in enumerate((ash,walnut,teal)):
        box(origin+turn@V(((i-1)*.067,-.125,-.01)),(.059,.068,.008),finish,.002,turn)
    bulb((x,1.56,9.567),(.011,.011,.009),gold,12,7)
    tube([(x,1.56,9.566),(x,1.56,9.607)],.004,bronze,10)
    h=1.135+.038*sin(2.4*j)
    lathe((x,0,9.526),[(.959,.058),(.964,.061),(h-.002,.061),(h,.06),
        (h,.028),(h-.121,.028)],tone,28)
    lathe((x,0,9.526),[(h-.126,.028),(h+.002,.028),(h+.002,.024),
        (h-.126,.024)],walnut,22)
    ring((x,h,9.526),.046,.0009,ivory,24)
    tube([(x,1.007,9.526),(x,1.045,9.526)],.062,ivory,24)
    box((x,1.026,9.464),(.024,.016,.004),tone,.001)
box((-2.51,.927,9.53),(1.702,.064,.177),ash,.011)
legend("ATELIER",(-2.51,1.74,9.59),(-1,0,0),(0,1,0),.694,.084,petrol)
# Fan of finish samples, steel rule, paper pad and pencil on the cutting mat.
for j,tone in enumerate((walnut,ash,*swatches)):
    angle=R("Y",-.99+.212*j)
    pivot=V((-2.229,.865+.0026*j,9.117))
    box(pivot+angle@V((0,0,.097)),(.044,.0025,.232),ivory,.001,angle)
    box(pivot+angle@V((0,.0013,.163)),(.041,.0004,.092),tone,0,angle)
tube([(-2.229,.863,9.117),(-2.229,.889,9.117)],.007,bronze,14)
box((-2.685,.87,9.24),(.222,.014,.283),ink,.004,R("Y",.14))
box((-2.685,.88,9.24),(.213,.011,.276),ivory,.003,R("Y",.14))
for j in range(7):
    p=V((-2.685,.886,9.24))+R("Y",.14)@V((0,0,.093-j*.019))
    box(p,(.179,.0006,.001),"solid.92b0bc",0,R("Y",.14))
tube([(-2.75,.891,9.176),(-2.619,.891,9.282),(-2.603,.891,9.295)],[.005,.005,.0006],ash,8)
box((-2.625,.865,9.063),(.333,.003,.026),silver,.001)
for j in range(31):
    box((-2.475-j*.01,.867,9.055),(.001,.0006,.013 if j%5==0 else .006),ink)
lathe((-3.238,.852,9.139),[(0,0),(.01,.074),(.162,.079),(.168,.063),(.028,.062),(.028,0)],cream)
for j in range(7):
    x=-3.238+.045*cos(j*2.4)
    z=9.139+.045*sin(j*2.4)
    end=(x+.051*cos(j*2.4),1.136+.026*sin(j*5),z+.04*sin(j*2.4))
    tube([(x,.89,z),end],.008,ash,10)
    bulb(end,(.015,.043,.015),[rose,teal,blue][j%3],14,8)
plant(-1.776,.851,9.259,.86)
