//! A foot the user holds: the leg that follows the hand and the stance that keeps the other
//! foot where it stands.
use super::{hands::world_delta, Rig, Trs};
use crate::{ui::FootGrip, Target};
use glam::{Mat4, Quat, Vec3};

const LEGS: [[&str; 4]; 2] = [
    ["leftUpperLeg", "leftLowerLeg", "leftFoot", "leftToes"],
    ["rightUpperLeg", "rightLowerLeg", "rightFoot", "rightToes"],
];
/// How far the thigh may leave the vertical, degrees: forwards, backwards, out to its own
/// side and in across the other leg.
const FORWARD: f32 = 110.;
const BACKWARD: f32 = 35.;
const OUTWARD: f32 = 70.;
const INWARD: f32 = 25.;
/// The knee never closes further than this, degrees between thigh and shin.
const KNEE_CLOSED: f32 = 35.;
/// The thigh turns about its own length no further than this, degrees.
const TWIST: f32 = 50.;
/// The hips move this far towards the standing leg under a fully raised foot, metres.
const SHIFT: f32 = 0.03;
/// The spine and the chest lean this far over the standing leg, degrees.
const LEAN: [(&str, f32); 2] = [("spine", 3.), ("chest", 2.)];
/// Arms spread for balance: the one over the raised leg and the other, degrees from where they hang.
const SPREAD: [f32; 2] = [55., 40.];
/// An arm spread for balance stays this far below level, degrees.
const BELOW_LEVEL: f32 = 8.;
/// The forearms come forwards by this much, degrees.
const ELBOW: f32 = 28.;
const ARMS: [[&str; 3]; 2] = [
    ["leftUpperArm", "leftLowerArm", "leftHand"],
    ["rightUpperArm", "rightLowerArm", "rightHand"],
];

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn position(m: Mat4) -> Vec3 {
    m.w_axis.truncate()
}

impl Rig {
    /// Subtle standing weight-shift loop: shifts the pelvis gently toward the supporting leg,
    /// softly bends the free knee, and pins both feet to the floor via 2-bone leg IK.
    pub(super) fn weight_shift(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        time_sec: f32,
        amount: f32,
        support: f32,
    ) {
        let amount = amount.clamp(0., 1.);
        if amount <= 1e-4 && support.abs() <= 1e-4 {
            return;
        }
        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else { return };
        let feet = LEGS.map(|[thigh, knee, ankle, _]| {
            let ankle = *self.bones.get(ankle)?;
            Some(([*self.bones.get(thigh)?, *self.bones.get(knee)?, ankle], world[ankle]))
        });
        if feet.iter().any(Option::is_none) {
            return;
        }
        // In the room settle over one foot and linger there, then unload it.
        // Generated pelvis roll can lead the change without unpinning the feet.
        let room = self.room_pose.is_some();
        let raw = if room {
            (1.55*(time_sec*0.91+0.52*(time_sec*0.537).sin()).sin()).tanh()
        } else { (time_sec*0.62).sin() };
        let sway = (raw.signum() * raw.abs().powf(0.9) * amount + support).clamp(-1., 1.);
        let lateral = sway * if room { 0.054*body.length } else { 0.015/self.scale };
        let drop = sway.abs() * if room { 0.014*body.length } else { 0.005/self.scale };
        let left_axis = body.up.cross(body.front).try_normalize().unwrap_or(Vec3::X);
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        let shift = left_axis*lateral-body.up*drop;
        local[hips].t += parent.inverse().transform_vector3(shift);
        // Subtle pelvic counter-roll and spine compensation.
        let roll = (sway * if room { 2.26_f32 } else { 0.7 }).to_radians();
        *world = self.world(local);
        world_delta(self, local, world, hips, Quat::from_axis_angle(body.front, roll));
        if let Some(&spine) = self.bones.get("spine") {
            *world = self.world(local);
            world_delta(self, local, world, spine, Quat::from_axis_angle(body.front, -roll * 0.8));
        }
        *world = self.world(local);
        for (side, foot) in feet.into_iter().enumerate() {
            let Some((chain, planted)) = foot else { continue };
            let unloaded = if side == 0 { (-sway).max(0.) } else { sway.max(0.) };
            let sign = if side == 0 { 1. } else { -1. };
            let pole = (body.front + left_axis * (sign * 0.08 * unloaded)).normalize();
            let goal = position(planted);
            self.solve_leg_end(local, world, chain, goal, pole);
            let delta = super::hands::rotation(planted) * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self, local, world, chain[2], delta);
            *world = self.world(local);
        }
    }

    pub(super) fn step(&self, local: &mut [Trs], world: &mut Vec<Mat4>, state: &crate::Companion) {
        let depth = state.step_depth();
        let Some(&hips) = self.bones.get("hips").filter(|_| depth > 0.) else { return };
        let forward = Quat::from_rotation_y(-state.turn_yaw()) * Vec3::Z;
        let stride = -0.24 * depth * forward;
        let dip = 0.026 * (std::f32::consts::PI * depth).sin().powi(2);
        let feet = LEGS.map(|[thigh, knee, ankle, _]| {
            let ankle = *self.bones.get(ankle)?;
            Some(([*self.bones.get(thigh)?, *self.bones.get(knee)?, ankle], world[ankle]))
        });
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t += parent.inverse().transform_vector3((stride - Vec3::Y * dip) / self.scale);
        *world = self.world(local);
        if depth >= 1. { return }
        for (side, foot) in feet.into_iter().enumerate() {
            let Some((chain, planted)) = foot else { continue };
            let (rise, offset) = state.step_offset(if side == 0 { 1. } else { -1. });
            let goal = position(planted) + (stride + forward * offset + Vec3::Y * rise) / self.scale;
            self.solve_leg_end(local, world, chain, goal, forward);
            let delta = super::hands::rotation(planted) * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self, local, world, chain[2], delta);
            *world = self.world(local);
        }
    }
    // One cycle covers exactly two steps. While a sole bears weight its
    // target retreats by the same metres the room root advances.
    pub(super) fn walk_cycle(&self, local: &mut [Trs], world: &mut Vec<Mat4>, motion: super::RoomMotion) {
        let (Some(body),Some(&hips)) = (self.body(world),self.bones.get("hips")) else { return };
        let [Some(a),Some(b)] = self.rest_ankles else { return };
        let w = motion.weight;
        let phase = motion.phase*std::f32::consts::TAU;
        let reach = phase.cos();
        let support = phase.sin();
        let length = body.length.clamp(0.35,1.3);
        let forward = Vec3::Z;
        let side = Vec3::X;
        let stride = motion.stride;
        // Leave the supporting knee just short of extension at heel strike.
        let drop = 0.013 + (stride*0.25).powi(2)/(2.*length)*reach*reach;
        let centre = self.middle() + side*(0.03*length*support) - Vec3::Y*drop;
        let parent = self.parents[hips].map_or(self.basis,|i| world[i]);
        local[hips].t += parent.inverse().transform_vector3((centre-position(world[hips]))*w);
        let twist = Quat::from_rotation_y(-0.078*reach*w)*Quat::from_rotation_z(-0.038*support*w);
        world_delta(self,local,world,hips,twist);
        self.world_into(local,world);
        if let Some(&spine) = self.bones.get("spine") {
            let counter = Quat::from_rotation_y(0.146*reach*w)*Quat::from_rotation_x(0.047*w)
                * Quat::from_rotation_z(0.061*support*w);
            world_delta(self,local,world,spine,counter);
            self.world_into(local,world);
        }
        for (i,rest) in [a,b].into_iter().enumerate() {
            let Some((chain,_)) = self.foot_chain(i) else { continue };
            let sign = if i==0 { 1. } else { -1. };
            let t = (motion.phase+i as f32*0.5).fract();
            let swing = ((t-0.54)/0.46).clamp(0.,1.);
            let offset = if t<=0.54 { stride*(0.27-t) } else { stride*0.54*(smooth(swing)-0.5) };
            let lift = (swing*std::f32::consts::PI).sin().max(0.);
            let mut landing = position(rest);
            landing.x = self.middle().x+sign*(length*0.104);
            landing.z += offset;
            landing.y += length*0.101*lift*(1.22-0.47*swing);
            let current = world[chain[2]];
            let goal = position(current).lerp(landing,w);
            self.solve_leg_end(local,world,chain,goal,forward+side*sign*0.065);
            let toe = Quat::from_rotation_x(0.38*lift*(1.-swing*1.63));
            let orient = super::hands::rotation(current).slerp(toe*super::hands::rotation(rest),w);
            let delta = orient * super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self,local,world,chain[2],delta);
            if let Some(&upper) = self.bones.get(ARMS[i][0]) {
                let counter = Quat::from_rotation_x((0.23*reach+0.042*support)*sign*w);
                world_delta(self,local,world,upper,counter);
            }
            self.world_into(local,world);
        }
    }

    // Cancel root yaw on the planted side, then turn that foot in the air.
    pub(super) fn turn_step(&self, local: &mut [Trs], world: &mut Vec<Mat4>, angle: f32, t: f32) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let lean = -(t*std::f32::consts::TAU).sin()*angle.signum();
        let amount = smooth(t.min(1.-t)*8.);
        let parent = self.parents[hips].map_or(self.basis,|i| world[i]);
        let offset = Vec3::X*0.024*lean-Vec3::Y*(0.012+0.009*lean.abs());
        local[hips].t += parent.inverse().transform_vector3((self.middle()+offset-position(world[hips]))*amount);
        self.world_into(local,world);
        if let Some(&spine)=self.bones.get("spine") {
            let lead = Quat::from_rotation_y(0.102*angle*amount)*Quat::from_rotation_z(-0.027*lean);
            world_delta(self,local,world,spine,lead);
            self.world_into(local,world);
        }
        for i in 0..2 {
            let (Some((chain,_)),Some(rest))=(self.foot_chain(i),self.rest_ankles[i]) else { continue };
            let first = (i==0)==(angle>0.);
            let u = ((t-if first { 0.035 } else { 0.535 })/0.43).clamp(0.,1.);
            let lift = (u*std::f32::consts::PI).sin().max(0.);
            let yaw = Quat::from_rotation_y(angle*(smooth(u)-smooth(t)));
            let start = world[chain[2]];
            let target = self.middle()+yaw*(position(rest)-self.middle())+Vec3::Y*(0.046*lift);
            self.solve_leg_end(local,world,chain,position(start).lerp(target,amount),yaw*Vec3::Z);
            let orient = super::hands::rotation(start).slerp(yaw*super::hands::rotation(rest),amount);
            let delta = orient*super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self,local,world,chain[2],delta);
            self.world_into(local,world);
        }
    }

    // Sit at the foot of the bed, lift both legs, then recline. The render
    // transform rotates the whole body about the pelvis during the last phase.
    pub(super) fn bed_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>, t: f32, free_hands: bool) {
        let sit = smooth(t/0.33);
        let lean = smooth((t-0.43)/0.57);
        let tilt = 1.49*lean;
        if let Some(&hips) = self.bones.get("hips") {
            let parent = self.parents[hips].map_or(self.basis,|i| world[i]);
            local[hips].t += parent.inverse().transform_vector3((self.middle()-position(world[hips]))*sit);
            self.world_into(local,world);
        }
        for i in 0..2 {
            let sign = if i==0 { 1. } else { -1. };
            let lift = smooth((t-0.23-i as f32*0.044)/0.28);
            let Some((chain,_)) = self.foot_chain(i) else { continue };
            let [hip,knee,ankle] = chain.map(|n| position(world[n]));
            let thigh = -1.04*sit-0.73*lift+0.16*lean+tilt;
            let shin = 0.09*sit-1.50*lift-0.10*lean+tilt;
            let point = |angle| Quat::from_rotation_x(angle)*-Vec3::Y;
            let bend = hip+(knee-hip).lerp(point(thigh)*hip.distance(knee),sit);
            let end = bend+(ankle-knee).lerp(point(shin)*knee.distance(ankle),sit);
            let before = super::hands::rotation(world[chain[2]]);
            self.align_chain(local,world,chain,bend,end);
            let toes = Quat::from_rotation_y(sign*0.146*lift)*Quat::from_rotation_x(tilt-1.29*lift);
            let target = before.slerp(toes*self.rest_rotations[chain[2]],sit);
            let rotation = target*super::hands::rotation(world[chain[2]]).inverse();
            world_delta(self,local,world,chain[2],rotation);
            self.world_into(local,world);
            if !free_hands { continue; }
            let [Some(a),Some(b),Some(c)] = ARMS[i].map(|name| self.bones.get(name).copied()) else { continue };
            let [arm,elbow,wrist] = [a,b,c].map(|n| position(world[n]));
            let upper = Vec3::new(0.126*sign,-1.,0.105).normalize();
            let lower = Vec3::new(-0.44*sign,-0.79,0.44+0.29*lean).normalize();
            let mid = arm+(elbow-arm).lerp(upper*elbow.distance(arm),sit);
            let hand = mid+(wrist-elbow).lerp(lower*wrist.distance(elbow),sit);
            self.align_chain(local,world,[a,b,c],mid,hand);
        }
        if let Some(&neck) = self.bones.get("neck").or_else(|| self.bones.get("head")) {
            let rotation = Quat::from_rotation_y(0.55*lean)*Quat::from_rotation_x(0.088*lean);
            world_delta(self,local,world,neck,rotation);
            self.world_into(local,world);
        }
    }

    // The room rotates the root about the pelvis. Work in the avatar's own
    // axes here so the chain lengths and bind rotations survive retargeting.
    pub(super) fn carry_pose(&self, local: &mut [Trs], world: &mut Vec<Mat4>,
                            kind: super::CarryKind, amount: f32) {
        let Some(&hips)=self.bones.get("hips") else { return };
        let cradle = kind==super::CarryKind::Cradle;
        let f=smooth(amount/0.82);
        let gather=smooth((amount-0.045)/0.70);
        // Ease out any gait or idle lean before folding the legs. Retain a
        // little of the live head movement while the player carries her.
        for (bone,weight) in [("hips",1.),("spine",0.9),("chest",0.85),("upperChest",0.85),
                              ("neck",0.73),("head",0.64)] {
            if let Some(&n)=self.bones.get(bone) {
                local[n].r=local[n].r.slerp(self.rest[n].r,f*weight);
            }
        }
        self.world_into(local,world);
        let parent=self.parents[hips].map_or(self.basis,|i| world[i]);
        local[hips].t+=parent.inverse().transform_vector3((self.middle()-position(world[hips]))*f);
        self.world_into(local,world);
        for (bone,pitch,yaw) in [
            ("spine",if cradle { 0.13 } else { 0.33 },0.),
            ("chest",if cradle { 0.08 } else { 0.20 },if cradle { -0.10 } else { 0.09 }),
            ("neck",if cradle { 0.065 } else { -0.14 },if cradle { -0.31 } else { 0.18 }),
            ("head",if cradle { 0.09 } else { -0.08 },if cradle { -0.20 } else { 0.11 }),
        ] {
            if let Some(&n)=self.bones.get(bone) {
                world_delta(self,local,world,n,
                    Quat::from_rotation_y(yaw*gather)*Quat::from_rotation_x(pitch*gather));
                self.world_into(local,world);
            }
        }
        let aim = |local: &mut [Trs], world: &mut Vec<Mat4>, chain: [usize;3],
                   upper:Vec3, lower:Vec3, weight:f32| {
            let [root,mid,tip]=chain.map(|n| position(world[n]));
            let segment = |v: Vec3, goal: Vec3| {
                let Some(dir)=v.try_normalize() else { return v; };
                let swing=Quat::from_rotation_arc(dir,goal.normalize());
                Quat::IDENTITY.slerp(swing,weight)*v
            };
            let bend=root+segment(mid-root,upper);
            let end=bend+segment(tip-mid,lower);
            self.align_chain(local,world,chain,bend,end);
        };
        for (i,arm) in ARMS.into_iter().enumerate() {
            let sign=if i==0 { 1. } else { -1. };
            if let Some((leg,_))=self.foot_chain(i) {
                let thigh = if cradle { -0.85+0.047*sign } else { -1.24+0.036*sign };
                let shin = if cradle { 1.02+0.07*sign } else { -0.81+0.048*sign };
                let dir = |a| Quat::from_rotation_x(a)*-Vec3::Y;
                aim(local,world,leg,dir(thigh)-Vec3::X*sign*0.061,dir(shin),gather);
                let before=super::hands::rotation(world[leg[2]]);
                let ankle=Quat::from_rotation_x(shin+0.20)*Quat::from_rotation_y(sign*0.10)
                    *self.rest_rotations[leg[2]];
                world_delta(self,local,world,leg[2],before.slerp(ankle,gather)*before.inverse());
                self.world_into(local,world);
            }
            let [Some(a),Some(b),Some(c)]=arm.map(|name| self.bones.get(name).copied()) else { continue };
            let (upper,lower) = if cradle && i==1 {
                // Keep the near elbow alongside the ribs, forearm across the waist.
                (Vec3::new(-0.06,-0.97,0.22), Vec3::new(0.78,0.27,0.59))
            } else if cradle {
                (Vec3::new(0.12,-0.94,0.32), Vec3::new(-0.68,-0.56,0.43))
            } else {
                (Vec3::new(0.14*sign,0.12,0.94), Vec3::new(-0.27*sign,0.49,0.78))
            };
            aim(local,world,[a,b,c],upper,lower,f);
        }
    }

    pub(super) fn carry_points(&self,world:&[Mat4],kind:super::CarryKind)->Option<[Vec3;2]> {
        let bone=|name:&str| self.bones.get(name).map(|&i| self.scaled(position(world[i])));
        let left=bone("leftUpperLeg")?.lerp(bone("leftLowerLeg")?,0.73);
        let right=bone("rightUpperLeg")?.lerp(bone("rightLowerLeg")?,0.73);
        if kind==super::CarryKind::Shoulder { return Some([left,right]); }
        let back=bone("chest").or_else(|| bone("spine")).or_else(|| bone("head"))?;
        Some([right.lerp(left,0.32),bone("hips")?.lerp(back,0.90)])
    }

    pub(super) fn foot_chain(&self, side: usize) -> Option<([usize; 3], Option<usize>)> {
        let [thigh, knee, ankle, toes] = LEGS[side].map(|bone| self.bones.get(bone).copied());
        Some(([thigh?, knee?, ankle?], toes))
    }

    // Correct only penetration after retargeting. An airborne foot keeps
    // its trajectory and the authored ankle turn survives the leg solve.
    pub(super) fn clip_ground(&self,local:&mut [Trs],world:&mut Vec<Mat4>,weight:f32) {
        if weight<=0.0001 {return;}
        for side in 0..2 {
            let (Some((chain,toe)),Some(rest))=(self.foot_chain(side),self.rest_ankles[side]) else {continue};
            let ankle=chain[2];
            let turn=super::hands::rotation(world[ankle]);
            let delta=turn*super::hands::rotation(rest).inverse();
            let down=delta*Vec3::NEG_Y;
            let start=position(world[ankle]);
            let heel=start+down*(position(rest).y-self.ground_y).max(0.);
            let tip=toe.map_or(heel.y,|i|{
                let clearance=if self.parents[i]==Some(ankle) {
                    (rest.transform_point3(self.rest[i].t).y-self.ground_y).max(0.)
                } else {0.};
                position(world[i]).y-clearance
            });
            let lift=(self.ground_y-heel.y.min(tip)).clamp(0.,0.26)*weight;
            if lift<=0.0005 {continue;}
            let pole=delta*Vec3::Z;
            self.solve_end_pole(local,world,chain,start+Vec3::Y*lift,pole,(lift/0.09).min(0.65));
            world_delta(self,local,world,ankle,turn*super::hands::rotation(world[ankle]).inverse());
            self.world_into(local,world);
        }
    }

    /// Ankle and toes of each foot in the space the model is drawn in, with the length of the leg.
    pub(super) fn foot_segments(&self, world: &[Mat4]) -> [Option<(Vec3, Vec3, f32)>; 2] {
        let normalize = |p: Vec3| (p - self.center) * self.scale;
        [0, 1].map(|side| {
            let ([thigh, knee, ankle], toes) = self.foot_chain(side)?;
            let (thigh, knee, ankle) = (position(world[thigh]), position(world[knee]), position(world[ankle]));
            let toes = toes.map_or(ankle + Vec3::new(0., -0.02, 0.09), |b| position(world[b]));
            let length = thigh.distance(knee) + knee.distance(ankle);
            (length > 1e-5 && toes.distance_squared(ankle) > 1e-10)
                .then(|| (normalize(ankle), normalize(toes), length * self.scale))
        })
    }

    /// Turns the thigh and the shin of `chain` so that the ankle comes to `ankle`.
    /// The knee opens towards `pole`. The foot keeps its angle to the shin.
    pub(super) fn place_ankle(&self, local: &mut [Trs], world: &mut Vec<Mat4>, chain: [usize; 3], ankle: Vec3, pole: Vec3) {
        let [thigh, knee, foot] = chain;
        let hip = position(world[thigh]);
        let upper = hip.distance(position(world[knee]));
        let lower = position(world[knee]).distance(position(world[foot]));
        if upper < 1e-5 || lower < 1e-5 {
            return;
        }
        let closed = (upper * upper + lower * lower - 2. * upper * lower * KNEE_CLOSED.to_radians().cos())
            .max(0.)
            .sqrt();
        let Some(along) = (ankle - hip).try_normalize() else { return };
        let max_reach = (upper + lower) * 0.999;
        let min_reach = closed.min(max_reach).max(1e-5);
        let reach = hip.distance(ankle).clamp(min_reach, max_reach);
        let ankle = hip + along * reach;
        let run = (upper * upper - lower * lower + reach * reach) / (2. * reach);
        let rise = (upper * upper - run * run).max(0.).sqrt();
        let side = (pole - along * pole.dot(along)).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
        let bend = hip + along * run + side * rise;
        // The thigh swings to the knee.
        if let (Some(from), Some(to)) = ((position(world[knee]) - hip).try_normalize(), (bend - hip).try_normalize()) {
            world_delta(self, local, world, thigh, Quat::from_rotation_arc(from, to));
            *world = self.world(local);
        }
        // Then it turns about its length until the shin can reach the ankle by folding alone.
        let axis = (position(world[knee]) - hip).try_normalize().unwrap_or(along);
        let across = |v: Vec3| v - axis * v.dot(axis);
        let now = across(position(world[foot]) - position(world[knee]));
        let wanted = across(ankle - position(world[knee]));
        if now.length() > upper * 0.02 && wanted.length() > upper * 0.02 {
            let angle = now.angle_between(wanted) * now.cross(wanted).dot(axis).signum();
            let limit = TWIST.to_radians();
            world_delta(self, local, world, thigh, Quat::from_axis_angle(axis, angle.clamp(-limit, limit)));
            *world = self.world(local);
        }
        let joint = position(world[knee]);
        if let (Some(from), Some(to)) = ((position(world[foot]) - joint).try_normalize(), (ankle - joint).try_normalize()) {
            world_delta(self, local, world, knee, Quat::from_rotation_arc(from, to));
            *world = self.world(local);
        }
    }

    /// Standing on one leg: the trunk leans over it and the arms spread, the wider the higher
    /// the other foot is. `outward` points to the side of the raised leg.
    fn keep_balance(&self, local: &mut [Trs], world: &mut Vec<Mat4>, side: usize, outward: Vec3, forward: Vec3, amount: f32) {
        if amount <= 0. {
            return;
        }
        let up = Vec3::Y;
        // A turn about `axis` that carries `from` towards `to`.
        let towards = |axis: Vec3, from: Vec3, to: Vec3, angle: f32| {
            Quat::from_axis_angle(axis, angle * axis.cross(from).dot(to).signum())
        };
        for (bone, degrees) in LEAN {
            if let Some(&bone) = self.bones.get(bone) {
                world_delta(self, local, world, bone, towards(forward, up, -outward, degrees.to_radians() * amount));
                *world = self.world(local);
            }
        }
        for (arm, names) in ARMS.iter().enumerate() {
            let [Some(&upper), Some(&lower), Some(&hand)] = names.map(|name| self.bones.get(name)) else { continue };
            let away = if arm == side { outward } else { -outward };
            let Some(hanging) = (position(world[lower]) - position(world[upper])).try_normalize() else { continue };
            let raised = hanging.angle_between(-up);
            let room = ((90. - BELOW_LEVEL).to_radians() - raised).max(0.);
            let spread = (SPREAD[usize::from(arm != side)].to_radians() * amount).min(room);
            world_delta(self, local, world, upper, towards(forward, hanging, away, spread));
            *world = self.world(local);
            let Some(forearm) = (position(world[hand]) - position(world[lower])).try_normalize() else { continue };
            let Some(hinge) = forearm.cross(forward).try_normalize() else { continue };
            world_delta(self, local, world, lower, towards(hinge, forearm, forward, ELBOW.to_radians() * amount));
            *world = self.world(local);
        }
    }

    pub(super) fn lift_foot(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        grip: FootGrip,
        target: Vec3,
    ) {
        let side = usize::from(grip.target == Target::RightFoot);
        let (Some((raised, raised_toes)), Some((support, support_toes)), Some(&pelvis)) =
            (self.foot_chain(side), self.foot_chain(1 - side), self.bones.get("hips"))
        else {
            return;
        };
        let engage = smooth(grip.engage);
        if engage <= 0. || self.scale <= 0. {
            return;
        }
        let planted = position(world[support[2]]);
        let ground = position(world[raised[2]]).y.min(planted.y);
        let leg = position(world[raised[0]]).distance(position(world[raised[1]]))
            + position(world[raised[1]]).distance(position(world[raised[2]]));
        // The body's own directions: up, out to the side of the raised leg and forwards.
        let up = Vec3::Y;
        let flat = |v: Vec3| (v - up * v.dot(up)).try_normalize();
        let Some(outward) = flat(position(world[raised[0]]) - position(world[support[0]])) else { return };
        let toes = support_toes.and_then(|b| flat(position(world[b]) - position(world[support[2]])));
        let forward = toes
            .and_then(|toes| (toes - outward * toes.dot(outward)).try_normalize())
            .unwrap_or_else(|| if side == 0 { up.cross(outward) } else { outward.cross(up) });
        // Where the hand wants the point of the foot it took.
        let raised_tip = raised_toes
            .map_or(position(world[raised[2]]) + forward * 0.09, |b| position(world[b]));
        let held = position(world[raised[2]]).lerp(raised_tip, grip.fraction.clamp(0., 1.));
        let mut goal = held.lerp(target / self.scale + self.center, engage);
        goal.y = goal.y.max(ground);
        // The hips lean over the standing foot as the other one leaves the ground.
        let height = ((goal.y - ground) / (leg * 0.5).max(1e-5)).clamp(0., 1.);
        let lean = -outward * (SHIFT / self.scale) * smooth(height) * engage;
        let parent = self.parents[pelvis].map_or(self.basis, |p| world[p]);
        local[pelvis].t += parent.inverse().transform_vector3(lean);
        *world = self.world(local);
        self.place_ankle(local, world, support, planted, forward);
        // The foot turns with the shin, so its offset from the ankle settles in a couple of rounds.
        for _ in 0..2 {
            let ankle_now = position(world[raised[2]]);
            let tip_now = raised_toes.map_or(ankle_now + forward * 0.09, |b| position(world[b]));
            let offset = ankle_now.lerp(tip_now, grip.fraction.clamp(0., 1.)) - ankle_now;
            let hip = position(world[raised[0]]);
            let wanted = goal - offset - hip;
            let Some(mut along) = wanted.try_normalize() else { return };
            // Keep the thigh inside what a hip allows.
            let (x, y, z) = (along.dot(outward), along.dot(up), along.dot(forward));
            let tilt = (-y).clamp(-1., 1.).acos();
            let level = Vec3::new(x, 0., z).try_normalize().unwrap_or(Vec3::Z);
            let widest = (if level.x >= 0. { OUTWARD } else { INWARD } * level.x * level.x
                + if level.z >= 0. { FORWARD } else { BACKWARD } * level.z * level.z)
                .to_radians();
            if tilt > widest {
                along = -up * widest.cos() + (outward * level.x + forward * level.z) * widest.sin();
            }
            // A knee points ahead; under a leg raised to the front it points up.
            let pole = forward + up * 2. * along.dot(forward).max(0.);
            self.place_ankle(local, world, raised, hip + along * wanted.length(), pole);
        }
        self.keep_balance(local, world, side, outward, forward, smooth(height) * engage);
    }
}
