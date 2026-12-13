//! Window and taskbar poses in the avatar's anatomical frame, anchored under the hips.
use super::{hands, wardrobe, Rig, Trs};
use crate::ui::ledge::LedgePose;
use crate::{Activity, Companion, Effect, Target};
use glam::{Mat4, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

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
        use LedgePose::*;

        let (Some(body), Some(&hips)) = (self.body(world), self.bones.get("hips")) else {
            return;
        };
        let up = Vec3::Y;
        let Some(forward) = (body.front - up * body.front.y).try_normalize() else {
            return;
        };
        let lateral = up.cross(forward);
        let side = lateral * lateral.dot(body.side).signum();
        let style = state.ledge_style.unwrap_or_default();
        let pose = style.pose;
        let lead = if style.mirrored { -1. } else { 1. };
        let headward = side * lead;
        let edge = self.ledge_anchor();

        let phase = state.ledge_seat_blend;
        let weight = (1. - state.torso_hold).clamp(0., 1.);
        let anticipation = ease(phase, 0., 0.26) * (1. - ease(phase, 0.30, 0.69)) * weight;
        let sit = ease(phase, 0.13, 0.82) * weight;
        let cushion = ease(phase, 0.56, 0.77) * (1. - ease(phase, 0.77, 1.)) * weight;
        let idle = ease(phase, 0.78, 1.) * weight;
        let seconds = (state.now() % 20_000) as f32 * 0.001;
        let sway = (seconds * std::f32::consts::TAU / 4.).sin() * idle;

        // Turn towards the edge before lowering the shoulders. The hips stay over the drop.
        let lie = if style.lying() { ease(phase, 0.23, 0.95) * weight } else { 0. };
        let toward = forward.cross(headward).dot(up).signum();
        let turn = match pose {
            Dangle => 0.34 * lead,
            CrossAnkles => -0.22 * lead,
            Brace => 0.52 * lead,
            Tuck => -0.46 * lead,
            Side => 0.,
            Prone => FRAC_PI_2 * toward,
            Recline => -FRAC_PI_2 * toward,
        };
        let yaw = Quat::from_axis_angle(up, turn * sit);
        let axis = up.cross(headward);
        let roll = Quat::from_axis_angle(axis, FRAC_PI_2 * lie);
        let along = roll * up;
        let facing = roll * (yaw * forward);
        let across = roll * (yaw * side);
        let camera_side = forward;
        let forward = yaw * forward;
        let side = yaw * side;
        let pitch = up.cross(forward).normalize();
        let shift = (side * (0.026 * sit + 0.003 * sway) * lead
            + forward * (0.036 * anticipation - 0.046 * sit)
            + up * (0.022 * anticipation - 0.018 * sit - 0.019 * cushion))
            * body.length;
        let rotation = if style.lying() {
            roll * yaw
        } else {
            Quat::from_axis_angle(forward, 0.048 * sit * lead)
                * Quat::from_axis_angle(pitch, -0.13 * sit) * yaw
        };
        let pivot = world[hips].w_axis.truncate();
        let pelvis = pivot + rotation * (body.center - pivot);
        let pad = if pose == Side { 0.18 } else { 0.12 };
        let shift = shift.lerp(edge + up * (pad * body.length) - pelvis, lie);
        let parent = self.parents[hips].map_or(self.basis, |i| world[i]);
        local[hips].t += parent.inverse().transform_vector3(shift);
        hands::world_delta(self, local, world, hips, rotation);
        self.world_into(local, world);
        let bends = match pose {
            Dangle => [0.11, 0.055, -0.06],
            CrossAnkles => [0.20, 0.12, -0.14],
            Brace => [-0.14, -0.045, 0.16],
            Tuck => [0.19, 0.15, -0.11],
            Side => [-0.17, -0.14, -0.16],
            Prone => [-0.21, -0.24, -0.38],
            Recline => [-0.32, -0.20, -0.28],
        };
        for (bone, tilt, prepare) in [
            ("spine", bends[0], 0.18 * anticipation + 0.035 * cushion),
            ("chest", bends[1], 0.10 * anticipation + 0.011 * sway),
            ("neck", bends[2], -0.13 * anticipation),
        ] {
            let joint = self.bones.get(bone).or_else(|| {
                if bone == "neck" { self.bones.get("head") } else { None }
            });
            if let Some(&i) = joint {
                let mut bend = if style.lying() {
                    Quat::from_axis_angle(axis, tilt * lie)
                } else {
                    Quat::from_axis_angle(pitch, tilt * sit)
                };
                if bone == "neck" && matches!(pose, Prone | Recline) {
                    let look = if pose == Prone { -0.68 } else { 0.52 };
                    bend = Quat::from_axis_angle(up.cross(camera_side), look * lie) * bend;
                }
                hands::world_delta(self, local, world, i, bend * Quat::from_axis_angle(pitch, prepare));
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
            let leading = sign == lead;
            let stagger = sign * lead;
            // Pick up the legs while the carry pose is fading, before they can straighten.
            let legs = ease(phase, 0.015 + delay, 0.67 + delay) * (1. - 0.45 * state.torso_hold);
            if legs > 0. && reach != Some(foot) && contact != Some(foot) {
                let base = leg.map(|i| local[i].r);
                let foot_rotation = hands::rotation(world[ankle]);
                let foot_pad = edge.y + length * 0.075 - hip.y;
                let (offset, pole, toes) = match pose {
                    CrossAnkles => (
                        forward * (upper + lower * (0.04 + stagger * 0.17 + 0.045 * sway))
                            - up * (lower * 0.97 + upper * 0.10) - out * (length * 0.155),
                        forward + out * 0.14,
                        0.36 + stagger * 0.08,
                    ),
                    Brace if !leading => (
                        forward * (upper * 0.97 + lower * (0.54 + 0.05 * sway))
                            - up * (lower * 0.92) + out * (length * 0.09),
                        forward + out * 0.12,
                        0.52,
                    ),
                    Tuck => (
                        forward * (length * (0.48 + 0.05 * stagger))
                            + up * foot_pad + out * (length * 0.035),
                        up + out * 0.22 + forward * 0.20,
                        0.05,
                    ),
                    Side => {
                        let reach = if leading { 0.95 } else { 0.66 };
                        let mut v = (-along * reach + facing * (0.035 - stagger * 0.055)) * length;
                        let pad = foot_pad + if leading { 0. } else { 0.10 * length };
                        v.y += (pad - v.y) * lie;
                        (v, facing + up * (if leading { 0.05 } else { 0.55 }), 0.40)
                    }
                    Prone => {
                        // The knees bear weight while the heels alternate above the edge.
                        let kick = 0.91 + stagger * (0.24 + 0.32 * sway);
                        (
                            -along * (upper + lower * kick.cos()) - facing * (lower * kick.sin())
                                + across * (sign * length * 0.055),
                            facing + across * (0.07 * sign),
                            kick + 0.32,
                        )
                    }
                    Recline => {
                        let reach = if leading { 0.51 } else { 0.96 };
                        let mut v = -along * (reach * length) + across * (sign * length * 0.04);
                        v.y += (foot_pad - v.y) * lie;
                        (v, facing + across * (sign * 0.12), if leading { 0.08 } else { 0.46 })
                    }
                    Dangle | Brace => (
                        forward * (upper * (0.94 + stagger * 0.055) + lower * 0.09
                            + length * 0.026 * sway * stagger)
                            - up * (upper * 0.15 + lower * 0.96) + out * (length * 0.035),
                        forward + out * 0.09,
                        0.28 + stagger * 0.043 * sway,
                    ),
                };
                self.place_ankle(local, world, leg, hip + offset, pole);
                let toes_down = Quat::from_axis_angle(along.cross(facing).normalize(), toes);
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
            let fingers_toward = if matches!(pose, Prone | Recline) || pose == Side && leading {
                // Project the upper arm onto the ledge. Pinning the elbow keeps a supporting
                // forearm from floating as the chest breathes or the head follows the pointer.
                let shoulder = world[upper_arm].w_axis.truncate();
                let humerus = shoulder.distance(world[elbow].w_axis.truncate());
                let drop = (shoulder.y - edge.y - 0.045 * length).clamp(0., humerus);
                let run = (humerus * humerus - drop * drop).max(0.).sqrt();
                let toward = match pose {
                    Side => headward + camera_side * 0.60,
                    Prone => headward + camera_side * (stagger * -0.65),
                    _ => headward + camera_side * (stagger * 0.32),
                };
                let support = shoulder - up * drop + toward.normalize() * run;
                let head = self.bones.get("head").map_or(shoulder, |&i| world[i].w_axis.truncate());
                let aim = match pose {
                    Side => head - up * (0.095 * length) + camera_side * (0.055 * length),
                    Prone => head + (headward * 0.04 - up * 0.11 - camera_side * (stagger * 0.09)) * length,
                    _ => support - headward * length,
                };
                self.align_chain(local, world, chain, support, aim);
                aim - support
            } else {
                let (goal, pole, fingers) = match pose {
                    Brace if leading => (
                        edge + (out * 0.30 - forward * 0.30 + up * 0.045) * length,
                        out - forward * 0.65,
                        out - forward * 0.35,
                    ),
                    Tuck => (
                        knee_pos + (up * 0.071 - out * 0.04) * length,
                        out - up * 0.75,
                        -out + forward * 0.22,
                    ),
                    Side => (
                        thigh_pos.lerp(knee_pos, 0.48) + (up * 0.10 + camera_side * 0.065) * length,
                        up - camera_side * 0.62,
                        -headward + camera_side * 0.38,
                    ),
                    _ => {
                        let spread = if pose == CrossAnkles { -0.038 } else { 0.085 + 0.04 * anticipation };
                        let goal = thigh_pos.lerp(knee_pos, 0.68 + stagger * 0.08)
                            + up * (length * 0.10) + out * (length * spread);
                        (goal, out - forward * 0.40, knee_pos - thigh_pos - up * (length * 0.12))
                    }
                };
                self.solve_end_pole(local, world, chain, goal, pole, 0.9);
                fingers
            };
            if let Some(middle) = middle {
                let fingers = (world[middle].w_axis - world[wrist].w_axis)
                    .truncate()
                    .try_normalize();
                if let (Some(fingers), Some(direction)) = (fingers, fingers_toward.try_normalize()) {
                    let turn = Quat::from_rotation_arc(fingers, direction);
                    hands::world_delta(self, local, world, wrist, hands::limit(turn, 1.15));
                }
            }
            for (i, start) in chain.into_iter().zip(base) {
                local[i].r = start.slerp(local[i].r, arms).normalize();
            }
            self.world_into(local, world);
        }
    }
}
