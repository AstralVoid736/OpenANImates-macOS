# Hinged travel board. Coordinates refer to the open board, Y up. The spine
# runs along X at Y=.0265. Each file and rank is 44 mm wide.
ebony = "walnut.633c33"
maple = "wood.f8d69c"
border = "walnut.8a523a"
inlay = "metal.e6bd74"
for sign,name in [(1,"Game2"),(-1,"ChessLid")]:
    part(name)
    z=.096*sign
    box((0,.0116,z),(.384,.0232,.1915),border,.0035)
    box((0,.0235,z),(.382,.002,.190),ebony,.0008)
    box((0,.025,sign*.1835),(.382,.002,.015),border,.0006)
    for s in (-1,1):
        box((.1835*s,.025,sign*.088),(.015,.002,.176),border,.0006)
        box((.177*s,.0261,z),(.0011,.00025,.182),inlay)
        box((.1845*s,.013,z),(.003,.002,.19),inlay)
        box((s*.1918,.013,z),(.0006,.002,.178),inlay)
        # Interleaved hinge barrels at either end of the board.
        for j in range(3):
            if (j==1)!=(sign==1):
                x=s*.133+j*.009
                tube([(x-.0044,.0265,0),(x+.0044,.0265,0)],.0019,inlay,12)
                box((x,.0256,.004*sign),(.008,.00075,.007),inlay,.0003)
        box((s*.114,.017,.192*sign),(.027,.012,.002),inlay,.0008)
        for t in (-1,1):
            bulb((s*.114+t*.009,.017,.1934*sign),(.0015,.0015,.0006),black,10,6)
    box((0,.0261,sign*.177),(.354,.00025,.0011),inlay)
    for i in range(8):
        x=(i-3.5)*.044
        legend("abcdefgh"[i],(x,.02616,sign*.184),(sign,0,0),(0,0,-sign),.0058,.0075,ivory)
        for j in range(4):
            rank=3-j if sign==1 else 4+j
            zz=sign*(j+.5)*.044
            box((x,.0252,zz),(.04395,.0016,.04395),ebony if (i+rank)%2==0 else maple)
            if i==0:
                for s in [-1,1]:
                    legend(str(rank+1),(s*.184,.02613,zz),(-s,0,0),(0,0,s),.0055,.0074,ivory)

# Outer lid with a two-tone parquet diamond, fine brass rules and recessed title.
part("ChessLid")
box((0,-.00015,-.096),(.349,.00045,.158),ebony,.0002)
for side in [-1,1]:
    box((side*.179,-.00055,-.096),(.001,.0005,.169),inlay)
    box((0,-.00055,-.096+side*.084),(.358,.0005,.001),inlay)
    for j in range(3):
        box((side*(.119+j*.017),-.0007,-.096),(.011,.0006,.011),maple if j==1 else inlay,0,R("Y",pi*.25))
legend("C H E S S",(0,-.0009,-.096),(1,0,0),(0,0,1),.177,.032,inlay)

# Turned profiles. Every template is instanced by piece type, including promotions.
# Stone is shaded ivory or lacquered midnight blue in the room shader.
stone="enamel.f8e4bd"
felt="fabric.284b45"
def pedestal(name,h,r):
    part("Chess"+name)
    lathe((0,0,0),[(0,.0001),(0,r*.87),(.0009,r*.91)],felt,28)
    lathe((0,0,0),[(.00085,r*.9),(.0018,r),(.004,r),(.005,r*.95),(.0061,r*.80),
                    (.0075,r*.86),(.0095,r*.70),(.011,r*.65),(.015,r*.46),
                    (h*.76,r*.36),(h-.005,r*.42),(h-.003,r*.65),(h-.001,r*.65),
                    (h,r*.50),(h,.00005)],stone,32)
    ring((0,.0068,0),r*.81,.0006,inlay,26)
    ring((0,h-.0012,0),r*.63,.0005,inlay,24)

pedestal("Pawn",.025,.013)
bulb((0,.0305,0),(.0082,.0089,.0082),stone,24,16)
pedestal("Rook",.032,.0164)
lathe((0,0,0),[(.030,.0095),(.035,.0126),(.038,.0138),(.041,.0138),(.041,.0001)],stone,28)
for i in range(6):
    a=tau*i/6
    box((.0106*sin(a),.043,.0106*cos(a)),(.0075,.006,.0054),stone,.00075,R("Y",a),2)
pedestal("Bishop",.036,.016)
lathe((0,0,0),[(.035,.007),(.039,.010),(.044,.0105),(.049,.0085),
               (.055,.003),(.057,.0001)],stone,32)
bulb((0,.056,0),(.0035,.0035,.0035),stone,18,10)
for s in [-1,1]:
    tube([(s*.0098,.044,.002),(s*.0062,.052,-.003)],.001,ebony,8)

pedestal("Knight",.0225,.016)
# Tapered carved horse profile. A convex bevel on each flank keeps light on the jaw.
silhouette=[(-.009,.020),(-.012,.025),(-.011,.036),(-.014,.042),(-.010,.045),
            (-.009,.050),(-.004,.054),(.004,.052),(.008,.047),(.017,.041),
            (.017,.036),(.013,.034),(.004,.038),(.002,.034),(.010,.026),(.009,.020)]
n=len(silhouette)
vs=[]
for x,shrink in [(-.007,.79),(-.0058,.96),(-.0038,1.),(.0038,1.),(.0058,.96),(.007,.79)]:
    vs.extend((x,.036+(y-.036)*shrink,-z*shrink) for z,y in silhouette)
fs=[tuple(reversed(range(n))),tuple(range(n*5,n*6))]
for j in range(5):
    for i in range(n):
        k=j*n+i
        b=j*n+(i+1)%n
        fs.append((k,b,b+n,k+n))
geometry(vs,fs,stone,smooth=True)
for s in (-1,1):
    tube([(s*.0038,.049,.001),(s*.0046,.058,.004)],[.0033,.00045],stone,12)
    bulb((s*.0067,.045,-.0046),(.0009,.0015,.0014),inlay,12,8)
    tube([(s*.006,.037,-.012),(s*.006,.044,-.010)],.00052,inlay,8)
for j in range(5):
    tube([(0,.028+j*.004,.009),(0,.03+j*.004,.014-j*.00025)],[.0029,.0007],stone,10)

pedestal("Queen",.044,.0175)
lathe((0,0,0),[(.043,.007),(.048,.008),(.057,.0125),(.058,.0125),(.058,.0001)],stone,32)
ring((0,.0565,0),.012,.0009,inlay,28)
for i in range(9):
    a=tau*i/9
    bulb((.011*cos(a),.059,.011*sin(a)),(.0022,.0033,.0022),stone,12,8)
bulb((0,.059,0),(.0052,.006,.0052),inlay,18,12)

pedestal("King",.046,.018)
lathe((0,0,0),[(.045,.009),(.049,.009),(.053,.012),(.056,.0135),(.058,.012),
               (.060,.008),(.061,.0001)],stone,32)
ring((0,.056,0),.013,.0009,inlay,32)
box((0,.0668,0),(.004,.014,.004),inlay,.0007)
box((0,.068,0),(.012,.0035,.0038),inlay,.00065)
