layout(location=0) in vec3 point;
layout(location=1) in vec3 normal;
layout(location=2) in vec2 uv0;
layout(location=3) in vec3 pigment;
layout(location=4) in vec2 bindingIds;
layout(location=5) in vec2 occlusion;
uniform mat4 vp, cup, hand, body, support, pot;
uniform mat4 games[3], books[2], ashtray, lighter, packBox, cigarette;
uniform vec4 lounge, liquid, serving, smoking, props;
uniform float roomTime, packFold;
uniform mat4 remoteModel;
uniform mat4 lampArm, deskLamp;
uniform vec4 computer, buttons;
uniform vec4 lights, joints, contact, drawers, seated;
uniform vec2 overhead; // ceiling output and wall rocker angle
uniform int shadowPass;
uniform vec2 carried;
out vec3 localPoint;
out vec3 world, tint, N;
out vec2 uv;
out vec2 visibility;
flat out int kind;
flat out float opacity;
mat2 bend(float a){
    float c=cos(a), s=sin(a);
    return mat2(c,s,-s,c);
}
void main(){
    int part=int(bindingIds.y+0.5);
    kind=int(bindingIds.x+0.5);
    opacity=contact.y;
    visibility=clamp(occlusion,0.,1.);
    localPoint=point;
    if(shadowPass!=0){
        // The curtain aperture is continuous in the colour pass. Do not
        // bake the moving pleats, emissive sources or worn props into depth.
        bool skip=part==10 || part==4 || part==5 || (part>=29 && part<=31)
            || (part>=36 && part<=40) || part==47 || part==51 || part==55
            || (part==3 && carried.x>.5) || (part==52 && carried.y>.5)
            || (shadowPass==2 && part==18) || (shadowPass==3 && (part==19 || part==57))
            || kind==13 || kind==34 || kind==15 || kind==16 || kind==17 || kind==18 || kind==19;
        if(skip){ gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return; }
    }
    vec3 p=point;
    N=normal;
    uv=uv0;
    tint=pigment;
    if(part==1 || part==2){
        p.z+=joints.x;
        if(part==2) p.y-=joints.w;
    }else if(part==3){
        p=(cup*vec4(point,1.)).xyz;
        N=mat3(cup)*normal;
    }else if(part==4 || part==5){
        float rail=part==4?-2.75:-0.45;
        float spread=mix(.22,1.,joints.y);
        p.z=rail+(point.z-rail)*spread;
        N.z/=spread;
        // The top seam and rail stay fixed. A closed drape still catches air.
        float slack=smoothstep(0.,1.87,2.63-p.y);
        float gust=abs(lounge.z)*slack*slack*smoothstep(-2.946,-2.82,p.x);
        float wave=sin(roomTime*2.08+point.z*4.9+slack*2.8);
        p.x+=gust*(.084+.044*wave+.026*sin(roomTime*3.75-5.3*point.z));
        p.y+=.029*gust*(1.+wave);
        N.z-=.18*gust*cos(roomTime*2.08+point.z*4.9+slack*2.8);
    }else if(part==6){
        p.z+=joints.z;
    }else if(part==7){
        if(contact.x==9.) p.y-=contact.z;
    }else if(part==8 || part==9 || part==21 || part==22 || part==23 || part==46 || part==53 || part==54 || part==58 || part==59 || part==60){
        bool carrying=contact.x==23. && (part==21 || part==23);
        bool assisting=(part==46 || part==59) && contact.z==float(part) && props.w>.002;
        bool thumb=part==54 && contact.x==53.;
        if(assisting) opacity=props.w;
        if(opacity<.002 || (!assisting && !carrying && !thumb && abs(float(part)-contact.x)>.1)){
            gl_Position=vec4(0.,0.,2.,1.);
            world=vec3(0.);
            return;
        }
        // Bend the distal fingers independently of the wrist as they meet
        // the surface. The two support palms keep their authored silhouette.
        if(part==60 || part==8){
            float palm=part==60?.064:.106;
            float fingertips=1.-smoothstep(palm-.052,palm,point.x);
            float open=(1.-smoothstep(.42,.99,opacity))*fingertips;
            p.x+=.028*open;
            p.z+=mix(-.042,.029,smoothstep(.011,.038,point.z))*open;
            p.y+=point.y*.23*open;
        }else if(part==22){
            float tips=1.-smoothstep(.005,.062,p.z);
            float spread=1.-smoothstep(.24,.96,opacity);
            p.y+=sign(p.y)*tips*(.013*spread-.002*contact.z);
            p.x+=.006*tips*spread;
        }else if(part==21 && !carrying){
            float tips=1.-smoothstep(.0,.076,p.z);
            float curl=contact.z==3.?.012:(contact.z==2.?.018:.007);
            if(contact.z==4.) curl=.003;
            p.y-=tips*curl*opacity;
            p.x+=tips*(p.x-.02)*(contact.z==4.?.27:.09)*opacity;
            N.yz=bend(curl*12.*tips*opacity)*N.yz;
        }
        if(thumb){
            float distal=1.-smoothstep(.012,.053,point.z);
            vec2 target=vec2(buttons.x*contact.w,buttons.y);
            p.x+=.018*distal*contact.z*(1.-buttons.z);
            p.xz+=(target-vec2(.019,.008))*distal*buttons.z;
            p.y+=distal*(.005*(1.-buttons.z)-.002*buttons.z);
        }
        mat4 grip=(part==23 || assisting)?support:hand;
        p=(grip*vec4(p,1.)).xyz;
        N=mat3(grip)*N;
    }else if(part==10){
        float along=mod(lights.z-6.+24.,24.);
        float arc=3.14159265*(along<13.?along/13.:(along-13.)/11.);
        p+=vec3(-20.,1.4+8.9*sin(arc),-1.6+10.5*cos(arc));
    }else if(part>=11 && part<=13){
        p.z+=drawers[part-11];
    }else if(part==17){
        float c=cos(overhead.y), s=sin(overhead.y);
        mat2 tilt=mat2(c,s,-s,c);
        vec2 pivot=vec2(1.175,2.904);
        p.yz=pivot+tilt*(p.yz-pivot);
        N.yz=tilt*N.yz;
        if(kind==9) kind=25;
    }else if(part==18){
        if(kind==0) kind=23;
        if(kind==3) kind=24;
    }else if(part==19 || part==56 || part==57){
        mat4 link=part==56?lampArm:deskLamp;
        p=(link*vec4(point,1.)).xyz;
        N=mat3(link)*normal;
        if(part==19) kind=26;
    }else if(part==24 || part==25){
        float pressure=part==24?lounge.x:lounge.y;
        if(pressure>0.){
            vec2 offset=p.xz-body[3].xz;
            float x=dot(offset,body[0].xz), z=dot(offset,body[2].xz);
            float seat=1.-smoothstep(.16,.47,length(vec2(x,z*.84)));
            float front=(1.-smoothstep(.13,.33,abs(x)))*(1.-smoothstep(-.31,-.02,z));
            float d=pressure*smoothstep(.025,.31,p.y)*(1.-smoothstep(.48,.86,p.y));
            p.y-=d*(.102*seat+.052*front);
            p.xz+=body[0].xz*x*d*.027;
            p.xz+=body[2].xz*pressure*smoothstep(.41,1.12,p.y)*.048;
            N.xz-=pressure*.32*seat*offset;
        }
    }else if(part==26 || part==27 || part==28){
        if(part==28){
            vec2 pivot=vec2(1.59,-1.587);
            p.yz=pivot+bend(lounge.w*1.50)*(p.yz-pivot);
            N.yz=bend(lounge.w*1.50)*N.yz;
        }
        p.z+=.893*(part==26?max(lounge.z,0.):min(lounge.z,0.));
    }else if(part==29){
        if(liquid.w==0.){ gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return; }
        // Keep the plane level in world space. Trim the dry side against
        // the ceramic base as the drinker rotates the rim to their mouth.
        float h=liquid.z+.049*dot(liquid.xy,p.xz);
        float r=.046+.0043*smoothstep(-.044,.05,h);
        r-=.008*(1.-smoothstep(-.052,-.033,h));
        p.xz*=r;
        p.y=liquid.z+dot(liquid.xy,p.xz)+.0012*smoothstep(.95,1.,uv.y);
        uv=p.xz;
        tint=liquid.w>1.5?vec3(.764,.349,.091):vec3(.316,.129,.072);
        N=mat3(cup)*normalize(vec3(-liquid.x,1.,-liquid.y));
        p=(cup*vec4(p,1.)).xyz;
    }else if(part==30 || part==31){
        if(serving.x<.002 || (part==31 && serving.y<.002)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==30){
            p=(pot*vec4(p,1.)).xyz;
            N=mat3(pot)*N;
        }else{
            kind=36;
            float down=-point.y;
            vec3 tip=(pot*vec4(0.,.162,-.18,1.)).xyz;
            vec3 target=cup[3].xyz+vec3(0.,max(-.049,liquid.z),0.);
            p=mix(tip,target,down);
            p.y+=.39*down*(1.-down)*(tip.y-target.y);
            p.xz+=point.xz*serving.y*(1.-.36*down);
            tint=serving.z>.5?vec3(.92,.47,.12):vec3(.411,.184,.076);
            uv=vec2(0.);
        }
    }else if(part==32 || part==47 || part==48 || (part>=33 && part<=35) || part==39){
        if((part==39 && smoking.w<.001) || (part==47 && props.y<uv0.x)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==48){
            vec2 pivot=vec2(.0176,-.012);
            p.yz=pivot+bend(-packFold)*(p.yz-pivot);
            N.yz=bend(-packFold)*N.yz;
        }
        if(part==34){
            vec2 pivot=vec2(-.019,.015);
            p.xy=pivot+bend(smoking.z)*(p.xy-pivot);
            N.xy=bend(smoking.z)*N.xy;
        }
        if(part==39){
            float h=p.y-.03;
            p.y=.03+h*smoking.w*(.95+.105*sin(roomTime*35.));
            p.x+=h*h*(5.*sin(roomTime*25.)+lounge.z*3.);
        }
        mat4 item=(part==32 || part==47)?ashtray:((part==35 || part==48)?packBox:lighter);
        p=(item*vec4(p,1.)).xyz;
        N=mat3(item)*N;
    }else if(part>=36 && part<=38){
        if(smoking.x<=0. || (part==38 && smoking.y<=0.)){
            gl_Position=vec4(0.,0.,2.,1.); world=vec3(0.); return;
        }
        if(part==38){
            float v=uv.y;
            vec3 tip=(cigarette*vec4(0.,0.,-smoking.x,1.)).xyz;
            p+=tip;
            p.x+=v*(.036*sin(8.*v-roomTime*1.8)+.112*abs(lounge.z)*v);
            p.z+=v*.049*cos(9.*v-roomTime*1.47);
        }else{
            if(part==36) p.z=-min(-p.z,.021)+min(0.,p.z+.021)*(smoking.x-.021)/.065;
            else p.z+=.086-smoking.x;
            p=(cigarette*vec4(p,1.)).xyz;
            N=mat3(cigarette)*N;
        }
    }else if(part==40){
        kind=35;
    }else if(part==49 || part==50){
        if(part==50) p.z-=computer.y;
        if(kind==9) kind=37;
    }else if(part==51){
        vec2 hub=vec2(-.503,p.y<.264?.168:.359);
        mat2 spin=bend(computer.z);
        p.xy=hub+spin*(p.xy-hub);
        N.xy=spin*N.xy;
    }else if(part==52){
        if(kind==9) kind=39;
        // Keep the coloured caps and printed symbols legible in a dark room.
        if(kind==0 && ((point.z<-.018 && point.z>-.049 && point.y>.0118) || point.y>.0146)) kind=41;
        if(point.y>.011 && buttons.z>0.){
            vec2 d=abs(point.xz-buttons.xy);
            bool pressed=buttons.y<-.018 ? length(d)<.0063 :
                (buttons.y>.022 ? (d.x<.012 && d.y<.008) : length(d)<.0158);
            if(pressed) p.y-=buttons.z*.0012;
        }
        if(point.z>.049 && point.z<.061 && point.y>.0118 && kind==2 &&
            floor(point.x/.008+2.5)<buttons.w) kind=40;
        p=(remoteModel*vec4(p,1.)).xyz;
        N=mat3(remoteModel)*N;
    }else if(part==55){
        kind=38;
    }else if(part>=41 && part<=45){
        mat4 item;
        if(part<=43) item=games[part-41];
        else item=books[part-44];
        p=(item*vec4(p,1.)).xyz;
        N=mat3(item)*N;
    }else if((part>=14 && part<=16) || part==20){
        float occupied=((part==15)==(contact.w<0.))?contact.y:props.w;
        opacity=seated.x*((part==15 || part==16)?1.-occupied:1.);
        if(opacity<.002){
            gl_Position=vec4(0.,0.,2.,1.);
            world=vec3(0.);
            return;
        }
        // Keep the same limbs throughout the swing onto the bed. The shin
        // rotates about the moving knee and the upper body about the pelvis.
        float rest=seated.z;
        float effort=abs(seated.w);
        const vec2 hip=vec2(.72,0.);
        if(part==14){
            const vec2 knee=vec2(.558,-.406);
            float lift=sin(3.14159265*smoothstep(.0,.82,rest));
            float thigh=.439*rest+.77*lift;
            float shin=1.493*smoothstep(.02,.73,rest)+.30*lift;
            float lower=1.-smoothstep(.491,.63,p.y);
            vec2 high=hip+bend(thigh)*(p.yz-hip);
            vec2 low=hip+bend(thigh)*(knee-hip)+bend(shin)*(p.yz-knee);
            p.yz=mix(high,low,lower);
            N.yz=bend(mix(thigh,shin,lower))*N.yz;
            p.z+=lower*seated.w*(p.x>0.?.095:-.087);
            p.y+=lower*effort*(p.x>0.?.023:.007);
        }else{
            float tilt=1.48*smoothstep(.18,1.,rest)-.104*effort;
            p.yz=hip+bend(tilt)*(p.yz-hip);
            N.yz=bend(tilt)*N.yz;
            if(part!=20){
                float wrist=1.-smoothstep(.795,1.08,point.y);
                p.z-=wrist*.104*effort;
                p.y-=wrist*(.07*effort+.117*rest);
            }
        }
        p.y+=seated.y*smoothstep(.15,.71,p.y);
        float bag=max(lounge.x,lounge.y);
        if(part==14){
            float knee=1.-smoothstep(.015,.26,abs(point.y-.555));
            p.y+=.151*bag*knee;
            p.x+=bag*sign(point.x)*.063*(1.-smoothstep(-.4,-.08,point.z));
            p.z-=bag*(.094*(1.-smoothstep(.19,.58,point.y))+.034*knee);
        }else{
            p.z+=bag*.139*smoothstep(.709,1.26,point.y);
            if(part!=20) p.y+=bag*.112*(1.-smoothstep(.79,1.07,point.y));
        }
        p=(body*vec4(p,1.)).xyz;
        N=mat3(body)*N;
    }
    world=p;
    gl_Position=vp*vec4(p,1.);
    // Keep the raised remote and its fingers together in front of nearby furniture.
    if(part>=52 && part<=54 && contact.x==53.) gl_Position.z-=.54*gl_Position.w*contact.z;
}
