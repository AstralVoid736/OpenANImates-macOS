# Under the desk, between the drawer pedestal and the chair.
part("Tower")
pc_x, pc_z = -.503, -2.389
porcelain = "metal.e3dfd1"
charcoal = "solid.202338"
slate = "metal.495970"
frost = "glow.7ce4d8"
for side in (-1, 1):
    for end in (-1, 1):
        box((pc_x+.093*side,.016,pc_z+.193*end),(.052,.031,.072),black,.009)
    box((pc_x+.123*side,.284,pc_z-.016),(.012,.491,.44),porcelain,.005)
    for end in (-1, 1):
        for y in (.062,.507):
            x=pc_x+.129*side
            z=pc_z-.016+.185*end
            tube([(x,y,z),(x+.002*side,y,z)],.006,slate,12)
            box((x+.002*side,y,z),(.001,.0017,.008),ink)
    for i in range(13):
        box((pc_x+.129*side,.105,pc_z-.15+i*.023),(.0018,.048,.009),slate,.0008,R("X",-.15))
box((pc_x,.286,pc_z-.009),(.249,.523,.48),charcoal,.015,segments=5)
box((pc_x,.537,pc_z),(.258,.023,.505),porcelain,.01)
box((pc_x,.04,pc_z),(.258,.023,.505),porcelain,.01)
box((pc_x,.549,pc_z-.053),(.184,.004,.293),slate,.0018)
for s in (-1,1):
    box((pc_x+.099*s,.548,pc_z-.053),(.003,.003,.302),gold,.001)
    for z in (-.208,.103):
        lathe((pc_x+.099*s,.5485,pc_z+z),[(0,.005),(.002,.005),(.0024,.0002)],black,12)
        box((pc_x+.099*s,.551,pc_z+z),(.006,.0008,.001),silver)
for i in range(15):
    box((pc_x-.077+i*.011,.551,pc_z-.054),(.004,.0015,.265),charcoal,.0007)
for side in (-1,1):
    box((pc_x+.116*side,.286,-2.15),(.028,.516,.039),porcelain,.009)
box((pc_x,.497,-2.149),(.232,.081,.035),porcelain,.008)
box((pc_x,.057,-2.149),(.232,.029,.035),slate,.005)
face_text("A O I    /    02",(pc_x,.057,-2.1341),.093,.009,ivory)
# The rotor sits behind the intake cage, with curved swept blades and a fixed rim.
def bezel(x,y,z,r,wire,mat,begin=0.,span=tau):
    tube([(x+r*cos(begin+span*i/44),y+r*sin(begin+span*i/44),z) for i in range(45)],wire,mat,6)

for y in (.168,.359):
    bezel(pc_x,y,-2.146,.092,.004,slate)
    part("CaseLed")
    bezel(pc_x,y,-2.14,.085,.0027,frost)
    part("CaseFans")
    for j in range(9):
        def blade(u,v):
            angle=tau*j/9+.51*u-.53*v
            r=.017+.065*v
            return (pc_x+r*cos(angle),y+r*sin(angle),-2.153+.006*(u-.5)+.003*sin(pi*v))
        grid(5,9,blade,"metal.627f90" if j%3==0 else slate)
    tube([(pc_x,y,-2.16),(pc_x,y,-2.146)],.022,black,24)
    tube([(pc_x,y,-2.146),(pc_x,y,-2.145)],.015,silver,24)
    part("Tower")
    for a in (.25*pi,.75*pi,1.25*pi,1.75*pi):
        x0,y0=pc_x+.114*cos(a),y+.114*sin(a)
        tube([(x0,y0,-2.161),(x0,y0,-2.143)],.008,slate,16)
        box((x0,y0,-2.1425),(.009,.0015,.001),silver,.00035,R("Z",a))
    for r in (.033,.056,.076):
        bezel(pc_x,y,-2.134,r,.0015,black)
    for j in range(6):
        a=j*tau/6+.19
        tube([(pc_x+r*cos(a),y+r*sin(a),-2.134) for r in (.016,.094)],.0018,black,6)

# Separate sprung power button, inset USB ports and headphone jack.
px,py = pc_x-.063,.496
tube([(px,py,-2.134),(px,py,-2.13)],.024,black,32)
for i in range(2):
    x=pc_x+.012+.034*i
    box((x,.496,-2.131),(.025,.013,.004),slate,.0018)
    box((x,.496,-2.1288),(.021,.009,.001),charcoal)
    box((x,.494,-2.128),(.017,.002,.001),aqua)
    for j in range(4):
        box((x+(j-1.5)*.00365,.4951,-2.12795),(.0015,.00055,.0008),gold)
    face_text("USB",(x,.478,-2.131),.019,.005,slate)
tube([(pc_x+.082,.496,-2.133),(pc_x+.082,.496,-2.129)],.007,black,18)
bezel(pc_x+.082,.496,-2.1288,.0068,.00065,gold)
part("PowerButton")
tube([(px,py,-2.135),(px,py,-2.125)],.0205,slate,32)
bezel(px,py,-2.124,.011,.00165,frost,.75*pi,1.5*pi)
tube([(px,py+.001,-2.123),(px,py+.014,-2.123)],.0018,frost,8)
part("Tower")
# The desk ends at -2.920 and the wall starts at -2.940. Both leads go
# over that edge, behind the crossbar, then into the rear display ports.
for side in (-1,1):
    x=.50*side
    port=pc_x+.048*side
    box((x,1.155,-2.711),(.019,.011,.029),slate,.003)
    arc([(x,1.155,-2.725),(x,1.155,-2.839),(x,.956,-2.930),(x,.822,-2.930)],.004,black)
    tube([(x,.822,-2.930),(x,.649,-2.930)],.004,black)
    arc([(x,.649,-2.930),(x,.503,-2.930),(port,.59,-2.909),(port,.40,-2.909)],.004,black,steps=32)
    arc([(port,.40,-2.909),(port,.282,-2.909),(port,.311,-2.72),(port,.311,-2.669)],.004,black)
    box((port,.311,-2.652),(.022,.014,.038),slate,.003)
