part("BedroomFloor")
# Floorboards cut to a staggered bond, cap rails, baseboards and an actual window opening.
box((0,-.071,0),(6,.06,6),walnut)
for i in range(27):
    x = -3
    while x < 2.996:
        w = min(3-x,1.51 if x > -3 else [.62,1.1,1.51][i%3])
        box((x+w/2,-.021,-2.889+i*2/9),(w-.001,.042,.2217),rng.choice(["wood.e1b187","wood.eabe93","wood.e9b485","wood.e4bb9b"]),.0017,segments=1)
        x += w
part("Roof")
box((0,3.04,0),(6,.08,6),"plaster.fff4e5")
part("Shell")
for s in (-1,1):
    if s<0:
        box((0,1.5,-2.97),(6,3,.06),"wall.91bdbc")
    else:
        for side in (-1,1):
            box((side*1.77,1.5,2.946),(2.46,3,.012),"wall.f8e4d1")
        box((0,2.615,2.966),(1.08,.77,.052),"wall.f8e4d1")
    for y,h,depth,m in [(.067,.134,.043,ivory),(.14,.014,.026,ash),(2.93,.14,.08,ivory),(2.84,.041,.045,ivory)]:
        if s>0 and y<1:
            for side in (-1,1): box((side*1.767,y,2.921),(2.366,h,depth),m,.006)
        else:
            box((0,y,s*2.921),(5.9,h,depth),m,.006)
        box((s*2.921,y,0),(depth,h,5.9),m,.006)
box((2.97,1.5,0),(.06,3,6),"wall.f9e5d7")
for y,z,h,w in [(1.5,1.2,3,3.6),(1.5,-2.8,3,.4),(.38,-1.6,.76,2),(2.76,-1.6,.48,2)]:
    box((-2.97,y,z),(.06,h,w),"wall.fff1de")
# Painted dado panels meet the casings, stopping short of the two window tracks.
# The working wall stays flush to leave the rear cable channel open.
for face,a,b,tone in (("west",-.51,2.911,"solid.d5ded0"),
                      ("east",-2.916,.578,"solid.d7dfce"),
                      ("door",-2.918,-.598,"solid.d5dfd0"),("door",.598,2.918,"solid.d5dfd0")):
    def trim_panel(at,y,w,h,depth,t,mat,bevel):
        if face=="door":
            box((at,y,2.94-depth),(w,h,t),mat,bevel)
        else:
            box(((-1 if face=="west" else 1)*(2.94-depth),y,at),(t,h,w),mat,bevel)
    span=b-a
    bays=round(span/.59)
    # Keep visibility samples just outside each moulding. A coarse row inside
    # the rail used to interpolate its full shadow across the painted panel.
    ys=[.14,.148,.154,.17,.19,.199,.208,.217,.227,.25,.30,.39,.48,.57,
        .66,.71,.731,.743,.752,.761,.778,.793,.806,.813]
    xs=[a]
    for k in range(bays):
        w=span/bays
        edge=[.024,.045,.05,.059,.068,.075,.096,.14,.21]
        xs.extend(a+k*w+q for q in edge+[w/2]+[w-q for q in reversed(edge)]+[w])
    def dado(x,y):
        if face=="door": return (x,y,2.93)
        return (-2.93 if face=="west" else 2.93,y,x)
    n=len(xs)
    panels=[(j,j+1,j+1+n,j+n) for row in range(len(ys)-1) for j in range(row*n,(row+1)*n-1)]
    if face!="east": panels=[q[::-1] for q in panels]
    part("DadoPanels")
    geometry([dado(x,y) for y in ys for x in xs],panels,tone)
    part("DadoTrim")
    trim_panel((a+b)*.5,.837,span,.057,.015,.029,ivory,.007)
    trim_panel((a+b)*.5,.867,span,.014,.021,.041,ash,.004)
    for k in range(bays):
        w=span/bays
        x=a+(k+.5)*w
        for side in (-1,1):
            trim_panel(x,.48+side*.272,w-.105,.013,.013,.012,ivory,.0038)
            trim_panel(x+side*(w-.118)*.5,.48,.013,.532,.013,.012,ivory,.0038)
    part("Shell")
for y,thickness in ((2.817,.007),(2.899,.014)):
    for side in (-1,1):
        box((0,y,side*2.894),(5.788,thickness,.023),ash,.0027)
        box((side*2.894,y,0),(.023,thickness,5.788),ash,.0027)
# Double track sliding window. Each leaf has a bead, gasket and a separate pane.
for y in (.76,2.52):
    box((-2.936,y,-1.6),(.194,.079,2.16),ash,.012)
    for x,stop in ((-2.988,-.876),(-2.899,-2.324)):
        box((x,y+(.043 if y<1 else -.043),-1.6),(.014,.011,1.98),silver,.003)
        box((x,y+(.067 if y<1 else -.067),stop),(.041,.045,.037),petrol,.005)
box((-2.866,.71,-1.6),(.244,.061,2.19),ivory,.014)
for z in (-2.611,-.589):
    box((-2.941,1.64,z),(.16,1.76,.061),ivory,.01)
    box((-2.862,1.64,z),(.032,1.74,.092),ash,.005)
    for y in (.849,1.642,2.42):
        tube([(-2.868,y,z),(-2.844,y,z)],.0065,gold,12)
        box((-2.8438,y,z),(.0009,.002,.009),walnut,.0003,R("X",.44))
for z in (-2.34,-.86):
    arc([(-2.925,.57,z),(-2.92,.652,z),(-2.78,.626,z),(-2.78,.68,z)],.009,walnut,12,20)
box((-2.744,.71,-1.6),(.01,.012,2.141),ash,.003)
for i, (x,z) in enumerate(((-2.988,-2.084),(-2.899,-1.116))):
    part(f"Sash{i}")
    for side in (-1,1):
        box((x,1.64,z+.471*side),(.052,1.672,.054),ivory,.005)
        box((x+.018,1.64,z+.444*side),(.012,1.571,.012),walnut,.003)
        box((x,1.64+.81*side,z),(.05,.052,.894),ivory,.005)
        box((x+.018,1.64+.784*side,z),(.012,.012,.887),walnut,.003)
    box((x,2.164,z),(.038,.03,.891),ivory,.005)
    quad([(x,2.43,z-.446),(x,2.43,z+.446),(x,.85,z+.446),(x,.85,z-.446)],"glass.b3e2ec")
    # A trailing grip stays exposed on the outer leaf even at the stop.
    side=1 if i==0 else -1
    pull=z-.334*side
    for h in (1.34,1.47,1.55):
        box((x+.022,h,z-.398*side),(.018,.035,.16),ivory,.004)
    box((x+.033,1.436,pull),(.01,.267,.042),petrol,.004)
    arc([(x+.036,1.34,pull),(x+.073,1.34,pull),(x+.073,1.47,pull),(x+.036,1.47,pull)],.009,gold)
    for h in (1.326,1.484):
        tube([(x+.038,h,pull),(x+.042,h,pull)],.005,silver,12)
    tube([(x+.038,1.55,pull),(x+.055,1.55,pull)],.019,petrol,22)
    part("Latch")
    box((x+.061,1.55,pull+.024*side),(.013,.018,.068),gold,.005)
    bulb((x+.069,1.55,pull),(.006,.007,.007),silver,14,7)
part("Shell")
tube([(-2.725,2.683,-2.806),(-2.725,2.683,-.394)],.021,gold,16)
for z in (-2.806,-.394):
    bulb((-2.725,2.683,z),(.046,.046,.069),walnut)
    tube([(-2.725,2.683,z),(-2.948,2.683,z)],.013,black)
    tube([(-2.94,2.683,z),(-2.927,2.683,z)],.043,gold,28)
    tube([(-2.927,2.683,z),(-2.918,2.683,z)],.029,walnut,24)
for s in (-1,1):
    part("CurtainA" if s<0 else "CurtainB")
    def pleat(u,v):
        z = -1.6+s*(1.15-1.159*u)
        x = -2.732+(.04+.027*v)*cos(tau*8*u+.64*v)+.013*sin(9*v+2*u)
        # Clear the quilt at the foot of the bed and drape over the sill.
        y = 2.656-v*1.939+.012*v*cos(tau*8*u)
        x += .061*v**5
        return (x,y,z)
    grid(128,36,pleat,"drape.e08977",s==1)
    # Return the outer hem to the wall so the sky cannot show around the rail ends.
    def curtain_return(u,v):
        x,y,z = pleat(0,v)
        return (x+(-2.946-x)*u,y,z+s*.009*sin(u*pi))
    grid(6,36,curtain_return,"drape.e08977",s<0)
    for v in (.04,.95,.975):
        tube([pleat(i/128,v) for i in range(129)],.004,stitch,7)
    for u in (0,1): tube([pleat(u,j/24) for j in range(25)],.005,ivory,7)
    for i in range(8):
        z = -1.6+s*(1.15-1.159*(i+.5)/8)
        tube([(-2.725+.039*cos(tau*j/24),2.68+.039*sin(tau*j/24),z) for j in range(25)],.005,gold,8)
        box((-2.725,2.639,z),(.018,.022,.031),gold,.004)

# The two-sided pocket door and its reveal are shared with the bathroom (hall.py).

# Recessed ivory switch on the handle side. The rocker pivots about X at the plate centre.
part("WallPlate")
sx,sy = .835,1.175
box((sx,sy,2.937),(.146,.196,.008),walnut,.0035)
box((sx,sy,2.926),(.142,.192,.022),cream,.010,segments=5)
box((sx,sy,2.915),(.108,.128,.006),gold,.0025)
box((sx,sy,2.912),(.101,.121,.006),ink,.0025)
for side in (-1,1):
    y = sy+side*.078
    bulb((sx,y,2.915),(.005,.005,.0022),silver,14,7)
    box((sx,y,2.9128),(.007,.0012,.0007),ink,.00025,R("Z",.45*side))
part("WallRocker")
box((sx,sy,2.904),(.092,.112,.014),ivory,.0065,segments=5)
box((sx,sy+.015,2.8968),(.003,.014,.001),blue,.00045)
tube([(sx+.005*cos(tau*i/20),sy-.016+.005*sin(tau*i/20),2.8969)
      for i in range(21)],.001,blue,6)
box((sx,sy-.039,2.8965),(.035,.008,.002),ink,.0009)
box((sx,sy-.039,2.8954),(.029,.004,.0015),"glow.ffbd71",.0007)
part("Door")
# Wall art faces the player. A narrow gallery ledge and a plant balance the silhouette.
def print_frame(x,y,z,w):
    box((x,y,z),(w+.087,w+.087,.054),walnut,.012)
    box((x,y,z+.03),(w+.055,w+.055,.009),ivory)
    for s in (-1,1):
        box((x+s*(w+.014)/2,y,z+.035),(.009,w+.024,.008),gold,.002)
        box((x,y+s*(w+.014)/2,z+.035),(w+.004,.009,.008),gold,.002)
    geometry([(x-w/2,y+w/2,z+.036),(x+w/2,y+w/2,z+.036),
          (x+w/2,y-w/2,z+.036),(x-w/2,y-w/2,z+.036)],[(3,2,1,0)],"poster.ffffff",[(0,0),(1,0),(1,1),(0,1)])
print_frame(-1.718,1.92,-2.906,.84)
def plant(x,y,z,size):
    pos = V((x,y,z))
    def profile(p,mat):
        lathe(pos,[(h*size,r*size) for h,r in p],mat,56)
    # Separate glazed saucer, foot, rolled rim and recessed soil.
    profile([(0,0),(0,.084),(.005,.096),(.017,.106),(.024,.107),
             (.026,.102),(.014,.092),(.009,.077),(.009,0)],"ceramic.437781")
    profile([(.009,.061),(.009,.074),(.017,.076),(.023,.074),
             (.032,.081),(.06,.087),(.152,.104),(.164,.104),
             (.17,.112),(.184,.112),(.191,.108),(.192,.101),
             (.187,.097),(.17,.096),(.143,.092),(.034,.064),(.034,0)],cream)
    ring((x,y+.157*size,z),.104*size,.0025*size,gold)
    ring((x,y+.047*size,z),.084*size,.0025*size,petrol)
    bulb(pos+V((0,.166*size,0)),(.096*size,.009*size,.096*size),"solid.664540",32,8)
    for i in range(18):
        a=i*2.39996
        r=.051+.033*sin(i*1.77)
        bulb(pos+V((r*cos(a),.174,r*sin(a)))*size,V((.008,.004,.006))*size,
             ("solid.91604a","solid.a68365","solid.674038")[i%3],8,5)
    for i in range(32):
        a=tau*i/32
        d=V((cos(a),0,sin(a)))
        line=[pos+size*(V((0,y,0))+d*r) for y,r in ((.058,.086),(.105,.095),(.142,.102))]
        tube(line,[.0007*size,.002*size,.0007*size],"ceramic.edd2b5",6)
    for i in range(12):
        a = i*2.4
        d = V((cos(a),0,sin(a)))
        ort = V((-sin(a),0,cos(a)))
        h = rng.uniform(.14,.37)
        height = .105+h*.52
        reach = .26-.46*h
        stem = pos+size*(V((0,.167,0))+d*(.023+.007*(i%3)))
        joint = pos+size*(V((0,.17+height*.48,0))+d*reach*.33)
        tube([stem,stem.lerp(joint,.6)-d*.009*size,joint],[.0045*size,.0035*size,.003*size],"solid.528364",7)
        def leaf(u,v):
            across = (u-.5)*.107*(.02+.98*sin(v*pi)**.73)
            lift = v*(.85*h-.146)+.066*sin(pi*v)-abs(across)*.39
            lift+=.006*sin(11*v+a)*abs(2*u-1)*sin(pi*v)+.012*sin(a*7.+v*4.)*(u-.5)*v
            return joint+size*(V((0,lift,0))+d*reach*.73*v+ort*across)
        grid(10,18,leaf,["leaf.438883","leaf.83aa68","leaf.357568","leaf.598e64"][i%4])
        tube([leaf(.5,j/12) for j in range(12)],[size*(.0028-j*.0002) for j in range(12)],"solid.bada7e",5)
part("Planters")
plant(1.045,.78,-2.544,.84)
shade(-2.073,.003,-2.351,.37,.31)
plant(-2.073,0,-2.351,2.12)
# Open front, shelves and sliding front panels, fronts are recessed into stepped frames.
part("Wardrobe")
shade(2.47,.003,1.67,.67,1.38)
# Both tracks end INSIDE the cheeks. Panels sweep z=.663..2.677.
for z in (.64,2.70):
    box((2.458,1.14,z),(.918,2.28,.04),walnut,.006)
    box((1.999,1.14,z),(.008,2.26,.025),ash,.003)
box((2.892,1.14,1.67),(.051,2.28,2.042),walnut)
for y in (.106,.683,1.201,1.719,2.237):
    box((2.541,y,1.67),(.658,.058,2.044),ash,.006)
    box((2.214,y,1.67),(.006,.021,2.033),walnut,.002)
for y in (.043,2.255):
    box((2.111,y,1.67),(.224,.086 if y<1 else .048,2.044),walnut,.004)
    for x in (2.066,2.167):
        box((x,.087 if y<1 else 2.229,1.67),(.045,.006,2.04),gold,.002)
part("WardrobeShared")
for y in (.136,.713,1.231):
    for k in range(3):
        y0=y+.056+k*.112
        cloth=[teal,"fabric.fde7c8","fabric.e78469"][k]
        box((2.42,y0,1.21),(.375,.108,.697),cloth,.042,segments=7)
        for sign in (-1,1):
            tube([(2.2325,y0+sign*.008+.003*sin(4*t+k),.913+.59*t) for t in (j/18 for j in range(19))],
                 .0022,stitch if k!=1 else teal,6)
        box((2.231,y0,1.434),(.003,.031,.048),ivory,.001)
for i in range(2):
    if i == 0: part("Slider")
    else: part("Wardrobe")
    z = 1.17+i*1.
    x = 2.066+.101*i
    box((x,1.158,z),(.053,2.136,1.014),ash,.006)
    box((x-.027,1.17,z),(.012,1.921,.833),"wood.dba881",.005)
    for s in (-1,1):
        box((x-.039,1.17,z+s*.404),(.019,1.948,.024),walnut,.008)
    for h in (.239,1.764,2.126):
        box((x-.038,h,z),(.018,.028,.79),walnut,.006)
        box((x-.047,h,z),(.002,.004,.77),gold,.0008)
    for j in range(8):
        box((x-.04,2.069-j*.046,z),(.024,.022,.78),ash,.008,R("Z",.44))
    # Opposite outer edges. Low-profile finger pulls clear the other track.
    grip = z+(.338 if i else -.338)
    box((x-.036,1.14,grip),(.012,.311,.068),gold,.006)
    box((x-.043,1.14,grip),(.006,.287,.047),ink,.003)
    box((x-.048,1.14,grip+(.017 if i else -.017)),(.012,.277,.012),gold,.005)
    for h in (1.007,1.273):
        tube([(x-.043,h,grip),(x-.048,h,grip)],.0057,gold,14)
# Two book ledges and an arched reading niche.
part("Library")
for level,y in enumerate((1.855,2.383)):
    box((-2.753,y,.69),(.382,.063,1.844),ash,.009)
    for z in (-.061,1.414):
        box((-2.931,y-.126,z),(.021,.224,.042),walnut,.004)
        box((-2.774,y-.039,z),(.312,.016,.042),gold,.004)
        tube([(-2.93,y-.204,z),(-2.651,y-.04,z)],.011,gold)
    z = -.16
    for i in range(7 if level else 9):
        w = rng.uniform(.041,.088)
        h = rng.uniform(.212,.356)
        z += w*.5
        col = rng.choice([teal,blue,ink,rose,walnut,ivory,aqua,"solid.deae55"])
        # Recess the paper block between covers. The spine carries the foil.
        base = y+.0315
        box((-2.759,base+h*.5,z),(.214,h-.006,w-.011),ivory,.0015,segments=1)
        for side in (-1,1):
            box((-2.754,base+h*.5,z+side*(w*.5-.004)),(.233,h,.004),col,.001,segments=1)
        box((-2.641,base+h*.5,z),(.017,h,w-.004),col,.003,segments=2)
        for t in (.1,.83,.88):
            box((-2.6324,base+h*t,z),(.001,.006,w-.014),gold)
        box((-2.6324,base+h*.4,z),(.001,.052,w*.63),ivory)
        legend("%02d"%(1+i+level*9),(-2.6315,base+h*.4,z),(0,0,-1),(0,1,0),w*.48,.029,ink)
        if i%3!=1:
            box((-2.632,base+h*.683,z),(.001,.015,.015),gold,.0004,R("X",pi*.25))
        z += w*.5+.002
plant(-2.746,1.8865,1.338,.64)

# Pleated ceiling lantern on a cloth cord.
part("Ceiling")
tube([(0,3.,0),(0,2.986,0)],.088,walnut,36)
lathe((0,2.986,0),[(0,.073),(-.012,.067),(-.028,.024),(-.032,.011)],gold,36)
tube([(0,3.,0),(0,2.752,0)],.011,black)
def pendant(u,v):
    a=tau*u
    r=.064+.204*sin(v*1.42)+(.003+.004*v)*cos(a*32)
    return (r*cos(a),2.753-.165*v,r*sin(a))
grid(192,12,pendant,"fabric.ffdfaf")
ring((0,2.588,0),.267,.006,walnut,72)
ring((0,2.596,0),.264,.0025,gold,72)
ring((0,2.753,0),.065,.005,walnut,48)
lathe((0,2.745,0),[(0,.056),(.014,.059),(.027,.038),(.029,.01)],gold,44)
bulb((0,2.632,0),(.078,.08,.078),ivory)
