# The finish replaces the boards at the same elevation. No seams under tile.
for shell, width, depth, z in (("BedroomFloor",6.,6.,0.),("HallFloor",8.,6.8,6.4)):
    part(shell+"@finish")
    grid(60,56,lambda u,v: ((u-.5)*width,0.,z+(.5-v)*depth),"solid.ffffff")

# The bedding, shelf contents, lamps and workstation electronics are shared.
# Preserve the original footprint, mattress, drawer runners and door tracks.
def bedroom(style):
    tech=style=="tech"
    shell="solid.354053" if tech else "solid.edece6"
    edge="metal.6a839c" if tech else "solid.b6c9c6"
    line="solid.77d5cc" if tech else "solid.7d9b9d"
    inset="solid.1c2633" if tech else "solid.96a7ab"
    fabric="suede.47566c" if tech else "suede.b4cec4"
    liner="fabric.465362" if tech else "fabric.abc1c4"
    def select(name):
        part(name+"@"+style)

    select("Bed")
    bx=-2.2
    if tech:
        # Undercut support, extruded alloy lip and two padded head rests.
        box((bx,.098,.53),(1.044,.196,1.938),inset,.028)
        box((bx,.194,.53),(1.236,.051,2.156),edge,.014)
        box((bx,.273,.53),(1.325,.143,2.25),shell,.028)
        box((bx,.337,.53),(1.295,.025,2.21),edge,.012)
        box((bx,.606,1.646),(1.317,.784,.104),inset,.042)
        for side in (-1,1):
            x=bx+side*.315
            box((x,.75,1.581),(.612,.429,.083),fabric,.041,segments=7)
            box((x,.968,1.568),(.461,.005,.012),line,.002)
            for i in range(3):
                box((x+side*(.142+.031*i),.885,1.538),(.014,.055,.003),edge,.001,R("Z",-.38))
            box((bx+side*.662,.269,.53),(.003,.025,2.061),inset,.001)
            box((bx+side*.664,.268,.46),(.002,.005,1.846),line,.0009)
            for z in (-.447,1.501):
                tube([(bx+side*x0,.268,z) for x0 in (.662,.666)],.008,edge,10)
        box((bx,.27,-.595),(.996,.036,.004),inset,.002)
        for side in (-1,1):
            box((bx+side*.359,.27,-.598),(.216,.006,.003),line,.001)
    else:
        # A soft continuous radius returns into a low plinth.
        box((bx,.091,.53),(1.156,.182,2.055),inset,.063,segments=7)
        box((bx,.232,.53),(1.33,.24,2.25),shell,.091,segments=9)
        box((bx,.343,.53),(1.259,.019,2.145),edge,.009)
        box((bx,.607,1.637),(1.33,.748,.118),shell,.057,segments=8)
        box((bx,.747,1.584),(1.224,.387,.104),fabric,.051,segments=8)
        for i in range(6):
            x=bx+(i-2.5)*.191
            box((x,.75,1.53),(.176,.324,.048),fabric,.023,segments=6)
        for side in (-1,1):
            box((bx+side*.664,.23,.53),(.004,.016,2.032),edge,.002)
        box((bx,.23,-.594),(1.11,.016,.004),edge,.002)

    select("Desk")
    # Keep the working surface at 780 mm, including the front edge.
    box((0,.749,-2.47),(2.46,.062,.90),shell,.011 if tech else .03,segments=7)
    box((0,.707,-2.47),(2.361,.027,.811),inset if tech else edge,.012)
    box((0,.62,-2.832),(2.22,.164,.045),shell,.012)
    for side in (-1,1):
        x=side*1.135
        if tech:
            # Telescopic T-legs with slotted side plates.
            box((x,.042,-2.465),(.112,.051,.749),edge,.015)
            for z in (-2.77,-2.16):
                box((x,.009,z),(.101,.018,.11),inset,.008)
            box((x,.257,-2.508),(.101,.394,.156),shell,.012)
            box((x,.45,-2.508),(.108,.025,.165),inset,.008)
            box((x,.567,-2.508),(.077,.262,.122),edge,.011)
            box((x,.679,-2.47),(.106,.049,.677),edge,.01)
            for i in range(5):
                box((x,.31+i*.022,-2.429),(.053,.008,.003),inset,.001)
            box((side*.913,.728,-2.0195),(.458,.004,.002),line,.0008)
        else:
            box((x,.359,-2.476),(.087,.697,.727),shell,.041,segments=8)
            box((x,.017,-2.476),(.074,.034,.624),edge,.014)
            box((x,.364,-2.113),(.008,.526,.004),edge,.0018)
    dx=-.863
    box((dx,.495,-2.756),(.422,.431,.033),shell,.008)
    for side in (-1,1):
        box((dx+side*.202,.495,-2.433),(.019,.431,.616),shell,.008)
    box((dx,.287,-2.433),(.397,.015,.616),shell,.006)
    for i in range(3):
        y=.355+i*.134
        select("Desk")
        for side in (-1,1):
            box((dx+side*.188,y,-2.441),(.01,.023,.586),edge,.002)
        select("Drawer"+str(i))
        box((dx,y-.044,-2.407),(.362,.012,.576),shell,.003)
        box((dx,y-.037,-2.4),(.332,.003,.55),liner,.001)
        box((dx,y,-2.69),(.36,.096,.014),shell,.004)
        for side in (-1,1):
            box((dx+side*.174,y,-2.4),(.014,.099,.568),shell,.004)
            box((dx+side*.182,y,-2.402),(.002,.012,.538),edge)
        box((dx,y,-2.097),(.405,.124,.044),shell,.007 if tech else .021)
        if tech:
            box((dx,y,-2.074),(.332,.054,.005),inset,.002)
            for side in (-1,1):
                box((dx+side*.109,y,-2.059),(.019,.021,.036),edge,.006)
            box((dx,y,-2.041),(.24,.027,.018),edge,.007)
            box((dx,y,-2.031),(.144,.003,.002),line,.0008)
        else:
            box((dx,y+.022,-2.073),(.159,.033,.007),inset,.003)
            box((dx,y+.033,-2.062),(.167,.016,.031),edge,.007)

    select("Wardrobe")
    for z in (.64,2.70):
        box((2.458,1.14,z),(.918,2.28,.04),shell,.009 if tech else .019)
        box((2.0,1.14,z),(.011,2.216,.026),edge,.005)
    box((2.892,1.14,1.67),(.051,2.28,2.042),inset,.006)
    for y in (.106,.683,1.201,1.719,2.237):
        box((2.541,y,1.67),(.658,.058,2.044),shell,.007)
        box((2.214,y,1.67),(.006,.011,2.033),edge,.002)
    for y in (.043,2.255):
        box((2.111,y,1.67),(.224,.086 if y<1 else .048,2.044),shell,.007)
        for x in (2.066,2.167):
            box((x,.087 if y<1 else 2.229,1.67),(.045,.006,2.04),edge,.002)
    for i in range(2):
        select("Slider" if i==0 else "Wardrobe")
        x,z=2.066+.101*i,1.17+i
        sign=-1 if i==0 else 1
        grip=z+sign*.338
        box((x,1.158,z),(.053,2.136,1.014),shell,.009 if tech else .025)
        if tech:
            box((x-.027,1.164,z),(.004,1.979,.907),inset,.001)
            for y,h in ((.497,.626),(1.279,.91),(1.946,.397)):
                box((x-.034,y,z),(.014,h,.886),shell,.006)
            for j in range(6):
                box((x-.042,1.94,z-sign*(.161+.039*j)),(.003,.174,.017),inset,.001,R("X",.32*sign))
            box((x-.043,1.279,z-sign*.41),(.004,.806,.006),line,.002)
            box((x-.046,1.14,grip),(.012,.471,.065),inset,.006)
            box((x-.055,1.14,grip+sign*.017),(.016,.439,.017),edge,.007)
        else:
            box((x-.027,1.133,grip),(.012,.524,.071),edge,.006)
            box((x-.037,1.13,grip),(.011,.481,.047),inset,.005)
            box((x-.049,1.136,grip+sign*.019),(.024,.457,.018),shell,.008)
            for j in range(3):
                box((x-.027,.239+.027*j,z-sign*.27),(.004,.009,.221),edge,.0018)

for variant in ("tech","modern"):
    bedroom(variant)
