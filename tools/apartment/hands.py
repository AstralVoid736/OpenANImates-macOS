# Free-standing hands. Each local origin is the interaction point.
skin = "hand.bff5fd"
nail = "hand.ffffff"

def wrist(base,end,r=.028):
    a,b=V(base),V(end)
    d=(b-a).normalized()
    # End the silhouette in a short rounded cap, even when seen from behind.
    tube([a,a.lerp(b,.55),b,b+d*.006,b+d*.012,b+d*.016,b+d*.018],
         [1.035*r,r*.945,r,r*.973,r*.81,r*.49,r*.08],skin,20)

def finger(joints,width):
    # Round off each interphalangeal joint before tapering to the fingertip.
    pts = list(map(V,joints))
    path,radii = [pts[0]],[width]
    for i in range(1,len(pts)-1):
        a,b,c = pts[i-1:i+2]
        path.extend([b.lerp(a,.19),b,b.lerp(c,.19)])
        r = width*(1-.058*i)
        radii.extend([r,r*1.04,r])
    d = (pts[-1]-pts[-2]).normalized()
    path.extend([pts[-1]-d*width*.47,pts[-1],pts[-1]+d*width*.23])
    radii.extend([width*.75,width*.56,width*.25])
    tube(path,radii,skin,10)
    bulb(pts[-1]-d*width*.44,(width*.72,width*.65,width*.81),skin,10,7)

part("Grip")
wrist((.119,.001,.038),(.134,-.017,.082))
bulb((.114,-.002,.019),(.021,.043,.049),skin,20,13,R("Y",.14))
bulb((.099,.02,.035),(.021,.025,.023),skin)
for i in range(4):
    y = .025-.017*i
    z = -.013+.008*(i==3)
    finger([(.117,y,.009),(.109,y,z),(.089,y,z-.012),(.073,y,z+.004),(.077,y,.009)],.0087-.00037*i)
finger([(.108,.013,.047),(.093,.029,.026),(.086,.042,.006),(.066,.043,-.003)],.0118)
bulb((.074,.052,0),(.007,.0019,.006),nail,12,7)

# Wrap the far wall of the cup. Finger centres follow the taper of the glaze
# with a fingertip's clearance. The thumb opposes the index on the near side.
part("CupGrip")
wrist((.075,-.006,.043),(.102,-.019,.091),.026)
bulb((.069,-.002,.013),(.017,.041,.046),skin,24,16,R("Y",.19))
bulb((.062,.012,.038),(.018,.026,.024),skin,20,12)
for i in range(4):
    y=.025-.017*i
    r=.062-.0013*i
    angles=[-.03,.45,1.02,1.51-.056*i,1.94-.088*i]
    joints=[(r*cos(a),y-.003*a,-r*sin(a)) for a in angles]
    finger(joints,.0089-.00043*i)
    a=angles[-1]-.12
    bulb(((r+.006)*cos(a),y-.003*a,-(r+.006)*sin(a)),(.0059,.0047,.00145),nail,12,8,R("Y",a-pi/2))
finger([(.073,.008,.038),(.051,.022,.048),(.026,.029,.059),(.003,.031,.064),(-.012,.03,.063)],.0113)
bulb((-.005,.033,.071),(.007,.0058,.0017),nail,12,8)

part("Point")
wrist((.03,-.014,.133),(.041,-.029,.184))
bulb((.024,-.009,.111),(.044,.022,.054),skin,22,14,R("X",.2))
for i in range(4):
    x = i*.019
    bend = [0,.012,.02,.027][i]
    finger([(x,-.008,.093),(x,-.002,.063),(x,-bend,.032+bend),(x,-bend*1.68,.016+1.3*bend),(x,-bend*2.15,.005+bend*1.65)],.0095-.00062*i)
    bulb((x,.006-bend*1.96,.011+bend*1.56),(.005,.0015,.008),nail,10,6)
finger([(.01,-.014,.135),(-.012,-.022,.119),(-.026,-.021,.09),(-.029,-.014,.067)],.012)

# Seated pose, facing -Z. Origin projects the hips onto the floor. Profiles run
# from heel to toe, or from the pelvis over the knee to the ankle.
part("Lap")
cloth = "hand.89b9df"
for s in (-1,1):
    rings = [
        (.087,.717,.086,.055,.063),(.088,.717,.046,.09,.092),
        (.091,.718,-.04,.094,.1),(.098,.715,-.12,.09,.094),
        (.108,.687,-.204,.085,.084),(.123,.642,-.31,.073,.075),
        (.132,.599,-.376,.064,.067),(.135,.562,-.399,.066,.071),
        (.135,.52,-.409,.061,.064),(.135,.471,-.415,.057,.058),
        (.134,.397,-.413,.059,.063),(.133,.34,-.421,.056,.058),
        (.133,.21,-.433,.039,.043),(.134,.124,-.446,.032,.039),
        (.134,.087,-.45,.036,.041)]
    def leg(u,v):
        i = round(v*(len(rings)-1))
        x,y,z,w,h = rings[i]
        a,b = rings[max(i-1,0)],rings[min(i+1,len(rings)-1)]
        up = V((0,a[2]-b[2],b[1]-a[1])).normalized()
        return V((s*x+w*cos(tau*u),y,z))+up*(h*sin(tau*u))
    grid(24,len(rings)-1,leg,cloth,True)
    tube([leg(.48 if s<0 else .02,i/(len(rings)-1)) for i in range(len(rings))],.0023,nail,6)
    for j in (0,1):
        tube([leg(i/24,(12+j)/(len(rings)-1)) for i in range(25)],.003,skin,6)
    foot = [(.134,.062,-.397,.02,.031),(.134,.066,-.423,.04,.06),
            (.135,.068,-.454,.043,.063),(.138,.057,-.493,.043,.052),
            (.142,.046,-.541,.047,.041),(.148,.042,-.588,.05,.037),
            (.151,.037,-.623,.044,.032),(.151,.036,-.643,.033,.025),
            (.151,.035,-.654,.006,.008)]
    def slipper(u,v):
        x,y,z,w,h = foot[round(v*(len(foot)-1))]
        return (s*x+w*power(cos(tau*u),.76),y+h*power(sin(tau*u),.71),z)
    grid(24,len(foot)-1,slipper,skin,True)
    tube([slipper(i/24,4/8) for i in range(25)],.003,nail,6)

part("LapTorso")
def torso(u,v):
    rings = [(.625,.053,.104,.04),(.672,.025,.165,.093),(.738,.024,.174,.104),
             (.802,.029,.153,.092),(.87,.026,.137,.086),(.952,.017,.145,.092),
             (1.043,.005,.162,.098),(1.124,.01,.17,.088),(1.159,.022,.119,.066)]
    y,z,w,h = rings[round(v*(len(rings)-1))]
    return (w*cos(tau*u),y,z+h*sin(tau*u))
grid(28,8,torso,skin,True)
for s in (-1,1):
    part("LeftArm" if s<0 else "RightArm")
    wrist((s*.143,.782,-.222),(s*.156,.801,-.176),.026)
    bulb((s*.138,.772,-.248),(.041,.02,.057),skin,22,12,R("X",-.42))
    for i in range(4):
        x = .11+i*.018
        d = [.015,.001,.005,.021][i]
        finger([(s*x,.759,-.279),(s*(x-.005),.74,-.31+d),
                (s*(x-.006),.722,-.334+d),(s*(x-.003),.704+d,-.345+d)],.0095-.00062*i)
    finger([(s*.119,.774,-.226),(s*.091,.759,-.245),
            (s*.081,.743,-.261),(s*.078,.73,-.28)],.0118)

# Open fingers for strokes. Local +Z points from the contacted surface to the wrist.
part("Palm")
wrist((.039,-.026,.099),(.055,-.042,.149))
bulb((.027,-.012,.075),(.045,.022,.053),skin,22,14,R("X",.32))
for i in range(4):
    x = -.006+.019*i
    tip = [.004,.002,.006,.017][i]
    finger([(x,0,.065),(x-.005,.009,.038),(x-.008,.007,tip+.013),
            (x-.012,.001,tip)],.0095-.00052*i)
    bulb((x-.009,.008,tip+.006),(.005,.0015,.006),nail,10,6)
finger([(.012,-.018,.103),(-.012,-.026,.082),(-.032,-.023,.05),(-.037,-.014,.028)],.0114)

# Index and thumb meet at the selected seam, with the other fingers loosely curled.
part("Pinch")
wrist((.048,-.034,.112),(.061,-.049,.163))
bulb((.041,-.027,.088),(.041,.024,.05),skin,22,14,R("Y",.18))
finger([(.02,-.018,.061),(.013,.01,.036),(.006,.013,.012),(0,.008,.003)],.009)
finger([(.015,-.034,.093),(-.01,-.044,.063),(-.012,-.031,.029),(0,-.011,.005)],.011)
for i in range(3):
    x = .037+.017*i
    finger([(x,-.014,.064),(x,-.018,.037+i*.007),
            (x-.008,-.041,.033+i*.008),(x-.014,-.049,.057+i*.006)],.009-.00065*i)
