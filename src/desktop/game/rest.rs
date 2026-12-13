//! An invitation reserves a place, not a teleport. Walk to the aisle, turn,
//! sit on the edge and only then swing the legs onto the cushion or into water.
use super::{Action, Object, Room, Vec3, Quat, navigation::Floor, russian, smooth, vec3};
use super::super::rig::RelaxPose;
use super::furniture::{BED_FRAME,SOFA,BATH};
use std::f32::consts::FRAC_PI_2;

pub(super) const RIM:Vec3=vec3(BATH.x-0.407,0.,BATH.z+0.249);
pub(super) const TUB:Vec3=vec3(BATH.x,0.,BATH.z+0.377);
const GUEST_RIM:Vec3=vec3(RIM.x,0.,BATH.z-0.119);
pub(super) const TOILET:Vec3=vec3(5.148,0.,5.094);
pub(super) const SOFA_HIPS:Vec3=vec3(SOFA.x+0.045,0.,SOFA.z+0.17);

#[derive(Clone,Copy)]
pub(super) struct Rest {
    pub kind:Action,
    pub progress:f32,
    pub leaving:bool,
    pub recline:f32,
    feet_down:bool,
    edge:Vec3,
    side:f32,
    change_side:Option<f32>,
    heading:f32,
    wait:f32,
}

fn interval(t:f32,a:f32,b:f32)->f32 { smooth(((t-a)/(b-a)).clamp(0.,1.)) }

// Both rigs turn on the rim, push off, then lower their weight inside the bowl.
fn turn_on_rim(t:f32)->f32 { interval(t,0.15,0.67) }
fn rim_transfer(t:f32)->f32 { ((t-0.327)/0.673).clamp(0.,1.) }

fn cross_rim(t:f32,travel:Vec3)->Vec3 {
    let push=interval(t,0.40,0.78);
    let drop=interval(t,0.70,0.97);
    travel*push+Vec3::Y*(0.032*(std::f32::consts::PI*push).sin()-0.48*drop)
}

impl Rest {
    pub fn bath(self)->bool { self.kind==Action::InviteBath }
    pub fn tandem(self)->bool { self.bath() && self.side<0. && self.change_side.is_none() }
    pub fn sofa(self)->bool { matches!(self.kind,Action::OnShoulder|Action::AtFeet|Action::Lie) }
    fn aisle(self)->Vec3 {
        self.edge+Vec3::X*if self.bath() { -0.49 } else { 0.585 }
    }

    pub fn seated(self)->f32 { interval(self.progress,0.07,0.32) }

}

// One placement for the mesh, virtual contacts, navigation volume and rig.
// Measurements come from the bind pose, never from a head already bent by IK.
impl super::walk::Resident {
    pub fn support(&self)->Option<RelaxPose> {
        let [height,head]=self.dimensions;
        let bed=self.bed>0.;
        let together=self.rest.is_some_and(|s|s.kind==Action::Lie);
        let feet_down=self.rest.is_some_and(|s|s.feet_down);
        let (t,edge,bath,feet,shoulder)=if bed {
            (self.bed,vec3(super::COMPANION_HIPS.x,2.*BED_FRAME.y+0.094,BED_FRAME.z-0.961),false,0.,0.)
        } else {
            let slot=self.rest.filter(|s|s.progress>0.)?;
            (slot.progress,slot.edge+Vec3::Y*if slot.bath() {2.*BATH.y+0.108} else {SOFA.y+0.022},slot.bath(),
                if together {-1.} else if slot.kind==Action::AtFeet {slot.side} else {0.},
                if slot.kind==Action::OnShoulder {slot.side} else {0.})
        };
        let sit=interval(t,0.07,0.32);
        let transfer=rim_transfer(t);
        let swing=if bath { turn_on_rim(transfer) } else { interval(t,0.37,0.73) };
        let lean=if bath {interval(transfer,0.75,1.)} else {interval(t,if bed {0.66} else {0.57},1.)};
        let bath_turn=self.rest.filter(|s|bath && s.bath()).map_or(0.,|s|s.side);
        let recline=self.rest.map_or(0.,|s|smooth(s.recline));
        let yaw=self.yaw+FRAC_PI_2*swing*(bath_turn-feet);
        let tilt=if bed {-1.49} else if bath_turn>0. {-0.55} else if bath {0.075-0.545*recline}
            else if together {-1.46} else if feet!=0. {-1.39} else {-0.095};
        let mut pivot=self.position.lerp(edge,0.29*interval(t,0.,0.15)+0.71*interval(t,0.10,0.32));
        pivot.y=height+(edge.y-height)*sit-0.017*(interval(t,0.26,0.32)-interval(t,0.32,0.39));
        if bed {
            // Shift weight to the palms twice rather than sliding a metre on a mattress.
            let first=interval(t,0.36,0.60);
            let second=interval(t,0.59,0.84);
            pivot.z+=(BED_FRAME.z+0.775-head-edge.z)*(0.47*first+0.53*second);
            pivot.x+=0.032*((first*3.141593).sin()-(second*3.141593).sin());
            pivot.y+=0.024*((first*3.141593).sin()+(second*3.141593).sin())+0.01*lean;
        } else if bath {
            // Slide back between the player's knees only once both are seated.
            let facing=bath_turn>0.;
            let z=if facing { -(0.767-0.523*head).clamp(0.295,0.407) } else { -0.162+0.238*recline };
            let x=if facing {BATH.x-0.037} else {BATH.x};
            pivot+=cross_rim(transfer,vec3(x,0.,BATH.z+z)-GUEST_RIM);
        } else {
            let mut end=if together {vec3(SOFA.x+0.455,SOFA.y+0.04,SOFA_HIPS.z)}
                else if feet!=0. {vec3(SOFA.x+0.393,SOFA.y+0.03,edge.z+feet*(head*0.977-0.618))}
                else {vec3(SOFA.x+0.204,SOFA.y+0.013,edge.z+shoulder*(head*0.47-0.295))};
            if feet_down {
                end.x=SOFA.x+0.505;
                end.y=SOFA.y+0.012;
            }
            pivot+=(end-edge)*swing;
        }
        let local=Quat::from_rotation_y(-yaw);
        let aisle=local*(self.position-pivot);
        let rim=local*(GUEST_RIM+Vec3::Y*(2.*BATH.y+0.035)-pivot);
        let roll=if feet_down {-feet*0.26} else {-shoulder*0.49};
        Some(RelaxPose {time:t,bed,together,feet_down,pivot,yaw,aisle,sit,swing,tilt:tilt*lean,
            roll:roll*lean,bath,bath_turn,transfer,rim,feet})
    }
}

impl Room {
    pub(super) fn tub_pivot(&self)->Vec3 {
        RIM+cross_rim(self.water.soak,TUB-RIM)
    }

    pub(super) fn tub_turn(&self)->f32 {
        turn_on_rim(self.water.soak)
    }

    pub(super) fn tub_tilt(&self)->f32 {
        let t=self.water.soak;
        let pair=self.resident.rest.filter(|s|s.bath()).map_or(0.,|s|interval(s.progress,0.22,0.62));
        (0.76-0.43*pair)*interval(t,0.75,1.)-0.15*(interval(t,0.,0.22)-interval(t,0.48,0.74))
    }

    pub(in crate::ui) fn bathing(&self)->bool {
        self.resident.rest.is_some_and(|s|s.bath() && (s.progress>=0.88 || s.change_side.is_some()))
    }

    pub(in crate::ui) fn bath_requested(&self)->bool {
        self.bathing() || self.resident.rest.is_some_and(|s|s.bath() && !s.leaving)
    }

    pub(super) fn around_bath(&self)->bool {
        self.eye.x>4.06 && self.eye.z>4.66 && self.eye.z<6.93
    }

    pub(super) fn at_fixture(&self,obj:Object)->bool {
        self.seat==Some(obj) || self.motion.as_ref().is_some_and(|m|m.object==obj)
    }

    pub(super) fn can_invite(&self)->bool {
        self.can_lift && self.resident_available()
    }

    pub(super) fn resident_available(&self)->bool {
        let r=&self.resident;
        r.rest.is_none() && r.bag.is_none() && !r.resting && r.bed==0.
            && !self.apartment.reserved(Object::Resident) && self.carry.is_none()
            && self.drink.service.is_none() && !self.busy_hand()
    }

    pub(super) fn bath_choices(&self,door:bool)->Vec<Action> {
        use Action::*;
        let mut list=Vec::new();
        let here=self.seat==Some(Object::Bath);
        let occupied=self.resident.rest.filter(|s|s.bath());
        if door { list.push(if self.home.open[1] {Close} else {Open}); }
        if let Some(r)=occupied {
            if !r.leaving { list.push(AskUp); }
        } else if !here && self.can_invite() {
            list.push(InviteBath);
        }
        if !door {
            let ready=occupied.is_none_or(|s|!s.leaving && s.progress>=1. && s.change_side.is_none());
            if ready && (here || (self.eye.z>5.33 && self.eye.z<6.4)) {
                if !here { list.insert(0,SitRim); }
                if self.water.soak==0. { list.insert(0,Soak); }
                else { list.push(SitRim); }
                if let Some(s)=occupied {
                    if self.water.soak<1. || !s.tandem() { list.push(FrontBath); }
                    else { list.push(FaceBath); }
                } else if self.can_invite() {
                    list.extend([FaceBath,FrontBath]);
                }
            }
            if let Some(i)=self.nearest_duck() { list.push(TakeDuck(i)); }
            if !self.water.airborne() {list.push(if self.water.ducks { HideDucks } else { ShowDucks });}
            if here { list.push(Stand); }
        }
        list
    }

    pub(super) fn share_bath(&mut self,action:Action) {
        let side=if action==Action::FaceBath {1.} else {-1.};
        if self.resident.rest.is_none() { self.invite_rest(Action::InviteBath); }
        if let Some(slot)=self.resident.rest.as_mut().filter(|s|s.bath() && !s.leaving) {
            if slot.progress==0. {slot.side=side;}
            else if slot.side!=side {slot.change_side=Some(side);}
        }
    }

    pub(super) fn invite_rest(&mut self,kind:Action) {
        if !self.can_invite() { return; }
        // Pick once per invitation. Reversing the motion must use the same feet.
        let mut variant=[0u8];
        let feet_down=matches!(kind,Action::Lie|Action::AtFeet)
            && getrandom::fill(&mut variant).is_ok() && variant[0]&1!=0;
        let side=if self.hips.z>SOFA.z { -1. } else { 1. };
        let heading=if kind==Action::InviteBath {-FRAC_PI_2} else {FRAC_PI_2};
        let edge=match kind {
            Action::InviteBath=>GUEST_RIM,
            Action::Lie if feet_down=>vec3(SOFA.x+0.473,0.,SOFA_HIPS.z),
            Action::Lie=>vec3(SOFA.x+0.473,0.,SOFA.z+if self.standing.z>SOFA.z {-0.60} else {0.60}),
            Action::AtFeet=>vec3(SOFA.x+0.473,0.,self.hips.z+side*0.81),
            _=>vec3(SOFA.x+0.473,0.,self.hips.z+side*0.56),
        };
        self.resident.stop_walking();
        let side=if kind==Action::InviteBath {1.} else {side};
        self.resident.rest=Some(Rest {kind,edge,side,heading,feet_down,recline:0.,
            change_side:None,progress:0.,leaving:false,wait:0.});
        if let Some(audio)=&self.audio {
            audio.prepare(if kind==Action::InviteBath { Object::Bath } else { Object::Sofa });
        }
    }

    pub(super) fn release_rest(&mut self) {
        if let Some(rest)=&mut self.resident.rest { rest.leaving=true; rest.change_side=None; }
    }

    // Return true while this animation owns the skeleton. Ordinary walking
    // and pivot steps still own the approach, including automatic doors.
    pub(super) fn rest_step(&mut self,dt:f32)->bool {
        let Some(mut slot)=self.resident.rest else { return false; };
        if slot.sofa() && self.seat!=Some(Object::Sofa) { slot.leaving=true; }
        if slot.leaving && slot.progress==0. {
            self.resident.rest=None;
            self.resident.stop_walking();
            return false;
        }
        if slot.progress==0. && !self.resident.focused() {
            let retry=slot.wait==0. || (slot.wait*2.).floor()!=((slot.wait+dt)*2.).floor();
            slot.wait+=dt;
            let at=slot.aisle();
            if retry {
                let stops=[0.,-0.10,0.10].map(|dz|at+Vec3::Z*dz);
                if let Some(path)=Floor::new(self).route(self.resident.position,&stops) {
                    let end=path.back().copied().unwrap_or(at);
                    let facing=end+Quat::from_rotation_y(slot.heading)*Vec3::Z;
                    self.resident.approach(facing,path,self.settings.agent_stride_m);
                } else if slot.wait>15. {
                    self.resident.rest=None;
                    self.resident.stop_walking();
                    self.notice(if russian() {"Подойти не удалось. Освободи проход и позови ещё раз"}
                        else {"The way is blocked. Clear the path and try again"}.into());
                    return false;
                } else if slot.wait<=dt {
                    self.notice(if russian() {"Освободи проход, я подожду"} else {"Let me through, I'll wait"}.into());
                }
            }
            self.resident.rest=Some(slot);
            if !self.resident.focused() { return true; }
        }
        if slot.progress==0. && !self.resident.facing_target() { return false; }
        if slot.progress==0. && (slot.heading-self.resident.yaw).cos()<0.9998 {
            let delta=slot.heading-self.resident.yaw;
            self.resident.yaw+=delta.sin().atan2(delta.cos()).clamp(-dt*3.1,dt*3.1);
            return true;
        }
        let old=slot.progress;
        if slot.bath() && old>=1. {
            let back=slot.tandem() && !slot.leaving && self.water.soak>=1.
                && !self.motion.as_ref().is_some_and(|m|m.action==Action::SitRim)
                && !self.interactions.upright_bath();
            let before=slot.recline;
            slot.recline=(slot.recline+if back {dt/1.12} else {-dt/0.84}).clamp(0.,1.);
            if (before<0.5)!=(slot.recline<0.5) {
                self.bath_splash(self.resident.centre(),0.34,"BathShift");
            }
            if slot.recline>0. {
                self.resident.rest=Some(slot);
                return true;
            }
        }
        if old==0. {
            self.resident.yaw=slot.heading;
            slot.wait=0.;
        }
        let duration=if slot.bath() {5.36} else if matches!(slot.kind,Action::AtFeet|Action::Lie) {3.42} else {2.68};
        // Reverse to the supported, feet-out pose before changing direction.
        // Both directions use exactly the same pelvis and foot targets here.
        if let Some(side)=slot.change_side.filter(|&side|side!=slot.side) {
            slot.progress=(old-1.22*dt/duration).max(0.327);
            if slot.progress<=0.327 {slot.side=side;}
        } else {
            slot.progress=(old+dt/duration*if slot.leaving {-1.12} else {1.}).clamp(0.,1.);
            if slot.progress>=1. {slot.change_side=None;}
        }
        self.resident.rest=Some(slot);
        if slot.progress==0. { return true; }
        let at=slot.edge+Vec3::Y*0.61;
        if slot.bath() {
            if (old<0.28)!=(slot.progress<0.28) {
                self.sound(if slot.progress>old {"BathRimSit"} else {"BathRimRise"},at);
            }
            self.bath_transfer(rim_transfer(old),rim_transfer(slot.progress),self.resident.centre(),slot.side);
        } else if old<0.28 && slot.progress>=0.28 {
            self.sound("BedSitDown",at);
        } else if old<0.735 && slot.progress>=0.735 {
            self.sound("BedLieDown",at);
        } else if old>0.36 && slot.progress<=0.36 && slot.change_side.is_none() {
            self.sound("BedRise",at);
        }
        true
    }


    pub(super) fn soak_eye(&self)->Vec3 {
        let head=Quat::from_rotation_x(self.tub_tilt())*vec3(0.,0.607,-0.05);
        let mut eye=self.tub_pivot()+Vec3::Y*0.712+Quat::from_rotation_y(self.seat_yaw())*head;
        // Leave room for the head to cross between shoulders. Use the resting
        // torso length so breathing and hand gestures never shake the camera.
        if let Some(pose)=self.resident.support().filter(|s|s.bath_turn<0. && s.tilt<0.) {
            let crown=pose.pivot+pose.rotation()*Vec3::Y*self.resident.dimensions[1];
            eye.z+=(crown.z+0.22-eye.z).clamp(0.,0.105);
        }
        eye
    }
}
