//! The reticle is a ray through the centre of the perspective camera. In the
//! rig's camera-aligned plane all points along that ray share a single pixel.
//! This lets the usual alpha masks, cloth picking and grab solver work here.
use super::{Mat4, Model, Room, Vec3, Quat, vec3};
use super::super::{App, Resource, View, input_mask, nylon};
use crate::Target;
use eframe::egui::{self, Pos2, Rect, Vec2};
use std::time::{Duration,Instant};

// One contact envelope for the room and both desktop views. A held limb
// has no repeating sound. Only hair can produce more than one stroke.
#[derive(Default)]
pub(super) struct Foley {
    last: Option<Instant>,
    travel: f32,
    pulled: bool,
    reaction: bool,
    last_voice: Option<Instant>,
}

impl Foley {
    pub fn begin(&mut self, target: Target) -> Option<&'static str> {
        self.travel=0.;
        self.pulled=false;
        self.reaction=target.is_limb();
        if target!=Target::Backside && self.last.is_some_and(|t| t.elapsed()<Duration::from_millis(330)) {
            return None;
        }
        self.last=Some(Instant::now());
        Some(match target {
            Target::Backside=>"Slap",
            Target::Stocking{..}=>"NylonPinch",
            Target::Hem(_)=>"ClothGrip",
            Target::Breast{..}=>"HumanTouch",
            Target::Head=>"HairTouch",
            _=>"HumanGrip",
        })
    }

    pub fn motion(&mut self, target: Target, metres: f32) -> Option<&'static str> {
        let (cue,travel,delay)=match target {
            Target::Head=>("HairStroke",0.125,740),
            Target::Hem(_) if !self.pulled=>("ClothPull",0.096,360),
            Target::Stocking{..} if !self.pulled=>("NylonStretch",0.083,360),
            _=>return None,
        };
        if metres<0.0005 { return None; }
        self.travel+=metres;
        if self.travel<travel || self.last.is_some_and(|t| t.elapsed()<Duration::from_millis(delay)) {
            return None;
        }
        self.last=Some(Instant::now());
        self.travel=0.;
        self.pulled=target!=Target::Head;
        Some(cue)
    }
}

impl Room {
    pub(in crate::ui) fn desktop_press(&mut self, reference:&super::listening::Reference, target:Target) {
        if let Some(cue)=self.foley.begin(target) { self.contact_sound(reference,cue); }
    }

    pub(in crate::ui) fn release_cloth(&mut self, reference:&super::listening::Reference) {
        if self.foley.pulled { self.contact_sound(reference,"ClothRelease"); }
    }

    pub(in crate::ui) fn puzzled_voice(&mut self, speech_busy:bool) {
        if !std::mem::take(&mut self.foley.reaction) || speech_busy ||
            self.foley.last_voice.is_some_and(|at| at.elapsed()<Duration::from_secs(40)) { return; }
        let Some(audio)=&self.audio else { return };
        let source=if self.last_touch_sound.is_some() {
            vec3(0.,0.,-0.65)
        } else {
            let mut head=self.resident.centre()+Vec3::Y*1.48;
            if self.resident.bed>0. { head=vec3(super::COMPANION_HIPS.x,0.84,1.305); }
            head
        };
        self.foley.last_voice=Some(Instant::now());
        audio.play("Murmur",source);
    }
}

pub(super) struct Hand {
    side: super::HandSide,
    target: Target,
    hit: Vec3,
    hit_normal: Vec3,
    normal: Vec3,
    fabric: Option<Vec3>,
    stress: f32,
    reacted: bool,
    anchor: Option<Vec3>,
    delta: Vec3,
    screen_start: Pos2,
    metres: f32,
    pub point: Vec3,
    pub held: bool,
    pub amount: f32,
    reached: bool,
}

impl Hand {
    pub fn pinch(&self) -> bool {
        matches!(self.target,Target::Hem(_)|Target::Stocking{..})
    }

    pub fn target(&self) -> Target {
        self.target
    }

    pub fn pose(&self,room:&Room) -> (Mat4,[f32;4]) {
        let slap=self.target==Target::Backside;
        let amount=super::smooth(self.amount);
        let camera=room.rotation();
        let side=self.side.sign();
        let palm=room.eye+camera*vec3(0.23*side,-0.36,-0.25);
        let toward=(palm-self.point).try_normalize().unwrap_or(camera*Vec3::Z);
        let n=self.normal.try_normalize().unwrap_or(camera*Vec3::Z);
        let pinch=self.pinch();
        let head=self.target==Target::Head;
        let chest=matches!(self.target,Target::Breast{..});
        let (rotation,place,gesture) = if pinch {
            let axis=(0.60*n+0.40*toward).normalize_or_zero();
            let axis=axis.try_normalize().unwrap_or(n);
            let wrist=Quat::from_rotation_arc(camera*Vec3::Z,axis)*camera
                *Quat::from_rotation_z((-0.49-0.18*self.stress)*side);
            (wrist,self.point+n*0.003,0.56+0.44*self.stress)
        } else {
            // Local +Y is the back of the hand. Keep the pad against the surface.
            let up=if head { (n+Vec3::Y*0.61).normalize_or_zero() } else { n };
            let tangent=toward-up*toward.dot(up);
            let z=tangent.try_normalize().unwrap_or_else(|| up.any_orthonormal_vector());
            let x=up.cross(z).normalize_or_zero();
            let rot=Quat::from_mat3(&glam::Mat3::from_cols(x,up,z))
                *Quat::from_rotation_y(side*if head { -0.17 } else if slap { 0.26 } else { 0.11 });
            let pad=if chest { vec3(0.021,-0.030,0.058) } else { vec3(0.019,-0.021,0.043) };
            (rot,self.point-rot*(pad*vec3(side,1.,1.)),if head { 3. } else if chest { 2. } else if slap { 4. } else { 0. })
        };
        let arc=4.*amount*(1.-amount);
        let mut position=place+(palm-place).clamp_length_max(0.21)*(1.-amount);
        if slap {
            position+=arc*(camera*Vec3::X*(0.21*side)+n*0.125);
        } else if head {
            position+=Vec3::Y*0.108*arc;
        } else {
            position+=n*0.047*arc;
        }
        let wrist=camera.slerp(rotation,amount);
        (Mat4::from_rotation_translation(wrist,position)*self.side.mirror(),
            [if pinch { 22. } else { 21. },amount,gesture,side])
    }

    pub fn follow(&mut self, model: &Model, transform: Mat4, dt: f32) -> bool {
        let slap=self.target==Target::Backside;
        if self.reached && !self.held {
            self.amount = (self.amount-dt/if slap { 0.23 } else { 0.18 }).max(0.);
            return false;
        }
        self.amount = (self.amount+dt/if slap { 0.132 } else { 0.116 }).min(1.);
        let shift = self.anchor.zip(model.anchor(self.target)).map(|(a,b)| b-a);
        let mut normal=self.hit_normal;
        let local = match self.target {
            Target::Head => {
                let centre=self.anchor.unwrap_or(self.hit)+Vec3::Y*(0.059*self.metres);
                let radius=(self.hit-centre).length().max(0.053*self.metres);
                let radial=(self.hit+self.delta-centre).try_normalize().unwrap_or(normal);
                normal=(normal*0.24+radial).normalize_or_zero();
                centre+shift.unwrap_or_default()+radial*radius
            }
            Target::Breast{..} => self.hit+shift.unwrap_or_default()+self.delta*0.37
                -normal*(0.006*self.metres*self.amount),
            Target::Stocking{..} => self.fabric.unwrap_or(self.hit+shift.unwrap_or(self.delta)),
            _ => self.hit+shift.unwrap_or(self.delta),
        };
        let goal = transform.transform_point3(local);
        let k=1.-(-58.*dt).exp();
        self.normal=self.normal.lerp(transform.transform_vector3(normal).normalize_or_zero(),k).normalize_or_zero();
        self.point=self.point.lerp(goal,k);
        let contact = !self.reached && self.amount>=1.;
        self.reached |= contact;
        contact
    }
}

fn pixel(view: View, local: Vec3) -> Pos2 {
    let v = view.rot()*local;
    view.center+egui::vec2(v.x,-v.y)*view.scale
}

fn crown(model: &Model, view: View) -> Option<(Pos2,f32)> {
    let head = model.anchor(Target::Head)?;
    let up = model.head_axes.unwrap_or_default()*Vec3::Y;
    Some((pixel(view,head+up*(0.08*model.metre)),(0.13*model.metre*view.scale).max(1.)))
}

impl Room {
    pub(in crate::ui) fn holding(&self) -> bool {
        self.hand.as_ref().is_some_and(|h| h.held || (!h.reached && h.target==Target::Backside))
    }

    pub(in crate::ui) fn follow_fabric(&mut self, grip:Option<(Vec3,f32)>) {
        if let Some(h)=self.hand.as_mut().filter(|h| h.held) {
            h.fabric=grip.map(|g| g.0);
            h.stress=grip.map_or(0.,|g| g.1);
        }
    }

    pub(in crate::ui) fn slap_landed(&mut self) -> bool {
        self.hand.as_mut().is_some_and(|h| {
            h.target==Target::Backside && h.reached && !std::mem::replace(&mut h.reacted,true)
        })
    }
}

impl App {
    fn room_pick(&self, view: View, dpi: f32) -> Option<(Hand,Option<nylon::Hit>)> {
        let fallback;
        let (model,rig) = match &self.mesh {
            Some(Resource::Animated(r)) => (self.frame.last_model()?,Some(r)),
            Some(Resource::Static(m)) => (m,None),
            None => {
                fallback = Model::mannequin(&self.state,None);
                (&fallback,None)
            }
        };
        let room = &self.game;
        let transform = room.avatar_transform(model,self.state.turn_yaw());
        let local_eye = transform.inverse().transform_point3(room.eye);
        let at = pixel(view,local_eye);
        let normal = view.rot().inverse()*Vec3::Z;
        // Only project on a fresh press. The previous frame may have been
        // prepared before the last mouse-look delta changed the camera.
        let faces = view.project_gl(model);
        let (face,depth) = input_mask::nearest_face(&faces,model,|i| rig?.coverage(i),at,normal)?;
        let hit = local_eye-normal*(local_eye.dot(normal)-depth);
        let point = transform.transform_point3(hit);
        let distance = (point-room.eye).dot(room.rotation()*-Vec3::Z);
        if distance<0.035 || distance>room.aim(false).1 { return None; }
        let metres = transform.x_axis.truncate().length().recip();
        let limb = rig.and_then(|r| self.frame.pick_limb(r,view,at))
            .filter(|t| model.anchor(*t).is_some_and(|p| p.distance(hit)<0.23*metres));
        let nylon = if self.physics.stockings_tear && limb.is_none()
            && matches!(face.3,None|Some(Target::Stocking{..})) {
            rig.and_then(|r| input_mask::nylon_hit(&faces,model,r,at,view,dpi,&self.nylon))
        } else { None };
        let target = limb.or_else(|| nylon.map(|(t,_)| t)).or(face.3).or_else(|| {
            // Some packages leave the outer hair cards untagged.
            crown(model,view).and_then(|(p,r)| (at.distance(p)<1.36*r).then_some(Target::Head))
        })?;
        if target==Target::Torso || !self.state.permits_target(target) || (self.state.hammer && target!=Target::Head) { return None; }
        if matches!(target,Target::Stocking{..}) && !self.physics.stockings_tear { return None; }
        if target==Target::Backside && self.state.back_tap.is_some() { return None; }
        let hit_normal=face.4.and_then(|s| model.faces.get(s.source)).and_then(|f| {
            let [a,b,c]=f.vertices;
            (b-a).cross(c-a).try_normalize()
        }).map_or(normal,|n| if n.dot(normal)<0. { -n } else { n });
        let hand = Hand {
            side:room.hand_near(point,room.resident.centre()),
            hit_normal,normal:transform.transform_vector3(hit_normal).normalize_or_zero(),
            fabric:None,stress:0.,reacted:false,
            target, hit, point, metres, anchor:model.anchor(target), screen_start:at,
            held:target!=Target::Backside, amount:0., reached:false, delta:Vec3::ZERO,
        };
        Some((hand,nylon.map(|(_,h)| h)))
    }

    fn begin_room_touch(&mut self, view: View, dpi: f32) {
        let Some((hand,nylon)) = self.room_pick(view,dpi) else { return };
        let target = hand.target;
        let at = hand.screen_start;
        let head = self.frame.last_model().and_then(|m| crown(m,view));
        if target==Target::Backside {
            self.game.resident.stop_walking();
            self.game.hand=Some(hand);
            return;
        }
        if matches!(target,Target::Breast{..}) {
            self.breast_grab = Some((target,at));
        } else {
            let fabric = if let (Some(Resource::Animated(r)),Some(hit)) = (&self.mesh,nylon) {
                if let Some(mesh) = r.nylon(hit.part) {
                    if !self.nylon.grab(mesh,hit,hand.hit) { return; }
                    true
                } else { false }
            } else { false };
            if target==Target::Head {
                self.state.head_impact.side = head.map_or(0.,|(c,r)| ((at.x-c.x)/r).clamp(-1.,1.));
            }
            if self.state.press(target).is_err() {
                if fabric { self.nylon.release(); }
                return;
            }
            self.nylon_contact = fabric;
            self.grab_origin = if target.is_limb() { hand.hit } else { hand.anchor.unwrap_or(hand.hit) };
            self.contact = Some((target,self.grab_origin));
            self.grab_velocity = Vec3::ZERO;
            self.state.foot_grip = None;
            self.stroke_sample = (target==Target::Head && !self.state.hammer).then_some(at);
            self.head_press_origin = self.stroke_sample;
            if target==Target::Head && self.state.hammer {
                self.prop_audio = super::super::audio::hammer_squeak(self.speech.reference.clone()).ok();
            }
        }
        self.releasing = None;
        self.game.resident.wait_for_touch();
        self.game.hand=Some(hand);
    }

    pub(in crate::ui) fn end_room_touch(&mut self) {
        let Some(hand) = self.game.hand.as_mut().filter(|h| h.held) else { return };
        hand.held=false;
        if hand.pinch() && hand.reached && self.game.foley.pulled && !self.nylon.ruptured {
            if let Some(a)=&self.game.audio { a.play("ClothRelease",hand.point); }
        }
        if self.nylon_contact { self.nylon.release(); }
        if self.state.contact.as_ref().is_some_and(|c| c.target==hand.target) {
            let _ = self.state.release();
        }
        if self.contact.is_some() {
            if hand.target.is_limb() { self.contact=None; }
            else { self.end_contact(); }
        }
        self.breast_grab=None;
        self.nylon_contact=false;
        self.head_press_origin=None;
        self.stroke_sample=None;
        self.hover_stroke=None;
        self.grab_velocity=Vec3::ZERO;
    }

    pub(in crate::ui) fn room_touch_input(&mut self, ctx: &egui::Context, rect: Rect, blocked: bool, ms: u64) {
        let view = self.game.avatar_view(rect,self.state.turn_yaw());
        let (clear,pressed,down,mouse) = ctx.input(|i| (
            i.focused && !i.key_pressed(egui::Key::Escape) && !i.key_pressed(egui::Key::Space)
                && !i.pointer.secondary_pressed(),
            i.pointer.primary_pressed(), i.pointer.primary_down(),
            i.pointer.motion().unwrap_or_else(|| i.pointer.delta())
        ));
        let allowed = !blocked && clear && self.game.captured && self.game.motion.is_none()
            && self.game.carry.is_none() && self.game.airtime==0. && !self.game.busy_hand()
            && !self.game.speaker.visible && self.game.drink.service.is_none()
            && self.game.wheel.is_none() && self.game.pointer.panel().is_none()
            && !self.game.displays.choosing() && self.avatar_change.is_none() && self.switching.is_none()
            && !(0.001..0.999).contains(&self.game.resident.bed);
        if self.game.holding() && (!allowed || !down || (self.contact.is_none() && self.breast_grab.is_none())) {
            self.end_room_touch();
        }
        if !allowed { self.game.hand=None; }
        if allowed && pressed && !self.game.holding() && self.contact.is_none() {
            self.begin_room_touch(view,ctx.pixels_per_point());
        }
        let mut pointer=None;
        let mut nylon_pointer=None;
        if let Some(mut hand)=self.game.hand.take() {
            if hand.held {
                let t=hand.target;
                let d=if pressed { Vec2::ZERO } else { mouse };
                let limit = if t==Target::Head { 0.17 } else if t.is_limb() { 0.87 }
                    else if hand.pinch() { 0.34 } else { 0.135 };
                let old=hand.delta;
                let factor = hand.metres*self.game.settings.mouse_sensitivity*0.56;
                hand.delta=(old+view.rot().inverse()*vec3(d.x,-d.y,0.)*factor).clamp_length_max(limit*hand.metres);
                let movement=hand.delta.distance(old)/hand.metres;
                let at=pixel(view,hand.hit+hand.delta);
                pointer=Some(at);
                let head=self.frame.last_model().and_then(|m| crown(m,view));
                if t==Target::Head && !self.state.hammer {
                    self.head_motion(view,at,head,Some(hand.screen_start));
                } else if t.is_limb() && movement>0.0004 {
                    self.state.hand_moved();
                    if matches!(t,Target::LeftHand|Target::RightHand) {
                        self.hover_pet(true,true,true,Some(at),head);
                    }
                }
                if self.nylon_contact { nylon_pointer=Some(hand.hit+hand.delta); }
                else if let Some((_,point))=&mut self.contact {
                    *point=self.grab_origin+hand.delta;
                    if matches!(t,Target::Stocking{..}) { input_mask::pull_stocking(&mut self.state,t,hand.delta.length()); }
                }
                if hand.reached {
                    if let Some(cue)=self.game.foley.motion(t,movement) { self.game.sound(cue,hand.point); }
                }
            }
            self.game.hand=Some(hand);
        }
        self.nylon.input(nylon_pointer,ms);
        if let Some(Resource::Animated(r))=&self.mesh {
            self.frame.hold_chest(r,view,self.breast_grab,pointer);
            if pointer.is_some() { self.frame.stir(r,view,pointer,ms); }
            else { self.frame.pause_stir(r); }
        }
    }
}
