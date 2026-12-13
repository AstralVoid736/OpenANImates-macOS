mod audio;
mod lounge;
mod drink;
mod kit;
mod lighting;
mod music;
mod render;
mod interior;
mod wheel;
mod screens;
mod walk;
mod carry;
mod touch;
mod control;
mod actions;
mod settings;
#[cfg(feature = "room-dev")]
mod reload;

use super::{listening, scene::Model};
use eframe::egui::{self, Key, ViewportCommand as Cmd};
use glam::{vec3, Mat4, Quat, Vec3};
use std::time::Duration;

const DESK: Vec3 = vec3(0., 0.736, -2.47);
const DRAWER_TRAVEL: f32 = 0.365;
const BED: Vec3 = vec3(-2.2, 0.28, 0.53);
const CLOSET: Vec3 = vec3(2.54, 1.14, 1.67);
const WINDOW: Vec3 = vec3(-2.86, 1.62, -1.6);
const LAMP: Vec3 = vec3(-0.91, 1., -2.39);
const WALL_SWITCH: Vec3 = vec3(0.835, 1.175, 2.904);
const CHAIR: Vec3 = vec3(0., 0.61, -1.65);
const PILLOW_HIPS: Vec3 = vec3(-2.50, 0., 0.627);
const COMPANION_HIPS: Vec3 = vec3(-1.903, 0., 0.627);
const FLOOR_PLANT: Vec3 = vec3(-2.073, 0.38, -2.351);
const BAGS: [Vec3;2] = [vec3(2.244,0.,-2.222),vec3(2.210,0.,-0.045)];
const TABLE: Vec3 = vec3(2.225,0.476,-1.105);
const SPEAKER: Vec3 = vec3(-1.088,0.886,-2.747);
const TOWER: Vec3 = vec3(-0.503,0.275,-2.389);
const POWER_BUTTON: Vec3 = vec3(TOWER.x-0.063,0.496,-2.123);

#[derive(Clone, Copy, PartialEq)]
enum Object {
    Chair, Mug, Curtain, Lamp, CeilingSwitch, Closet, Bed, Drawer(usize), Monitor(usize), Resident, Solid,
    Window(usize), Beanbag(usize), Desk, CoffeeTable, Game(usize), Book(usize), Speaker, Kit(usize), Cigarette, Tower,
    BedCabinet, Remote,
}

#[derive(Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Sit, Stand, Pull, Push, ScootIn, ScootOut, Drink, Move, Open, Close, On, Off, Rest, Lie, LieAlone, Wait,
    TakeCup, SetCup, PourTea, PourCoffee, CancelPour, SwitchMusic, PlaceGame, StoreGame, ReadBook,
    TakeKit, StowKit, TakeStick, Ignite, Inhale, Snuff,
    TakeRemote, SetRemote,
    #[serde(skip)] Shoulder, #[serde(skip)] Cradle, #[serde(skip)] PutDown,
    #[serde(skip)] PutToBed, #[serde(skip)] AskUp,
    #[serde(skip)] Mirror, #[serde(skip)] Stop, #[serde(skip)] Browse, #[serde(skip)] Control,
}

#[derive(Clone,Copy,PartialEq,Default)]
enum HandSide {
    Left,
    #[default]
    Right,
}

impl HandSide {
    fn opposite(self) -> Self { if self==Self::Left { Self::Right } else { Self::Left } }
    fn sign(self) -> f32 { if self==Self::Left { -1. } else { 1. } }
    fn mirror(self) -> Mat4 { Mat4::from_scale(vec3(self.sign(),1.,1.)) }
}

struct Motion {
    action: Action,
    object: Object,
    hand: HandSide,
    time: f32,
    duration: f32,
    speed: f32,
    gesture: settings::Gesture,
    sounds: Option<Vec<(f32, String)>>,
    start: Vec3,
    angles: [f32;2],
}

impl Action {
    fn label(self) -> &'static str {
        use Action::*;
        let (ru, en) = match self {
            Sit => ("Сесть", "Sit"), Stand => ("Встать", "Stand"),
            Pull => ("Выдвинуть", "Pull out"), Push => ("Задвинуть", "Push in"),
            ScootIn => ("К столу", "Roll in"), ScootOut => ("Отодвинуться", "Roll back"),
            Drink => ("Отпить", "Sip"), Move => ("Подвинуть", "Move"),
            TakeCup => ("Взять кружку","Take mug"), SetCup => ("Поставить","Set down"),
            PourTea => ("Попросить чай","Ask for tea"), PourCoffee => ("Попросить кофе","Ask for coffee"),
            CancelPour => ("Отменить заказ","Cancel order"),
            SwitchMusic => ("Музыка","Music"), PlaceGame => ("На столик","Set on table"),
            StoreGame => ("На полку","Put back"), ReadBook => ("Рассмотреть","Examine"),
            TakeKit => ("На стол","Take out"), StowKit => ("Убрать в ящик","Put away"),
            TakeStick => ("Достать сигарету","Take one"), Ignite => ("Прикурить","Light"),
            Inhale => ("Затяжка","Take a drag"), Snuff => ("Затушить","Put out"),
            TakeRemote => ("Взять пульт","Pick up remote"), SetRemote => ("Положить пульт","Put down remote"),
            Open => ("Открыть", "Open"), Close => ("Закрыть", "Close"),
            On => ("Включить", "Turn on"), Off => ("Выключить", "Turn off"),
            Rest => ("Присесть", "Sit down"),
            Lie => ("Прилечь рядом", "Lie down together"),
            LieAlone => ("Лечь одному", "Lie down alone"),
            AskUp => ("Попросить встать", "Ask to get up"),
            Wait => ("Подождать", "Wait"),
            Shoulder => ("На плечо", "Over shoulder"),
            Cradle => ("На руки", "Bridal carry"),
            PutDown => ("Поставить на пол", "Put down"),
            PutToBed => ("Уложить на кровать", "Lay on the bed"),
            Mirror => ("Показать экран", "Mirror display"),
            Stop => ("Отключить", "Disconnect"),
            Browse => ("Курсор", "Cursor"),
            Control => ("Управлять ПК (альфа)", "Control PC (alpha)"),
        };
        if russian() { ru } else { en }
    }
}

fn russian() -> bool { super::i18n::language() == crate::profile::UiLanguage::Ru }

pub(super) struct Room {
    settings: settings::Settings,
    scripts: Vec<actions::Script>,
    steps: std::collections::VecDeque<actions::Step>,
    resident: walk::Resident,
    carry: Option<carry::Carry>,
    can_lift: bool,
    can_serve: bool,
    hand: Option<touch::Hand>,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    seat: Option<Object>,
    standing: Vec3,
    footfall: f32,
    airtime: f32,
    jump_book: Option<usize>,
    step_side: f32,
    hips: Vec3,
    sitting: f32,
    recline: f32,
    invite: bool,
    on_bed: bool,
    wheel: Option<Object>,
    captured: bool,
    pulled: bool,
    chair: f32,
    closed: bool,
    curtain: f32,
    sash: f32,
    latch: f32,
    clock: f32,
    game_box: Option<usize>,
    drink: drink::Mug,
    kit: kit::Kit,
    remote: lighting::Remote,
    speaker: music::Speaker,
    closet_open: bool,
    slide: f32,
    drawers: [f32;3],
    lamp: bool,
    task_lamp: lighting::TaskLamp,
    ceiling: bool,
    moved: bool,
    mug: f32,
    motion: Option<Motion>,
    stand_requested: bool,
    selection: wheel::Selection,
    displays: screens::Displays,
    pointer: control::Mode,
    audio: Option<audio::Audio>,
    last_touch_sound: Option<std::time::Instant>,
    foley: touch::Foley,
    renderer: render::Renderer,
    #[cfg(feature = "room-dev")]
    reload: reload::Watcher,
    menu_cursor: Option<egui::Pos2>,
    previous_pointer: Option<egui::Pos2>,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            settings: settings::Settings::initial(),
            scripts: actions::initial(),
            steps: Default::default(),
            resident: Default::default(),
            carry: None, can_lift: false, can_serve:false,
            hand: None,
            eye: vec3(0.12, 1.58, 1.24), yaw: 0., pitch: -0.21,
            seat: None, standing: Vec3::ZERO, wheel: None, captured: false,
            footfall: 0.61, step_side: 1., airtime: 0., jump_book:None,
            hips: Vec3::ZERO, sitting: 0., recline: 0., invite: false, on_bed: false, drawers: [0.;3],
            pulled: false, chair: 0., closed: false, curtain: 0.,
            sash: 0., latch: 0., clock: 0., game_box: None,
            drink: Default::default(), kit: Default::default(), speaker: Default::default(),
            remote: Default::default(),
            closet_open: false, slide: 0., lamp: true, ceiling: true, moved: false, mug: 0.,
            task_lamp: Default::default(),
            motion: None, stand_requested: false, selection: Default::default(),
            pointer: Default::default(),
            #[cfg(feature = "room-dev")]
            reload: Default::default(),
            displays: Default::default(), audio: None, last_touch_sound: None, foley:Default::default(),
            renderer: Default::default(), menu_cursor: None, previous_pointer: None,
        }
    }
}

impl Room {
    fn jump_height(&self) -> f32 {
        (self.airtime*(2.85-4.905*self.airtime)).max(0.)
    }

    fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(self.pitch)
    }

    fn chair_pos(&self) -> Vec3 { CHAIR + Vec3::Z * (0.5 * self.chair) }
    fn chair_hips(&self) -> Vec3 { vec3(0.,0.,self.chair_pos().z+0.035) }

    fn body_pose(&self) -> Mat4 {
        let swing = smooth(((self.recline-0.09)/0.69).clamp(0.,1.));
        let yaw = self.seat_yaw()*(1.-swing);
        let pivot = self.hips.lerp(PILLOW_HIPS,swing);
        Mat4::from_rotation_translation(Quat::from_rotation_y(yaw),pivot)
    }

    fn bed_eye(&self) -> Vec3 {
        let tilt = smooth(((self.recline-0.18)/0.82).clamp(0.,1.))*1.48;
        let head = Quat::from_rotation_x(tilt)*vec3(0.,0.624,-0.092);
        self.body_pose().transform_point3(vec3(0.,0.72,0.)+head)
    }
    fn drawer(&self, i: usize) -> Vec3 {
        vec3(-0.863,0.355+i as f32*0.134,-2.097+self.drawers[i])
    }

    fn bed_access(&self) -> bool {
        // The aisle is on the +X side. Keep the whole lap off the pillow and footboard.
        self.seat.is_none() && (-1.34..=-0.76).contains(&self.eye.x)
            && (-0.33..=0.93).contains(&self.eye.z)
            && self.yaw.sin()>0.52
    }

    fn foot_seat(&self) -> bool { self.on_bed && self.hips.x<BED.x }

    // Walk around the end of an occupied bed before sitting on the wall half.
    // Use this same path in reverse on the way out.
    fn bed_approach(&self, u:f32) -> Vec3 {
        let corner=vec3(-1.164,1.58,-1.038);
        let foot=vec3(-2.405,1.58,-1.038);
        let split=self.standing.distance(corner)/(self.standing.distance(corner)+corner.distance(foot));
        if u<split { self.standing.lerp(corner,smooth(u/split)) }
        else { corner.lerp(foot,smooth((u-split)/(1.-split))) }
    }


    // The same volumes govern walking and the first visible object under the reticle.
    fn volumes(&self) -> [(Object, Vec3, Vec3); 25] {
        use Object::*;
        let drawer = |i| (Drawer(i), self.drawer(i)-Vec3::Z*0.276, vec3(0.199,0.062,0.337));
        let drape = 0.58*(0.22+0.78*self.curtain);
        [
            (Monitor(0), vec3(-0.42,1.225,-2.63),vec3(0.41,0.24,0.035)),
            (Monitor(1), vec3(0.42,1.225,-2.63),vec3(0.41,0.24,0.035)),
            (Mug, self.at_rest(self.drink.table), vec3(0.105,0.078,0.09)),
            (Chair, self.chair_pos()+vec3(0.,0.07,0.045), vec3(0.377,0.68,0.43)),
            (Lamp, vec3(-0.91,0.804,-2.39), vec3(0.128,0.034,0.124)),
            (CeilingSwitch, WALL_SWITCH, vec3(0.105,0.135,0.035)),
            (Curtain, vec3(-2.732,1.69,-2.75+drape), vec3(0.118,0.99,drape)),
            (Curtain, vec3(-2.732,1.69,-0.45-drape), vec3(0.118,0.99,drape)),
            (Window(0), vec3(-2.96,1.64,-2.084+0.893*self.sash.max(0.)),vec3(0.032,0.84,0.5)),
            (Window(1), vec3(-2.874,1.64,-1.116+0.893*self.sash.min(0.)),vec3(0.052,0.84,0.5)),
            (Beanbag(0), BAGS[0]+Vec3::Y*0.28,vec3(0.64,0.28,0.61)),
            (Beanbag(1), BAGS[1]+Vec3::Y*0.28,vec3(0.64,0.28,0.61)),
            (CoffeeTable, TABLE-Vec3::Y*0.238,vec3(0.427,0.238,0.394)),
            (Speaker, SPEAKER,vec3(0.112,0.106,0.112)),
            (Tower, TOWER,vec3(0.132,0.275,0.266)),
            (BedCabinet, vec3(-2.65,0.659,2.31),vec3(0.247,0.659,0.561)),
            (Closet, vec3(2.46,1.14,1.67), vec3(0.465,1.14,1.05)),
            (Bed, BED+Vec3::Y*0.046, vec3(0.67,0.326,1.13)),
            (Desk, DESK, vec3(1.23,0.044,0.45)),
            (Solid, FLOOR_PLANT, vec3(0.227,0.38,0.227)),
            (Solid, vec3(-0.863,0.489,-2.45), vec3(0.211,0.21,0.325)),
            drawer(0), drawer(1), drawer(2),
            (Resident, self.resident.centre()+Vec3::Y*0.84, vec3(0.28,0.84-0.64*self.resident.bed,0.25+0.68*self.resident.bed)),
        ]
    }

    fn aim(&self, include_resident: bool) -> (Option<Object>,f32) {
        let ray = self.rotation() * -Vec3::Z;
        let mut nearest = self.settings.reach_m;
        let mut hit = None;
        let mut probe = |obj,center:Vec3,half:Vec3| {
            let a = (center - half - self.eye) / ray;
            let b = (center + half - self.eye) / ray;
            let t = a.min(b).max_element().max(0.);
            if t < nearest && t <= a.max(b).min_element() {
                nearest = t;
                hit = Some(obj);
            }
        };
        for (obj, center, half) in self.volumes() {
            if Some(obj)==self.seat || (!include_resident && obj==Object::Resident)
                || (obj==Object::Mug && self.drink.held) { continue; }
            // The open drawer is hollow. Its front still occludes the contents from below.
            if let Object::Drawer(i)=obj {
                probe(obj,self.drawer(i),vec3(0.199,0.062,0.027));
            } else if let Object::Beanbag(i)=obj {
                let back=Self::bag_back(i);
                probe(obj,center-Vec3::Y*0.06,vec3(0.611,0.22,0.58));
                probe(obj,BAGS[i]+back*0.23+Vec3::Y*0.604,vec3(0.427,0.214,0.319));
                probe(obj,BAGS[i]+back*0.345+Vec3::Y*0.934,vec3(0.246,0.166,0.161));
            } else { probe(obj,center,half); }
        }
        // Leave the opening between the base and shade available to the speaker.
        let shade=self.task_lamp.shade();
        probe(Object::Lamp,shade.transform_point3(Vec3::Y*0.033),vec3(0.149,0.115,0.149));
        let arm=self.task_lamp.arm();
        let elbow=arm.transform_point3(lighting::ELBOW);
        for (start,end) in [(arm.transform_point3(Vec3::Y*0.815),elbow),(elbow,arm.transform_point3(lighting::NECK))] {
            for j in 0..=6 { probe(Object::Lamp,start.lerp(end,j as f32/6.),Vec3::splat(0.029)); }
        }
        for i in 0..3 {
            if self.kit.out[i] || self.drawers[0]>0.31 {
                let half=[vec3(0.067,0.026,0.067),vec3(0.032,0.02,0.045),vec3(0.041,0.022,0.056)][i];
                probe(Object::Kit(i),self.kit_at(i,self.kit.out[i])+Vec3::Y*0.01,half);
            }
            let on_table=self.game_box==Some(i);
            let half=if on_table { vec3(0.158,0.045,0.138) } else { vec3(0.052,0.158,0.138) };
            probe(Object::Game(i),Self::game_at(i,on_table),half);
        }
        for i in 0..2 {
            probe(Object::Book(i),Self::book_at(i),vec3(0.106,0.132,0.059));
        }
        if !self.remote.held {
            let half=if self.remote.desk { vec3(0.049,0.027,0.089) } else { vec3(0.089,0.027,0.049) };
            probe(Object::Remote,self.remote.home(),half);
        }
        (hit,nearest)
    }

    fn target(&self) -> Option<Object> {
        use Object::*;
        if self.carry.is_some() { return Some(Resident); }
        if let control::Mode::Browse(i,_) = self.pointer { return Some(Monitor(i)); }
        let aimed=self.aim(true).0;
        if self.airtime>0. {
            if self.eye.y<=1.735 || self.busy_hand() { return None; }
            if matches!(aimed,Some(Book(_))) { return aimed; }
            // Keep the spine under the original sight line as the camera rises.
            let i=self.jump_book?;
            let delta=Self::book_at(i)-self.eye;
            let original=delta+Vec3::Y*self.jump_height();
            return (aimed.is_none() && delta.length()<self.settings.reach_m+0.1
                && original.normalize_or_zero().dot(self.rotation()*-Vec3::Z)>0.993)
                .then_some(Book(i));
        }
        if self.remote.held {
            return match aimed {
                Some(obj) if self.remote_slot(obj).is_some()=>aimed,
                Some(Chair | Beanbag(_)) if self.seat.is_none()=>aimed,
                Some(Bed) if self.bed_access()=>aimed,
                _=>None,
            };
        }
        if self.drink.held {
            if self.drink.service.is_some() { return Some(Mug); }
            return match aimed {
                Some(Desk | CoffeeTable | Speaker) => aimed,
                Some(Chair | Beanbag(_)) if self.seat.is_none() => aimed,
                Some(Bed) if self.bed_access() => aimed,
                _ => Some(Mug),
            };
        }
        if self.kit.in_hand() {
            return match aimed {
                Some(Kit(0)) => aimed,
                Some(Kit(1)) if self.kit.needs_flame() => aimed,
                Some(Speaker) => aimed,
                Some(Chair | Beanbag(_)) if self.seat.is_none() => aimed,
                _ => Some(Cigarette),
            };
        }
        match aimed {
            Some(Chair | Beanbag(_)) if self.seat.is_some() => self.seat,
            Some(Bed) if !self.bed_access() => self.seat,
            Some(Drawer(i)) if self.eye.z < self.drawer(i).z => self.seat,
            Some(Resident) if self.resident.bed>0. && self.bed_access() => Some(Bed),
            Some(Resident) if !self.lift_ready() => self.seat,
            Some(Window(_)) if self.sash!=0. => Some(Window(usize::from(self.sash<0.))),
            Some(Game(i)) if self.game_box.is_some_and(|j| i!=j) => self.seat,
            Some(Desk | CoffeeTable | BedCabinet | Book(_) | Solid) | None => self.seat,
            other => other,
        }
    }

    fn busy_hand(&self) -> bool { self.drink.held || self.kit.in_hand() || self.remote.held }

    fn walkable(&self, p: Vec3) -> bool {
        if !self.carry_fits(p,self.yaw) { return false; }
        p.x.abs() < 2.69 && p.z.abs() < 2.69 && self.volumes().iter().all(|(obj,c,h)| {
            if *obj==Object::Resident && self.carry.is_some() { return true; }
            if matches!(obj, Object::Lamp | Object::Speaker | Object::CeilingSwitch | Object::Mug | Object::Monitor(_)) { return true; }
            // Keep the near plane on the room side of the pleats even while the panels move.
            if *obj == Object::Curtain { return p.x > -2.56 || (p.z-WINDOW.z).abs() > 1.24; }
            let d = (p - *c).abs() - *h;
            d.x > 0.2 || d.z > 0.2
        })
    }

    fn available(&self, obj: Object) -> Vec<Action> {
        use Action::*;
        match obj {
            Object::Resident if self.carry.is_some() => vec![if self.aiming_at_bed() { PutToBed } else { PutDown }],
            Object::Resident if self.lift_ready() => vec![Cradle,Shoulder],
            Object::Chair if self.seat.is_none() && self.busy_hand() => vec![Sit],
            Object::Chair if self.seat.is_none() => {
                let mut options = vec![Sit];
                let delta = (self.eye - CHAIR).abs();
                if self.pulled { options.push(Push); }
                else if delta.x > 0.551 || delta.z > 1.09 { options.push(Pull); }
                options
            }
            Object::Chair if self.seat==Some(obj) => vec![if self.pulled { ScootIn } else { ScootOut }, Stand],
            Object::Bed if self.bed_access() && self.busy_hand() => vec![Rest],
            Object::Bed if self.bed_access() && self.resident.resting => vec![Rest,Lie,AskUp],
            Object::Bed if self.bed_access() => vec![Rest,Lie,LieAlone],
            Object::Bed if self.seat==Some(obj) && self.recline>0. => vec![Rest,Stand],
            Object::Bed if self.seat==Some(obj) && self.busy_hand() => vec![Stand],
            Object::Bed if self.seat==Some(obj) && self.resident.resting => vec![Lie,Stand],
            Object::Bed if self.seat==Some(obj) => vec![Lie,LieAlone,Stand],
            Object::Drawer(i) => vec![if self.drawers[i]>0. { Close } else { Open }],
            Object::Mug => self.cup_actions(),
            Object::Remote if !self.busy_hand() => vec![TakeRemote],
            Object::Desk | Object::BedCabinet if self.remote_slot(obj).is_some() => vec![SetRemote],
            Object::Desk | Object::CoffeeTable if self.drink.held => vec![SetCup],
            Object::Beanbag(_) if self.seat.is_none() => vec![Sit],
            Object::Window(_) => vec![if self.sash==0. { Open } else { Close }],
            Object::Speaker => vec![SwitchMusic],
            Object::Book(_) => vec![ReadBook],
            Object::Game(i) if self.game_box==Some(i) => vec![StoreGame],
            Object::Game(_) if self.game_box.is_none() => vec![PlaceGame],
            Object::Kit(_) | Object::Cigarette => self.kit_actions(obj),
            Object::Tower => vec![if self.displays.powered() { Off } else { On }],
            Object::Monitor(_) if !self.displays.powered() => Vec::new(),
            Object::Monitor(i) if !self.displays.active(i) => vec![Mirror],
            Object::Monitor(i) if self.seat==Some(Object::Chair) && self.displays.ready(i) => {
                let mut actions = Vec::new();
                if !matches!(self.pointer,control::Mode::Browse(..)) { actions.push(Browse); }
                if self.displays.desktop(i) { actions.push(Control); }
                actions.push(Stop);
                actions
            }
            Object::Monitor(_) => vec![Stop],
            Object::Lamp => vec![if self.lamp { Off } else { On }],
            Object::CeilingSwitch => vec![if self.ceiling { Off } else { On }],
            Object::Curtain => vec![if self.closed { Open } else { Close }],
            Object::Closet => vec![if self.closet_open { Close } else { Open }],
            _ if self.seat == Some(obj) => vec![Stand],
            _ => Vec::new(),
        }
    }

    fn sound(&self, name: &str, source: Vec3) {
        if self.motion.as_ref().is_some_and(|m| m.sounds.is_some()) { return; }
        if let Some(audio) = &self.audio {
            audio.play(name, source);
        }
    }

    fn act(&mut self, obj: Object, step: actions::Step, gesture: settings::Gesture) {
        use Action::*;
        let action = step.motion;
        if action==TakeStick {
            if let Some(message)=self.missing_kit() { self.notice(message.into()); return; }
        }
        if action==StowKit && self.drawers[0]<0.31 {
            self.notice(if russian() { "Сначала открой нижний ящик" } else { "Open the bottom drawer first" }.into());
            return;
        }
        if action==SwitchMusic {
            self.speaker.open();
            self.sound("PhoneTap",SPEAKER);
            return;
        }
        if action==CancelPour { self.cancel_service(); return; }
        if matches!(action,PourTea|PourCoffee) {
            if let Err(message)=self.request_drink(action==PourTea) { self.notice(message.into()); }
            return;
        }
        if obj==Object::Resident {
            self.handle_carry(action);
            return;
        }
        if action==AskUp {
            self.resident.resting=false;
            return;
        }
        // Chain the same edge / aisle transitions for the wheel, Space and scripts.
        let first = match (obj,action) {
            (Object::Bed,Lie | LieAlone) if self.seat.is_none() => Some(Rest),
            (Object::Bed,Stand) if self.recline>0. => Some(Rest),
            (Object::Chair,Stand) if !self.pulled => Some(ScootOut),
            _ => None,
        };
        if let Some(first) = first {
            self.steps.push_front(step);
            self.act(obj,actions::Step::plain(first),gesture);
            return;
        }
        if let Object::Monitor(i) = obj {
            if !self.displays.powered() { return; }
            let source = vec3(if i==0 { -0.42 } else { 0.42 },1.0,-2.59);
            match action {
                Browse | Control if self.seat==Some(Object::Chair) && self.displays.ready(i) => {
                    self.sound("MonitorCursor",source);
                    self.enter_monitor(i,matches!(action,Control));
                }
                Mirror | Stop => {
                    self.sound("MonitorSwitch",source);
                    self.pointer = control::Mode::Look;
                    self.displays.toggle(i);
                }
                _ => {}
            }
            return;
        }
        if let Some(audio) = &self.audio {
            if let Some(cues) = &step.sounds {
                for (_,name) in cues { audio.prepare_name(name); }
            } else if action!=Wait { audio.prepare(obj); }
        }
        let duration = match action {
            Rest if self.seat==Some(Object::Bed) => {
                if self.resident.bed>0. { self.hips=vec3(PILLOW_HIPS.x,0.,-0.42); }
                1.32
            }
            Lie | LieAlone => {
                self.invite=action==Lie;
                1.72
            }
            TakeCup | SetCup => 1.21,
            TakeRemote | SetRemote => 1.06,
            PlaceGame | StoreGame => 1.92,
            ReadBook => 3.48,
            TakeKit | StowKit => 1.26,
            TakeStick => 2.60, Ignite => 2.46, Inhale => 2.52, Snuff => 1.34,
            PourTea | PourCoffee | CancelPour | SwitchMusic => return,
            Sit | Rest => {
                self.standing = vec3(self.eye.x,1.58,self.eye.z);
                self.on_bed = obj==Object::Bed;
                self.hips = if self.on_bed && self.resident.bed>0. { vec3(PILLOW_HIPS.x,0.,-0.42) }
                            else if self.on_bed { vec3(-1.693,0.,self.eye.z) }
                            else if let Object::Beanbag(i)=obj { Self::bag_hips(i) }
                            else { self.chair_hips() };
                if obj==Object::Chair && self.standing.x.abs()<0.58 {
                    self.standing.z = self.standing.z.max(-0.455);
                }
                1.15
            }
            Stand => 0.96,
            Drink => {
                self.drink.before_sip=self.drink.level;
                2.45
            }
            Move => 1.24,
            Pull | Push => 1.33,
            ScootIn | ScootOut => 1.08,
            Open | Close => match obj {
                Object::Curtain => 1.83, Object::Window(_) => 1.79, Object::Drawer(_) => 1.1, _ => 1.56,
            },
            On | Off => 0.56,
            Wait => 1.,
            Mirror | Stop | Browse | Control | Shoulder | Cradle | PutDown | PutToBed | AskUp => return,
        };
        let around_bed=self.foot_seat() && obj==Object::Bed &&
            (action==Stand || (action==Rest && self.seat.is_none()));
        let walk=if around_bed { 1.34+(self.standing.z+0.33)*0.43 } else { 0. };
        let speed = (duration+walk) / (step.seconds.unwrap_or(duration)+walk);
        let duration=duration+walk;
        let hand=self.action_hand(obj,action);
        // The near hand picks up the pack. Keep the cigarette in the free one.
        let hand=if action==TakeStick { hand.opposite() } else { hand };
        match action {
            TakeCup | Drink | Move => self.grasp_cup(hand),
            TakeStick => self.kit.hand=hand,
            TakeRemote => self.remote.hand=hand,
            _ => {}
        }
        self.motion = Some(Motion { action, object: obj, hand, time: 0., duration, speed, sounds: step.sounds,
            gesture, start: self.eye, angles: [self.yaw,self.pitch] });
    }

    fn tick(&mut self, dt: f32) {
        use Action::*;
        if self.motion.is_none() && self.stand_requested {
            self.stand_requested = false;
            self.steps.clear();
            if let Some(seat) = self.seat { self.act(seat, actions::Step::plain(Stand), self.settings.gesture); }
        }
        self.tick_kit(dt);
        let Some(m) = &mut self.motion else { return };
        let prev = m.time;
        m.time = (prev + dt*m.speed).min(m.duration);
        let (obj,action,t,end,from,[yaw,pitch]) = (m.object,m.action,m.time,m.duration,m.start,m.angles);
        let gesture = m.gesture;
        if m.sounds.is_some() {
            let speed = m.speed;
            self.play_cues(obj,prev/speed,if t>=end { f32::INFINITY } else { t/speed });
        }
        let crossed = |at| prev < at && t >= at;
        let progress = |start: f32, stop: f32| smooth(((t-start)/(stop-start)).clamp(0.,1.));
        let travel = progress(0.25,end-0.25);
        let at_end = t >= end;
        match action {
            TakeRemote | SetRemote => self.remote_step(obj,action,prev,t,end),
            Lie | LieAlone | Rest if self.seat==Some(Object::Bed) => {
                let down = action!=Rest;
                let f = smooth(t/end);
                self.recline = if down { f } else { 1.-f };
                self.eye = self.bed_eye();
                let look = if !down { self.seat_yaw() } else if self.invite { -1.32 } else { -0.21 };
                let gaze = if !down { gesture.bed_pitch_degrees.to_radians() } else if self.invite { 0.07 } else { 0.48 };
                self.yaw = yaw + (look-yaw).sin().atan2((look-yaw).cos())*f;
                self.pitch = pitch + (gaze-pitch)*f + 0.17*(std::f32::consts::PI*f).sin();
                if crossed(0.18) {
                    self.sound(if down { "BedLieDown" } else { "BedRollOver" }, self.eye-Vec3::Y*0.21);
                }
            }
            Sit | Rest | Stand => {
                let up = matches!(action,Stand);
                let chair = obj == Object::Chair;
                let foot=obj==Object::Bed && self.foot_seat();
                let seat_time=if up { 0.96 } else { 1.15 };
                let walk=if foot { end-seat_time } else { 0. };
                let walk_in=if up { 0. } else { walk };
                let walk_progress=if !foot { 0. } else if up { (end-t)/walk } else { t/walk };
                let path=if foot { self.bed_approach(walk_progress.clamp(0.,1.)) } else { self.standing };
                if foot && walk_progress<1. {
                    let elapsed=if up { (t-seat_time).max(0.) } else { t };
                    if (elapsed/0.43).floor()>((elapsed-(t-prev)).max(0.)/0.43).floor() {
                        self.sound("Footstep",vec3(path.x,0.,path.z));
                    }
                }
                let from=if foot && !up { path } else { from };
                let end=end-walk;
                let crossed=|at| crossed(at+walk_in);
                let t=(t-walk_in).clamp(0.,end);
                let progress=|a:f32,b:f32| smooth(((t-a)/(b-a)).clamp(0.,1.));
                if chair && !up && !self.pulled {
                    if crossed(0.07) { self.sound("OfficeChairPull", self.chair_pos()); }
                    self.chair = progress(0.07,0.62);
                    self.hips = self.chair_hips();
                    if at_end { self.pulled = true; }
                }
                let bag=matches!(obj,Object::Beanbag(_));
                let seat = if chair { self.hips+vec3(0.,1.22,-0.095) }
                    else if bag { self.hips+Quat::from_rotation_y(self.seat_yaw())*vec3(0.,1.025,0.041) }
                    else { self.bed_eye() };
                let goal = if up { path } else { seat };
                let u = t/end;
                let stride = if up { progress(0.29,end) } else { progress(0.,end*0.68) };
                self.eye = from.lerp(goal,stride);
                let drop = if up { progress(0.,end*0.61) } else { progress(end*0.39,end*0.9) };
                let raised = if up { from.y } else { from.y+(1.58-from.y)*progress(0.,0.26) };
                let settle = (1.-((u-0.87)*10.).abs()).max(0.);
                self.eye.y = raised + (goal.y-raised)*drop - 0.037*smooth(settle);
                let look = if up { yaw } else { self.seat_yaw() };
                let delta = look-yaw;
                self.yaw = yaw + delta.sin().atan2(delta.cos()) * progress(0.,end*0.85);
                let gaze = if up { -0.16 } else if bag { -0.29 } else if chair { gesture.chair_pitch_degrees.to_radians() }
                           else { gesture.bed_pitch_degrees.to_radians() };
                self.pitch = pitch + (gaze-pitch)*smooth(u) - 0.13*(std::f32::consts::PI*u).sin();
                self.sitting = if up { 1.-progress(0.,0.42) } else { progress(end*0.44,end*0.81) };
                if crossed(if up { 0.09 } else { end*0.62 }) {
                    if chair { self.sound(if up { "OfficeChairStandUp" } else { "OfficeChairSitDown" }, seat); }
                    else if bag { self.sound(if up { "BagRise" } else { "BagSit" },self.hips+Vec3::Y*0.32); }
                    else { self.sound(if up { "BedRise" } else { "BedSitDown" },self.hips+Vec3::Y*0.64); }
                }
                if at_end { self.seat = (!up).then_some(obj); }
            }
            Drink | Move | TakeCup | SetCup => {
                self.cup_step(obj,action,prev,t,end,travel);
            }
            TakeKit | StowKit | TakeStick | Ignite | Inhale | Snuff => {
                self.kit_step(obj,action,prev,t,end);
            }
            PlaceGame | StoreGame | ReadBook => {
                if crossed(0.23) || crossed(end-0.24) {
                    let p=match obj {
                        Object::Game(i) => self.game_pose(i).w_axis.truncate(),
                        Object::Book(i) => self.book_pose(i).w_axis.truncate(),
                        _ => TABLE,
                    };
                    self.sound(if t<0.5 { "GameBox" } else { "BookSetDownDeskSoft" },p);
                }
                if let Object::Game(i)=obj {
                    if at_end { self.game_box=(action==PlaceGame).then_some(i); }
                }
            }
            Pull | Push | ScootIn | ScootOut => {
                let out = matches!(action,Pull|ScootOut);
                let riding = matches!(action,ScootIn|ScootOut);
                let begin = if riding { 0.13 } else { 0.25 };
                let roll = progress(begin,end-begin);
                if crossed(begin) { self.sound(if out { "OfficeChairPull" } else { "OfficeChairPush" }, self.chair_pos()); }
                self.chair = if out { roll } else { 1.-roll };
                if riding {
                    self.hips = self.chair_hips();
                    let lean = (std::f32::consts::PI*t/end).sin();
                    self.eye = self.hips+vec3(0.,1.22-0.044*lean,-0.095-0.065*lean);
                    self.pitch = pitch-0.052*lean;
                }
                if at_end { self.pulled = out; }
            }
            Open | Close => {
                let open = matches!(action,Open);
                if let Object::Drawer(i) = obj {
                    if crossed(0.25) {
                        self.sound(if open { "DrawerOpen" } else { "DrawerClose" },self.drawer(i));
                    }
                    self.drawers[i] = DRAWER_TRAVEL * if open { travel } else { 1.-travel };
                    if open {
                        if self.seat.is_none() && (from.x+0.863).abs()<0.405 {
                            self.eye.z = from.z + (-1.46-from.z).max(0.)*progress(0.,0.66);
                        } else if self.seat.is_some() && (self.standing.x+0.863).abs()<0.405 {
                            self.standing.z = self.standing.z.max(-1.46);
                        }
                    }
                } else if let Object::Window(i)=obj {
                    self.handle_window(i,open,prev,t,end);
                } else if obj == Object::Curtain {
                    if crossed(0.25) { self.sound(if open { "CurtainOpen" } else { "CurtainClose" },WINDOW); }
                    self.curtain = if open { 1.-travel } else { travel };
                    if at_end { self.closed = !open; }
                } else {
                    if crossed(0.25) { self.sound(if open { "ClosetOpen" } else { "ClosetClose" },CLOSET); }
                    self.slide = if open { travel } else { 1.-travel };
                    if at_end { self.closet_open = open; }
                }
            }
            On | Off if obj==Object::Tower && crossed(0.27) => {
                self.displays.set_power(action==On);
                self.sound("PowerButton",POWER_BUTTON);
            }
            On | Off if crossed(0.27) => {
                let on = action == On;
                let source = if obj == Object::CeilingSwitch {
                    self.ceiling = on;
                    WALL_SWITCH
                } else {
                    self.lamp = on;
                    LAMP
                };
                self.sound("LightRemoteSwitchOn",source);
            }
            _ => {}
        }
        if at_end {
            self.motion = None;
            if !self.stand_requested { self.continue_action(obj, gesture); }
        }
    }

    fn capture(&mut self, ctx: &egui::Context, active: bool) {
        if active { ctx.set_cursor_icon(egui::CursorIcon::None); }
        if active == self.captured { return; }
        self.captured = active;
        let grab = if cfg!(target_os = "windows") ||
            (cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_none()) {
            egui::CursorGrab::Confined
        } else { egui::CursorGrab::Locked };
        ctx.send_viewport_cmd(Cmd::CursorGrab(if active { grab } else { egui::CursorGrab::None }));
        ctx.send_viewport_cmd(Cmd::CursorVisible(!active));

    }

    pub(super) fn leave(&mut self, ctx: &egui::Context) {
        self.exit_monitor(ctx);
        self.finish_carry();
        self.can_serve=false;
        self.speaker.leave();
        self.cancel_service();
        self.eye.y -= self.jump_height();
        self.airtime = 0.;
        self.jump_book=None;
        self.hand = None;
        self.task_lamp.dragging=false;
        self.task_lamp.reach=0.;
        self.capture(ctx, false);
        self.wheel = None;
        self.audio = None;
        self.last_touch_sound=None;
        self.displays.disconnect();
        self.stand_requested = false;
        self.menu_cursor = None;
    }

    pub(super) fn contact_sound(&mut self, reference:&listening::Reference, cue:&str) {
        self.last_touch_sound=Some(std::time::Instant::now());
        let audio=self.audio.get_or_insert_with(|| audio::Audio::for_contact(reference.clone()));
        audio.listener(Vec3::ZERO,Vec3::X);
        audio.play(cue,vec3(0.,0.,-0.65));
    }

    pub(super) fn desktop_touch_audio(&mut self, reference:&listening::Reference, target:Option<crate::Target>, distance:f32) {
        if let Some(part)=target {
            if let Some(cue)=self.foley.motion(part,distance*0.0014) { self.contact_sound(reference,cue); }
        }
        if target.is_none() && self.last_touch_sound.is_some_and(|t| t.elapsed()>Duration::from_secs(2)) {
            self.audio=None;
            self.last_touch_sound=None;
        }
    }

    pub(super) fn torn_sound(&self) {
        if let Some(h)=&self.hand { self.sound("NylonTear",h.point); }
    }

    pub(super) fn destroy(&self, gl: &eframe::glow::Context) { self.renderer.destroy(gl); }

    pub(super) fn notice(&mut self, message: String) { self.displays.notice(message); }

    pub(super) fn avatar_view(&self, rect: egui::Rect, turn: f32) -> super::scene::View {
        let mut v = super::scene::View::new(rect, 1., crate::Pose::Front);
        v.add_yaw(-self.yaw - 0.08);
        v.set_pitch(-self.pitch);
        v.body_rotation = self.avatar_rotation(turn);
        v
    }

    // A locked Wayland pointer may be nowhere near the reticle. Give egui the
    // same local pointer that is drawn over the menu, including button events.
    pub(super) fn menu_input(&mut self, input: &mut egui::RawInput, rect: egui::Rect) {
        use egui::Event;
        let Some(cursor) = &mut self.menu_cursor else { return };
        let raw = input.events.iter().any(|e| matches!(e,Event::MouseMoved(_)));
        let pixels = input.viewports.get(&input.viewport_id).and_then(|v| v.native_pixels_per_point)
            .unwrap_or(1.).max(0.1);
        for event in &mut input.events {
            match event {
                Event::MouseMoved(delta) => {
                    *cursor = rect.clamp(*cursor + *delta/pixels);
                }
                Event::PointerMoved(pos) => {
                    if let Some(last) = self.previous_pointer.replace(*pos) {
                        if !raw { *cursor = rect.clamp(*cursor + (*pos-last)); }
                    }
                    *pos = *cursor;
                }
                Event::PointerButton { pos,.. } => *pos = *cursor,
                _ => {}
            }
        }
        input.events.push(Event::PointerMoved(*cursor));
    }

    pub(super) fn paint_pointer(&self,ctx: &egui::Context) {
        let Some(p) = self.menu_cursor else { return };
        ctx.set_cursor_icon(egui::CursorIcon::None);
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip,egui::Id::new("room pointer")));
        painter.add(egui::Shape::convex_polygon(vec![p,p+egui::vec2(2.,19.),p+egui::vec2(14.,13.)],
            egui::Color32::WHITE,egui::Stroke::new(1.7f32,egui::Color32::BLACK)));
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, rect: egui::Rect, model: &Model,
        surface: Option<render::Surface<'_>>, turn: f32, blocked: bool, menu_open: bool,
        (bridge,bridge_wheel): (Option<egui::Pos2>,i32), dt: f32, reference: &listening::Reference, frame: &eframe::Frame,
        change: Option<&mut super::avatar_change::Change>, outputs: &[egui::Rect], window: Option<egui::Rect>)
        -> Option<egui::Pos2> {
        let ctx = ui.ctx();
        self.last_touch_sound=None;
        self.audio.get_or_insert_with(|| audio::Audio::start(reference.clone()));
        self.clock=(self.clock+dt)%6283.185;
        self.displays.tick_fans(dt);
        let focused = ctx.input(|i| i.focused);
        let panel=self.speaker.visible;
        let choosing=self.displays.choosing();
        if choosing {
            ctx.set_cursor_icon(egui::CursorIcon::Default);
            if focused && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE,Key::Escape)) {
                self.displays.cancel_choice();
            } else if !self.captured {
                self.displays.open_requested(frame);
            }
        }
        let blocked=blocked || panel || choosing;
        if !menu_open { self.menu_cursor = None; }
        let monitoring = self.pointer.panel().is_some();
        let native = self.pointer.native();
        #[cfg(feature = "room-dev")]
        {
            let force = focused && !native && !blocked
                && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F5));
            if force {
                if let Some(audio) = &mut self.audio { audio.refresh(reference); }
            }
            self.reload_room(frame, force);
        }
        let cancel = !blocked && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)
            || (!native && (bridge.is_some() || i.pointer.button_pressed(egui::PointerButton::Secondary))));
        let return_click = native && ctx.input(|i| i.pointer.primary_clicked()
            && i.pointer.interact_pos().is_some_and(|p| Self::return_button(rect).contains(p)));
        let menu = focused && !blocked && cancel && self.wheel.is_none() && !monitoring;
        if menu {
            let click = ctx.input(|i| i.pointer.interact_pos());
            let origin = if self.captured { rect.center() }
                else { rect.clamp(bridge.or(click).unwrap_or(rect.center())) };
            self.menu_cursor = Some(origin);
            self.previous_pointer = click;
        }
        let taking_seat = self.motion.as_ref().is_some_and(|m| matches!(m.action,Action::Sit|Action::Rest));
        let space = focused && !blocked && ctx.input(|i| pressed(i,Key::Space));
        let stand = space && (self.seat.is_some() || taking_seat);
        if stand { self.stand_requested = true; }
        if stand || cancel {
            self.steps.clear();
            if self.motion.as_ref().is_some_and(|m| m.action == Action::Wait) {
                self.motion = None;
            }
        }
        let exiting = monitoring && (blocked || stand || return_click || (cancel && self.wheel.is_none())
            || (!native && !focused) || (native && self.displays.escape()));
        if exiting {
            self.exit_monitor(ctx);
            if native && !blocked { ctx.send_viewport_cmd(Cmd::Focus); }
        } else if native {
            self.transfer_pointer(ctx,outputs,window);
        }
        if blocked || cancel || !focused || stand { self.wheel = None; }
        let active = focused && !blocked && !cancel && !native && !exiting && !stand && !self.holding()
            && self.wheel.is_none();
        let controls=active && self.captured && self.motion.is_none() && !self.lifting();
        if !controls || !ctx.input(|i| i.pointer.primary_down()) {
            self.task_lamp.dragging=false;
        }
        let inspect=controls && self.remote.held && ctx.input(|i| i.key_down(Key::R));
        self.remote.tick(dt,inspect);
        if controls {
            ctx.input(|i| {
                let axis = |a,b| i.key_down(a) as i32 as f32 - i.key_down(b) as i32 as f32;
                let mouse = i.pointer.motion().unwrap_or_else(|| i.pointer.delta());
                if matches!(self.pointer,control::Mode::Browse(..)) {
                    self.move_cursor(mouse);
                    if pressed(i,Key::E) { self.open_wheel(i.time); }
                    return;
                }
                if self.remote.held {
                    self.remote_input(i,bridge_wheel,rect,inspect);
                    if inspect { return; }
                }
                let sensitivity = self.settings.mouse_sensitivity;
                if i.pointer.primary_pressed() && self.target()==Some(Object::Lamp) {
                    self.task_lamp.hand=self.action_hand(Object::Lamp,Action::On);
                    self.task_lamp.dragging=true;
                }
                if self.task_lamp.dragging {
                    self.task_lamp.adjust(mouse*(sensitivity*2.35));
                    return;
                }
                let yaw = self.yaw + axis(Key::ArrowLeft,Key::ArrowRight)*dt*1.9 - mouse.x*sensitivity;
                if self.carry_fits(self.eye,yaw) { self.yaw=yaw; }
                self.pitch = (self.pitch + axis(Key::ArrowUp,Key::ArrowDown)*dt*1.9 - mouse.y*sensitivity).clamp(-1.42,1.42);
                if self.seat.is_some() {
                    let forward = if self.recline>0. { -0.56 } else { self.seat_yaw() };
                    let delta = self.yaw-forward;
                    self.yaw = forward+delta.sin().atan2(delta.cos()).clamp(-1.53,1.53);
                    if self.recline>0. { self.pitch = self.pitch.max(-0.48); }
                    if self.seat==Some(Object::Chair) && i.key_pressed(if self.pulled { Key::W } else { Key::S }) {
                        let action = if self.pulled { Action::ScootIn } else { Action::ScootOut };
                        if let Some(choice) = self.actions(Object::Chair).into_iter().find(|c| c.action==action) {
                            self.choose(Object::Chair,choice);
                        }
                        return;
                    }
                } else {
                    let speed = if self.carry.is_some() { 0.72*self.settings.walk_mps }
                        else if i.modifiers.shift { self.settings.sprint_mps } else { self.settings.walk_mps };
                    let dir = vec3(axis(Key::D,Key::A),0.,axis(Key::S,Key::W)).normalize_or_zero();
                    let before=self.eye;
                    let step = Quat::from_rotation_y(self.yaw) * dir * speed * dt;
                    for d in [Vec3::X * step.x, Vec3::Z * step.z] {
                        if self.walkable(self.eye + d) { self.eye += d; }
                    }
                    // Integrate actual travel so a blocked player stays quiet.
                    let stride = if self.carry.is_some() { 0.475 } else if i.modifiers.shift { 0.769 } else { 0.606 };
                    if self.airtime==0. { self.footfall+=self.eye.distance(before)/stride; }
                    if self.footfall>=1. {
                        self.footfall-=1.;
                        self.step_side = -self.step_side;
                        let source = vec3(self.eye.x,0.02,self.eye.z)
                            +Quat::from_rotation_y(self.yaw)*(Vec3::X*self.step_side*0.105+dir*0.17);
                        self.sound(if walk::rug(source)>0.5 { "RugStep" } else { "Footstep" },source);
                    }
                    let height = if i.modifiers.ctrl && self.carry.is_none() { 1.06 } else { 1.58 };
                    self.eye.y += (height + self.jump_height() - self.eye.y) * (dt * 10.).min(1.);
                    if space && self.airtime==0. && self.carry.is_none() {
                        self.jump_book=match self.aim(true).0 { Some(Object::Book(i))=>Some(i), _=>None };
                        self.airtime = f32::EPSILON;
                        self.sound("Jump",vec3(self.eye.x,0.02,self.eye.z));
                    }
                }
                if pressed(i,Key::E) { self.open_wheel(i.time); }
            });
        }
        self.task_lamp.reach=(self.task_lamp.reach+if self.task_lamp.dragging { dt*6. } else { -dt*8. }).clamp(0.,1.);
        if self.airtime>0. {
            let previous = self.jump_height();
            self.airtime += dt;
            let next = self.jump_height();
            self.eye.y += next-previous;
            if next<=0. {
                self.airtime=0.;
                self.jump_book=None;
                self.footfall=0.25;
                let floor=vec3(self.eye.x,0.02,self.eye.z);
                self.sound(if walk::rug(floor)>0.5 { "RugLand" } else { "Land" },floor);
            }
        }
        self.capture(ctx, focused && !self.speaker.visible && (!blocked || menu_open) && !self.displays.choosing() && !self.pointer.native());
        // Continue a sound-linked gesture even if a menu opens during it.
        if self.motion.is_some() || self.kit.in_hand() || (!blocked && focused) { self.tick(dt); }
        self.slosh(dt);
        let right=self.rotation()*Vec3::X;
        let pouring=self.drink.service.filter(|s| (0.81..2.53).contains(&s.pour)).map(|_| self.cup());
        if let Some(a)=&mut self.audio {
            a.listener(self.eye,right);
            a.ambience(self.settings.hour.unwrap_or_else(render::hour),self.sash.abs(),self.curtain,pouring);
            self.speaker.update(&a.music);
        }
        let view = Mat4::from_rotation_translation(self.rotation(), self.eye).inverse();
        let aspect = rect.aspect_ratio().max(0.1);
        let fov = if self.pointer.panel().is_some() {
            2.*((0.89/aspect).max(0.34)/(self.eye.z+2.596)).atan()
        } else { self.settings.fov_degrees.to_radians() };
        let projection = Mat4::perspective_rh_gl(fov, aspect, 0.035, 96.);
        let matrix = projection * view;
        self.displays.update(ctx,rect,matrix,focused || self.pointer.native());
        if self.pointer.panel().is_some_and(|i| !self.displays.ready(i)) {
            self.exit_monitor(ctx);
            self.wheel = None;
        }
        let transform = self.avatar_transform(model,turn);
        if let Some(hand) = &mut self.hand {
            if hand.follow(model,transform,dt) {
                if let (Some(a),Some(cue))=(&self.audio,self.foley.begin(hand.target())) {
                    a.play(cue,hand.point);
                }
            }
        }
        if self.hand.as_ref().is_some_and(|h| !h.held && h.amount<=0.) { self.hand=None; }
        let agent = matrix*(self.resident.centre()+Vec3::Y*0.88).extend(1.);
        let visible = self.carry.is_some() || (agent.w > -0.75 && agent.x.abs()<agent.w+1.85 && agent.y.abs()<agent.w+2.55);
        ui.painter().rect_filled(rect,0.,egui::Color32::from_rgb(112,160,197));
        self.renderer.paint(ui.painter(),rect,self,matrix,model,transform,visible,surface);
        if visible { render::censor(ui.painter(),rect,model,matrix*transform); }
        if self.sitting>0. || self.motion.is_some() || self.hand.is_some() || self.carry.is_some()
            || self.task_lamp.reach>0. || self.busy_hand() {
            self.renderer.paint_player(ui.painter(),rect);
        }
        if let Some(change) = change {
            change.paint_room(ui.painter(), rect, model, matrix, transform, self.resident.centre());
        }
        if self.speaker.visible {
            if let Some(a)=&self.audio { self.speaker.panel(ui,rect,&a.music, panel); }
        } else if self.pointer.panel().is_some() && self.wheel.is_none() {
            self.monitor_hud(ui,rect,matrix);
        } else { self.hud(ui, rect, active); }
        ctx.request_repaint_after(Duration::from_millis(if focused { 16 } else if self.pointer.native() { 32 } else { 150 }));
        if menu { self.menu_cursor } else { None }
    }
}

fn smooth(t: f32) -> f32 { t*t*(3.-2.*t) }

fn pressed(input: &egui::InputState, code: Key) -> bool {
    input.events.iter().any(|e| matches!(e,egui::Event::Key {
        key, pressed: true, repeat: false, ..
    } if *key==code))
}
