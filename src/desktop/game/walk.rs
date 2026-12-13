use super::{Action, Object, Quat, Room, Vec3, smooth, vec3};
use super::super::rig::RoomMotion;
use std::f32::consts::PI;

// Clear floor positions, in metres. Only search on departure, never per frame.
const GATE: Vec3 = vec3(-1.04,0.,-1.11);
const FOOT: Vec3 = vec3(super::COMPANION_HIPS.x,0.,-1.086);
const SPOTS: [Vec3;7] = [
    vec3(1.142,0.,-1.34), vec3(0.61,0.,-0.18), vec3(1.36,0.,1.24),
    vec3(-0.74,0.,1.97), vec3(-0.91,0.,-0.16), vec3(0.59,0.,1.92),
    vec3(1.286,0.,0.07),
];

pub(super) struct Resident {
    pub position: Vec3,
    pub yaw: f32,
    pub bed: f32,
    pub resting: bool,
    destination: usize,
    departures: u32,
    attention_delay: f32,
    goal: Option<Vec3>,
    joining: bool,
    pause: f32,
    settled: f32,
    weight: f32,
    phase: f32,
    stride: f32,
    pivot: Option<(f32,f32)>,
}

impl Default for Resident {
    fn default() -> Self {
        Self { position: SPOTS[0], yaw: -0.5, bed: 0., resting:false, destination: 0, departures: 0, attention_delay: 0., goal: None, joining: false,
               pause: 1.65, settled: 0., weight: 0., phase: 0.25, stride: 0.86, pivot: None }
    }
}

fn flat(v: Vec3) -> Vec3 { vec3(v.x,0.,v.z) }

pub(super) fn rug(p: Vec3) -> f32 {
    let edge = (1.60-(p.x+0.20).abs()).min(1.215-(p.z-0.42).abs());
    smooth(((edge+0.045)/0.09).clamp(0.,1.))
}

impl Resident {
    pub fn tilt(&self) -> f32 { -1.49*smooth(((self.bed-0.43)/0.57).clamp(0.,1.)) }

    pub fn wait_for_touch(&mut self) {
        self.goal = None;
        self.pivot = None;
        self.pause = 1.65;
        self.attention_delay = 0.;
    }

    fn pose(&self) -> RoomMotion {
        RoomMotion {
            phase:self.phase, stride:self.stride, weight:self.weight, bed:self.bed, pivot:self.pivot,
            ..Default::default()
        }
    }

    pub fn stop_walking(&mut self) {
        self.wait_for_touch();
        self.weight=0.;
        self.settled=0.;
    }

    pub fn centre(&self) -> Vec3 {
        self.position.lerp(super::COMPANION_HIPS,smooth(self.bed))
    }

    pub fn lay_on_bed(&mut self) {
        self.stop_walking();
        self.position=FOOT;
        self.yaw=PI;
        self.bed=1.;
        self.resting=true;
        self.joining=true;
    }
}

impl Room {
    fn clear_for_resident(&self, p: Vec3) -> bool {
        if p.x.abs()>2.56 || p.z.abs()>2.56 { return false; }
        let approaching = |center: Vec3, radius: f32| {
            let distance = flat(center-p).length_squared();
            distance<radius*radius && distance<=flat(center-self.resident.position).length_squared()
        };
        if approaching(self.eye,if self.drink.service.is_some() { 0.53 } else { 0.68 }) { return false; }
        if self.recline<0.25 && (self.seat.is_some() || self.sitting>0. ||
            self.motion.as_ref().is_some_and(|m| matches!(m.object,Object::Bed|Object::Chair|Object::Beanbag(_)))) {
            let feet = self.hips - Quat::from_rotation_y(self.seat_yaw())*Vec3::Z*0.47;
            if approaching(self.standing,0.66) || approaching(feet,0.64) { return false; }
        }
        self.volumes().iter().all(|(object,center,half)| {
            if matches!(object,Object::Resident|Object::Speaker|Object::Lamp|Object::CeilingSwitch|Object::Mug|Object::Monitor(_)) { return true; }
            let d = (p-*center).abs()-*half;
            d.x>0.33 || d.z>0.33
        })
    }

    fn path_clear(&self, from: Vec3, to: Vec3) -> bool {
        let count = (from.distance(to)/0.10).ceil() as i32;
        (1..=count).all(|s| self.clear_for_resident(from.lerp(to,s as f32/count as f32)))
    }

    // Route to the foot end around the chair, including when it is pulled out.
    // The player occupies the wall pillow. Enter along the aisle half.
    fn bed_route(&self) -> Option<Vec3> {
        let start = self.resident.position;
        if self.path_clear(start,FOOT) { return Some(FOOT); }
        if self.path_clear(start,GATE) { return Some(GATE); }
        let aisle = vec3(-0.96,0.,0.14);
        if self.path_clear(start,aisle) { return Some(aisle); }
        let corner = vec3(0.94,0.,0.16);
        self.path_clear(start,corner).then_some(corner)
    }

    // Only search when starting a leg. Try the points around the receiving
    // cup, then existing aisle waypoints, with the player as a moving obstacle.
    fn service_route(&self) -> Option<Vec3> {
        let start=self.resident.position;
        let cup=flat(self.cup());
        if (0.34..0.86).contains(&start.distance(cup)) { return None; }
        // Try the natural reach first. Near the corner of the desk there may
        // only be room for a shorter side step or a slightly longer reach.
        let mut stops=Vec::with_capacity(48);
        for radius in [0.694,0.548,0.824] {
            let mut nearest=None;
            let mut distance=f32::MAX;
            for i in 0..16 {
                let a=i as f32*PI/8.;
                let stop=cup+vec3(a.cos(),0.,a.sin())*radius;
                if !self.clear_for_resident(stop) { continue; }
                let d=start.distance_squared(stop);
                if d<distance && self.path_clear(start,stop) {
                    nearest=Some(stop);
                    distance=d;
                }
                stops.push(stop);
            }
            if nearest.is_some() { return nearest; }
        }
        if stops.is_empty() { return None; }
        let mut best=None;
        let mut shortest=f32::MAX;
        for via in [GATE,SPOTS[0],SPOTS[1],SPOTS[4],SPOTS[6],vec3(-0.2,0.,0.36),
                    vec3(1.02,0.,0.54),vec3(-1.11,0.,0.68)] {
            let first=start.distance(via);
            if first<0.08 || first>=shortest || !self.path_clear(start,via) { continue; }
            for &stop in &stops {
                let length=first+via.distance(stop);
                if length<shortest && self.path_clear(via,stop) {
                    best=Some(via);
                    shortest=length;
                }
            }
        }
        best
    }

    fn serve(&mut self, dt:f32, pose:&mut RoomMotion) {
        let Some(mut order)=self.drink.service else { return; };
        let r=&self.resident;
        let offset=flat(self.cup()-r.position);
        let turn=offset.x.atan2(offset.z)+0.23-r.yaw;
        let facing=turn.sin().atan2(turn.cos()).abs()<0.12;
        let nearby=(0.34..0.86).contains(&offset.length());
        let reached=nearby && facing && r.bed==0.
            && r.pivot.is_none() && r.goal.is_none() && r.weight<0.015 && self.airtime==0.;
        order.age+=dt;
        if order.age-dt<3.2 && order.age>=3.2 && !nearby && r.goal.is_none() && r.pivot.is_none() {
            self.displays.notice(if super::russian() { "Оставь место рядом с кружкой, чтобы я могла подойти" }
                else { "Leave some room next to the mug so I can reach it" }.into());
        }
        if order.age>28. && order.pour==0. {
            self.cancel_service();
            self.notice(if super::russian() { "Нет прохода к кружке. Освободи место рядом." }
                        else { "The mug is out of reach. Make some room nearby." }.into());
            return;
        }
        if reached && order.age>=0.5 {
            order.pour+=dt;
            if order.pour>=0.89 {
                self.drink.tea=order.tea;
                let fill=smooth(((order.pour-0.89)/1.62).clamp(0.,1.));
                self.drink.level=order.start+(1.-order.start)*fill;
            }
        } else if order.pour>0. {
            // Moving away with the cup interrupts the pour, never refills at a distance.
            if order.pour>=2.51 { order.pour+=dt; }
            else {
                order.start=self.drink.level;
                order.pour=(order.pour-dt*3.).min(0.73).max(0.);
            }
        }
        if order.pour>=3.32 {
            self.cancel_service();
            return;
        }
        if r.bed==0. { pose.serving=Some((self.serving_arm(order),order.blend())); }
        self.drink.service=Some(order);
    }

    fn depart(&mut self, join: bool) {
        let from = self.resident.position;
        // Alternate longer trips with two or three small steps nearby.
        // Reuse the same path and footfall constraints for both distances.
        let short = if !join && self.drink.service.is_none() && self.resident.departures%3==1 && from.distance(FOOT)>0.2 {
            let sign=if self.resident.departures%2==0 { 1. } else { -1. };
            [0.58,-0.67,1.42,-1.34].into_iter().map(|angle| {
                from + Quat::from_rotation_y(self.resident.yaw+angle*sign)*Vec3::Z*0.83
            }).find(|&to| self.path_clear(from,to))
        } else { None };
        let goal = if self.drink.service.is_some() {
            self.service_route()
        } else if join {
            self.bed_route()
        } else if short.is_some() { short
        } else if from.distance(FOOT)<0.12 {
            self.path_clear(from,GATE).then_some(GATE)
        } else {
            (1..=SPOTS.len()).map(|i| (self.resident.destination+i)%SPOTS.len())
                .find(|&i| from.distance(SPOTS[i])>0.48 && self.path_clear(from,SPOTS[i]))
                .map(|i| { self.resident.destination = i; SPOTS[i] })
        };
        let r = &mut self.resident;
        let Some(to) = goal else { r.pause=0.65; return };
        let distance = from.distance(to);
        if distance<0.01 { r.pause=0.4; return; }
        // Begin and stop at mid-stance, with an integral number of footfalls.
        let steps = (distance*2./self.settings.agent_stride_m).round().max(1.);
        r.stride = distance*2./steps;
        r.phase = 0.25;
        r.goal = Some(to);
        r.departures = r.departures.wrapping_add(1);
    }

    pub(in crate::ui) fn advance_resident(&mut self, dt: f32, free: bool, ready: bool, turn: f32) -> RoomMotion {
        self.can_lift = ready;
        self.can_serve=ready && turn.abs()<0.001;
        if self.drink.service.is_some() && (!ready || turn.abs()>0.05) {
            self.cancel_service();
            self.notice(if super::russian() { "Подача прервана. Агент занят." }
                        else { "Service interrupted. The companion is busy." }.into());
        }
        if !ready && self.carry.is_some() { self.finish_carry(); }
        if let Some(pose) = self.advance_carry(dt) { return pose; }
        let free = free && self.wheel!=Some(Object::Resident);
        let mut pose = self.step_resident(dt,free);
        self.serve(if free {dt} else {0.},&mut pose);
        let r = &mut self.resident;
        let stationary = free && r.goal.is_none() && r.pivot.is_none() && r.bed==0. && r.weight<0.03;
        r.settled = (r.settled + if stationary { dt*1.65 } else { -dt*5. }).clamp(0.,1.);
        pose.idle = smooth(r.settled);
        let ray = flat(self.eye-r.position).normalize_or_zero();
        pose.rear = (Quat::from_rotation_y(r.yaw+turn)*Vec3::Z).dot(ray) < -0.45
            && r.bed==0. && r.pivot.is_none();
        pose
    }

    fn step_resident(&mut self, dt: f32, free: bool) -> RoomMotion {
        if !free {
            self.resident.weight = (self.resident.weight-dt*4.8).max(0.);
            return self.resident.pose();
        }
        if self.drink.service.is_some() { self.resident.resting=false; }
        let clearing_foot=self.invite && self.foot_seat() && self.seat==Some(Object::Bed) && self.resident.bed>0.;
        let join = self.drink.service.is_none() && (self.resident.resting || clearing_foot ||
            (self.invite && self.recline>0.6 && !self.stand_requested &&
            !self.motion.as_ref().is_some_and(|m| m.action==Action::Rest)));
        let r = &mut self.resident;
        if join!=r.joining {
            r.joining=join;
            r.goal=None;
            r.pause=0.;
        }
        if let Some((angle,t)) = r.pivot {
            let next = (t+dt/(0.398+0.171*angle.abs())).min(1.);
            r.yaw += angle*(smooth(next)-smooth(t));
            for (contact,sign) in [(0.465,1.),(0.965,-1.)] {
                if t<contact && next>=contact {
                    let foot = r.position+Quat::from_rotation_y(r.yaw)*Vec3::X*(angle.signum()*sign*0.097);
                    if let Some(a)=&self.audio { a.play("Shuffle",foot); }
                }
            }
            r.pivot=(next<1.).then_some((angle,next));
            return r.pose();
        }
        let arrived = join && r.position.distance(FOOT)<0.021;
        if r.bed>0. || arrived {
            let turn = PI-r.yaw;
            let turn = turn.sin().atan2(turn.cos());
            r.weight = (r.weight-dt*5.).max(0.);
            if turn.abs()>0.15 && r.bed==0. {
                if r.weight<0.001 { r.pivot=Some((turn.clamp(-1.26,1.26),0.)); }
                return r.pose();
            }
            r.yaw += turn.clamp(-dt*2.,dt*2.);
            if turn.abs()<0.018 && r.weight<0.001 {
                let old = r.bed;
                r.bed = (old+if arrived { dt/2.5 } else { -dt/2.24 }).clamp(0.,1.);
                let source = r.centre()+Vec3::Y*0.68;
                let cue = if old<0.22 && r.bed>=0.22 { Some("BedSitDown") }
                    else if old<0.51 && r.bed>=0.51 { Some("BedLieDown") }
                    else if old>0.88 && r.bed<=0.88 { Some("BedRollOver") }
                    else if old>0.27 && r.bed<=0.27 { Some("BedRise") } else { None };
                if let (Some(a),Some(name)) = (&self.audio,cue) { a.play(name,source); }
            }
            return r.pose();
        }
        r.pause -= dt;
        if r.goal.is_none() && r.pause<=0. && r.weight<0.001 { self.depart(join); }
        let r = &self.resident;
        let serving=r.goal.is_none() && self.drink.service.is_some();
        let delta = r.goal.map_or_else(|| if serving { flat(self.cup()-r.position) } else { flat(self.eye-r.position) },|to| to-r.position);
        let distance = delta.length();
        let angle = delta.x.atan2(delta.z)-r.yaw+if serving { 0.23 } else { 0. };
        let turn = angle.sin().atan2(angle.cos());
        let moving = r.goal.is_some();
        let aligned = moving && turn.abs()<0.095;
        let target = if aligned { (distance/(0.25*r.stride).max(0.08)).clamp(0.17,1.) } else { 0. };
        let weight = r.weight+(target-r.weight).clamp(-dt*5.2,dt*4.1);
        let step = if aligned { (dt*self.settings.agent_mps*weight).min(distance) } else { 0. };
        let next = r.position+delta.normalize_or_zero()*step;
        let clear = step==0. || self.clear_for_resident(next);
        let r = &mut self.resident;
        let threshold = if moving { 0.15 } else if serving { 0.39 } else { 0.82 };
        if moving || turn.abs()<=threshold { r.attention_delay=0.; }
        else { r.attention_delay+=dt; }
        if weight<0.001 && turn.abs()>threshold && (moving || serving || r.attention_delay>1.45) {
            r.attention_delay=0.;
            r.pivot=Some((turn.clamp(-1.26,1.26),0.));
            return r.pose();
        }
        if moving || serving { r.yaw += turn.clamp(-dt*2.,dt*2.); }
        r.weight=weight;
        if moving {
            if clear {
                r.position=next;
                let phase=r.phase+step/r.stride;
                if (r.phase*2.).floor() != (phase*2.).floor() {
                    let side = if phase>=1. { 1. } else { -1. };
                    let sole = next+Quat::from_rotation_y(r.yaw)*vec3(side*0.09,0.015,r.stride*0.27);
                    if let Some(a) = &self.audio { a.play(if rug(sole)>0.5 { "RugStep" } else { "Footstep" },sole); }
                }
                r.phase=phase.fract();
            }
            if !clear || distance-step<=0.001 {
                r.goal=None;
                r.pause=if !clear { 0.7 } else if self.drink.service.is_some() || join || next.distance(GATE)<0.02 { 0.12 }
                    else { self.settings.agent_pause_seconds+(r.destination%4) as f32*1.35 };
            }
        }
        r.pose()
    }

    pub(in crate::ui) fn look_at_player(&self) -> (Vec3,f32) {
        let point=if self.drink.service.is_some() { self.cup() } else { self.eye };
        let local = Quat::from_rotation_y(-self.resident.yaw)*(point-self.resident.position);
        let attention = if self.carry.is_some() { 0. } else { 0.68 };
        (local, (1.-self.resident.weight)*(1.-self.resident.bed)*attention)
    }
}
