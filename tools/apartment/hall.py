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
        tube([(x,2.788,9.54),(x,2.716,9.55)],.009,walnut,8)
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
part("EntryShell")
entry="entry.f8e4d1"
box((4.63,-.03,3.82),(1.26,.06,1.64),"ceramic.c6bcae")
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

# Low slatted oak credenza, open centre bay with separate hardware.
part("MediaUnit")
for z in (6.34,8.56):
    for x in (3.492,3.811):
        tube([(x,.008,z),(x,.146,z)],[.034,.041],walnut,16)
        tube([(x,0,z),(x,.027,z)],.035,gold,16)
for y in (.139,.566):
    box((3.654,y,7.45),(.526,.046,2.63),ash,.015)
for z in (6.169,6.916,7.984,8.731):
    box((3.672,.351,z),(.469,.385,.036),walnut,.007)
box((3.897,.352,7.45),(.018,.39,2.538),walnut,.004)
for z in (6.546,8.354):
    box((3.43,.35,z),(.042,.373,.688),walnut,.009)
    for j in range(17):
        box((3.403,.352,z+(j-8)*.04),(.033,.355,.029),"wood.ce976b",.009)
    box((3.377,.388,z),(.023,.126,.024),gold,.009)
box((3.675,.351,7.45),(.456,.024,1.033),ash,.006)
# Floating display on a fluted walnut surround. -X is the screen normal.
part("Television")
for j in range(33):
    box((3.909,1.637,7.45+(j-16)*.078),(.053,2.188,.07),"wood.cc9569",.009)
box((3.858,1.514,7.45),(.062,.64,.65),black,.016)
box((3.788,1.514,7.45),(.095,1.32,2.31),black,.03)
box((3.74,1.515,7.45),(.018,1.302,2.292),ink,.008)
quad([(3.729,2.145,6.33),(3.729,2.145,8.57),(3.729,.885,8.57),(3.729,.885,6.33)],"television.1e2635")
box((3.729,.868,7.45),(.008,.004,.032),"glow.9edbc8",.001)
box((3.563,.645,7.45),(.147,.106,1.37),"grille.343343",.043)
for s in (-1,1):
    box((3.556,.644,7.45+.622*s),(.148,.107,.008),gold,.003)
plant(3.668,.589,8.645,.57)

# Standalone console, cooling fins and a pair of sculpted wireless controllers.
part("Console")
box((3.625,.44,7.45),(.337,.113,.511),black,.027)
for side in (-1,1):
    box((3.622,.442+.057*side,7.45),(.359,.022,.552),"enamel.faf1e4",.01)
for j in range(19):
    box((3.456,.441,7.313+j*.021),(.009,.051,.009),"metal.494956",.003)
box((3.452,.454,7.251),(.007,.007,.063),"enamel.36675e",.002)
for z in (7.19,7.71):
    bulb((3.587,.232,z),(.081,.037,.119),ivory,26,14)
    for s in (-1,1):
        bulb((3.538,.215,z+.088*s),(.105,.044,.042),ivory,24,12,R("Y",s*.18))
        tube([(3.553,.256,z+s*.038),(3.553,.287,z+s*.038)],.017,black,16)
        bulb((3.553,.288,z+s*.038),(.022,.007,.022),ink,14,7)
    for j in range(4):
        bulb((3.611+.016*cos(j*pi/2),.26,z+.067+.016*sin(j*pi/2)),(.006,.007,.006),
             [rose,aqua,blue,gold][j],10,6)
    for l,w in ((.04,.012),(.012,.04)): box((3.608,.261,z-.067),(l,.007,w),black,.002)

part("HallLights")
def pendant(x,z,drop,r):
    lathe((x,3,z),[(-.052,0),(-.052,.052),(-.04,.07),(0,.07),(0,0)],gold)
    tube([(x,2.955,z),(x,3-drop,z)],.006,walnut,10)
    y=3-drop
    lathe((x,y,z),[(-r*.53,r),(-r*.51,1.02*r),(-r*.36,.99*r),(-r*.03,.68*r),
                    (r*.21,.19*r),(r*.34,.17*r),(r*.34,0)],"enamel.f2ba82",48)
    ring((x,y-.513*r,z),r,.008,gold,56)
    bulb((x,y-.497*r,z),(.98*r,r*.21,.98*r),"lit.ffe8b6",40,12)
for spec in ((1.81,7.44,.34,.439),(-1.568,6.252,.63,.286),(-2.51,9.06,.37,.22),
             (4.468,3.83,.13,.173),(5.218,5.84,.18,.264),(.09,4.423,.2,.24)):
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
        tube([(x,.009,9.292+s*.311),(x,.795,9.292+s*.104)],[.039,.044],walnut,16)
    box((x,.274,9.292),(.063,.044,.489),ash,.009)
box((-2.51,.809,9.292),(1.866,.084,.761),ash,.018)
box((-2.51,1.368,9.662),(1.735,1.018,.081),walnut,.015)
box((-2.51,1.391,9.611),(1.647,.906,.027),"fabric.d7cab1",.008)
box((-2.44,.857,9.223),(.843,.012,.481),"solid.517d76",.005)
for i in range(15):
    box((-2.44+(i-7)*.053,.864,9.223),(.001,.001,.426),"solid.94b9a2")
for i in range(9):
    box((-2.44,.864,9.223+(i-4)*.053),(.742,.001,.001),"solid.94b9a2")
for j,tone in enumerate(("f1d2c8","eddfb7","cae2d5","c8dcec","dad2eb","f1d8dc")):
    x=-3.151+.254*j
    box((x,1.419,9.581),(.219,.36,.011),"solid."+tone,.004,R("Z",.042*cos(j*2.)))
    bulb((x,1.56,9.567),(.011,.011,.009),gold,12,7)
    tube([(x,.954,9.526),(x,1.102,9.526)],.061,"solid."+tone,28)
    tube([(x,1.101,9.526),(x,1.104,9.526)],.034,walnut,26)
box((-2.51,.927,9.53),(1.702,.064,.177),ash,.011)
legend("ATELIER",(-2.51,1.74,9.59),(-1,0,0),(0,1,0),.694,.084,petrol)
lathe((-3.238,.852,9.139),[(0,0),(.01,.074),(.162,.079),(.168,.063),(.028,.062),(.028,0)],cream)
for j in range(7):
    x=-3.238+.045*cos(j*2.4)
    z=9.139+.045*sin(j*2.4)
    end=(x+.051*cos(j*2.4),1.136+.026*sin(j*5),z+.04*sin(j*2.4))
    tube([(x,.89,z),end],.008,ash,10)
    bulb(end,(.015,.043,.015),[rose,teal,blue][j%3],14,8)
plant(-1.776,.851,9.259,.86)
