# Chamfered ash writing desk with contrasting edge band and a suspended drawer bank.
part("Desk")
for y,w,d,h,mat in [(.721,2.44,.87,.057,walnut),(.746,2.46,.9,.011,gold),(.765,2.46,.9,.03,ash)]:
    box((0,y,-2.47),(w,h,d),mat,.011)
for s in (-1,1):
    for z in (-2.82,-2.14):
        tube([(s*1.14,.02,z),(s*1.1,.69,z)],[.034,.052],walnut,20)
        tube([(s*1.14,.005,z),(s*1.138,.065,z)],.036,gold,24)
        lathe((s*1.14,0,z),[(0,.028),(.003,.034),(.008,.035)],black,24)
        tube([(s*1.106,.615,z),(s*1.1,.69,z)],[.052,.057],walnut,24)
        ring((s*1.106,.618,z),.052,.002,gold)
    box((s*1.112,.16,-2.48),(.056,.05,.69),walnut,.008)
    shade(1.11*s,.002,-2.48,.21,.65)
box((0,.57,-2.84),(2.19,.25,.04),walnut,.012)
for y in (.712,.736):
    box((0,y,-2.034),(2.398,.002,.003),ash,.0009)
for s in (-1,1):
    box((1.13*s,.627,-2.479),(.068,.135,.729),walnut,.009)
    box((1.13*s,.571,-2.479),(.072,.009,.687),ash,.003)
box((-.863,.489,-2.766),(.422,.42,.026),walnut,.005)
for s in (-1,1):
    box((-.863+.202*s,.489,-2.439),(.018,.42,.628),walnut,.005)
for y in (.286,.692):
    box((-.863,y,-2.439),(.39,.014,.628),walnut,.004)
for i in range(3):
    y = .355+i*.134
    for s in (-1,1):
        box((-.863+s*.188,y,-2.441),(.01,.023,.586),silver,.003)
    part(f"Drawer{i}")
    box((-.863,y-.044,-2.407),(.362,.012,.576),ash,.003)
    box((-.863,y-.037,-2.4),(.332,.003,.55),"fabric.51646a",.001)
    box((-.863,y,-2.69),(.36,.096,.014),walnut,.004)
    for s in (-1,1):
        box((-.863+s*.174,y,-2.4),(.014,.099,.568),ash,.004)
        box((-.863+s*.182,y,-2.402),(.002,.012,.538),gold)
    box((-.863,y,-2.097),(.397,.123,.039),ash,.009)
    box((-.863,y,-2.0775),(.372,.098,.003),walnut,.001)
    box((-.863,y,-2.0758),(.362,.088,.004),"wood.ebb687",.0018)
    for x in (-.94,-.79):
        tube([(x,y,-2.075),(x,y,-2.07)],.0155,gold,24)
        tube([(x,y,-2.07),(x,y,-2.067)],.010,petrol,20)
    arc([(-.94,y,-2.068),(-.94,y,-2.029),(-.79,y,-2.029),(-.79,y,-2.068)],.007,gold,12,22)
    tube([(-.902,y,-2.04),(-.828,y,-2.04)],.0084,walnut,16)
    part("Desk")
part("DeskShared")
# Two thin displays with Y stands, camera, ports, seams and vents.
for s in (-1,1):
    x = s*.42
    shade(x,.781,-2.68,.36,.225)
    for k in (-1,1):
        tube([(x,.817,-2.714),(x+.165*k,.793,-2.559)],[.024,.012],black,16)
        box((x+.161*k,.784,-2.562),(.043,.008,.036),ink,.003)
        tube([(x+.014*k,.837,-2.699),(x+.16*k,.804,-2.562)],[.003,.0014],silver,8)
    box((x,.99,-2.718),(.066,.402,.06),black,.018)
    box((x,.955,-2.685),(.035,.12,.011),blue,.005)
    box((x,1.22,-2.672),(.61,.33,.06),ink,.027)
    box((x,1.225,-2.63),(.82,.482,.051),black,.014,segments=5)
    box((x,1.229,-2.602),(.795,.444,.009),"solid.15192c",.004)
    quad([(x-.392,1.45,-2.596),(x+.392,1.45,-2.596),
          (x+.392,1.009,-2.596),(x-.392,1.009,-2.596)],"left.ffffff" if s<0 else "right.ffffff")
    # A two-step lower bezel and a tiny inset light sensor.
    box((x,.996,-2.601),(.793,.017,.007),"metal.384254",.0028)
    face_text("AOI",(x,.996,-2.5972),.047,.0087,silver)
    for j in range(4):
        box((x+.242+j*.021,.996,-2.597),(.011,.00135,.0007),blue,.00028)
    for q in (-1,1):
        box((x+.404*q,1.228,-2.605),(.0018,.45,.0018),"metal.6f7784",.0007)
    box((x,.815,-2.713),(.093,.039,.096),black,.014)
    box((x,.795,-2.734),(.058,.027,.077),ink,.011)
    part("CaseLed")
    bulb((x+.358,.995,-2.601),(.004,.003,.002),"glow.6df8cf",8,5)
    part("DeskShared")
    for k in range(29):
        box((x-.28+.02*k,1.466,-2.63),(.012,.002,.023),ink)
box((-.42,1.464,-2.637),(.066,.017,.072),black,.006)
box((-.42,1.482,-2.62),(.123,.045,.045),ink,.016)
for r,z,mat in [(.019,-2.596,silver),(.014,-2.593,ink),(.007,-2.589,blue)]:
    tube([(-.42,1.482,z-.004),(-.42,1.482,z)],r,mat,24)
bulb((-.422,1.485,-2.588),(.003,.002,.001),ivory,12,8)
for s in (-1,1):
    for j in range(4):
        tube([(-.42+s*(.029+j*.005),1.482,-2.599),
              (-.42+s*(.029+j*.005),1.482,-2.596)],.0014,black,8)
# Felt desk mat, wireless keyboard and mouse.
box((.03,.783,-2.278),(1.014,.006,.374),"suede.3e5867",.003)
for z in (-2.453,-2.103):
    tube([(-.46,.787,z),(.52,.787,z)],.0014,stitch,6)
for x in (-.46,.52):
    tube([(x,.787,-2.453),(x,.787,-2.103)],.0014,stitch,6)
cap_text("AOI   01",(-.408,.7864,-2.425),.068,.011,stitch)
box((-.069,.801,-2.275),(.522,.026,.188),ink,.011)
box((-.069,.815,-2.275),(.509,.012,.175),silver,.005)
keys=[["ESC",*"1234567890-=","DEL","<"],["TAB",*"QWERTYUIOP[]","END"],
      ["CAPS",*"ASDFGHJKL;'", "ENTER"],["SHIFT",*"ZXCVBNM,./","SHIFT"],
      ["CTRL","FN","ALT","","ALT","FN","MENU","CTRL"]]
for row,units in enumerate([[1]*15,[1.45]+[1]*12+[1.55],[1.72]+[1]*11+[2.28],[2.12]+[1]*10+[2.88],[1.3,1.2,1.3,6.2,1.2,1.2,1.3,1.3]]):
    x = -.317
    for j,w in enumerate(units):
        z = -2.34+row*.032
        width = .033*w
        x += width*.5
        mat = (rose if (row,j)==(0,0) or (row==2 and j==len(units)-1)
               else aqua if w>1.1 and w<3 else ivory)
        lift=.0022*abs(row-2)
        top=.837+lift
        box((x,.824+lift*.5,z),(width-.002,.014+lift,.03),ink,.0025,segments=2)
        box((x,top-.006,z),(width-.003,.012,.029),"key."+mat.split(".")[1],.0037,segments=3)
        mark=keys[row][j]
        if mark:
            cap_text(mark,(x,top+.00024,z-.001),width-.011,.0097 if len(mark)==1 else .0067,ink)
        if mark in ("F","J"):
            box((x,top+.0004,z+.008),(.008,.00085,.0014),cream,.00038)
        x += width*.5
def mouse_shell(u,v):
    a,b=tau*u,(v-.5)*3.134
    z=.078*sin(b)
    w=cos(b)**.65
    x=.046*w*cos(a)*(1.+.09*sin(2*b))
    y=.797+w*(.010+.031*sin(a))+.004*sin(b)
    return (.306+x,max(.788,y),-2.276+z)
grid(44,30,mouse_shell,"enamel.fff0d6")
tube([mouse_shell(.25,j/50) for j in range(1,28)],.0011,ink,8)
tube([mouse_shell(j/36,.545) for j in range(19)],.0012,walnut,8)
tube([(.301,.833,-2.309),(.311,.833,-2.309)],.011,black,24)
for j in range(8):
    a=pi*(j+.5)/8
    tube([(x,.833+.0109*sin(a),-2.309+.0109*cos(a)) for x in (.302,.31)],.00058,blue,6)
for z in (-2.289,-2.27):
    box((.261,.807,z),(.006,.007,.015),gold,.0027)
# Task lamp with articulated brass pivots, cutaway shade and warm bulb.
shade(-.91,.781,-2.39,.18,.16)
lathe((-.91,.78,-2.39),[(0,.001),(0,.111),(.009,.121),(.024,.113),(.031,.088),(.032,.001)],petrol)
ring((-.91,.804,-2.39),.11,.003,gold)
# The arm turns around the pedestal. The second joint tips the shade about its neck.
part("TaskArm")
for x in (-.011,.011):
    tube([(x,.81,0),(x-.12,1.099,-.145),(x+.08,1.27,.094)],.009,petrol)
for xyz in [(0,.829,0),(-.12,1.099,-.145),(.08,1.27,.094)]:
    hub=V(xyz)
    tube([hub+V((q*.022,0,0)) for q in (-1,1)],.024,gold,28)
    for q in (-1,1):
        tube([hub+V((q*r,0,0)) for r in (.021,.025)],.017,black,24)
        tube([hub+V((q*r,0,0)) for r in (.025,.027)],.009,gold,20)
        box(hub+V((q*.027,0,0)),(.001,.013,.002),ink,.0004,R("X",.711))
for a,b in [((0,.843,-.006),(-.12,1.091,-.15)), ((-.116,1.109,-.15),(.076,1.268,.079))]:
    # Coiled tension springs sit inside the pair of rails.
    origin=V(a).lerp(V(b),.14)
    delta=(V(b)-V(a))*.49
    offset=delta.cross(V((1,0,0))).normalized()
    tube([origin+delta*(j/112)+.006*(V((cos(tau*j/8),0,0))+offset*sin(tau*j/8)) for j in range(113)],.0015,silver,6)
part("TaskShade")
lathe((0,.082,0),[(-.1,.144),(-.095,.148),(-.086,.145),(-.067,.138),(-.036,.123),
      (-.009,.095),(.007,.071),(.015,.052),(.044,.045),(.049,.002)],"enamel.245e6c",64)
for h,r in ((.098,.052),(.11,.049),(.118,.047)):
    ring((0,h,0),r,.0015,gold,44)
ring((0,-.016,0),.145,.0048,gold)
bulb((0,0,0),(.056,.052,.056),"bulb.ffdb8e")
part("TaskLiner")
lathe((0,.082,0),[(-.099,.14),(-.088,.139),(-.036,.118),(-.013,.09),(.005,.046),(.006,.002)],cream,64)
part("Switch")
lathe((-.91,.811,-2.31),[(0,.016),(.011,.013),(.012,.001)],gold,16)

# A hollow thrown ceramic cup. Handle, wall, glaze bands and tea are separate surfaces.
part("Cup")
lathe((0,0,0),[(-.059,.001),(-.059,.039),(-.054,.046),(-.035,.051),
               (.048,.055),(.057,.056),(.06,.055),(.061,.054),(.061,.052),(.06,.051)],"ceramic.f39c76",72)
for h,r in [(.055,.0555),(-.042,.05)]: ring((0,h,0),r,.0015,gold,64)
for h,r in ((.05,.0553),(-.035,.051)): ring((0,h,0),r,.00065,ivory,64)
lathe((0,0,0),[(.06,.051),(.055,.05),(.041,.0494),(-.033,.046),(-.042,.043),(-.052,.035),(-.052,.001)],cream,72)
arc([(.051,.036,0),(.115,.058,0),(.112,-.04,0),(.048,-.034,0)],.008,"ceramic.ffcc99",20,36)
for h in (.036,-.034):
    bulb((.052,h,0),(.007,.011,.011),"ceramic.ffcc99",18,10)
for i in range(9):
    a = tau*i/9
    for j in range(5):
        b = a+.142*cos(j*tau/5)
        bulb((.053*cos(b),.006+.008*sin(j*tau/5),.053*sin(b)),(.0014,.005,.004),ivory,8,5,R("Y",-b))
    bulb((.054*cos(a),.006,.054*sin(a)),(.0014,.004,.004),gold,10,6,R("Y",-a))
part("Liquid")
# Normalized disc. Conical wall, meniscus and free surface are solved at runtime.
grid(80,16,lambda u,v:(max(.0001,v)*cos(tau*u),0.,max(.0001,v)*sin(tau*u)),"liquid.87442d",True)
