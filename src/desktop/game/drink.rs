//! Metres and seconds. The surface is a plane in the tapered cup, described
//! by its centre height and two slopes. Only the shader draws the meniscus.
use super::{Action, HandSide, Mat4, Model, Object, Quat, Room, Vec3, TABLE, russian, smooth, vec3};
use glam::Vec2;
use std::f32::consts::PI;

pub(super) struct Mug {
    pub hand: HandSide,
    pub handle_side: HandSide,
    rest_yaw: f32,
    last_sip: Option<HandSide>,
    pub held: bool,
    pub table: bool,
    pub level: f32,
    pub before_sip: f32,
    pub tea: bool,
    pub service: Option<Service>,
    last: Option<Vec3>,
    velocity: Vec3,
    tilt: Vec2,
    angular: Vec2,
}

impl Default for Mug {
    fn default() -> Self {
        Self { hand:HandSide::Right, handle_side:HandSide::Right, rest_yaw:0., last_sip:None,
            held:false, table:false, level:1., before_sip:1., tea:false, service:None,
            last:None, velocity:Vec3::ZERO, tilt:Vec2::ZERO, angular:Vec2::ZERO }
    }
}

#[derive(Clone,Copy)]
pub(super) struct Service {
    pub tea: bool,
    pub age: f32,
    pub pour: f32,
    pub start: f32,
}

impl Service {
    pub fn blend(self) -> f32 {
        smooth((self.age/0.48).min(1.))*smooth(((3.32-self.pour)/0.42).clamp(0.,1.))
    }

    fn tip(self) -> f32 {
        smooth(((self.pour-0.31)/0.55).clamp(0.,1.))*smooth(((2.91-self.pour)/0.43).clamp(0.,1.))
    }
}

const SPOUT: Vec3=vec3(0.,0.162,-0.18);
const HANDLE: Vec3=vec3(0.,0.094,0.158);
const RADIUS:f32=0.049;
const BASE:f32= -0.051;
const LIP:f32=0.057;

// Integrate the wetted portion of 16 chords across the cylindrical bore.
// At the last sip the lower end of the plane intersects the bottom.
fn depth_at_rim(slope:f32) -> f32 {
    let (mut sum,mut area)=(0.,0.);
    for i in 0..16 {
        let t=(i as f32+0.5)/8.-1.;
        let w=(1.-t*t).sqrt();
        sum+=w*(LIP-BASE-RADIUS*slope*(1.-t)).max(0.);
        area+=w;
    }
    sum/area
}

impl Room {
    pub(super) fn cup_actions(&self)->Vec<Action> {
        use Action::*;
        let m=&self.drink;
        if m.service.is_some() { return vec![CancelPour]; }
        let mut actions=Vec::new();
        if m.level>0.001 { actions.push(Drink); }
        if !m.held {
            actions.push(TakeCup);
            if !m.table { actions.push(Move); }
        }
        if m.level<0.999 && self.recline==0. {
            if m.level<0.001 || !m.tea { actions.push(PourCoffee); }
            if m.level<0.001 || m.tea { actions.push(PourTea); }
        }
        actions
    }

    pub(super) fn mug_title(&self)->String {
        let ru=russian();
        let m=&self.drink;
        if let Some(s)=m.service {
            return match (s.tea,ru) {
                (true,true)=>"Ждём чай", (true,false)=>"Tea on the way",
                (false,true)=>"Ждём кофе", (false,false)=>"Coffee on the way",
            }.to_owned();
        }
        if m.level<=0.001 { return if ru { "Пустая кружка" } else { "Empty mug" }.into(); }
        let label=match (m.tea,ru) {
            (true,true)=>"Чай", (true,false)=>"Tea", (false,true)=>"Кофе", (false,false)=>"Coffee",
        };
        format!("{label} · {:.0} {}",300.*m.level,if ru {"мл"} else {"ml"})
    }

    pub(super) fn at_rest(&self, table:bool) -> Vec3 {
        if table { TABLE+vec3(-0.238,0.059,-0.026) }
        else { vec3(0.45+0.29*self.mug,0.845-0.006*self.mug,-2.21) }
    }

    pub(super) fn mug_hand(&self, action:Action, desk:Vec3) -> HandSide {
        let m=&self.drink;
        if m.held { return m.hand; }
        let cup=self.at_rest(m.table);
        let lateral=self.reach_offset(cup,if m.table { TABLE } else { desk });
        let near=if lateral< -0.012 { HandSide::Left } else { HandSide::Right };
        // A fresh reach can change hands. A held cup never changes hands mid-sip.
        if action==Action::Drink && m.last_sip==Some(near) && lateral.abs()<0.56 {
            near.opposite()
        } else { near }
    }

    pub(super) fn grasp_cup(&mut self, hand:HandSide) {
        if self.drink.held { return; }
        self.drink.hand=hand;
        // Keep the handle in its nearest half-turn. The other hand cups
        // the ceramic, so neither wrist has to turn through the vessel.
        self.drink.handle_side=if (self.drink.rest_yaw-self.yaw).cos()<0. {
            HandSide::Left
        } else { HandSide::Right };
    }

    fn in_hand(&self) -> Vec3 {
        // Keep the rim in the lower part of the view at rest. The elbow
        // follows the gaze a little, but the liquid stays level.
        let aim=Quat::from_rotation_y(self.yaw)*Quat::from_rotation_x((self.pitch*0.56).clamp(-0.49,0.37));
        let mut p=self.eye+aim*vec3(0.178*self.drink.hand.sign(),-0.211,-0.427);
        p.x=p.x.clamp(-2.51,2.61);
        p.z=p.z.clamp(-2.50,2.64);
        if p.z< -1.932 && p.x.abs()<1.29 { p.y=p.y.max(0.935); }
        if self.on_bed && self.seat.is_some() { p.y=p.y.max(0.83); }
        p
    }

    fn sip_angle(&self) -> f32 {
        let Some(m)=self.motion.as_ref().filter(|m| m.action==Action::Drink) else { return 0.; };
        let f=smooth(((m.time.min(m.duration-m.time)-0.70)/0.31).clamp(0.,1.));
        if f==0. { return 0.; }
        let depth=0.089*self.drink.level.max(0.004);
        let (mut low,mut high)=(0.,7.5);
        for _ in 0..10 {
            let slope=(low+high)*0.5;
            if depth_at_rim(slope)>depth { low=slope; } else { high=slope; }
        }
        f*low.atan().min((m.gesture.sip_tilt_degrees+31.).to_radians())
    }

    pub(super) fn cup_pose(&self) -> Mat4 {
        let m=&self.drink;
        let side=m.hand.sign();
        let handle=m.handle_side.sign();
        let hand=Quat::from_rotation_y(self.yaw+if handle<0. { PI } else { 0. });
        let rest=Quat::from_rotation_y(m.rest_yaw);
        let mut rot=if m.held { hand } else { rest };
        let mut p=if m.held { self.in_hand() } else { self.at_rest(m.table) };
        if let Some(motion)=&self.motion {
            let t=motion.time;
            let f=smooth(((t.min(motion.duration-t)-0.25)/0.58).clamp(0.,1.));
            match motion.action {
                Action::Drink=>{
                    rot=rot.slerp(hand,f)*Quat::from_rotation_x(handle*self.sip_angle());
                    let lip=self.eye+self.rotation()*vec3(0.014*side,-0.073,-0.122);
                    let width=if m.hand==m.handle_side { 0.145 } else { 0.205 };
                    let lift=if m.held { 0.08 } else { 0.29 };
                    let arc=self.rotation()*Vec3::X*(width*side)+Vec3::Y*lift;
                    p=p.lerp(lip-rot*vec3(0.,0.059,0.051*handle),f)+arc*(f*(1.-f));
                }
                Action::Move=>p.y+=motion.gesture.mug_lift_m*
                    ((t.min(motion.duration-t)-0.25)/0.27).clamp(0.,1.),
                Action::TakeCup | Action::SetCup=>{
                    let taking=motion.action==Action::TakeCup;
                    let table=if taking { m.table } else { motion.object==Object::CoffeeTable };
                    let phase=smooth(((t-0.25)/(motion.duration-0.5)).clamp(0.,1.));
                    let u=if taking { phase } else { 1.-phase };
                    p=self.at_rest(table).lerp(self.in_hand(),u)+Vec3::Y*(0.146*(u*PI).sin());
                    rot=if taking { rest.slerp(hand,u) } else { hand };
                }
                _=>{}
            }
        }
        Mat4::from_rotation_translation(rot,p)
    }

    pub(super) fn cup(&self)->Vec3 { self.cup_pose().w_axis.truncate() }

    pub(super) fn cup_step(&mut self, obj:Object, a:Action, prev:f32,t:f32,end:f32,travel:f32) {
        use Action::*;
        let crossed=|v| prev<v && t>=v;
        if !self.drink.held && crossed(0.25) { self.sound("MugPickUpDesk",self.cup()); }
        if a==Drink {
            if crossed(1.02) { self.sound("DrinkGulp",self.cup()); }
            let swallowed=0.2*smooth(((t-1.005)/0.455).clamp(0.,1.));
            self.drink.level=(self.drink.before_sip-swallowed).max(0.);
            if self.drink.level<0.001 { self.drink.level=0.; }
        } else if a==Move {
            self.mug=if self.moved { 1.-travel } else { travel };
            if t>=end { self.moved=!self.moved; }
        }
        if (a==SetCup || (!self.drink.held && a!=TakeCup)) && crossed(end-0.25) {
            self.sound("MugSetDownDesk",self.cup());
        }
        if t>=end {
            if a==TakeCup { self.drink.held=true; }
            if a==Drink { self.drink.last_sip=Some(self.drink.hand); }
            if a==SetCup {
                self.drink.held=false;
                self.drink.table=obj==Object::CoffeeTable;
                self.drink.rest_yaw=self.yaw+if self.drink.handle_side==HandSide::Left { PI } else { 0. };
                self.drink.last_sip=None;
            }
        }
    }

    pub(super) fn slosh(&mut self, dt:f32) {
        if dt<0.0001 { return; }
        let p=self.cup();
        let m=&mut self.drink;
        let velocity=((p-m.last.replace(p).unwrap_or(p))/dt).clamp_length_max(3.);
        let impulse=(velocity-m.velocity).clamp_length_max(1.1);
        m.velocity=velocity;
        m.angular-=Vec2::new(impulse.x,impulse.z)*1.58;
        let steps=(dt*120.).ceil() as usize;
        let h=dt/steps as f32;
        for _ in 0..steps {
            m.angular-=(m.tilt*184.+m.angular*7.9)*h;
            m.tilt=(m.tilt+m.angular*h).clamp_length_max(0.19);
        }
    }

    pub(super) fn liquid(&self, cup:Mat4) -> [f32;4] {
        let m=&self.drink;
        if m.level<0.001 { return [0.;4]; }
        let n=cup.inverse().transform_vector3(vec3(-m.tilt.x,1.,-m.tilt.y));
        let slope=(-Vec2::new(n.x,n.z)/n.y.max(0.12)).clamp_length_max(7.5);
        let h=(BASE+0.089*m.level).min(LIP-slope.length()*RADIUS);
        [slope.x,slope.y,h,if m.tea { 2. } else { 1. }]
    }

    fn order_allowed(&self,tea:bool)->Result<(),&'static str> {
        let ru=russian();
        let m=&self.drink;
        if m.service.is_some() { return Err(if ru { "Заказ уже принят" } else { "Already serving a drink" }); }
        if m.level>=0.999 { return Err(if ru { "Кружка уже полная" } else { "The mug is full" }); }
        if m.level>0.001 && m.tea!=tea {
            return Err(if ru { "Сначала допей напиток в кружке" } else { "Finish your current drink first" });
        }
        if !self.can_serve || self.carry.is_some() || self.holding() || self.recline>0. {
            return Err(if ru { "Для подачи нужен свободный агент с ригом, лицом вперёд" }
                       else { "Serving needs an idle, forward-facing rigged companion" });
        }
        if self.motion.is_some() || self.stand_requested || self.airtime>0. || self.wheel.is_some() {
            return Err(if ru { "Дождись завершения текущего действия" } else { "Finish the current action first" });
        }
        Ok(())
    }

    pub(in crate::ui) fn mug_state(&self)->serde_json::Value {
        let m=&self.drink;
        let name=|tea:bool| if tea { "tea" } else { "coffee" };
        let available:Vec<_>=[false,true].into_iter().filter(|&t| self.order_allowed(t).is_ok()).map(name).collect();
        serde_json::json!({
            "capacity_ml":300, "remaining_ml":(300.*m.level).round() as u32,
            "drink":(m.level>0.001).then(||name(m.tea)),
            "location":if m.held { "hand" } else if m.table { "coffee_table" } else { "desk" },
            "order":m.service.map(|s| name(s.tea)), "available":available,
        })
    }

    pub(in crate::ui) fn request_drink(&mut self,tea:bool)->Result<(),&'static str> {
        self.order_allowed(tea)?;
        self.drink.service=Some(Service { tea, age:0., pour:0., start:self.drink.level });
        self.resident.stop_walking();
        if let Some(a)=&self.audio { a.prepare_name("Pour"); }
        self.notice(self.mug_title());
        Ok(())
    }

    pub(super) fn cancel_service(&mut self) {
        if self.drink.service.take().is_some() { self.resident.stop_walking(); }
    }

    fn pot_rotation(&self, s:Service)->Quat {
        Quat::from_rotation_y(self.resident.yaw+PI)*Quat::from_rotation_x(-0.97*s.tip())
    }

    pub(super) fn serving_arm(&self, s:Service)->Vec3 {
        let forward=Quat::from_rotation_y(self.resident.yaw);
        let wrist=self.cup()+Vec3::Y*0.234+self.pot_rotation(s)*(HANDLE-SPOUT);
        let reach=forward.inverse()*(wrist-self.resident.position);
        let raise=smooth((s.pour/0.72).min(1.))*smooth(((3.3-s.pour)/0.72).clamp(0.,1.));
        vec3(-0.246,1.04,0.297).lerp(reach,raise)
    }

    // Follow the evaluated wrist, including the rig's own reach limits. The stream
    // starts at the actual spout and converges on the mouth of the receiving cup.
    pub(super) fn pot_pose(&self, model:&Model, transform:Mat4) -> (Mat4, [f32;4]) {
        let Some(s)=self.drink.service else { return (Mat4::IDENTITY,[0.;4]); };
        let wrist=model.anchor(crate::Target::RightHand)
            .map(|w| transform.transform_point3(w)).unwrap_or_else(||
                self.resident.position+Quat::from_rotation_y(self.resident.yaw)*self.serving_arm(s));
        let rot=self.pot_rotation(s);
        let pour=smooth(((s.pour-0.77)/0.14).clamp(0.,1.))*smooth(((2.53-s.pour)/0.14).clamp(0.,1.));
        let scale=s.blend();
        let pose=Mat4::from_scale_rotation_translation(Vec3::splat(scale),rot,wrist-rot*HANDLE*scale);
        (pose,[scale,pour,if s.tea { 1. } else { 0. },0.])
    }
}
