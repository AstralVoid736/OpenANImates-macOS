# Freestanding die-cut scenery viewed along negative X. The foreground stays open.
part("Stage")
quad([(-36,29,60),(-36,29,-60),(-36,-4,-60),(-36,-4,60)],"sky.9ad7ef")
for z in (-60,60):
    quad([(-36,29,z),(-2.95,29,z),(-2.95,-4,z),(-36,-4,z)],"sky.9ad7ef")
quad([(-2.95,-.035,-60),(-2.95,-.035,60),(-36,-.035,60),(-36,-.035,-60)],"field.a4bf84")

def card(x,z,outline,color,thickness=.109):
    # The unpainted edge sits between the two printed liners.
    n = len(outline)
    for dx,paint in ((0,color),(-thickness,"paper.be854e")):
        pts = [(x+dx,y,z+w) for w,y in outline]
        geometry(pts,[list(range(n)) if dx else list(reversed(range(n)))],paint,
                 [(w*.46,y*.46) for w,y in outline])
    for i,(w,h) in enumerate(outline):
        u,v = outline[(i+1)%n]
        length = sqrt((w-u)**2+(h-v)**2)
        for start,end,mat in [(0,.12,"paper.f1c892"),(.12,.88,"flute.aa683e"),(.88,1,"paper.f6ce93")]:
            a,b = x-thickness*start,x-thickness*end
            geometry([(a,h,z+w),(b,h,z+w),(b,v,z+u),(a,v,z+u)],[(0,1,2,3)],mat,
                     [(0,0),(1,0),(1,length),(0,length)])

def disc(x,z,y,r,col,n=48):
    card(x,z,[(r*cos(i*tau/n),y+r*sin(i*tau/n)) for i in range(n)],col,.085)

def decal(x,z,y,w,h,mat):
    quad([(x,y+h/2,z-w/2),(x,y+h/2,z+w/2),(x,y-h/2,z+w/2),(x,y-h/2,z-w/2)],mat)

for j in range(2):
    for i in range(-10,11):
        z = i*3.48+(.65 if j else 0)
        x = -24+j*7.65+rng.uniform(-1.27,1.27)
        w,h = rng.uniform(1.31,1.8),rng.uniform(2.15,4.35)-j*.77
        roof = rng.uniform(.73,1.36)
        wall = rng.choice(["paper.edab88","paper.f9e2b1","paper.7abbb4","paper.d7aec0","paper.92aabd"])
        card(x,z,[(-w,0),(w,0),(w,h),(0,h+roof),(-w,h)],wall)
        card(x+.06,z,[(-w-.2,h-.05),(0,h+roof+.17),(w+.2,h-.05),(w+.13,h-.22),(0,h+roof-.06),(-w-.13,h-.22)],"paper.984756")
        # Hand-cut fascia, ceiling rosette and chimney behind the roof.
        if (i+j)%3:
            card(x-.14,z+.62,[(-.16,h),(.16,h),(.16,h+roof+.29),(-.16,h+roof+.29)],"paper.ca7961")
            decal(x-.117,z+.62,h+roof+.26,.43,.115,"paper.8e4d45")
        decal(x+.021,z,h-.16,2*w-.057,.072,"paper.f4ca8b")
        disc(x+.026,z,h+.22,.201,"paper.f5dab0",24)
        disc(x+.04,z,h+.22,.155,"paper.424560",24)
        decal(x+.053,z,h+.22,.04,.32,"paper.f5d395")
        decal(x+.053,z,h+.22,.31,.04,"paper.f5d395")
        decal(x+.012,z,.122,2*w,.215,"paper.c47d63")
        for k in range(3):
            for f in range(max(1,int(h/1.26))):
                a,b = z+(k-1)*.84,h-.61-1.11*f
                decal(x+.025,a,b,.56,.708,"paper.614358")
                decal(x+.035,a,b,.46,.584,"pane.ffdc8a" if rng.random()>.43 else "paper.669aa4")
                decal(x+.046,a,b,.035,.61,"paper.fce1bd")
                decal(x+.048,a,b,.49,.032,"paper.fce1bd")
                decal(x+.052,a,b-.363,.664,.063,"paper.fbecbe")
                if f==0 and (i+k)%3==0:
                    decal(x+.062,a,b-.306,.48,.126,"paper.9b514b")
                    for m in (-1,0,1):
                        decal(x+.072,a+m*.141,b-.205,.112,.128,"paper.558267")
        shade(x,.001,z,1.16,w*1.35)
# Slotted feet are real cross cards, silhouettes alternate cypress and scalloped crowns.
for i in range(-6,7):
    x,z = rng.uniform(-14.,-11.07),i*3.33-.56
    h = rng.uniform(1.95,3.38)
    card(x,z,[(-.142,0),(.142,0),(.077,h*.61),(-.079,h*.61)],"paper.aa7041")
    box((x-.053,.12,z),(.88,.24,.086),"paper.b78355")
    shade(x,.002,z,1.15,.62)
    if i%2:
        shape = [(-.82,.64),(-.46,1.39),(-.72,1.32),(-.33,2.01),(-.46,1.98),(0,3.16),
                 (.46,1.98),(.33,2.01),(.72,1.32),(.46,1.39),(.82,.64)]
        card(x+.076,z,[(w,h*y/3.16) for w,y in shape],"paper.498e81")
        for w,y in ((.63,.98),(.45,1.67),(.29,2.38)):
            card(x+.10,z,[(-w,h*y/3.16),(.025,h*(y+.28)/3.16),(w,h*y/3.16),
                          (0,h*(y+.11)/3.16)],"paper.96bf86",.036)
    else:
        def crown(i):
            a = tau*i/60
            r = (.83+.067*cos(a*8)+.059*sin(3*a))
            return r*cos(a),h*.69+r*1.13*sin(a)
        card(x+.038,z,[crown(k) for k in range(60)],"paper.77aa64")
        for k in range(5):
            a=k*1.93
            u=z+.41*cos(a)
            t=h*.692+.49*sin(a)
            card(x+.067,z,[(u-z-.173,t),(u-z+.042,t+.123),(u-z+.19,t+.07),
                           (u-z+.041,t-.027)],"paper.a5c771",.036)
    for d in (-1,1):
        tube([(x+.061,.3,z),(x+.061,h*.6,z+.31*d)],.021,"paper.a76c43",6)
# Suspended paper clouds and the brass arc of the clockwork sun.
for i in range(9):
    x,z,y = -22+i%3*3,i*5.88-22,5.1+1.78*(i%2)+rng.random()
    shape = [(-2.34,0),(-2.45,.19)]
    for center,r in [(-1.76,.69),(-.15,.93),(1.54,.76)]:
        shape.extend((center-r*cos(pi*j/16),.2+r*sin(pi*j/16)) for j in range(17))
    shape.extend([(2.3,.12),(2.24,0)])
    card(x,z,[(a,b+y) for a,b in shape],"paper.fff6df")
    decal(x+.02,z,y+.11,4.244,.086,"paper.f7d4be")
    for d in (-1,1): tube([(x-.04,y0,z+1.1*d) for y0 in (.21+y,24)],.013,walnut,6)
part("Track")
tube([(-20.27,1.4+8.9*sin(i*pi/80),-1.6+10.5*cos(i*pi/80)) for i in range(81)],.024,gold)
part("Sun")
disc(0,0,0,1.24,"sun.ffcc5d",72)
disc(.045,0,0,1.115,"sun.ffdf85",72)
for j in range(12):
    a = j*tau/12
    card(0,0,[(r*cos(a+b),r*sin(a+b)) for r,b in [(1.37,-.084),(1.74,0),(1.37,.084)]],"paper.f6b34b",.076)
