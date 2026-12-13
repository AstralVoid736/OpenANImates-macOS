# A recessed aluminium channel just under the crown moulding. The two
# visible faces of the opal diffuser meet at the mitres.
for side in (-1,1):
    part("Shell")
    for x,z,w,d in ((0,side*2.895,5.81,.033),(side*2.895,0,.033,5.76)):
        box((x,2.833,z),(w,.029,d),silver,.004)
    part("Strip")
    box((0,2.829,side*2.876),(5.774,.017,.016),ivory,.004)
    box((side*2.876,2.829,0),(.016,.017,5.744),ivory,.004)

# Small one-handed remote. Local +Y is the control face, -Z is the IR end.
part("Remote")
case="enamel.383d58"
box((0,-.001,0),(.067,.021,.156),case,.0098,segments=5)
box((0,.004,0),(.066,.013,.155),ivory,.006,segments=5)
box((0,.010,0),(.06,.003,.149),ink,.0014)
box((0,.001,-.078),(.021,.007,.003),black,.0012)
bulb((0,.001,-.079),(.006,.0028,.0014),"enamel.533745",14,8)
for s in (-1,1):
    box((.0326*s,.001,0),(.0009,.0015,.134),gold,.0004)
    for z in (-.058,.06):
        lathe((.023*s,-.0115,z),[(-.00065,.0025),(.0006,.0025)],silver,12)
        box((.023*s,-.01223,z),(.003,.0002,.0006),black)
cap_text("A O I",(0,.0118,-.067),.019,.004,stitch)
box((0,-.011,.023),(.049,.002,.078),slate,.001)
for i in (-1,0,1):
    box((i*.007,-.0125,.053),(.003,.001,.012),black)
# A colour lens, indexed colour keys and the central power symbol.
box((0,.012,-.059),(.043,.002,.005),"glow.8eeacc",.0009)
for i,color in enumerate(("ff6869","ffac62","ffde9e","6bd897","5ee5e6","6185ff","b57bff","ff7caf")):
    x,z=(i%4-1.5)*.0132,-.041+(i//4)*.014
    lathe((x,.0113,z),[(0,.0054),(.002,.0056),(.003,.0045),(.0031,.0002)],"solid."+color,20)
lathe((0,.0114,.002),[(0,.015),(.002,.015),(.0036,.0133),(.0036,.0001)],"solid.58647f",32)
tube([(.007*cos(-.25*pi+1.5*pi*i/24),.0154,.002+.007*sin(-.25*pi+1.5*pi*i/24))
      for i in range(25)],.00093,ivory,6)
tube([(0,.0154,-.007),(0,.0154,.002)],.001,ivory,7)
for s in (-1,1):
    box((s*.014,.0117,.033),(.026,.002,.018),black,.0009)
    box((s*.014,.013,.033),(.023,.004,.015),slate,.0019)
    box((s*.014,.0153,.033),(.009,.001,.0017),ivory)
    if s>0:
        box((s*.014,.01535,.033),(.0017,.001,.009),ivory)
for i in range(5):
    box(((i-2)*.008,.012,.055),(.005,.0015,.003+i*.0012),silver,.0006)
cap_text("L U M E",(0,.0118,.067),.026,.0037,stitch)
part("RemoteGrip")
wrist((.032,-.023,.047),(.055,-.032,.095))
bulb((.018,-.024,.028),(.04,.018,.052),skin,22,14,R("X",.13))
for i in range(4):
    z=-.011+.017*i
    finger([(.006,-.025,z),(-.021,-.021,z),(-.038,-.012,z+.003),
            (-.038,.002,z+.005),(-.032,.011,z+.005)],.0091-i*.0005)
part("RemoteThumb")
finger([(.042,-.015,.057),(.046,.009,.038),(.034,.024,.023),(.019,.026,.008)],.0118)
bulb((.024,.034,.012),(.007,.0018,.009),nail,12,7,R("Y",.62))
