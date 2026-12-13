in vec3 world, tint, N;
in vec2 uv, visibility;
in vec3 localPoint;
flat in int kind;
flat in float opacity;
uniform sampler2D atlas, finishes, editions, displayA, displayB;
uniform sampler2D occluders;
uniform sampler2D actorDepth;
uniform mat4 actorView;
uniform bool actorPresent;
uniform mat4 sunView, pendantView, taskView;
uniform vec3 shadowMask;
uniform vec2 windowSlope;
uniform int shadowPass;
uniform vec2 activeScreen;
uniform vec3 eye;
uniform mat4 body,cup,ashtray,lighter,packBox,remoteModel;
uniform mat4 deskLamp;
uniform vec4 lounge,liquid,smoking,props;
uniform vec4 computer,roomStrip,landing,buttons;
uniform float roomTime;
uniform vec4 lights, contact, seated, joints;
uniform vec2 soleLengths;
uniform vec4 footA, footB, resident;
uniform vec2 overhead;
out vec4 result;

vec3 tile(vec2 cell,vec2 coord){
    // Reflected repeats avoid cross-cell seams on long grain and upholstery.
    vec2 st=1.-abs(mod(coord,2.)-1.);
    return textureGrad(atlas,.5*cell+.016+.468*st,.468*dFdx(coord),.468*dFdy(coord)).rgb;
}
vec3 finishTile(vec2 cell,vec2 coord){
    vec2 st=1.-abs(mod(coord,2.)-1.);
    return textureGrad(finishes,.5*cell+.016+.468*st,.468*dFdx(coord),.468*dFdy(coord)).rgb;
}
float valueOf(vec3 c){return dot(c,vec3(.27,.64,.09));}
float linen(vec2 coord){
    return clamp(valueOf(finishTile(vec2(0),coord))/.805,.65,1.31);
}
float shadowTile(mat4 matrix,vec3 tileRect,vec3 point,float bias){
    vec4 projected=matrix*vec4(point,1.);
    if(projected.w<=.001) return 0.;
    vec3 ndc=projected.xyz/projected.w;
    float edge=max(abs(ndc.x),abs(ndc.y));
    if(edge>=.99 || abs(ndc.z)>=1.) return 0.;
    vec2 p=tileRect.xy+(.5+.5*ndc.xy)*tileRect.z;
    ivec2 centre=ivec2(p);
    vec2 d=fract(p)-.5;
    vec2 lo=.5*(.5-d)*(.5-d);
    vec2 hi=.5*(.5+d)*(.5+d);
    vec3 wx=vec3(lo.x,.75-d.x*d.x,hi.x);
    vec3 wy=vec3(lo.y,.75-d.y*d.y,hi.y);
    float z=.5+.5*ndc.z-bias;
    float blocked=0.;
    for(int y=0;y<3;++y){
        for(int x=0;x<3;++x){
            float depth=texelFetch(occluders,centre+ivec2(x-1,y-1),0).r;
            blocked+=wx[x]*wy[y]*step(depth,z);
        }
    }
    return blocked*(1.-smoothstep(.913,.99,edge));
}
// The rig fits an orthographic shadow map around the occupied volume.
// Receivers beyond its far plane are legal, the clear depth is not a caster.
float actorShadow(vec3 at,vec3 normal){
    vec3 q=(actorView*vec4(at,1.)).xyz*.5+.5;
    if(q.z<=0. || any(lessThan(q.xy,vec2(0.))) || any(greaterThan(q.xy,vec2(1.)))) return 0.;
    mat3 rows=transpose(mat3(actorView));
    float span=2./max(length(rows[2]),.001);
    float facing=dot(normal,-rows[2])*.5*span;
    if(facing<=.015 || (q.z-1.)*span>3.1) return 0.;
    vec2 spread=vec2(length(rows[0]),length(rows[1]))*(.0017+.0043*smoothstep(.15,1.8,q.z));
    float shadow=0.;
    for(int y=-1;y<=1;++y){
        for(int x=-1;x<=1;++x){
            float d=textureLod(actorDepth,q.xy+vec2(x,y)*spread,0.).r;
            float gap=(q.z-d)*span;
            if(d<.99999) shadow+=smoothstep(.001,.012,gap)*(1.-smoothstep(.38,3.1,gap));
        }
    }
    return shadow*(1./9.)*smoothstep(.015,.315,facing);
}
// Reflect the rectangular light source in the glazing, clear coat and steel.
float windowImage(vec3 origin,vec3 ray,float gap,float blur){
    if(ray.x>-.015 || gap<.001) return 0.;
    vec3 hit=origin+ray*((-2.85-origin.x)/ray.x);
    vec2 offset=abs(hit.zy-vec2(-1.6,1.64));
    vec2 edge=offset-vec2(gap,.84);
    float pane=1.-smoothstep(-blur,blur,max(edge.x,edge.y));
    float frame=min(offset.x,abs(hit.z+1.6-.893*lounge.z));
    pane*=.38+.62*smoothstep(.017,.048+blur*.45,frame);
    pane*=.54+.46*smoothstep(.01,.033+blur*.45,abs(hit.y-2.164));
    return pane*smoothstep(.0,.13,origin.x+2.85);
}
float line(float t,float width){
    float aa=max(fwidth(t),.0001);
    float detail=1.-smoothstep(width-aa,width+aa,abs(fract(t+.5)-.5));
    return mix(detail,min(1.,2.*width),smoothstep(.21,.76,aa));
}
float ellipse(vec2 p,vec2 r){
    vec2 d=p/r;
    return 1.-smoothstep(.25,1.,dot(d,d));
}
float footprint(vec2 delta,vec2 halfSize,float blur){
    vec2 d=abs(delta)-halfSize;
    float sdf=length(max(d,vec2(0.)))+min(max(d.x,d.y),0.);
    return 1.-smoothstep(-blur,blur,sdf);
}
float soleShadow(vec2 floorPoint,vec4 foot,float span){
    if(foot.w<.001) return 0.;
    float c=cos(foot.z),s=sin(foot.z);
    vec2 d=mat2(c,s,-s,c)*(floorPoint-foot.xy);
    // Taper the arch between the heel and toe. Both soles share a single
    // visibility term, even when their penumbrae overlap.
    float extent=span>0.?span:.223;
    float width=extent*(.169+.043*smoothstep(-.046,.028,d.y));
    return foot.w*footprint(d,vec2(width,.47*extent),.032+.046*(1.-foot.w));
}
float furnitureContact(vec2 p){
    float shade=0.;
    if(p.y<-.46){
        vec2 post=abs(vec2(abs(p.x)-1.14,abs(p.y+2.48)-.34));
        shade=.21*footprint(post,vec2(.042),.061);
        shade=max(shade,.21*footprint(p-vec2(-.503,-2.389),vec2(.124,.244),.062));
        vec2 chair=p-vec2(0.,-1.65+joints.x);
        if(dot(chair,chair)<.21){
            // Fold the five actual spokes and caster contacts into one sector.
            float a=mod(atan(chair.x,chair.y+.00001)-.30+.6283185,1.256637)-.6283185;
            vec2 spoke=vec2(sin(a),cos(a))*length(chair);
            shade=max(shade,.10*footprint(spoke-vec2(0.,.162),vec2(.031,.158),.072));
            shade=max(shade,.165*footprint(spoke-vec2(0.,.334),vec2(.037,.029),.043));
        }
    }
    if(p.x< -1.32){
        shade=max(shade,.18*footprint(p-vec2(-2.2,.53),vec2(.641,1.105),.173));
        vec2 d=p-vec2(-2.073,-2.351);
        shade=max(shade,.16*(1.-smoothstep(.078,.173,length(d))));
    }
    if(p.x< -2.23 && p.y>1.63){
        vec2 post=abs(p-vec2(-2.649,2.31))-vec2(.151,.46);
        shade=max(shade,.15*footprint(post,vec2(.034),.059));
    }
    if(p.x>1.47){
        shade=max(shade,.20*footprint(p-vec2(2.54,1.67),vec2(.411,1.035),.116));
        vec2 post=abs(p-vec2(2.225,-1.105))-vec2(.323,.296);
        shade=max(shade,.195*footprint(post,vec2(.031),.041));
        vec2 seat=p-(p.y< -1.105?vec2(2.244,-2.222):vec2(2.210,-.045));
        shade=max(shade,.224*(1.-smoothstep(.485,.645,length(seat*vec2(.98,1.025)))));
    }
    if(p.y< -2.22) shade=max(shade,.175*(1.-smoothstep(.093,.179,length(p-vec2(.817,-2.526)))));
    return shade;
}
float glint(vec3 normal,vec3 viewDir,vec3 lightDir){
    vec3 halfVector=viewDir+lightDir;
    float shine=dot(normal,halfVector)*inversesqrt(max(dot(halfVector,halfVector),1.e-6));
    return (.24*smoothstep(.952,.965,shine)+.26*smoothstep(.99,.996,shine))*smoothstep(-.03,.12,dot(normal,lightDir));
}
void main(){
    if(shadowPass!=0){ result=vec4(0.); return; }
    float day=clamp(lights.x,0.,1.), lamp=lights.y, ceiling=overhead.x;
    // Both drapes extend 1.159 m from rails 1.15 m off centre and overlap at closure.
    float gap=max(1.15-1.159*mix(.22,1.,lights.w),0.);
    float aperture=gap/.89502;
    float windowLight=lights.x*aperture;
    vec3 n=N*inversesqrt(max(dot(N,N),1.e-10));
    vec3 view=normalize(eye-world);
    if(dot(n,view)<0.) n=-n;
    vec3 color=tint;
    float alpha=1.;
    vec3 reflected=reflect(-view,n);
    float grazing=1.-clamp(dot(n,view),0.,1.);
    float dusk=1.-abs(2.*day-1.);
    float adaptation=1.-smoothstep(.08,1.04,windowLight+.89*ceiling+.26*lamp+.21*roomStrip.w);
    if(kind==37){
        float power=world.y>.9?computer.x:mix(computer.x,computer.w,.41);
        result=vec4(mix(vec3(.091,.109,.138),color,power),1.);
        return;
    }
    if(kind==38 && roomStrip.w>.001){
        vec3 opal=roomStrip.rgb*(1.16+.44*(1.-roomStrip.w))+vec3(.15*roomStrip.w);
        result=vec4(mix(vec3(.15,.16,.17),opal,smoothstep(.0,.13,roomStrip.w)),1.);
        return;
    }
    if(kind==39 || kind==40){
        vec3 led=kind==39?roomStrip.rgb:vec3(.61,.86,.97)*roomStrip.w;
        result=vec4(vec3(.125,.143,.181)+led*.83+vec3(.31)*buttons.z,1.);
        return;
    }
    if(kind==41){
        result=vec4(color*(.79+.21*max(dot(n,view),0.)),1.);
        return;
    }
    if(kind==7 || kind==8){
        if((kind==7?activeScreen.x:activeScreen.y)>.5){
            vec3 picture=kind==7?texture(displayA,uv).rgb:texture(displayB,uv).rgb;
            result=vec4(picture,1.);
            return;
        }
        float gloss=1.-smoothstep(.11,.46,abs(uv.x-.38*uv.y+.18*view.x-.16));
        float pane=windowImage(world,reflected,gap,.073);
        vec3 glass=vec3(.041,.052,.082)+vec3(.029,.039,.061)*(1.-uv.y);
        glass+=vec3(.034,.046,.069)*gloss+vec3(.17,.21,.25)*pane*(.28+day);
        glass+=roomStrip.rgb*(.056+.084*grazing);
        glass+=vec3(.088,.103,.134)*grazing*grazing+vec3(.024,.043,.066)*computer.x;
        result=vec4(glass*(.62+.38*max(day*aperture,ceiling)),1.);
        return;
    }
    if(kind==21){
        if(world.x> -2.985) discard; // old room-dev assets also contain indoor decals
        alpha=.22*ellipse(uv-vec2(.5),vec2(.5));
        result=vec4(vec3(.026,.016,.045)*alpha,alpha);
        return;
    }
    if(kind==22){
        float rim=1.-max(0.,dot(n,view));
        alpha=opacity*(.36+.44*smoothstep(.39,.92,rim));
        if(alpha<.002) discard;
    }
    if(kind==27){
        float h=liquid.z+dot(liquid.xy,uv);
        if(h<-.0515 || h>.059) discard;
        float rim=smoothstep(.042,.049,length(uv));
        float ring=1.-smoothstep(.00045,.00145,abs(length(uv)-.046));
        color+=vec3(.19,.109,.04)*rim+vec3(.24,.179,.116)*ring;
        color+=vec3(.26,.205,.14)*smoothstep(.28,.92,grazing);
        color+=vec3(.096,.061,.033)*sin(67.*length(uv));
    }else if(kind==28){
        float stripe=uv.x+.46*uv.y+.1*view.z;
        float highlight=(1.-smoothstep(.012,.036,abs(stripe-.59)))+
            .37*(1.-smoothstep(.034,.12,abs(stripe-.86)));
        alpha=.052+.09*(1.-abs(n.x*view.x))+.164*highlight;
        result=vec4((color*(.28+.58*day+.21*ceiling)+vec3(.19)*highlight)*alpha,alpha);
        return;
    }else if(kind==29){
        vec2 p=uv*vec2(372.,176.);
        float twill=line(p.x+p.y*.57,.21)*line(p.y,.29);
        float thread=linen(uv*vec2(8.,4.));
        color*=(.968+.048*twill+.058*grazing)*mix(1.,thread,.38);
    }else if(kind==30){
        if(smoking.y>.001){
            result=vec4(mix(vec3(.48,.135,.04),vec3(1.,.59,.131),smoking.y),1.);
            return;
        }
        color=vec3(.39,.247,.179);
    }else if(kind==31){
        float v=uv.y;
        float wisps=.67+.33*sin(24.*v-roomTime*3.4);
        alpha=.156*(.63+props.x)*wisps*(1.-smoothstep(.14,1.,v))*
              (1.-smoothstep(.07,.49,abs(uv.x-.5)));
        result=vec4(color*alpha,alpha);
        return;
    }else if(kind==32){
        vec2 cell=uv*vec2(114.,29.);
        cell.x+=.5*mod(floor(cell.y),2.);
        float d=length(fract(cell)-.5);
        float aa=min(.19,.5*fwidth(d));
        float hole=1.-smoothstep(.28-aa,.32+aa,d);
        color*=1.143-.573*hole;
    }else if(kind==33){
        alpha=.72*smoking.w;
        result=vec4(color*alpha,alpha);
        return;
    }else if(kind==34){
        vec2 woven=uv*vec2(73.,29.);
        float grille=max(line(woven.x+woven.y,.079),line(woven.x-woven.y,.079));
        if(grille<.22 && max(fwidth(woven.x),fwidth(woven.y))<1.6) discard;
        color*=.5+.69*grille;
    }else if(kind==35){
        result=vec4(color*(.205+.888*props.z),1.);
        return;
    }
    if(kind==25){
        result=vec4(color*(overhead.y > 0. ? .16 : 1.),1.);
        return;
    }
    bool wood=kind==1 || kind==46;
    bool fabric=kind==3 || kind==4 || kind==6 || kind==12 || kind==24 || kind==29 || kind==48;
    if(kind==1){
        vec3 grain=tile(vec2(0),uv);
        float streak=clamp(valueOf(grain)/.65,.72,1.26);
        color*=mix(vec3(streak),grain/vec3(.85,.61,.364),.31);
        color=mix(color,tint,.24);
    }else if(kind==46){
        vec3 grain=finishTile(vec2(0,1),uv);
        color=mix(color,grain*vec3(1.05,1.19,1.29),.66);
    }else if(kind==4){
        color=tile(vec2(0,1),uv*vec2(2.4,2.86));
        vec2 seam=abs(fract(uv*vec2(5.,6.)+.5)-.5);
        float valley=min(seam.x,seam.y);
        color*=.91+.09*smoothstep(0.,.048,valley);
        float thread=1.-smoothstep(.004,.012,valley);
        color=mix(color,vec3(1.,.823,.68),.44*thread*line((uv.x+uv.y)*154.,.32));
    }else if(kind==6){
        float hem=1.-smoothstep(.021,.028,abs(uv.y-.928));
        color=mix(color,tile(vec2(0,1),uv*vec2(2.7,4.7)),.28+.5*hem);
        color*=.956+.066*cos(uv.x*50.2655+uv.y*.64);
        color=mix(color,vec3(1.,.868,.639),.57*hem*line(uv.x*38.,.07));
    }else if(kind==11){
        color=tile(vec2(1),uv);
    }else if(kind==12){
        vec2 p=(world.xz-vec2(-.2,.42))/vec2(3.2,2.43)+.5;
        color=texture(finishes,.504+.492*clamp(p,0.,1.)).rgb;
        color=mix(color,vec3(.76,.489,.283),.25*(1.-abs(n.y)));
    }else if(kind==13){
        vec2 woven=uv*vec2(92.,120.);
        float threads=max(line(woven.x,.163),line(woven.y,.14));
        if(threads<.2 && max(fwidth(woven.x),fwidth(woven.y))<.8) discard;
        color*=.71+.48*threads+.083*cos(uv.x*25.13);
    }else if(kind==14 || kind==47){
        vec2 p=kind==47?world.xz:vec2(abs(n.z)>.5?world.x:world.z,world.y);
        float plaster=valueOf(finishTile(vec2(1,0),p*.86));
        color*=clamp(.45+.616*plaster,.9,1.067);
        if(kind==14){
            color*=.945+.066*smoothstep(.15,2.36,world.y);
            // A low-contrast wave print on the sea-glass wall behind the desk.
            if(world.z< -2.91 && n.z>.9){
                vec2 scale=p*vec2(4.,8.);
                vec2 a=fract(scale)-.5;
                vec2 b=fract(scale+.5)-.5;
                float radius=min(length(a*vec2(1.,.5)),length(b*vec2(1.,.5)));
                color+=vec3(.032,.025,.02)*line(radius*12.,.065);
            }
        }
    }else if(kind==15){
        float band=smoothstep(-.05,.64,-view.y);
        vec3 sky=mix(vec3(1.,.901,.736),vec3(.265,.715,.954),band);
        vec3 night=mix(vec3(.351,.359,.556),vec3(.075,.118,.282),band);
        color=mix(night,sky,day);
        color+=dusk*vec3(.326,.092,.008)*(1.-band);
        vec2 st=(world.zy+vec2(.21,.6))*.79;
        float seed=fract(sin(dot(floor(st),vec2(113.5,271.9)))*3858.17);
        color+=vec3(.55,.571,.493)*smoothstep(.91,.99,seed)*(1.-day)*band*
            (1.-smoothstep(.013,.054,length(fract(st)-.5)));
    }else if(kind==16){
        float depth=smoothstep(3.,16.,-world.x);
        color=mix(vec3(.69,.75,.49),vec3(.885,.87,.61),depth);
        color*=.83+.18*valueOf(finishTile(vec2(1,0),world.xz*.19));
    }else if(kind==17 || kind==18){
        vec3 paper=tile(vec2(1,0),uv);
        color*=mix(vec3(1.),paper/vec3(.81,.58,.36),.94);
        if(kind==18) color*=.66+.36*cos(uv.y*144.+sin(uv.x*6.28));
    }else if(kind==42){
        color=texture(editions,uv).rgb;
    }else if(kind==43){
        float sheets=line(uv.x+.032*sin(uv.y*8.),.078);
        color*=1.-.118*sheets;
    }else if(kind==44){
        float vein=abs(uv.x-.5);
        float rib=line(uv.y*7.-vein*1.78,.036)*smoothstep(.02,.127,vein);
        float mottling=valueOf(finishTile(vec2(1,0),uv));
        color*=mix(.72,1.14,uv.y)*(.74+.29*mottling+.081*step(.5,uv.x));
        color=mix(color,vec3(.791,.883,.482),.23*rib+.145*smoothstep(.36,.49,vein));
    }else if(kind==45){
        color*=.825+.175*max(n.y,0.);
    }else if(kind==48){
        color*=.952+.068*linen(uv*4.);
    }
    if(fabric && kind!=29){
        // The weave stays attached to its rest pose when the seat or hem moves.
        vec2 yarn=vec2(localPoint.x+localPoint.z,localPoint.y+.53*localPoint.z);
        if(kind==4 || kind==6) yarn=uv*vec2(1.49,1.86);
        if(kind==12) yarn=world.xz;
        color*=mix(1.,linen(yarn*(kind==12?2.36:4.44)),kind==48?.43:.29);
    }

    // The diorama stays outdoors. Interior switches never change its exposure.
    if(kind==9 || kind==20){
        result=vec4(kind==20?mix(vec3(.858,.94,1.),color,day):color,1.);
        return;
    }
    if(world.x < -2.985){
        float over=day*smoothstep(.43,3.8,eye.x+2.94);
        vec3 outside=kind==15?color:color*mix(vec3(.26,.39,.69),vec3(1.11,1.09,1.),day);
        if(kind==19) outside=mix(color,vec3(.612,.803,.886),day*.86);
        if(kind!=15){
            float haze=smoothstep(9.,29.,-world.x);
            outside=mix(outside,mix(vec3(.279,.319,.526),vec3(.925,.88,.81),day),haze*.22);
        }
        result=vec4(mix(outside,vec3(1.,.985,.954),over*.89),1.);
        return;
    }

    // Lilac bounce in the unlit room preserves local colour in the shadows.
    // Warm bounce comes from the floor. The sky and strip stay directional.
    vec3 fill=mix(vec3(.135,.149,.192),vec3(.204,.238,.323),adaptation);
    fill*=.91+.135*n.y;
    fill+=vec3(.09,.048,.022)*max(-n.y,0.)*min(1.,windowLight+ceiling);
    float coating=0.;
    if(kind==2) coating=.84;
    else if(kind==5 || kind==49) coating=.67;
    else if(kind==27 || kind==36) coating=.96;
    else if(wood) coating=.121;
    else if(kind==45) coating=.196;
    else if(kind==0) coating=.096;
    bool polished=coating>0.;
    bool floorSurface=world.y<.039 && n.y>.68;
    float below=clamp(.758-world.y,0.,.758);
    float overheadBlock=0.;
    float windowBlock=0.;
    bool fallback=(shadowMask.y<.5 && ceiling>0.) || (shadowMask.x<.5 && windowLight>.001);
    if(fallback && below>.006 && world.z< -1.51){
        // Keep the coarse projections on drivers without a depth attachment.
        vec2 toCeiling=world.xz*(1.-below/(2.632-world.y));
        vec2 toPane=world.xz-vec2(1.,windowSlope.y)*(below/max(.1,windowSlope.x));
        vec2 desk=vec2(0.,-2.47);
        overheadBlock=footprint(toCeiling-desk,vec2(1.23,.45),.026+.30*below);
        windowBlock=footprint(toPane-desk,vec2(1.23,.45),.021+.153*below);
    }
    if(fallback && world.x>1.34 && world.y<.465){
        float low=.465-world.y;
        vec2 projected=world.xz*(1.-low/(2.632-world.y));
        overheadBlock=max(overheadBlock,footprint(projected-vec2(2.225,-1.105),vec2(.407,.372),.025+.26*low));
        vec2 projectedSun=world.xz-vec2(1.,windowSlope.y)*(low/max(.1,windowSlope.x));
        windowBlock=max(windowBlock,footprint(projectedSun-vec2(2.225,-1.105),vec2(.403,.37),.02+.18*low));
    }
    if(fallback && floorSurface && world.x< .56 && world.z< -1.72){
        vec2 tower=vec2(-.503,-2.389);
        overheadBlock=max(overheadBlock,footprint(world.xz*.792-tower,vec2(.123,.237),.135));
        windowBlock=max(windowBlock,footprint(world.xz-vec2(1.,windowSlope.y)*(.53/max(.1,windowSlope.x))-tower,vec2(.124,.235),.126));
    }
    vec3 reflection=vec3(0.);
    float daylightBeam=0.;
    if(aperture>0.){
        vec3 key=normalize(vec3(-1.,windowSlope.x,-windowSlope.y));
        float nd=dot(n,key);
        float bands=.744+.131*smoothstep(-.35,-.18,nd)+.176*smoothstep(.31,.52,nd);
        vec3 sky=mix(vec3(.132,.195,.32),vec3(.703,.734,.766),day);
        sky+=vec3(.157,.038,-.049)*dusk;
        fill+=sky*bands*aperture;
        float reach=world.x+2.73;
        float side=1.-smoothstep(.0,4.68,reach);
        float pane=1.-smoothstep(gap,gap+.53,abs(world.z+1.6));
        fill+=side*pane*vec3(.17,.21,.28)*(.27*aperture+windowLight);
        // Project the unoccluded part of the window and both mullions onto receivers.
        float across=world.z+1.6-windowSlope.y*reach;
        float stripe=abs(across);
        float frame=min(stripe,abs(across-.893*lounge.z));
        float height=world.y+windowSlope.x*reach;
        float beam=(1.-smoothstep(gap-.065,gap+.065,stripe))*smoothstep(.018,.075,frame);
        beam*=smoothstep(.76,.86,height)*(1.-smoothstep(2.42,2.52,height));
        float opening=smoothstep(.016,.058,-across*sign(lounge.z)-(.968-.893*abs(lounge.z)));
        beam*=mix(smoothstep(.016,.054,abs(height-2.164)),1.,opening)*smoothstep(.02,.13,reach);
        if(beam>.001 && shadowMask.x>.5 && kind!=22)
            windowBlock=shadowTile(sunView,vec3(1280.,0.,768.),world+n*.0023,.00029);
        beam*=1.-.91*windowBlock;
        daylightBeam=beam*windowLight;
        vec3 directSun=mix(vec3(.667,.541,.338),vec3(.929,.451,.151),dusk);
        fill+=windowLight*beam*directSun*smoothstep(.02,.56,nd);
        if(kind==6 || kind==44) fill+=vec3(.21,.132,.066)*windowLight*abs(nd);
        if(polished){
            float paneGloss=windowImage(world,reflected,gap,wood?.204:.062);
            reflection+=windowLight*vec3(1.,.95,.87)*glint(n,view,key)*(.21+.79*beam);
            reflection+=vec3(.324,.398,.495)*paneGloss*(.206+.794*day)*(.36+.64*grazing);
        }
    }
    if(ceiling>0.){
        vec3 delta=vec3(0.,2.632,0.)-world;
        float r2=dot(delta,delta);
        vec3 l=delta*inversesqrt(max(r2,.0001));
        float direct=.175+.645*max(dot(n,l),0.)+.18*smoothstep(.21,.37,dot(n,l));
        float shade=mix(.42,1.,smoothstep(-.12,.18,delta.y));
        vec3 warm=vec3(1.,.901,.788)*ceiling;
        float falloff=shade/(1.65+.37*r2);
        // A broad bounced component keeps the walls readable beyond the pool on the rug.
        if(shadowMask.y>.5 && kind!=22 && delta.y>.105)
            overheadBlock=shadowTile(pendantView,vec3(0.,0.,1280.),world+n*.0046,.000062);
        float exposed=1.-.885*overheadBlock;
        fill+=warm*(.451+1.57*exposed*falloff*direct);
        if(polished) reflection+=warm*glint(n,view,l)*min(1.,3.*falloff)*exposed;
        fill/=1.+.21*min(ceiling,1.)*min(windowLight,1.);
    }
    if(lamp>0. && world.y>=.775 && world.z<-.94 && world.x<.61){
        vec3 delta=deskLamp[3].xyz-world;
        float r2=dot(delta,delta);
        vec3 l=delta*inversesqrt(max(r2,.0001));
        float cone=smoothstep(.54,.87,dot(l,deskLamp[1].xyz));
        cone*=smoothstep(.016,.094,dot(delta,deskLamp[1].xyz));
        float falloff=1.-smoothstep(.42,2.08,r2);
        float wrap=.1+.9*max(dot(n,l),0.);
        float blocked=0.;
        if(shadowMask.z>.5 && kind!=22 && cone>.001)
            blocked=shadowTile(taskView,vec3(1280.,768.,768.),world+n*.0017,.000115);
        float spot=cone*wrap*.268*(1.-.92*blocked)/(.112+r2);
        float bounce=(.06+.176*wrap)/(1.+3.7*r2);
        vec3 amber=vec3(1.,.689,.332)*lamp*falloff;
        fill+=amber*(spot+bounce);
        if(polished) reflection+=amber*glint(n,view,l)*(.17+.83*cone)*(1.-blocked);
    }
    float wallEdge=min(2.94-abs(world.z),2.94-abs(world.x));
    float base=1.-smoothstep(.0,.24,min(world.y,3.-world.y));
    fill*=1.-.176*base*(1.-smoothstep(.0,.32,wallEdge));
    if(roomStrip.w>.001){
        // Distance to the nearest run of diffuser, including the ceiling return.
        vec2 band=vec2(wallEdge-.064,world.y-2.829);
        float r2=dot(band,band);
        float wash=1./(1.+.97*r2);
        float bounce=(.196+.456*wash)*(.86+.32*max(n.y,0.));
        vec3 bounced=mix(roomStrip.rgb,vec3(valueOf(roomStrip.rgb)),.23);
        fill+=bounced*bounce+roomStrip.rgb*(1.12/(1.+31.*r2));
        reflection+=roomStrip.rgb*(.18/(1.+64.*r2));
    }
    if(actorPresent && kind!=22) {
        float strength=min(.32,.078*aperture+.124*windowLight+.225*daylightBeam+.218*ceiling
            +.044*roomStrip.w+.122*lamp/(1.+3.*dot(deskLamp[3].xyz-world,deskLamp[3].xyz-world)));
        if(strength>.001) {
            float silhouette=actorShadow(world,n);
            fill*=1.-vec3(1.,.927,.752)*strength*silhouette;
            reflection*=1.-.65*silhouette;
        }
    }
    if(floorSurface){
        vec2 f=world.xz;
        float contactShade=furnitureContact(f)*mix(.49,1.,visibility.y);
        float shoe=max(soleShadow(f,footA,soleLengths.x),soleShadow(f,footB,soleLengths.y));
        float energy=clamp(.51*ceiling+.47*windowLight+.11*lamp,0.,1.);
        contactShade=max(contactShade,(.094+.097*energy)*shoe);
        if(seated.x>0.){
            vec3 delta=world-body[3].xyz;
            float bag=max(lounge.x,lounge.y);
            vec2 shoes=vec2(abs(dot(delta,body[0].xyz))-.143,dot(delta,body[2].xyz)+.53+.094*bag);
            float planted=seated.x*(1.-smoothstep(.0,.28,seated.z));
            contactShade=max(contactShade,.16*planted*footprint(shoes,vec2(.049,.112),.047));
        }
        fill*=1.-min(contactShade,.25)*vec3(.94,.88,.78);
    }
    if(world.y>.54 && world.y<.76 && world.x< -1.5){
        float bedding=resident.z*footprint(world.xz-resident.xy,vec2(.205,.802),.165);
        bedding=max(bedding,seated.z*footprint(world.xz-body[3].xz,vec2(.196,.81),.148));
        fill*=1.-.158*bedding;
    }
    if(abs(world.y-.78)<.01){
        float occ=(1.-smoothstep(.031,.084,length(world.xz-cup[3].xz)))*
            (1.-smoothstep(.01,.097,abs(cup[3].y-.842)));
        float stand=footprint(vec2(abs(world.x)-.42,world.z+2.676),vec2(.144,.079),.078);
        float lampBase=1.-smoothstep(.074,.131,length(world.xz-vec2(-.91,-2.39)));
        float desk=max(occ*.24,max(stand*.124,lampBase*.186));
        desk=max(desk,.168*(1.-smoothstep(.073,.124,length(world.xz-vec2(-1.088,-2.747)))));
        if(abs(ashtray[3].y-.78)<.018) desk=max(desk,.18*(1.-smoothstep(.044,.075,length(world.xz-ashtray[3].xz))));
        if(abs(lighter[3].y-.795)<.022) desk=max(desk,.165*footprint(world.xz-lighter[3].xz,vec2(.022,.031),.011));
        if(abs(packBox[3].y-.799)<.024) desk=max(desk,.165*footprint(world.xz-packBox[3].xz,vec2(.03,.046),.014));
        fill*=1.-desk;
    }
    if(abs(world.y-.476)<.004 && abs(cup[3].y-.535)<.022){
        fill*=1.-.185*(1.-smoothstep(.032,.077,length(world.xz-cup[3].xz)));
    }
    if(wood && n.y>.93 && abs(world.y+.0125-remoteModel[3].y)<.036){
        vec3 local=world-remoteModel[3].xyz;
        vec2 pad=vec2(dot(local,remoteModel[0].xyz),dot(local,remoteModel[2].xyz));
        float weight=1.-smoothstep(.001,.036,abs(local.y+.0125));
        fill*=1.-.235*weight*footprint(pad,vec2(.034,.079),.018);
    }
    if(smoking.w>.001){
        vec3 delta=(lighter*vec4(.007,.041,0.,1.)).xyz-world;
        fill+=vec3(.54,.235,.047)*smoking.w/(1.+78.*dot(delta,delta));
    }
    if(world.z < -1.32){
        vec3 deltaScreen=vec3(world.x,world.y-1.23,world.z+2.63);
        fill+=vec3(.033,.081,.146)*max(activeScreen.x,activeScreen.y)/(.24+dot(deltaScreen,deltaScreen));
    }
    float edge=smoothstep(.69,.94,grazing);
    float cavity=.29*(1.-visibility.x)+.203*(1.-visibility.y);
    float bounceLight=clamp(valueOf(fill),.15,1.15);
    fill*=1.-vec3(1.,.898,.69)*cavity;
    // Matte fibres, glossy enamel and polished metal split the key differently.
    vec3 painted=color*fill+reflection*coating*(1.-.72*cavity);
    if(fabric) painted+=mix(color,vec3(1.,.93,.89),.30)*grazing*grazing*bounceLight*.15;
    if(polished){
        float horizon=smoothstep(-.18,.19,reflected.y);
        vec3 env=mix(vec3(.336,.194,.143),vec3(.474,.634,.836),horizon);
        float fresnel=.056+.245*grazing*grazing;
        if(kind==2) env*=mix(vec3(1.),tint,.56);
        painted+=env*coating*fresnel*bounceLight*(1.-cavity);
    }
    if(kind==22) painted+=vec3(.135,.251,.29)*(.41+.59*edge);
    if(landing.w>0. && abs(world.y-landing.y)<.0025 && n.y>.93 && wood){
        vec2 d=abs(world.xz-landing.xz);
        if(landing.x<0.) d=d.yx;
        vec2 q=d-vec2(.026,.071);
        float sdf=length(max(q,vec2(0.)))+min(max(q.x,q.y),0.)-.012;
        float aa=max(fwidth(sdf),.0014);
        float outline=1.-smoothstep(.001,.002+aa,abs(sdf));
        float ghost=1.-smoothstep(.0,aa,sdf);
        float pulse=.91+.09*sin(roomTime*4.3);
        painted=mix(painted,vec3(.51,1.,.88),landing.w*pulse*(.76*outline+.20*ghost));
    }
    if(kind==10) painted=mix(painted,vec3(1.12,.934,.626),min(lamp,1.));
    if(kind==26) painted=mix(painted,vec3(1.05,.814,.498),min(lamp,1.));
    if(kind==23) painted=mix(painted,vec3(1.16,1.07,.864),min(ceiling,1.));
    if(kind==24){
        float pleat=.94+.06*cos(atan(world.z,world.x)*32.);
        painted=mix(painted,color*vec3(1.2,1.12,1.)*pleat,min(ceiling,1.)*.85);
    }
    // Compress only the highlights, so the grain survives overlapping light pools.
    vec3 excess=max(painted-vec3(.84),vec3(0.));
    painted=min(painted,vec3(.84))+excess/(1.+6.25*excess);
    if(kind!=14 && kind!=11 && kind!=47 && !wood)
        painted=mix(painted,painted*vec3(.56,.59,.78),edge*(polished?.28:.49));
    result=vec4(painted*alpha,alpha);
}
