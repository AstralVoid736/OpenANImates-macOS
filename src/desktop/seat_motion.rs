//! Procedural sit and lift-off for a humanoid resting on a desktop edge.
use super::{hands, wardrobe, Rig, Trs};
use crate::{Activity, Companion, Effect, Target};
use glam::{Mat4, Quat, Vec3};

const ARMS: [[&str; 4]; 2] = [
    [
        "leftUpperArm",
        "leftLowerArm",
        "leftHand",
        "leftMiddleProximal",
    ],
    [
        "rightUpperArm",
        "rightLowerArm",
        "rightHand",
        "rightMiddleProximal",
    ],
];

fn ease(phase: f32, start: f32, end: f32) -> f32 {
    let t = ((phase - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Rig {
    pub(in crate::ui) fn ledge_anchor(&self) -> Vec3 {
        let hips = self.middle();
        // The seat is under the pelvis joint. Keep that reference fixed as the body settles.
        hips - Vec3::Y * (hips.y - self.ground_y).max(0.) * 0.12
    }

    pub(super) fn sit_on_ledge(
        &self,
        local: &mut [Trs],
        world: &mut Vec<Mat4>,
        state: &Companion,
        reach: Option<Target>,
    ) {
        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else {
            return;
        };
        let up = Vec3::Y;
        let Some(forward) = (body.front - up * body.front.y).try_normalize() else {
            return;
        };
        let Some(side) = (body.side - up * body.side.y).try_normalize() else {
            return;
        };

        let phase = state.ledge_seat_blend;
        let weight = (1. - state.torso_hold).clamp(0., 1.);
        let anticipation = ease(phase, 0., 0.26) * (1. - ease(phase, 0.30, 0.69)) * weight;
        let sit = ease(phase, 0.13, 0.82) * weight;
        let cushion = ease(phase, 0.56, 0.77) * (1. - ease(phase, 0.77, 1.)) * weight;
        let idle = ease(phase, 0.78, 1.) * weight;
        let seconds = (state.now() % 20_000) as f32 * 0.001;
        let sway = (seconds * std::f32::consts::TAU / 4.).sin() * idle;

        // Lean towards the knees first, then shift back onto one hip and absorb the landing.
        let yaw = Quat::from_axis_angle(up, 0.34 * sit);
        let forward = yaw * forward;
        let side = yaw * side;
        let pitch = up.cross(forward).normalize();
        let shift = (side * (0.026 * sit + 0.003 * sway)
            + forward * (0.036 * anticipation - 0.046 * sit)
            + up * (0.022 * anticipation - 0.018 * sit - 0.019 * cushion))
            * body.length;
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t += parent.inverse().transform_vector3(shift);
        hands::world_delta(
            self,
            local,
            world,
            hips,
            Quat::from_axis_angle(forward, 0.048 * sit)
                * Quat::from_axis_angle(pitch, -0.13 * sit)
                * yaw,
        );
        self.world_into(local, world);
        for (bone, tilt) in [
            ("spine", 0.18 * anticipation + 0.11 * sit + 0.035 * cushion),
            ("chest", 0.10 * anticipation + 0.055 * sit + 0.011 * sway),
            ("neck", -0.13 * anticipation - 0.06 * sit),
        ] {
            if let Some(&i) = self.bones.get(bone) {
                hands::world_delta(self, local, world, i, Quat::from_axis_angle(pitch, tilt));
                self.world_into(local, world);
            }
        }

        let contact = state.contact.as_ref().map(|value| value.target);
        let hands_busy = matches!(reach.or(contact), Some(Target::Hem(_)))
            || matches!(state.effect(), Some((Effect::Spray, _)));
        for (index, sign, delay, foot, hand) in [
            (0, 1., 0., Target::LeftFoot, Target::LeftHand),
            (1, -1., 0.075, Target::RightFoot, Target::RightHand),
        ] {
            let Some((leg, _)) = self.foot_chain(index) else {
                continue;
            };
            let [thigh, knee, ankle] = leg;
            let [hip, knee_pos, ankle_pos] = leg.map(|i| world[i].w_axis.truncate());
            let upper = hip.distance(knee_pos);
            let lower = knee_pos.distance(ankle_pos);
            let length = upper + lower;
            let out = side * sign;
            // Pick up the legs while the carry pose is fading, before they can straighten.
            let legs = ease(phase, 0.015 + delay, 0.67 + delay) * (1. - 0.45 * state.torso_hold);
            if legs > 0. && reach != Some(foot) && contact != Some(foot) {
                let base = leg.map(|i| local[i].r);
                let foot_rotation = hands::rotation(world[ankle]);
                // Use each leg's proportions. One shin settles a little farther back.
                let goal = hip
                    + forward
                        * (upper * (0.94 + sign * 0.055)
                            + lower * 0.09
                            + length * 0.012 * sway * sign)
                    - up * (upper * 0.15 + lower * 0.96)
                    + out * (length * 0.035);
                self.place_ankle(local, world, leg, goal, forward + out * 0.09);
                let toes_down = Quat::from_axis_angle(pitch, 0.28 + sign * 0.043 * sway);
                let foot_delta =
                    toes_down * foot_rotation * hands::rotation(world[ankle]).inverse();
                hands::world_delta(self, local, world, ankle, foot_delta);
                for (i, start) in leg.into_iter().zip(base) {
                    local[i].r = start.slerp(local[i].r, legs).normalize();
                }
                self.world_into(local, world);
            }

            let arms = ease(phase, 0.26 + delay, 0.89 + delay) * weight;
            let lifting = matches!(state.activity(), Activity::Lift(zone) if wardrobe::lift_uses_hand(zone, sign));
            if arms <= 0. || hands_busy || lifting || reach == Some(hand) || contact == Some(hand) {
                continue;
            }
            let [upper_arm, elbow, wrist, middle] =
                ARMS[index].map(|name| self.bones.get(name).copied());
            let (Some(upper_arm), Some(elbow), Some(wrist)) = (upper_arm, elbow, wrist) else {
                continue;
            };
            let chain = [upper_arm, elbow, wrist];
            let base = chain.map(|i| local[i].r);
            let thigh_pos = world[thigh].w_axis.truncate();
            let knee_pos = world[knee].w_axis.truncate();
            let goal = thigh_pos.lerp(knee_pos, 0.68 + sign * 0.08)
                + up * (length * 0.10)
                + out * (length * (0.085 + 0.04 * anticipation));
            self.solve_end_pole(local, world, chain, goal, out - forward * 0.40, 0.9);
            if let Some(middle) = middle {
                let fingers = (world[middle].w_axis - world[wrist].w_axis)
                    .truncate()
                    .try_normalize();
                let towards_knee = (knee_pos - thigh_pos - up * (length * 0.12)).try_normalize();
                if let (Some(fingers), Some(towards_knee)) = (fingers, towards_knee) {
                    let turn = Quat::from_rotation_arc(fingers, towards_knee);
                    hands::world_delta(self, local, world, wrist, Quat::IDENTITY.slerp(turn, 0.55));
                }
            }
            for (i, start) in chain.into_iter().zip(base) {
                local[i].r = start.slerp(local[i].r, arms).normalize();
            }
            self.world_into(local, world);
        }
    }
}
