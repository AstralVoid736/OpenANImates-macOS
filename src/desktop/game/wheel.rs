//! Native egui action wheel. Keyboard focus follows SL UI Matte Actions Menu;
//! the single sliding selection follows Matte Dock Navigation's easing.
use super::{Action, Object, Room, actions::Choice, russian};
use super::super::{icons::Icon, theme};
use eframe::egui::{self, Align2, Color32 as Color, FontId, Key, Pos2, Rect, Stroke, Vec2, vec2};
use std::f32::consts::{PI, TAU};

const WHITE: Color = Color::from_rgb(248,248,245);
const DIM: Color = Color::from_rgb(186,190,196);
const INK: Color = Color::from_rgb(22,24,28);

impl Object {
    fn title(self) -> &'static str {
        let (ru,en) = match self {
            Self::Chair => ("Кресло","Chair"), Self::Bed => ("Кровать","Bed"),
            Self::Curtain => ("Шторы","Curtains"), Self::Lamp => ("Настольная лампа","Desk lamp"),
            Self::CeilingSwitch => ("Верхний свет","Ceiling light"),
            Self::Tower => ("Системный блок","Computer"),
            Self::BedCabinet => ("Тумба у кровати","Bedside cabinet"),
            Self::Remote => ("Подсветка RGB","RGB lighting"),
            Self::Mug => ("Кружка","Mug"), Self::Closet => ("Шкаф","Wardrobe"),
            Self::Monitor(0) => ("Монитор 1","Display 1"), Self::Monitor(_) => ("Монитор 2","Display 2"),
            Self::Drawer(2) => ("Верхний ящик","Top drawer"),
            Self::Drawer(1) => ("Средний ящик","Middle drawer"),
            Self::Drawer(_) => ("Нижний ящик","Bottom drawer"),
            Self::Resident => ("Персонаж","Companion"),
            Self::Beanbag(_) => ("Кресло-мешок","Beanbag"),
            Self::Desk => ("Рабочий стол","Desk"), Self::CoffeeTable => ("Столик","Coffee table"),
            Self::Window(_) => ("Окно","Window"), Self::Speaker => ("Колонка","Speaker"),
            Self::Game(0) => ("Карты","Cards"), Self::Game(1) => ("Цветные карты","Colour cards"),
            Self::Game(_) => ("Шахматы","Chess"), Self::Book(_) => ("Книга","Book"),
            Self::Kit(0) => ("Пепельница","Ashtray"), Self::Kit(1) => ("Зажигалка","Lighter"),
            Self::Kit(_) => ("Пачка","Pack"), Self::Cigarette => ("Сигарета","Cigarette"),
            Self::Solid => ("",""),
        };
        if russian() { ru } else { en }
    }
}

impl Action {
    fn glyph(self, obj: Object) -> (Icon,u8) {
        use Action::*;
        match self {
            Sit => (Icon::Armchair,0), Rest => (Icon::Armchair,0), Lie => (Icon::Heart,0), Stand => (Icon::GetUp,0),
            LieAlone | PutToBed => (Icon::Bed,0), AskUp => (Icon::User,0),
            Pull | ScootOut => (Icon::GetUp,2), Push | ScootIn => (Icon::GetUp,0),
            Open | Close => (match obj {
                Object::Drawer(_) => Icon::Drawer, Object::Curtain => Icon::Curtain,
                Object::Window(_) => Icon::Window,
                _ => Icon::Wardrobe,
            },0),
            TakeCup | SetCup => (Icon::Mug,0), PourTea => (Icon::Drop,0), PourCoffee => (Icon::Mug,0),
            CancelPour => (Icon::Close,0), SwitchMusic => (Icon::Music,0),
            PlaceGame | StoreGame | ReadBook => (Icon::Book,0),
            TakeKit | TakeStick => (Icon::GetUp,0), StowKit => (Icon::Drawer,0),
            TakeRemote | SetRemote => (Icon::Palette,0),
            Ignite => (Icon::Sun,0), Inhale => (Icon::User,0), Snuff => (Icon::Power,0),
            Move => (Icon::Slide,0), Drink => (Icon::Mug,0), Wait => (Icon::Music,0),
            On => (Icon::Sun,0), Off => (Icon::Moon,0),
            Cradle => (Icon::Heart,0), Shoulder => (Icon::User,0), PutDown => (Icon::GetUp,2),
            Mirror => (Icon::Display,0), Stop => (Icon::Power,0),
            Browse => (Icon::Cursor,0), Control => (Icon::Mouse,0),
        }
    }
}

fn direction(angle: f32) -> Vec2 { vec2(angle.sin(),-angle.cos()) }

fn sector(p: &egui::Painter, origin: Pos2, angle: f32, span: f32,
          radius: [f32;2], colors:[Color;2]) {
    let mut mesh = egui::Mesh::default();
    let steps = (span*28.).ceil() as u32;
    for i in 0..=steps {
        let d = direction(angle+span*(i as f32/steps as f32-0.5));
        for j in 0..2 { mesh.colored_vertex(origin+d*radius[j],colors[j]); }
        if i>0 {
            let k = 2*i;
            mesh.add_triangle(k-2,k-1,k);
            mesh.add_triangle(k,k-1,k+1);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

fn keycap(p: &egui::Painter, center: Pos2, text: &str, size: f32, ink: Color, fill: Color) {
    let label = p.layout_no_wrap(text.into(),FontId::proportional(size),ink);
    let bounds = Rect::from_center_size(center,vec2((label.size().x+size*0.85).max(size*1.6),size*1.6));
    p.rect_filled(bounds,4.,fill);
    p.rect_stroke(bounds,4.,Stroke::new(1_f32,Color::from_white_alpha(55)),egui::StrokeKind::Inside);
    p.galley(center-label.size()*0.5,label,ink);
}

fn angle(count: usize, i: usize) -> f32 {
    match count {
        1 => 0.,
        2 => (i as f32-0.5)*2.46,
        // Keep one sector free below the ring for cancel, regardless of the script count.
        _ => (i as f32-(count-1) as f32*0.5)*TAU/(count+1) as f32,
    }
}

#[derive(Default)]
pub(super) struct Selection {
    opened: f64,
    cursor: Vec2,
    index: Option<usize>,
    from: f32,
    changed: f64,
    slide_seconds: f64,
}

impl Selection {
    fn indicator(&self, count: usize, now: f64, motion: bool) -> f32 {
        let Some(i) = self.index else { return self.from };
        let target = angle(count,i.min(count-1));
        if !motion || self.slide_seconds == 0. { return target; }
        let t = theme::ease(((now-self.changed)/self.slide_seconds) as f32);
        self.from + (target-self.from)*t
    }

    fn select(&mut self, next: Option<usize>, count: usize, now: f64) {
        if next==self.index { return; }
        self.from = if self.index.is_none() {
            next.map(|i| angle(count,i)).unwrap_or(0.)
        } else { self.indicator(count,now,true) };
        self.changed = now;
        self.index = next;
    }

    fn input(&mut self, input: &egui::InputState, actions: &[Choice], radius: f32) -> Option<Option<Choice>> {
        let now = input.time;
        let elapsed = now-self.opened;
        if elapsed<=0.001 { return None; }
        let count = actions.len();
        let delta = input.pointer.motion().unwrap_or_else(|| input.pointer.delta());
        if delta.length_sq()>0.01 {
            self.cursor += delta;
            if self.cursor.length()>radius { self.cursor = self.cursor.normalized()*radius; }
            let distance = self.cursor.length()/radius;
            if distance>0.18 {
                let a = self.cursor.x.atan2(-self.cursor.y);
                let mut next = (0..count).min_by(|&i,&j|
                    (a-angle(count,i)).abs().total_cmp(&(a-angle(count,j)).abs()));
                if let (Some(old),Some(new)) = (self.index,next) {
                    if (a-angle(count,old)).abs()<(a-angle(count,new)).abs()+0.10 {
                        next = Some(old);
                    }
                }
                let limit = if count==1 { 1.72 } else if count<=3 { 2.45 } else { PI-PI/(count+1) as f32 };
                self.select(next.filter(|_| a.abs()<limit),count,now);
            } else if distance<0.11 && count>1 {
                self.select(None,count,now);
            }
        }
        let pressed = |k| input.key_pressed(k);
        let digit = [Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9]
            .iter().take(count).position(|k| pressed(*k));
        let next = if digit.is_some() { digit }
            else if pressed(Key::Home) { Some(0) }
            else if pressed(Key::End) { Some(count-1) }
            else if pressed(Key::ArrowLeft) || pressed(Key::ArrowUp) {
                Some((self.index.unwrap_or(0)+count-1)%count)
            } else if pressed(Key::ArrowRight) || pressed(Key::ArrowDown) {
                Some((self.index.map_or(0,|i| i+1))%count)
            } else if input.raw_scroll_delta.y.abs()>0.1 {
                let step = if input.raw_scroll_delta.y<0. { 1 } else { count-1 };
                Some((self.index.unwrap_or(0)+step)%count)
            } else { None };
        if let Some(i) = next {
            self.select(Some(i),count,now);
            self.cursor = direction(angle(count,i))*radius*0.64;
        }
        let selected = self.index.and_then(|i| actions.get(i)).copied();
        let click = input.pointer.primary_clicked() || pressed(Key::Enter);
        let release = elapsed>=0.21 && input.key_released(Key::E);
        let toggle = super::pressed(input,Key::E);
        // Only a deliberate click or Enter can hand the pointer over to the OS.
        if click { return Some(selected); }
        if selected.is_some_and(|c| c.action == Action::Control) { return None; }
        (digit.is_some() || release || toggle).then_some(selected)
    }
}

impl Room {
    pub(super) fn open_wheel(&mut self, now: f64) {
        let Some(obj) = self.target() else { return };
        let actions = self.actions(obj);
        let count = actions.len();
        if count == 0 { return; }
        if count==1 && (matches!(obj,Object::Beanbag(_)|Object::Speaker|Object::Window(_)|
            Object::Game(_)|Object::Book(_)|Object::Desk|Object::CoffeeTable|
            Object::Kit(_)|Object::Cigarette|Object::BedCabinet|Object::Remote)) {
            self.choose(obj,actions[0]);
            return;
        }
        if matches!(obj,Object::CeilingSwitch|Object::Lamp|Object::Tower) {
            if let Some(toggle) = actions.into_iter().find(|c| matches!(c.action,Action::On|Action::Off)) {
                self.choose(obj,toggle);
            }
            return;
        }
        if obj==Object::Resident {
            if self.carry.is_some() {
                self.choose(obj,actions[0]);
                return;
            }
            self.resident.wait_for_touch();
        }
        self.sound("WheelOpen",self.eye);
        self.wheel = Some(obj);
        self.selection = Selection { opened: now, changed: now, index: (count==1).then_some(0),
                                     ..Default::default() };
    }

    fn object_title(&self,obj:Object)->String {
        match obj {
            Object::Mug=>self.mug_title(),
            Object::Cigarette=>self.kit.title(russian()),
            Object::Kit(0) if self.kit.stubs>0 => format!("{} · {} {}",obj.title(),
                if russian() { "Окурков" } else { "Butts" },self.kit.stubs),
            _=>obj.title().into(),
        }
    }

    fn prompt(&self, p: &egui::Painter, rect: Rect) {
        let center = rect.center();
        if self.task_lamp.dragging {
            let at=rect.center_bottom()-vec2(0.,39.);
            p.rect_filled(Rect::from_center_size(at,vec2(298.,32.)),8.,Color::from_black_alpha(169));
            p.text(at,Align2::CENTER_CENTER,if russian() { "Мышь   Поворот и наклон лампы" }
                else { "Mouse   Swivel and tilt lamp" },FontId::proportional(14.),WHITE);
            return;
        }
        if self.carry.is_some() {
            if !self.lifting() {
                let at=rect.center_bottom()-vec2(0.,39.);
                let action=if self.aiming_at_bed() { Action::PutToBed } else { Action::PutDown };
                p.rect_filled(Rect::from_center_size(at,vec2(220.,32.)),8.,Color::from_black_alpha(169));
                p.text(at,Align2::CENTER_CENTER,format!("E    {}",action.label()),
                       FontId::proportional(14.),WHITE);
            }
            return;
        }
        if self.remote.held {
            self.remote.hud(p,rect,self.seat.is_some());
            if self.remote.inspecting() { return; }
        }
        let target = self.target().filter(|o| Some(*o)!=self.seat);
        p.circle_filled(center,2.,WHITE);
        p.circle_stroke(center,2.4,Stroke::new(1_f32,Color::from_black_alpha(148)));
        let aim=self.aim(true).0;
        if matches!(aim,Some(Object::Book(_))) && self.airtime==0. && self.seat.is_none() && !self.busy_hand() {
            let at=center+vec2(0.,38.);
            p.rect_filled(Rect::from_center_size(at,vec2(228.,30.)),7.,Color::from_black_alpha(177));
            p.text(at,Align2::CENTER_CENTER,if russian() {"Прыжок + E    Рассмотреть"} else {"Jump + E    Examine"},
                FontId::proportional(14.),WHITE);
            return;
        }
        if self.airtime>0. && target.is_none() { return; }
        if aim==Some(Object::Resident) && target!=Some(Object::Bed) && !self.busy_hand() && self.drink.service.is_none() {
            let (ru,en) = if target==Some(Object::Resident) {
                ("ЛКМ    Коснуться       E    Поднять","LMB    Touch       E    Lift")
            } else { ("ЛКМ    Коснуться","LMB    Touch") };
            let text = if russian() { ru } else { en };
            let at = center+vec2(0.,38.);
            p.circle_stroke(center,6.,Stroke::new(1.25_f32,WHITE));
            p.rect_filled(Rect::from_center_size(at,vec2(if target==Some(Object::Resident) { 258. } else { 162. },30.)),7.,Color::from_black_alpha(177));
            p.text(at,Align2::CENTER_CENTER,text,FontId::proportional(14.),WHITE);
        } else if let Some(obj) = target {
            p.circle_stroke(center,6.,Stroke::new(1.25_f32,WHITE));
            let actions=self.actions(obj);
            let name=self.object_title(obj);
            let title = if actions.len()==1 && obj!=Object::Mug {
                format!("{} · {}",name,actions[0].label(self))
            } else { name };
            let title=if matches!(obj,Object::Monitor(_)) && !self.displays.powered() {
                if russian() { "Включи ПК под столом у ящиков" } else { "Turn on the PC under the desk by the drawers" }.into()
            } else if obj==Object::Lamp {
                format!("{}     {}",title,if russian() { "ЛКМ + мышь   Повернуть" } else { "LMB + drag   Adjust" })
            } else if actions.is_empty() {
                if russian() { "Подойди к столу" } else { "Move closer to the desk" }.into()
            } else { title };
            let label = p.layout_no_wrap(title,FontId::proportional(15.),WHITE);
            let at = center+vec2(0.,38.);
            let plate = Rect::from_center_size(at,vec2(label.size().x+48.,32.));
            p.rect_filled(plate,7.,Color::from_black_alpha(177));
            if !actions.is_empty() { keycap(p,plate.left_center()+vec2(16.,0.),"E",13.,INK,WHITE); }
            p.galley(plate.left_center()+vec2(33.,-label.size().y*0.5),label,WHITE);
        }
        if self.seat.is_some() {
            let at = rect.center_bottom()-vec2(0.,35.);
            let (ru,en) = match (self.seat,self.pulled) {
                (Some(Object::Chair),true) => ("W   К столу       Пробел   Встать","W   Roll in       Space   Stand up"),
                (Some(Object::Chair),false) => ("S   Отодвинуться       Пробел   Встать","S   Roll back       Space   Stand up"),
                (Some(Object::Bed),_) if target.is_none() && !self.busy_hand() => ("E   Кровать       Пробел   Встать","E   Bed       Space   Stand up"),
                _ => ("Пробел   Встать","Space   Stand up"),
            };
            let label = p.layout_no_wrap(if russian() { ru } else { en }.into(),FontId::proportional(14.),WHITE);
            p.rect_filled(Rect::from_center_size(at,vec2(label.size().x+32.,30.)),6.,Color::from_black_alpha(158));
            p.galley(at-label.size()*0.5,label,WHITE);
        }
    }

    pub(super) fn hud(&mut self, ui: &egui::Ui, rect: Rect, active: bool) {
        let p = ui.painter();
        let Some(obj) = self.wheel else {
            if active && self.motion.is_none() { self.prompt(p,rect); }
            return;
        };
        let actions = self.actions(obj);
        let count = actions.len();
        if count == 0 { self.wheel = None; return; }
        let now = ui.input(|i| i.time);
        let motion = ui.style().animation_time>0.;
        let style = &self.settings.wheel;
        self.selection.slide_seconds = f64::from(style.slide_ms)/1000.;
        let [r,g,b] = style.accent;
        let accent = Color::from_rgb(r,g,b);
        let open = if motion && style.open_ms>0 {
            theme::ease((now-self.selection.opened) as f32*1000./f32::from(style.open_ms))
        } else { 1. };
        let fit = (rect.height()/440.).min(rect.width()/540.);
        let scale = ((rect.height()/520.).min(rect.width()/660.).clamp(0.52,1.18)*style.scale)
            .min(fit).max(0.1)*(0.94+0.06*open);
        let c = rect.center();
        let inner = 92.*scale;
        let outer = 154.*scale;
        let event = ui.input(|input| self.selection.input(input,&actions,outer));
        if let Some(result) = event {
            self.wheel = None;
            if let Some(action) = result {
                self.sound("WheelChoose",self.eye);
                self.choose(obj,action);
            }
            return;
        }
        let selected = self.selection.index.filter(|&i| i<count);
        let hover = selected.map(|i| actions[i]);
        let span = match count { 1 => 1.98, 2 => 2.37, _ => 0.96*TAU/(count+1) as f32 };
        let faded = |color: Color| color.gamma_multiply(open);
        p.rect_filled(rect,0.,faded(Color::from_black_alpha(65)));
        sector(p,c,0.,TAU,[0.,outer*1.72],[faded(Color::from_black_alpha(115)),Color::TRANSPARENT]);
        sector(p,c,0.,TAU,[inner-1.,outer+1.],
               [faded(Color::from_black_alpha(85)),faded(Color::from_black_alpha(36))]);
        p.circle_filled(c,inner-4.*scale,faded(Color::from_rgba_unmultiplied(14,16,19,155)));
        p.circle_stroke(c,inner-4.*scale,Stroke::new(1_f32,faded(Color::from_white_alpha(49))));
        p.circle_stroke(c,outer+6.*scale,Stroke::new(1_f32,faded(Color::from_white_alpha(101))));
        for i in 0..48 {
            let d = direction(TAU*i as f32/48.);
            let long = i%6==0;
            let tick = if long { 7. } else { 3. };
            let ink = if long { Color::from_white_alpha(150) } else { Color::from_white_alpha(66) };
            p.line_segment([c+d*(outer+6.*scale),c+d*(outer+(6.+tick)*scale)],Stroke::new(1_f32,faded(ink)));
        }
        for (i,&action) in actions.iter().enumerate() {
            let hot = selected==Some(i);
            let a = angle(count,i);
            let d = direction(a);
            let fill = if hot { [Color::from_rgba_unmultiplied(64,65,66,235),Color::from_rgba_unmultiplied(101,96,87,244)] }
                else { [Color::from_rgba_unmultiplied(22,25,29,206),Color::from_rgba_unmultiplied(36,39,44,221)] };
            sector(p,c,a,span,[inner,outer],fill.map(faded));
            sector(p,c,a,span,[outer-1.,outer],[faded(Color::from_white_alpha(72));2]);
            let ink = faded(if hot { WHITE } else { DIM });
            let pos = c+d*((outer+inner)*0.5);
            let (icon,turn) = action.icon(self).map(|i| (i,0)).unwrap_or_else(|| action.action.glyph(obj));
            icon.paint(p,Rect::from_center_size(pos,Vec2::splat(scale*if hot { 36. } else { 32. })),ink,turn);
            let top = a.abs()<0.1;
            let at = c+d*(outer+33.*scale);
            let align = if top { Align2::CENTER_CENTER } else if a<0. { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER };
            let text = action.label(self);
            let mut font = FontId::proportional(16.*scale);
            let width = p.layout_no_wrap(text.into(),font.clone(),WHITE).size().x;
            let available = if top { rect.width()*0.5 } else { rect.width()*0.5-(at.x-c.x).abs()-6. };
            font.size *= (available/width.max(1.)).clamp(0.45,1.);
            for offset in [vec2(0.,2.),vec2(0.,-1.),vec2(-1.,0.),vec2(1.,0.)] {
                p.text(at+offset,align,text,font.clone(),faded(Color::from_black_alpha(135)));
            }
            p.text(at,align,text,font,if hot { faded(WHITE) } else { faded(Color::from_gray(223)) });
            keycap(p,c+d*(inner+1.*scale),&(i+1).to_string(),11.*scale,if hot { faded(INK) } else { faded(DIM) },
                   if hot { faded(WHITE) } else { faded(INK) });
        }
        if selected.is_some() {
            let a = self.selection.indicator(count,now,motion);
            let d = direction(a);
            let half = d.rot90()*6.*scale;
            let tip = c+d*(outer+4.*scale);
            sector(p,c,a,span-0.045,[outer-2.*scale,outer+2.*scale],[faded(accent);2]);
            p.add(egui::Shape::convex_polygon(vec![tip+half,tip-half,tip-d*9.*scale],faded(accent),Stroke::NONE));
        }
        let center = |y: f32, text: &str, size: f32, ink: Color| {
            let mut font = FontId::proportional(size*scale);
            let width = p.layout_no_wrap(text.into(),font.clone(),ink).size().x;
            font.size *= (inner*1.75/width.max(1.)).min(1.);
            p.text(c+vec2(0.,y*scale),Align2::CENTER_CENTER,text,font,faded(ink));
        };
        let title=self.object_title(obj);
        if let Some(action) = hover {
            center(-23.,&title,14.,DIM);
            center(3.,action.label(self),23.,WHITE);
            let confirm = if russian() { "ЛКМ  /  Enter" } else { "Click  /  Enter" };
            center(34.,confirm,12.5,DIM);
        } else {
            center(-7.,&title,22.,WHITE);
            center(18.,if russian() { "Выбери действие" } else { "Choose action" },13.,DIM);
        }
        let at = c+vec2(0.,123.*scale);
        keycap(p,at-vec2(30.*scale,0.),"Esc",12.*scale,faded(WHITE),faded(INK));
        p.text(at-vec2(4.*scale,0.),Align2::LEFT_CENTER,if russian() { "Назад" } else { "Back" },
            FontId::proportional(14.*scale),faded(WHITE));
        if self.selection.cursor.length()>outer*0.1 {
            let d = self.selection.cursor.normalized();
            p.circle_filled(c+d*(inner-17.*scale),2.6*scale,faded(WHITE));
        }
    }
}
