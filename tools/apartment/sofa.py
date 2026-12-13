# Soft components share a squarish section with curved crowns and inset piping.

def cushion(at,radii,mat,welt,turn=None,power=.46,seat=False):
    rot=turn if turn is not None else Matrix.Identity(3)
    rx,ry,rz=radii
    def cover(u,v):
        a,b=tau*u,pi*(v-.5)*.9998
        scale=cos(b)**power
        dx=scale*signed_pow(cos(a),power)
        dz=scale*signed_pow(sin(a),power)
        dy=signed_pow(sin(b),power)
        # Loose gathers at corners, compression under the centre of each seat.
        tuck=.015*sin(17*a+2*b)*abs(dx*dz)**3*sin(pi*v)
        if seat:
            dy-=.135*exp(-4*(dx*dx+dz*dz))*max(dy,0.)
            dy-=.046*cos(22*dz+3*dx)*exp(-6*(1-abs(dx)))*max(dy,0.)
        else:
            dx-=.091*max(dx,0.)*exp(-5*(dy*dy+dz*dz))
        return V(at)+rot@V((rx*(dx+tuck),ry*dy,rz*(dz+tuck)))
    grid(64,28,cover,mat,True)
    for v in (.229,.771):
        tube([cover(i/128,v) for i in range(129)],.0037,welt,7)

part("Sofa")
oat="suede.d9b59a"
flax="fabric.b58267"
seam="fabric.f8d7b4"
for x in (.295,1.22):
    for z in (5.996,7.45,8.904):
        tube([(x,.004,z),(x,.184,z)],[.044,.061],walnut,20)
        ring((x,.023,z),.045,.003,gold,20)
box((.772,.156,7.45),(1.095,.079,3.291),walnut,.022)
cushion((.766,.256,7.45),(.61,.12,1.712),flax,flax,power=.27)
cushion((.262,.69,7.45),(.134,.451,1.686),oat,flax,R("Z",.086),.32)
for i in range(3):
    z=6.496+.954*i
    cushion((.919,.405,z),(.494,.133,.478),oat,seam,power=.35,seat=True)
    cushion((.485,.813,z),(.226,.417,.49),oat,seam,R("Z",.174),.46)
    # Upholstered buttons and hand-set plackets.
    for s in (-1,1):
        bulb((.691,.816,z+s*.195),(.014,.019,.019),flax,14,9)
for side in (-1,1):
    z=7.45+1.577*side
    cushion((.812,.503,z),(.612,.279,.161),oat,flax,power=.38)
    cushion((.747,.781,7.45+1.198*side),(.114,.27,.198),
        "suede.60998f" if side<0 else "suede.c67669",seam,
        R("X",side*-.19)@R("Y",side*.41)@R("Z",.24),.64)
    # Keep the turned-back end independent so its two corners can overlap.
    part("ThrowA" if side<0 else "ThrowB")
    def folded(u,v,thickness=0.):
        # Follow the same superellipse as the arm, then fall vertically
        # outside it. One folded width clears the backrest and the bolster.
        x=1.076+(u-.5)*.486
        crown=min(1.,max(0.,(v-.33)/.56))
        a=pi*crown
        loose=.5+.5*cos(6*pi*u+.8*sin(v*4)+.43*sin(u*13+1.4))
        fold=.009+.012*loose+.002*sin(17*pi*u+v*5)+thickness
        fall=max(0.,1-v/.33)
        side_drop=max(0.,(v-.89)/.11)
        z=1.577+(.165+fold)*signed_pow(cos(a),.38)
        y=.503+(.282+fold)*max(0.,sin(a))**.38
        y-=fall*(.326+.019*sin(u*7)+.008*cos(u*18))
        # Stop on the top of the cushion instead of going through the seat.
        if v>.74:
            y=max(.553+.008*loose,y)
            z-=side_drop*.053
        z+=fall*(.009+.016*loose)
        x+=.004*sin(11*v+4*u)
        return x,y,7.45+side*z
    dye="74998c" if side<0 else "d68779"
    grid(64,78,folded,"throw."+dye,side<0)
    def turnover(u,v):
        return folded(.018+.964*u,.39+.32*v+.014*sin(5*u)*v,.009+.003*sin(pi*v))
    grid(80,24,turnover,"shawl."+dye,side<0)
    part("Sofa")

# Soft-edged rug and bound selvedge, with a clear path between couch and screen.
part("HallRug")
box((2.196,.008,7.45),(2.322,.016,3.528),"fabric.718d89",.007)
for inset,thread in ((.058,"fabric.e3caa3"),(.082,"fabric.355a5c")):
    for s in (-1,1):
        box((2.196,.0165,7.45+s*(1.764-inset)),(2.322-2*inset,.001,.012),thread)
        box((2.196+s*(1.161-inset),.0165,7.45),(.012,.001,3.528-2*inset),thread)
for s in (-1,1):
    for k in range(69):
        x=1.083+.0327*k
        z=7.45+s*1.751
        tube([(x,.009,z),(x+.006*sin(k),.004,z+s*(.067+.007*sin(3*k)))],.004,stitch,5)
