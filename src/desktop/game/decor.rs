//! A cutaway of the same apartment. Only the applied palette enters the profile.
use super::{Mat4,Room,Vec3,russian,vec3};
use eframe::egui::{self,Align2,Color32 as Ink,FontId,Key,Rect,Sense,Stroke,vec2};

const ROOMS:[(&str,&str,[f32;4]);4]=[
    ("Спальня","Bedroom",[-3.,-3.,3.,3.]),
    ("Зал и кухня","Living & kitchen",[-4.,3.,4.,9.8]),
    ("Прихожая","Entry",[3.94,3.,5.3,4.59]),
    ("Санузел","Bathroom",[4.,4.59,6.6,7.]),
];
const PAPERS:[(&str,&str,[u8;3]);9]=[
    ("Исходные","Original",[213,216,208]),
    ("Молоко","Milk",[253,243,224]),
    ("Пудра","Powder",[248,219,221]),
    ("Персик","Peach",[250,219,194]),
    ("Мёд","Honey",[249,234,184]),
    ("Шалфей","Sage",[210,227,201]),
    ("Мята","Mint",[194,228,219]),
    ("Небо","Sky",[204,224,244]),
    ("Сирень","Lilac",[224,215,243]),
];

#[derive(Default)]
pub(super) struct Decor {
    pub visible:bool,
    saved:[u8;4],
    draft:[u8;4],
    room:usize,
}

impl Room {
    pub(in crate::ui) fn set_wallpapers(&mut self,values:[u8;4]) {
        self.decor.saved=values.map(|v| if (v as usize)<PAPERS.len() { v } else { 0 });
        self.decor.visible=false;
    }

    pub(in crate::ui) fn wallpapers(&self)->[u8;4] { self.decor.saved }
}

fn scale(rect:Rect)->f32 {
    ((rect.height()-24.)/566.).min(rect.width()/770.).clamp(0.35,1.14)
}

impl Decor {
    pub fn open(&mut self) {
        self.room=1;
        self.draft=self.saved;
        self.visible=true;
    }

    pub fn papers(&self)->[[f32;4];4] {
        let values=if self.visible { self.draft } else { self.saved };
        values.map(|index| {
            let [r,g,b]=PAPERS[index as usize].2.map(|x|x as f32/255.);
            [r,g,b,if index==0 {0.} else {1.}]
        })
    }

    pub fn bounds(&self)->[f32;4] {
        if self.visible { ROOMS[self.room].2 } else { [0.;4] }
    }

    pub fn camera(&self,rect:Rect)->(Vec3,Mat4) {
        let [x,z,x1,z1]=self.bounds();
        let target=vec3((x+x1)*0.5,1.42,(z+z1)*0.5);
        let eye=target+vec3(-7.3,10.8,9.5);
        let view=Mat4::look_at_rh(eye,target,Vec3::Y);
        let half=vec3((x1-x)*0.5,1.55,(z1-z)*0.5);
        let aspect=rect.aspect_ratio().max(0.1);
        let sidebar=(370.*scale(rect)/rect.width().max(1.)).min(0.65);
        let width=view.row(0).truncate().abs().dot(half)/(1.-sidebar);
        let height=view.row(1).truncate().abs().dot(half);
        let h=1.09*height.max(width/aspect);
        let w=h*aspect;
        let projection=Mat4::orthographic_rh_gl(w*(sidebar-1.),w*(sidebar+1.),-h,h,0.02,48.);
        (eye,projection*view)
    }

    pub fn panel(&mut self,host:&egui::Ui,screen:Rect,already_open:bool) {
        let ctx=host.ctx();
        if already_open && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)) {
            self.visible=false;
            return;
        }
        let k=scale(screen);
        let size=vec2(330.,566.)*k;
        let origin=screen.right_center()-vec2(size.x+20.*k,size.y*0.5);
        let ru=russian();
        let accent=Ink::from_rgb(170,230,207);
        let white=Ink::from_rgb(248,246,241);
        let dim=Ink::from_rgb(184,195,205);
        let dark=Ink::from_rgb(28,33,42);
        let surface=Ink::from_rgb(45,52,63);
        egui::Area::new(egui::Id::new("room-workbench")).order(egui::Order::Foreground)
            .fixed_pos(origin).default_size(size).movable(false).fade_in(false).show(ctx,|ui|{
            ui.set_min_size(size);
            let origin=ui.min_rect().min;
            let at=|x,y| origin+vec2(x,y)*k;
            let r=|x,y,w,h| Rect::from_min_size(at(x,y),vec2(w,h)*k);
            let p=ui.painter().clone();
            let font=|s| FontId::proportional(s*k);
            let button=|bounds:Rect,id:usize,label:&str,active:bool| {
                let b=ui.interact(bounds,ui.id().with(id),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let bg=if active {accent} else if b.hovered() {Ink::from_rgb(57,67,81)} else {surface};
                p.rect_filled(bounds,9.,bg);
                p.text(bounds.center(),Align2::CENTER_CENTER,label,font(14.),if active {dark} else {white});
                b.clicked()
            };
            p.rect_filled(Rect::from_min_size(origin,size),18.,dark);
            p.text(at(22.,20.),Align2::LEFT_TOP,if ru {"Оформление дома"} else {"Home decor"},font(23.),white);
            p.text(at(23.,59.),Align2::LEFT_TOP,if ru {"КОМНАТА"} else {"ROOM"},font(12.),dim);
            for (i,&(name,en,_)) in ROOMS.iter().enumerate() {
                let cell=r(22.+146.*(i%2) as f32,82.+44.*(i/2) as f32,140.,38.);
                if button(cell,i,if ru {name} else {en},self.room==i) { self.room=i; }
            }
            p.text(at(23.,186.),Align2::LEFT_TOP,if ru {"ОБОИ"} else {"WALLPAPER"},font(12.),dim);
            for (i,&(name,en,[red,green,blue])) in PAPERS.iter().enumerate() {
                let cell=r(22.+98.*(i%3) as f32,211.+83.*(i/3) as f32,90.,75.);
                let b=ui.interact(cell,ui.id().with(("paper",i)),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                if b.clicked() { self.draft[self.room]=i as u8; }
                let selected=self.draft[self.room] as usize==i;
                let sample=Rect::from_min_size(cell.min,vec2(90.,48.)*k);
                if selected || b.hovered() { p.rect_filled(sample.expand(3.*k),10.,if selected {accent} else {dim}); }
                p.rect_filled(sample,8.,Ink::from_rgb(red,green,blue));
                if i==0 {
                    for (n,c) in [Ink::from_rgb(145,189,188), Ink::from_rgb(248,228,209), Ink::from_rgb(213,223,208)].iter().enumerate() {
                        p.circle_filled(sample.center()+vec2((n as f32-1.)*15.*k,0.),10.*k,*c);
                    }
                }
                if selected {
                    let c=sample.right_top()+vec2(-13.,13.)*k;
                    p.circle_filled(c,9.*k,dark);
                    p.line_segment([c+vec2(-4.,0.)*k,c+vec2(-1.,3.)*k],Stroke::new(1.6*k,accent));
                    p.line_segment([c+vec2(-1.,3.)*k,c+vec2(4.,-3.)*k],Stroke::new(1.6*k,accent));
                }
                p.text(cell.center_bottom()-vec2(0.,4.*k),Align2::CENTER_BOTTOM,if ru {name} else {en},
                    font(13.),if selected {accent} else {dim});
            }
            p.line_segment([at(22.,466.),at(308.,466.)],Stroke::new(1_f32,surface));
            p.text(at(22.,477.),Align2::LEFT_TOP,if ru {"Esc   Выйти без сохранения"} else {"Esc   Discard changes"},font(13.),dim);
            if button(r(22.,504.,113.,42.),10,if ru {"Отмена"} else {"Cancel"},false) { self.visible=false; }
            if button(r(143.,504.,165.,42.),11,if ru {"Применить"} else {"Apply"},true) {
                self.saved=self.draft;
                self.visible=false;
            }
        });
    }
}
