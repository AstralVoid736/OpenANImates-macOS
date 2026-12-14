# Soft components share a squarish section with curved crowns and inset piping.

def cushion(at,radii,mat,cord,turn=None,power=.46):
    rot=turn if turn is not None else Matrix.Identity(3)
    rx,ry,rz=radii
    def cover(u,v):
        a,b=tau*u,pi*(v-.5)*.9998
        scale=cos(b)**power
        dx=scale*signed_pow(cos(a),power)
        dz=scale*signed_pow(sin(a),power)
        dy=signed_pow(sin(b),power)
        tuck=.015*sin(17*a+2*b)*abs(dx*dz)**3*sin(pi*v)
        return V(at)+rot@V((rx*(dx+tuck),ry*dy,rz*(dz+tuck)))
    upholstery(64,28,cover,mat)
    for v in (.229,.771):
        tube([cover(i/96,v) for i in range(97)],min(.0037,ry*.036),cord,7)

part("Sofa")
oat="suede.dcbca1"
flax="fabric.b58267"
seam="fabric.f8d7b4"

# Separate front, boxing and back panels. In the pad frame X is the face
# normal, so the button dimples, gathered seams and piping move together.
def tailored(at,radii,turn,mat,style):
    rx,ry,rz=radii
    origin=V(at)
    def point(h,w,depth=1.,size=.937):
        a,b=h*(1.-.12*w**6),w*(1.-.12*h**6)
        crown=1.-.18*(h**4+w**4)+.097*(w*h)**4
        x=rx*crown
        if depth>0.:
            ridge=(a*a+b*b)
            if style=="seat":
                x-=.018*exp(-3.9*ridge)
                x-=.012*max(-h,0.)**4
            if style=="back":
                # Four short diagonal folds converge at the pull of each button.
                d=abs(w)-.4
                x-=.048*exp(-48.*(h*h+d*d))
                x-=.008*exp(-9.*(h*h+d*d))*cos(31*h)*cos(32*d)
            if style=="scatter":
                x-=.026*exp(-3.8*ridge)
                x-=.012*(h*w)**2
            pinch=exp(-6.*(1.-abs(h)))*cos(w*23.+h*5.)
            pinch+=exp(-6.*(1.-abs(w)))*sin(h*19.-w*6.)
            x-=.004*pinch
        return origin+turn@V((x*depth,ry*a*size,rz*b*size))

    n=40 if style=="back" else 24
    grid(n,n,lambda u,v:point(u*2-1,v*2-1),mat)
    grid(n,n,lambda u,v:point(u*2-1,v*2-1,-1.),mat,True)
    def edge(u):
        p=u*4
        if p<=1: return 2*p-1,-1
        if p<=2: return 1,2*p-3
        if p<=3: return 5-2*p,1
        return -1,7-2*p
    curve=[(-1.,.937),(-.86,.979),(-.58,.998),(0.,1.),
           (.58,.998),(.86,.979),(1.,.937)]
    grid(4*n,len(curve)-1,lambda u,v:point(*edge(u),*curve[round(v*(len(curve)-1))]),mat)
    for sign in (-1,1):
        tube([point(*edge(i/(4*n)),sign) for i in range(4*n+1)],.0033,seam,7)
    if style=="back":
        for side in (-1,1):
            p=point(0.,side*.4)
            bulb(p+turn@V((.006,0.,0.)),(.012,.021,.021),flax,16,10,turn)
            for s in (-1,1):
                tube([p+turn@V((.017,.006*t,.005*s*t)) for t in (-1,1)],.0014,seam,6)
    if style=="scatter":
        # Inlaid chevrons follow the stuffed face, right up to the boxing.
        for h,width,tone in ((-.58,.026,seam),(-.48,.065,stitch),(-.38,.018,seam)):
            grid(48,2,lambda u,v:point(h+width*(v-.5)+.13*abs(2*u-1),2*u-1)
                 +turn@V((.002,0,0)),tone)

# Splayed legs, low oak reveal and a curved wooden support on the kitchen side.
for x in (.295,1.22):
    for z in (5.996,7.45,8.904):
        y=.016 if x>1. else 0.
        foot=V((x+.073*(x-.77),y,z+.024*(z-7.45)))
        head=V((x,.16,z))
        tube([foot,foot+V((0,.012,0))],.031,ink,16)
        tube([foot.lerp(head,.06),foot.lerp(head,.25),foot.lerp(head,.91),head],
             [.03,.035,.05,.058],walnut,18)
        tube([foot.lerp(head,.07),foot.lerp(head,.22)],[.032,.036],gold,16)
box((.772,.156,7.45),(1.095,.079,3.291),walnut,.022)
box((.772,.143,7.45),(1.105,.016,3.298),ash,.007)
cushion((.766,.256,7.45),(.61,.12,1.712),flax,flax,power=.27)
cushion((.282,.69,7.45),(.134,.451,1.686),oat,flax,R("Z",.086),.32)
for z in (6.019,6.973,7.927,8.881):
    box((.15,.501,z),(.041,.688,.088),walnut,.017,R("Z",.09))
    for y in (.241,.774):
        x=.15-(y-.501)*.09
        tube([(x-.018,y,z),(x-.023,y,z)],.011,bronze,14)
box((.143,.704,7.45),(.046,.068,3.131),walnut,.015,R("Z",.09))
box((.122,.721,7.45),(.004,.006,3.075),ash,.001)
for i in range(3):
    z=6.496+.954*i
    tailored((.919,.405,z),(.133,.494,.476),R("Z",pi/2),oat,"seat")
    tailored((.485,.813,z),(.226,.417,.476),R("Z",.174),oat,"back")
for side in (-1,1):
    z=7.45+1.577*side
    cushion((.812,.503,z),(.612,.279,.161),oat,flax,power=.38)
    tailored((.743,.775,7.45+1.196*side),(.12,.263,.192),
             R("X",side*-.19)@R("Y",side*.41)@R("Z",.24),
             "suede.528a82" if side<0 else "suede.c67669","scatter")
    # The turned-back end unfolds into the two free ends of the shawl.
    part("ThrowA" if side<0 else "ThrowB")
    def folded(u,v,thickness=0.):
        # Follow the same superellipse as the arm, then fall vertically
        # outside it. One folded width clears the backrest and the bolster.
        x=1.076+(u-.5)*.486+.004*sin(11*v+4*u)
        front=abs((x-.812)/.612)**(2./.38)
        section=(1.-front)**(.38/2.)
        crown=min(1.,max(0.,(v-.33)/.56))
        a=pi*crown
        loose=.5+.5*cos(6*pi*u+.8*sin(v*4)+.43*sin(u*13+1.4))
        fold=.009+.012*loose+.002*sin(17*pi*u+v*5)+thickness
        fall=max(0.,1-v/.33)
        side_drop=max(0.,(v-.89)/.11)
        z=1.577+(.161*section+fold)*signed_pow(cos(a),.38)
        y=.503+(.279*section+fold)*max(0.,sin(a))**.38
        y-=fall*(.326+.019*sin(u*7)+.008*cos(u*18))
        # Stop on the top of the cushion instead of going through the seat.
        if v>.74:
            y=max(.532+.008*loose-.034*front,y)
            z-=side_drop*.053
        z+=fall*(.009+.016*loose)
        return x,y,7.45+side*z
    dye="74998c" if side<0 else "d68779"
    grid(64,78,folded,"throw."+dye,side<0)
    def turnover(u,v):
        return folded(.018+.964*u,.39+.32*v+.014*sin(5*u)*v,.009+.003*sin(pi*v))
    grid(80,24,turnover,"shawl."+dye,side<0)
    part("Sofa")

# Soft-edged rug and bound selvedge, with a clear path between couch and screen.
part("HallRug")
box((2.196,.008,7.45),(2.322,.016,3.528),"rug.739995",.007)
for inset,thread in ((.058,"fabric.e3caa3"),(.082,"fabric.355a5c")):
    for s in (-1,1):
        box((2.196,.0165,7.45+s*(1.764-inset)),(2.322-2*inset,.001,.012),thread)
        box((2.196+s*(1.161-inset),.0165,7.45),(.012,.001,3.528-2*inset),thread)
for s in (-1,1):
    for k in range(69):
        x=1.083+.0327*k
        z=7.45+s*1.751
        tube([(x,.009,z),(x+.006*sin(k),.004,z+s*(.067+.007*sin(3*k)))],.004,stitch,5)
