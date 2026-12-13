use super::{Action, Object, Quat, Room, Vec3, navigation::Floor, smooth, vec3};
use std::collections::VecDeque;
use super::super::rig::{BeanbagPose,RoomMotion};
use std::f32::consts::PI;

// Clear floor positions, in metres. Only search on departure, never per frame.
const GATE: Vec3 = vec3(super::BED.x+1.16,0.,super::BED.z-1.64);
const FOOT: Vec3 = vec3(super::COMPANION_HIPS.x,0.,super::BED.z-1.616);
const SPOTS: [Vec3;11] = [
    vec3(1.142,0.,-1.34), vec3(0.61,0.,-0.18), vec3(1.36,0.,1.24),
    vec3(-0.74,0.,1.97), vec3(-0.91,0.,-0.16), vec3(0.59,0.,1.92),
    vec3(1.286,0.,0.07), vec3(0.,0.,4.18), vec3(2.42,0.,5.14),
    vec3(2.36,0.,7.63), vec3(-2.635,0.,6.48),
];

pub(super) struct Resident {
    pub position: Vec3,
    pub dimensions:[f32;2],
    pub yaw: f32,
    pub bed: f32,
    pub bag: Option<usize>,
    pub sit: f32,
    pub resting: bool,
    pub rest: Option<super::rest::Rest>,
    destination: usize,
    departures: u32,
    attention_delay: f32,
    goal: Option<Vec3>,
    path: VecDeque<Vec3>,
    retry: Option<(Vec3,u8)>,
    cup_target: Option<Vec3>,
    focus: Option<Vec3>,
    joining: bool,
    pause: f32,
    settled: f32,
    weight: f32,
    phase: f32,
    travel: Vec3,
    stride: f32,
    pivot: Option<(f32,f32)>,
}

impl Default for Resident {
    fn default() -> Self {
        Self { position: SPOTS[0], dimensions:[0.9,0.635], yaw: -0.5, bed: 0., resting:false, destination: 0, departures: 0, attention_delay: 0., goal: None, joining: false,
               path:VecDeque::new(), retry:None, cup_target:None, focus:None, bag:None, sit:0., rest:None,
               pause: 1.65, settled: 0., weight: 0., phase: 0.25, travel:Vec3::Z, stride: 1.01, pivot: None }
    }
}

fn flat(v: Vec3) -> Vec3 { vec3(v.x,0.,v.z) }

pub(super) fn rug(p: Vec3) -> f32 {
    let edge = (1.60-(p.x+0.20).abs()).min(1.215-(p.z-0.42).abs());
    let living=(1.161-(p.x-2.196).abs()).min(1.764-(p.z-7.45).abs());
    smooth(((edge.max(living)+0.045)/0.09).clamp(0.,1.))
}

impl Resident {
    pub fn wait_for_touch(&mut self) {
        self.redirect();
        self.pause = 1.65;
    }

    pub fn redirect(&mut self) {
        self.goal = None;
        self.path.clear();
        self.retry=None;
        self.cup_target=None;
        self.focus=None;
        self.pivot = None;
        self.pause = 0.;
        self.attention_delay = 0.;
    }

    fn start_route(&mut self, mut path: VecDeque<Vec3>, stride: f32) {
        let mut last=self.position;
        let mut length=0.;
        for &p in &path {
            length+=last.distance(p);
            last=p;
        }
        let limit=self.dimensions[0]*1.36;
        let steps=(length*2./stride).round().max((length*2./limit).ceil()).max(1.);
        self.stride=(length*2./steps).clamp(0.10,limit);
        if self.weight<0.03 { self.phase=0.25; }
        self.goal=path.pop_front();
        self.path=path;
        self.departures=self.departures.wrapping_add(1);
    }

    pub fn walking(&self) -> bool { self.goal.is_some() || self.retry.is_some() }
    pub fn focused(&self) -> bool { self.focus.is_some() }

    pub fn watch(&mut self, at:Option<Vec3>, pause:f32) {
        self.redirect();
        self.focus=at;
        self.pause=pause;
    }

    pub fn approach(&mut self, at:Vec3, path:VecDeque<Vec3>, stride:f32) {
        self.watch(Some(at),5.);
        self.start_route(path,stride);
    }

    pub fn facing_target(&self) -> bool {
        let Some(p)=self.focus else { return false; };
        let turn=(p.x-self.position.x).atan2(p.z-self.position.z)-self.yaw;
        !self.walking() && self.pivot.is_none() && self.weight<0.03 && turn.cos()>0.985
    }

    fn pose(&self) -> RoomMotion {
        let perch=self.bag.filter(|_|self.sit>0.).map(|i| {
            let inverse=Quat::from_rotation_y(-self.yaw);
            let at=self.centre();
            BeanbagPose { time:self.sit, drop:self.bag_drop(), height:self.bag_height(),
                table_edge:(super::TABLE.z-at.z).abs()-super::furniture::TABLE_HALF.z,
                aisle:inverse*(self.position-at), seat:inverse*(Self::bag_anchor(i)-at) }
        });
        RoomMotion {
            phase:self.phase, travel:self.travel, stride:self.stride, weight:self.weight, bed:self.bed, pivot:self.pivot, perch,
            relax:self.support(),
            ..Default::default()
        }
    }

    pub fn stop_walking(&mut self) {
        self.wait_for_touch();
        self.weight=0.;
        self.settled=0.;
    }

    pub fn centre(&self) -> Vec3 {
        if let Some(s)=self.support() {return flat(s.pivot);}
        if let Some(i)=self.bag.filter(|_| self.sit>0.) {
            return self.position.lerp(Self::bag_anchor(i),smooth((self.sit/0.85).min(1.)));
        }
        self.position
    }

    pub fn volume(&self,frame:Option<&crate::ui::interactions::Pose>)->(Object,Vec3,Vec3) {
        let centre=self.centre();
        let drop=frame.map_or(0.,|p|self.dimensions[0]*(0.317*p.crouch+0.23*p.kneel));
        let mut y=0.84-drop;
        let mut half=vec3(0.28,y-0.64*self.bed,0.25+0.68*self.bed+0.5*drop);
        if let Some(slot)=self.rest {
            let (height,extent)=match slot.kind {
                Action::AtFeet|Action::Lie=>(0.748,vec3(0.32,0.22,0.87)),
                Action::InviteBath=>(0.579,vec3(0.29,0.422,0.716)),
                Action::OnShoulder=>(0.849,vec3(0.34,0.546,0.34)),
                _=>(y,half),
            };
            let t=smooth(slot.progress);
            y+=(height-y)*t;
            half=half.lerp(extent,t);
        }
        (Object::Resident,centre+Vec3::Y*y,half)
    }

    pub fn bag_anchor(i:usize) -> Vec3 {
        let p=super::BAGS[i];
        // The near rail needs a full thigh, knee and shoe ahead of the hip.
        // The two sacks are not equidistant from the board.
        let edge=super::furniture::TABLE_HALF.z+0.594;
        p+flat(super::TABLE-p).normalize()*((super::TABLE.z-p.z).abs()-edge).clamp(0.,0.19)
    }

    pub fn bag_height(&self) -> f32 {
        0.411-0.027*(PI*((self.sit-0.72)/0.28).clamp(0.,1.)).sin()
    }

    pub fn bag_drop(&self) -> f32 { smooth(((self.sit-0.085)/0.805).clamp(0.,1.)) }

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
    pub(in crate::ui) fn size_resident(&mut self,dimensions:[f32;2]) {
        self.resident.dimensions=dimensions;
    }

    pub(super) fn start_chess(&mut self, fresh:bool) {
        if self.apartment.reserved(Object::Resident) || self.drink.service.is_some()
            || self.resident.bag.is_some() || self.resident.rest.is_some() || !self.can_lift {
            self.notice(if super::russian() { "Дай агенту закончить действие" }
                else { "Wait for your companion to finish" }.into());
            return;
        }
        let floor=Floor::new(self);
        for i in [0,1] {
            if self.seat==Some(Object::Beanbag(i)) { continue; }
            let z=Resident::bag_anchor(i).z;
            // The desk blocks the aisle next to the window-side cushion.
            let stops=if i==0 {
                [vec3(1.268,0.,-1.645),vec3(1.272,0.,-1.59),vec3(1.245,0.,-1.65)]
            } else { [0.,-0.22,0.22].map(|dz| vec3(1.251,0.,z+dz)) };
            let Some(path)=floor.route(self.resident.position,&stops) else { continue; };
            let r=&mut self.resident;
            r.resting=false;
            r.joining=false;
            r.bag=Some(i);
            r.approach(super::TABLE,path,self.settings.agent_stride_m);
            self.chess.enter(fresh,i);
            if let Some(a)=&self.audio { a.prepare(Object::Beanbag(i)); }
            return;
        }
        self.notice(if super::russian() { "Освободи проход к пуфику или сядь напротив" }
            else { "Leave a path to the beanbag or sit opposite" }.into());
    }

    fn chess_seat(&mut self,dt:f32) -> Option<RoomMotion> {
        let r=&mut self.resident;
        let i=r.bag?;
        let moving_piece=self.chess.hand_target();
        let playing=self.chess.active || moving_piece.is_some();
        if !playing && r.sit==0. {
            r.bag=None;
            r.wait_for_touch();
            return None;
        }
        if r.walking() || r.bed>0. || r.pivot.is_some() { return None; }
        let seat=Resident::bag_anchor(i);
        if r.position.distance(seat)>1.12 {
            r.bag=None;
            r.wait_for_touch();
            self.chess.exit();
            self.notice(if super::russian() { "Не получается подойти к пуфику" }
                else { "The beanbag is out of reach" }.into());
            return None;
        }
        let facing=super::TABLE-seat;
        let delta=facing.x.atan2(facing.z)-r.yaw;
        let turn=delta.sin().atan2(delta.cos());
        r.weight=(r.weight-dt*6.4).max(0.);
        if r.sit==0. && turn.abs()>0.44 {
            if r.weight<0.01 { r.pivot=Some((turn.clamp(-1.57,1.57),0.)); }
            return Some(r.pose());
        }
        r.yaw+=turn.clamp(-dt*3.1,dt*3.1);
        let prev=r.sit;
        r.sit=(r.sit+if playing { dt/1.65 } else { -dt/1.46 }).clamp(0.,1.);
        for contact in [0.235,0.44] {
            if (prev<contact)!=(r.sit<contact) {
                if let Some(a)=&self.audio { a.play("Shuffle",r.centre()); }
            }
        }
        if (prev<0.67 && r.sit>=0.67) || (prev>0.84 && r.sit<=0.84) {
            if let Some(a)=&self.audio { a.play(if playing { "BagSit" } else { "BagRise" },seat+Vec3::Y*0.32); }
        }
        self.chess.seated=self.chess.active && r.sit>=1.;
        let mut pose=r.pose();
        if let Some((point,weight,pinch))=moving_piece {
            let local=Quat::from_rotation_y(-r.yaw)*(point-seat-Vec3::Y*r.bag_height());
            pose.chess_reach=Some((local,weight,pinch));
        }
        Some(pose)
    }

    fn service_route(&self, floor: &Floor) -> Option<VecDeque<Vec3>> {
        let start=self.resident.position;
        let cup=flat(self.cup());
        // Try the comfortable reach first. Keep stops on the aisle side
        // of a desk or bed even when the player's chair is pulled out.
        for radius in [0.628,0.527,0.728,0.448] {
            let stops:[Vec3;24]=std::array::from_fn(|i| {
                let a=i as f32*PI/12.;
                cup+vec3(a.cos(),0.,a.sin())*radius
            });
            if let Some(path)=floor.route(start,&stops) { return Some(path); }
        }
        None
    }
    fn serve(&mut self, dt:f32, pose:&mut RoomMotion) {
        let Some(mut order)=self.drink.service else { return; };
        let r=&self.resident;
        let offset=flat(self.cup()-r.position);
        let turn=offset.x.atan2(offset.z)+0.23-r.yaw;
        let facing=turn.sin().atan2(turn.cos()).abs()<0.12;
        let nearby=(0.405..0.761).contains(&offset.length());
        let reached=nearby && facing && r.bed==0.
            && r.pivot.is_none() && r.goal.is_none() && r.weight<0.015 && self.airtime==0.;
        order.age+=dt;
        if order.age-dt<3.2 && order.age>=3.2 && !nearby && r.goal.is_none() && r.pivot.is_none() {
            self.displays.notice(if super::russian() { "Оставь место рядом с кружкой, чтобы я могла подойти" }
                else { "Leave some room next to the mug so I can reach it" }.into());
        }
        if order.age>28. && order.pour<2.51 {
            self.cancel_service();
            self.notice(if super::russian() { "Нет прохода к кружке. Освободи место рядом." }
                        else { "The mug is out of reach. Make some room nearby." }.into());
            return;
        }
        if reached && order.age>=0.5 {
            if order.pour<0.82 || self.drink.aligned || order.pour>=2.51 { order.pour+=dt; }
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
        if r.bed==0. { pose.serving=Some(self.serving_arm(order)); }
        self.drink.service=Some(order);
    }

    fn depart(&mut self, join: bool) {
        let from=self.resident.position;
        if self.drink.service.is_some() && (0.405..0.761).contains(&from.distance(flat(self.cup()))) {
            self.resident.pause=0.16;
            return;
        }
        let floor=Floor::new(self);
        let path=if self.drink.service.is_some() {
            self.resident.cup_target=Some(flat(self.cup()));
            self.service_route(&floor)
        } else if join {
            floor.route(from,&[FOOT])
        } else if from.distance(FOOT)<0.12 {
            floor.route(from,&[GATE])
        } else if (from.z>3.)!=(self.eye.z>3.) {
            let choices=if self.eye.z>3. { &SPOTS[7..] } else { &SPOTS[..7] };
            floor.route(from,choices)
        } else {
            let short=(self.resident.departures%3==1).then(|| {
                let sign=if self.resident.departures%2==0 { 1. } else { -1. };
                [0.58,-0.67,1.42,-1.34].into_iter().map(|angle|
                    from+Quat::from_rotation_y(self.resident.yaw+angle*sign)*Vec3::Z*0.83)
                    .find(|&to| floor.clear(from,to))
            }).flatten();
            if let Some(p)=short { Some(VecDeque::from([p])) } else {
                (1..=SPOTS.len()).map(|i| (self.resident.destination+i)%SPOTS.len())
                    .find(|&i| (from.z>3.)==(SPOTS[i].z>3.) && from.distance(SPOTS[i])>0.48 && floor.clear(from,SPOTS[i]))
                    .map(|i| { self.resident.destination=i; VecDeque::from([SPOTS[i]]) })
            }
        };
        let Some(path)=path else { self.resident.pause=0.32; return; };
        self.resident.focus=None;
        self.resident.start_route(path,self.settings.agent_stride_m);
    }
    pub(in crate::ui) fn needs_approach(&self)->bool {
        self.interactions.running() || self.resident.rest.is_some() || self.resident.bag.is_some()
            || self.invite || self.resident.resting || self.resident.bed>0.
    }

    pub(in crate::ui) fn advance_resident(&mut self, dt:f32, free:bool, ready:bool, can_lift:bool,
        can_reach:bool, turn:f32) -> RoomMotion {
        self.can_lift = can_lift;
        self.can_serve=can_reach && turn.abs()<0.001;
        if self.drink.service.is_some() && (!can_reach || turn.abs()>0.05) {
            self.cancel_service();
            self.notice(if super::russian() { "Подача прервана. Агент занят." }
                        else { "Service interrupted. The companion is busy." }.into());
        }
        if !can_lift && self.carry.is_some() { self.finish_carry(); }
        if let Some(pose) = self.advance_carry(dt) { return pose; }
        let free = free && !self.decor.visible && self.wheel!=Some(Object::Resident);
        self.chess.suspended=!(free && can_lift);
        let mut pose = if self.interactions.settled() {self.resident.pose()} else {self.step_resident(dt,free)};
        self.advance_scene(if free {dt} else {0.},ready);
        self.serve(if free {dt} else {0.},&mut pose);
        self.use_fixture(if free {dt} else {0.},&mut pose);
        let r = &mut self.resident;
        let stationary = free && !self.interactions.reserved() && r.goal.is_none() && r.pivot.is_none() && r.bed==0. && r.bag.is_none() && r.rest.is_none() && r.weight<0.03;
        r.settled = (r.settled + if stationary { dt*1.65 } else { -dt*5. }).clamp(0.,1.);
        pose.idle = smooth(r.settled);
        let ray = flat(self.eye-r.position).normalize_or_zero();
        pose.rear = (Quat::from_rotation_y(r.yaw+turn)*Vec3::Z).dot(ray) < -0.45
            && r.bed==0. && r.bag.is_none() && r.rest.is_none() && r.pivot.is_none();
        pose
    }

    fn step_resident(&mut self, dt: f32, free: bool) -> RoomMotion {
        if !free {
            self.resident.weight = (self.resident.weight-dt*4.8).max(0.);
            if self.resident.sit>0. {
                if let Some(pose)=self.chess_seat(0.) { return pose; }
            }
            return self.resident.pose();
        }
        if let Some(pose)=self.chess_seat(dt) { return pose; }
        if self.rest_step(dt) { return self.resident.pose(); }
        let on_order=self.drink.service.is_some();
        if on_order {
            self.resident.resting=false;
            if self.resident.cup_target.is_some_and(|p| p.distance(flat(self.cup()))>0.185) {
                self.resident.redirect();
            }
        }
        let clearing_foot=self.invite && self.foot_seat() && self.seat==Some(Object::Bed) && self.resident.bed>0.;
        let join = self.drink.service.is_none() && (self.resident.resting || clearing_foot ||
            (self.invite && self.recline>0.6 && !self.stand_requested &&
            !self.motion.as_ref().is_some_and(|m| m.action==Action::Rest)));
        let r = &mut self.resident;
        if join!=r.joining {
            r.joining=join;
            r.redirect();
        }
        let directed=on_order || join || r.focus.is_some();
        if let Some((angle,t)) = r.pivot {
            let duration=if directed || r.goal.is_some() { 0.172+0.133*angle.abs() }
                else { 0.31+0.164*angle.abs() };
            let next = (t+dt/duration).min(1.);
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
                r.bed = (old+if arrived { dt/3.92 } else { -dt/3.46 }).clamp(0.,1.);
                let source = r.centre()+Vec3::Y*0.68;
                let cue = if old<0.28 && r.bed>=0.28 { Some("BedSitDown") }
                    else if old<0.76 && r.bed>=0.76 { Some("BedLieDown") }
                    else if old>0.88 && r.bed<=0.88 { Some("BedRollOver") }
                    else if old>0.27 && r.bed<=0.27 { Some("BedRise") } else { None };
                if let (Some(a),Some(name)) = (&self.audio,cue) { a.play(name,source); }
            }
            return r.pose();
        }
        r.pause -= dt;
        if let Some((end,attempts))=r.retry {
            r.weight=(r.weight-dt*7.8).max(0.);
            if r.pause>0. { return r.pose(); }
            let from=r.position;
            let path=Floor::new(self).route(from,&[end]);
            let r=&mut self.resident;
            if let Some(path)=path {
                r.retry=None;
                r.start_route(path,self.settings.agent_stride_m);
            } else if attempts>1 {
                r.retry=Some((end,attempts-1));
                r.pause=0.27;
            } else {
                r.wait_for_touch();
                self.apartment.blocked();
            }
            return r.pose();
        }
        if r.goal.is_none() && r.pause<=0. && (directed || r.weight<0.001) {
            if on_order || join {
                self.depart(join);
            } else if !self.apartment.holds_position() && !self.interactions.reserved() {
                // Between model choices keep natural idle motion and gaze,
                // without dispatching the companion to a random destination.
                if self.apartment.local_routine() { self.depart(false); }
                else { r.focus=None; }
            }
        }
        if let Some(goal)=self.resident.goal {
            if self.wait_for_door(self.resident.position,goal) {
                self.resident.weight=(self.resident.weight-dt*7.8).max(0.);
                return self.resident.pose();
            }
        }
        let r = &self.resident;
        let serving=r.goal.is_none() && on_order;
        let delta = r.goal.map_or_else(|| if serving { flat(self.cup()-r.position) }
            else { flat(r.focus.unwrap_or(self.eye)-r.position) },|to| to-r.position);
        let distance = delta.length();
        let moving = r.goal.is_some();
        let mut heading=delta.normalize_or_zero();
        if let (Some(goal),Some(&after))=(r.goal,r.path.front()) {
            let lead=smooth((1.-distance/0.31).clamp(0.,1.));
            heading=heading.lerp((after-goal).normalize_or_zero(),lead*0.52);
        }
        let angle = heading.x.atan2(heading.z)-r.yaw+if serving { 0.23 } else { 0. };
        let turn = angle.sin().atan2(angle.cos());
        let aligned=moving && (distance<0.001 || turn.abs()<0.94);
        let brake=if r.path.is_empty() { (distance/(0.22*r.stride).max(0.08)).sqrt().clamp(0.32,1.) } else { 1. };
        let target=if aligned { brake*(1.-0.36*turn.abs()) } else { 0. };
        let weight=r.weight+(target-r.weight).clamp(-dt*7.8,dt*6.2);
        let speed=(self.settings.agent_mps*if directed { 1.105 } else { 0.90 })
            .min((1.55*r.stride).max(0.54));
        let step=if aligned { (dt*speed*weight).min(distance) } else { 0. };
        let next = r.position+delta.normalize_or_zero()*step;
        let clear = step==0. || Floor::new(self).clear(r.position,next);
        let r = &mut self.resident;
        let threshold = if moving { 0.94 } else if directed { 0.66 } else { 0.82 };
        if moving || turn.abs()<=threshold { r.attention_delay=0.; }
        else { r.attention_delay+=dt; }
        if weight<0.001 && turn.abs()>threshold && (moving || directed || r.attention_delay>1.45) {
            r.attention_delay=0.;
            r.weight=0.;
            r.pivot=Some((turn.clamp(-1.58,1.58),0.));
            return r.pose();
        }
        if moving || directed { r.yaw += turn.clamp(-dt*4.65,dt*4.65); }
        r.weight=weight;
        if moving {
            if clear {
                r.position=next;
                if step>0. {
                    let local=Quat::from_rotation_y(-r.yaw)*delta.normalize_or_zero();
                    r.travel=r.travel.lerp(local,1.-(-dt*17.).exp()).try_normalize().unwrap_or(Vec3::Z);
                }
                let phase=r.phase+step/r.stride;
                if (r.phase*2.).floor() != (phase*2.).floor() {
                    let side = if phase>=1. { 1. } else { -1. };
                    let sole = next+Quat::from_rotation_y(r.yaw)*(vec3(side*0.09,0.015,0.)+r.travel*(r.stride*0.27));
                    if let Some(a) = &self.audio { a.play(if rug(sole)>0.5 { "RugStep" } else { "Footstep" },sole); }
                }
                r.phase=phase.fract();
            }
            if !clear {
                // Keep the requested stop when a player cuts across a route.
                // Bed and drink orders already recalculate their own goals.
                if r.focus.is_some() {
                    r.retry=r.path.back().copied().or(r.goal).map(|p| (p,7));
                    r.goal=None;
                    r.path.clear();
                } else {
                    r.redirect();
                }
                r.pause=0.16;
            } else if distance-step<=0.001 {
                r.goal=r.path.pop_front();
                if r.goal.is_none() {
                    r.pause=if on_order || join || next.distance(GATE)<0.02 { 0. }
                        else if r.focus.is_some() { 5. }
                        else { self.settings.agent_pause_seconds+(r.destination%4) as f32*1.35 };
                }
            }
        }
        r.pose()
    }

    pub(in crate::ui) fn look_at_player(&self) -> (Vec3,f32) {
        let point=if self.drink.service.is_some() { self.cup() }
            else if let Some((at,_,_))=self.chess.hand_target() { at }
            // The navigation focus is a floor point, not the player's eye line.
            else if self.interactions.running() { self.eye }
            else { self.resident.focus.unwrap_or(self.eye) };
        let mut local = Quat::from_rotation_y(-self.resident.yaw)*(point-self.resident.centre());
        local.y+=(0.89-self.resident.bag_height())*self.resident.sit;
        let attention = if self.carry.is_some() { 0. }
            else { 0.68*(1.-self.resident.rest.map_or(0.,|s|s.seated())) };
        (local, (1.-self.resident.weight)*(1.-self.resident.bed)*attention)
    }
}
