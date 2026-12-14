//! The local cursor stays in the room. Only Control PC transfers the physical pointer.
use super::{Room, Object, Mat4, Vec3, vec3, russian, openani_os::Display};
use eframe::egui::{self, pos2, vec2, Color32, Key, Pos2, Rect, ViewportCommand as Cmd};

#[derive(Default,Copy,Clone)]
pub(super) enum Mode {
    #[default]
    Look,
    Phone,
    System(usize,Pos2),
    Browse(usize,Pos2),
    Releasing(usize,Pos2),
    Desktop(usize),
}

impl Mode {
    pub fn looking(self) -> bool { matches!(self,Self::Look) }
    pub fn native(self) -> bool { matches!(self,Self::Releasing(..)|Self::Desktop(_)) }
    pub fn app(self) -> Option<Display> {
        match self {
            Self::System(i,_)=>Some(Display::Monitor(i)),
            Self::Phone=>Some(Display::Phone),
            _=>None,
        }
    }
    pub fn phone(self) -> bool {matches!(self,Self::Phone)}
    pub fn panel(self) -> Option<usize> {
        match self {
            Self::Look | Self::Phone => None,
            Self::System(i,_) | Self::Browse(i,_) | Self::Releasing(i,_) | Self::Desktop(i) => Some(i),
        }
    }
}

pub(super) fn center_x(i: usize) -> f32 { if i==0 { -0.42 } else { 0.42 } }

impl Room {
    pub(in crate::ui) fn system_cursor(&self)->bool { self.pointer.app().is_some() }

    pub(super) fn enter_monitor(&mut self, i: usize, control: bool) {
        let uv = if let Mode::Browse(current,uv) = self.pointer {
            if current==i { uv } else { pos2(0.5,0.5) }
        } else {
            let ray = self.rotation()*-Vec3::Z;
            let hit = self.eye+ray*((-2.596-self.eye.z)/ray.z.min(-0.001));
            pos2((hit.x-center_x(i))/0.784+0.5,(1.45-hit.y)/0.441)
        };
        let uv = self.displays.content(i).clamp(uv);
        self.yaw = 0.;
        self.pitch = 0.;
        self.pointer = if control && self.displays.desktop(i) { Mode::Releasing(i,uv) }
            else { Mode::Browse(i,uv) };
    }

    pub(super) fn move_cursor(&mut self, delta: egui::Vec2) {
        let Mode::Browse(mut i,mut uv) = self.pointer else { return };
        uv += delta / vec2(1280.,720.);
        let content = self.displays.content(i);
        if self.displays.ready(1-i) {
            if i==0 && uv.x>content.right() {
                uv.x = self.displays.content(1).left()+uv.x-content.right();
                i = 1;
            } else if i==1 && uv.x<content.left() {
                uv.x = self.displays.content(0).right()+uv.x-content.left();
                i = 0;
            }
        }
        self.pointer = Mode::Browse(i,self.displays.content(i).clamp(uv));
    }

    pub(super) fn exit_monitor(&mut self, ctx: &egui::Context) {
        if let Some(i)=self.pointer.app() {self.displays.os.leave_display(i);}
        if let Some(i)=self.pointer.panel() {
            self.sound("MonitorCursor",vec3(center_x(i),1.0,-2.59));
        }
        if self.pointer.native() {
            ctx.send_viewport_cmd(Cmd::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(Cmd::MousePassthrough(false));
        }
        self.pointer = Mode::Look;
    }

    // Wait for the window's cursor grab and the selection click to be released
    // before moving the OS cursor. No input event is forwarded by the game.
    pub(super) fn transfer_pointer(&mut self, ctx: &egui::Context, outputs: &[Rect], window: Option<Rect>) {
        let Mode::Releasing(i,uv) = self.pointer else { return };
        if self.captured || ctx.input(|s| s.pointer.any_down() || s.key_down(Key::Enter) || s.key_down(Key::E)) {
            return;
        }
        if !self.displays.ready(i) || self.seat!=Some(Object::Chair) || !ctx.input(|s| s.focused) {
            self.exit_monitor(ctx);
            return;
        }
        let placed = self.displays.handoff(i,uv,outputs,window);
        if !placed {
            #[cfg(target_os="linux")]
            self.notice(if russian() { "Мышь свободна. Переведи её на выбранный дисплей." }
                else { "Mouse released. Move it onto the shared display." }.into());
            #[cfg(not(target_os="linux"))]
            {
                self.notice(if russian() { "Не удалось передать управление дисплею" }
                    else { "Could not transfer display control" }.into());
                self.exit_monitor(ctx);
                return;
            }
        }
        ctx.send_viewport_cmd(Cmd::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        self.pointer = Mode::Desktop(i);
    }

    pub(in crate::ui) fn needs_layout(&self) -> bool { matches!(self.pointer,Mode::Releasing(..)) }

    // On Linux the game is excluded by selecting another output. The other
    // platforms exclude this window from capture and can show its own output.
    pub(in crate::ui) fn passthrough(&self) -> bool {
        #[cfg(any(target_os="windows",target_os="macos"))]
        { matches!(self.pointer,Mode::Desktop(i) if self.displays.native_pointer(i).is_some()) }
        #[cfg(target_os="linux")]
        { false }
    }

    pub(in crate::ui) fn return_button(rect: Rect) -> Rect {
        Rect::from_center_size(rect.center_top()+vec2(0.,27.),vec2(292.,34.))
    }

    pub(super) fn monitor_hud(&self, ui: &egui::Ui, rect: Rect, matrix: Mat4) {
        let p = ui.painter();
        let pointer = match self.pointer {
            Mode::System(i,uv) | Mode::Browse(i,uv) => Some((i,uv)),
            #[cfg(any(target_os="windows",target_os="macos"))]
            Mode::Desktop(i) => self.displays.native_pointer(i),
            _ => None,
        };
        if let Some((i,uv)) = pointer {
            let project = |u,v| {
                let clip = matrix*vec3(center_x(i)+0.784*(u-0.5),1.45-0.441*v,-2.596).extend(1.);
                rect.center()+vec2(clip.x*rect.width(),-clip.y*rect.height())*(0.5/clip.w.max(0.001))
            };
            let view = Rect::from_two_pos(project(0.,0.),project(1.,1.)).intersect(rect);
            let at = project(uv.x,uv.y);
            let p = p.with_clip_rect(view);
            if self.system_cursor() {self.displays.os.paint(&p,view,Display::Monitor(i),uv,self.displays.local(1-i));}
            let d = [vec2(0.,0.),vec2(1.,19.),vec2(5.,14.),vec2(9.,21.),vec2(12.,19.),
                     vec2(8.,12.),vec2(15.,12.)];
            let points = d.map(|v| at+v*(view.height()/235.).clamp(0.68,1.3));
            let mut mesh = egui::Mesh::default();
            for point in points { mesh.colored_vertex(point,Color32::WHITE); }
            for [a,b,c] in [[0,1,2],[0,2,5],[0,5,6],[2,3,4],[2,4,5]] { mesh.add_triangle(a,b,c); }
            p.add(egui::Shape::mesh(mesh));
            p.add(egui::Shape::closed_line(points.to_vec(),egui::Stroke::new(1.45_f32,Color32::BLACK)));
        }
        if self.system_cursor() {return;}
        let button = Self::return_button(rect);
        let text = if self.pointer.native() {
            if russian() { "ПК (альфа)    •    Вернуться в комнату" } else { "PC (alpha)    •    Return to room" }
        } else if self.pointer.panel().is_some_and(|i| self.displays.desktop(i)) {
            if russian() { "Просмотр    •    E  Действия    Esc  Назад" } else { "View    •    E  Actions    Esc  Back" }
        } else if russian() { "Окно    •    Только просмотр    Esc  Назад" } else { "Window    •    View only    Esc  Back" };
        p.rect_filled(button,7.,Color32::from_black_alpha(209));
        p.text(button.center(),egui::Align2::CENTER_CENTER,text,egui::FontId::proportional(14.),Color32::WHITE);
    }
}
