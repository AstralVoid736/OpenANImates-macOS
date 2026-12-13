//! The room uses a shared index buffer. Relative motion is applied in room.vert.
use super::{Action, HandSide, Mat4, Model, Object, Quat, Room, Vec3, vec3};

pub(super) type Vertex = [f32; 15];

pub(super) struct Scene {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub sections: Vec<Section>,
    pub opaque: i32,
    pub body_start: i32,
}

// Opaque groups have contiguous indices. Keep a conservative envelope for
// known moving parts and leave hand-held or locally authored pieces unculled.
pub(super) struct Section {
    pub end: i32,
    pub bounds: Option<(Vec3,Vec3)>,
    pub casts: bool,
}

impl Section {
    fn new(name:&str,part:usize,lo:Vec3,hi:Vec3,end:i32)->Self {
        let outside=matches!(name,"Stage"|"Sun"|"Track");
        let centre=(lo+hi)*0.5;
        let extent=(hi-lo)*0.5;
        let bounds=if outside {
            // From inside the room the whole diorama is clipped by this opening.
            Some((vec3(-2.94,1.64,-1.6),vec3(0.13,0.93,1.12)))
        } else {
            let extra=match name {
                "Seat"|"Base"|"Drawer0"|"Drawer1"|"Drawer2"=>Some(vec3(0.,0.035,0.53)),
                "CurtainA"|"CurtainB"=>Some(vec3(0.18,0.07,0.04)),
                "Beanbag0"|"Beanbag1"=>Some(vec3(0.08,0.18,0.08)),
                "Sash0"|"Sash1"|"Slider"=>Some(vec3(0.,0.,1.1)),
                "Ceiling"|"Strip"|"PowerButton"|"CaseLed"=>Some(Vec3::splat(0.01)),
                _ if part==0=>Some(Vec3::ZERO),
                _=>None,
            };
            extra.map(|margin|(centre,extent+margin))
        };
        let casts=!outside && !matches!(name,"CurtainA"|"CurtainB"|"CaseFans"|"Strip"|"SpeakerRing"
            |"Liquid"|"Pot"|"Stream"|"Stick"|"Ember"|"Stub");
        Self {end,bounds,casts}
    }
}

// IDs correspond to the rig and materials in room.vert and room.frag.
const PARTS: &[&str] = &["Room","Base","Seat","Cup","CurtainA","CurtainB","Slider",
    "Switch","Grip","Point","Sun","Drawer0","Drawer1","Drawer2","Lap","LeftArm","RightArm",
    "WallRocker","Ceiling","TaskLiner","LapTorso","Palm","Pinch","Support",
    "Beanbag0","Beanbag1","Sash0","Sash1","Latch","Liquid","Pot","Stream",
    "Ashtray","Lighter","Lid","Pack","Stick","Ember","Smoke","Flame","SpeakerRing",
    "Game0","Game1","Game2","Book0","Book1","LeftGrip","Stub","PackLid",
    "CaseLed","PowerButton","CaseFans","Remote","RemoteGrip","RemoteThumb","Strip",
    "TaskArm","TaskShade","StickGrip","PackGrip","CupGrip"];
const MATERIALS: &[&str] = &["solid","wood","metal","fabric","flowers","ceramic","drape",
    "left","right","glow","bulb","poster","rug","net","wall","sky","field","paper",
    "flute","pane","sun","shadow","hand","canopy","shade","locator","reflector",
    "liquid","glass","wool","ember","mist","grille","flame","mesh",
    // 35..41 are also selected dynamically by the corresponding rig parts.
    "meter","pour","power","strip","pilot","level","label",
    "print","pages","leaf","key","walnut","plaster","suede","enamel"];

impl Scene {
    pub fn load(bytes: &[u8]) -> Result<Self,String> {
        let doc = gltf::Gltf::from_slice(bytes).map_err(|e| e.to_string())?;
        let data = doc.blob.as_deref().ok_or("missing geometry")?;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut sections = Vec::new();
        let mut transparent = Vec::new();
        let mut body = Vec::new();
        for mesh in doc.meshes() {
            let name = mesh.name().unwrap_or_default();
            let part = PARTS.iter().position(|&s| s==name).unwrap_or(0);
            let first=indices.len();
            let mut lo=Vec3::splat(f32::INFINITY);
            let mut hi=-lo;
            for p in mesh.primitives() {
                if p.mode()!=gltf::mesh::Mode::Triangles { return Err(format!("{name}: expected triangles")); }
                let tag = p.material().name().ok_or("missing surface")?;
                let (kind,hex) = tag.split_once('.').ok_or("missing pigment")?;
                // The outdoor stage keeps its printed shadows. Indoor occlusion
                // is evaluated on the receiver, so it never writes decal depth.
                if kind=="shadow" && name!="Stage" { continue; }
                let material = MATERIALS.iter().position(|&s| s==kind).ok_or_else(|| format!("unknown {tag}"))?;
                let [_,r,g,b] = u32::from_str_radix(hex,16).map_err(|e| e.to_string())?.to_be_bytes();
                let id = vertices.len() as u32;
                let reader = p.reader(|b| (b.index()==0).then_some(data));
                let positions = reader.read_positions().ok_or("missing positions")?;
                let normals = reader.read_normals().ok_or("missing normals")?;
                let coords = reader.read_tex_coords(0).ok_or("missing UVs")?.into_f32();
                // Blender bakes cavity and diffuse visibility into a second UV
                // set. Older rooms and user models without a bake remain lit.
                let mut visibility=reader.read_tex_coords(1).map(|uv| uv.into_f32());
                let count = positions.len() as u32;
                if normals.len()!=positions.len() || coords.len()!=positions.len()
                    || visibility.as_ref().is_some_and(|v| v.len()!=positions.len()) {
                    return Err(format!("{name}: mismatched vertex attributes"));
                }
                for (([x,y,z],[nx,ny,nz]),[u,v]) in positions.zip(normals).zip(coords) {
                    let [near,wide]=visibility.as_mut().and_then(Iterator::next).unwrap_or([1.;2]);
                    lo=lo.min(vec3(x,y,z));
                    hi=hi.max(vec3(x,y,z));
                    vertices.push([x,y,z,nx,ny,nz,u,v,r as f32/255.,g as f32/255.,b as f32/255.,
                        material as f32,part as f32,near,wide]);
                }
                let destination = match kind {
                    "hand" => &mut body, "shadow" | "glass" | "mist" | "flame" => &mut transparent,
                    _ => &mut indices,
                };
                let start=destination.len();
                let faces = reader.read_indices().ok_or("missing indices")?.into_u32();
                if faces.len()%3!=0 { return Err(format!("{name}: incomplete triangle")); }
                for i in faces {
                    if i>=count { return Err(format!("{name}: vertex index out of bounds")); }
                    destination.push(id+i);
                }
                // Bake the small tray layout once. Solid filters use U for
                // their visibility threshold, so the batch never needs rebuilding.
                if name=="Stub" {
                    let end=vertices.len();
                    let indices_end=destination.len();
                    for slot in (0..super::kit::STUB_SLOTS).rev() {
                        let transform=super::kit::stub_slot(slot);
                        let offset=if slot==0 { 0 } else { vertices.len() as u32-id };
                        for i in id as usize..end {
                            let mut v=vertices[i];
                            let point=transform.transform_point3(vec3(v[0],v[1],v[2]));
                            let normal=transform.transform_vector3(vec3(v[3],v[4],v[5]));
                            v[..3].copy_from_slice(&point.to_array());
                            v[3..6].copy_from_slice(&normal.to_array());
                            v[6]=slot as f32+0.5;
                            if slot==0 { vertices[i]=v; } else { vertices.push(v); }
                        }
                        if slot>0 {
                            for index in start..indices_end {
                                destination.push(destination[index]+offset);
                            }
                        }
                    }
                }
                // Mirror the same open hand for the left support without
                // requiring a new room asset or another draw call.
                if name=="Palm" && kind=="hand" {
                    let end=vertices.len();
                    for i in id as usize..end {
                        let mut v=vertices[i];
                        v[12]=23.;
                        vertices.push(v);
                    }
                    for i in start..destination.len() {
                        let index=destination[i]+count;
                        destination.push(index);
                    }
                }
            }
            if indices.len()>first {
                sections.push(Section::new(name,part,lo,hi,indices.len() as i32));
            }
        }
        if indices.is_empty() { return Err("empty room".into()); }
        let opaque = indices.len() as i32;
        indices.append(&mut transparent);
        let body_start = indices.len() as i32;
        indices.append(&mut body);
        Ok(Self { vertices, indices, sections, opaque, body_start })
    }
}

pub(super) fn fallback_avatar(m: &Model, transform: Mat4) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(m.faces.len()*3);
    for f in &m.faces {
        let [r,g,b,a] = f.color.to_array();
        if a < 32 { continue; }
        let points = f.vertices.map(|v| transform.transform_point3(v));
        let n = (points[1]-points[0]).cross(points[2]-points[0]).normalize_or_zero();
        for p in points {
            out.push([p.x,p.y,p.z,n.x,n.y,n.z,0.,0.,r as f32/255.,g as f32/255.,b as f32/255.,0.,0.,1.,1.]);
        }
    }
    out
}

impl Room {
    // Compare the reach from each shoulder in the torso frame. A reticle ray
    // always lies on the camera midline, even when looking sideways in a chair.
    pub(super) fn reach_offset(&self,point:Vec3,facing:Vec3)->f32 {
        let (origin,right)=if self.seat.is_some() {
            (self.hips,self.body_pose().x_axis.truncate())
        } else {
            let right=(facing-self.eye).cross(Vec3::Y).try_normalize()
                .unwrap_or(Quat::from_rotation_y(self.yaw)*Vec3::X);
            (self.eye,right)
        };
        (point-origin).dot(right)
    }

    pub(super) fn hand_near(&self,point:Vec3,facing:Vec3)->HandSide {
        if self.reach_offset(point,facing)< -0.012 { HandSide::Left } else { HandSide::Right }
    }

    pub(super) fn action_hand(&self,obj:Object,action:Action)->HandSide {
        if self.drink.held { return self.drink.hand; }
        if self.kit.in_hand() { return self.kit.hand; }
        if self.remote.held { return self.remote.hand; }
        let ahead=|direction:Vec3| self.eye+direction;
        // From the front the shoulders are parallel to the drawer faces.
        // Turning the view to the handle must not change which hand is nearer.
        let desk=if self.eye.z>=-2.02 { ahead(-Vec3::Z) } else { super::DESK };
        let (point,facing)=match obj {
            Object::Drawer(i)=>(self.drawer(i),desk),
            Object::Tower=>(super::POWER_BUTTON,desk),
            Object::Lamp=>(super::LAMP,desk),
            Object::Kit(i)=>(self.kit_at(i,self.kit.out[i]),desk),
            Object::Mug=>return self.mug_hand(action,desk),
            Object::Remote=>(self.remote.home(),if self.remote.desk {desk} else {ahead(-Vec3::X)}),
            Object::Game(i)=>(Self::game_at(i,action==Action::StoreGame),ahead(Vec3::X)),
            Object::Book(i)=>(Self::book_at(i),ahead(-Vec3::X)),
            Object::Chair=>(self.chair_pos(),ahead(-Vec3::Z)),
            Object::Closet=>(vec3(2.011,1.14,0.832+self.slide),ahead(Vec3::X)),
            Object::Curtain=>(super::WINDOW,ahead(-Vec3::X)),
            Object::Window(i)=>(self.window_grip(i),ahead(-Vec3::X)),
            Object::CeilingSwitch=>(super::WALL_SWITCH,ahead(Vec3::Z)),
            _=>return HandSide::Right,
        };
        self.hand_near(point,facing)
    }
}

pub(super) struct Pose {
    pub service: (Mat4,[f32;4]),
    pub cup: Mat4,
    pub hand: Mat4,
    pub support: Mat4,
    pub body: Mat4,
    pub drawers: [f32;4],
    pub seated: [f32;4],
    pub joints: [f32;4],
    pub contact: [f32;4],
    pub rocker: f32,
    pub lounge: [f32;4],
    pub liquid: [f32;4],
    pub games: [Mat4;3],
    pub books: [Mat4;2],
    pub accessories: [Mat4;3],
    pub cigarette: Mat4,
    pub smoking: [f32;4],
    pub pack_fold: f32,
    pub props: [f32;4],
    pub computer: [f32;4],
    pub remote: Mat4,
    pub buttons: [f32;4],
    pub landing: [f32;4],
    pub clock: f32,
}

impl Pose {
    pub fn new(room: &Room,model:&Model,transform:Mat4) -> Self {
        use Action::*;
        const TILT: f32 = 0.115;
        let cup=room.cup_pose();
        let (accessories,cigarette,smoking,draw)=room.smoking_pose();
        let bag=room.bag();
        let pressure=|i| if bag==Some(i) { room.sitting } else { 0. };
        let mut pose = Self {
            service:room.pot_pose(model,transform),
            cup, hand:Mat4::IDENTITY, support:Mat4::IDENTITY,
            lounge:[pressure(0),pressure(1),room.sash,room.latch],
            liquid:room.liquid(cup),
            games:[0,1,2].map(|i| room.game_pose(i)),
            books:[0,1].map(|i| room.book_pose(i)),
            accessories, cigarette, smoking, pack_fold:room.pack_fold(),
            props:[draw,room.kit.stubs as f32,room.speaker.level(),0.],
            computer:room.displays.case_pose(),
            remote:room.remote_pose(),buttons:room.remote.buttons(),landing:room.remote_landing(),
            clock:room.clock,
            body: room.body_pose(),
            drawers: [room.drawers[0],room.drawers[1],room.drawers[2],0.],
            seated: [room.sitting,if bag.is_some() { -0.332 } else if room.on_bed { 0. } else { -0.112 },room.recline,0.],
            joints: [room.chair*0.5,room.curtain,room.slide,if room.seat==Some(Object::Chair) { 0.024 } else { 0. }],
            contact: [0.,0.,0.,1.],
            rocker: if room.ceiling { TILT } else { -TILT },
        };
        if let Some(([right,left],amount))=room.support_hands(model,transform) {
            pose.hand=right;
            pose.support=left;
            pose.contact=[23.,amount,0.,1.];
            return pose;
        }
        if room.task_lamp.reach>0. && room.motion.is_none() && room.hand.is_none() && !room.busy_hand() {
            let amount=super::smooth(room.task_lamp.reach);
            let knob=room.task_lamp.arm().transform_point3(super::lighting::NECK);
            let toward=(room.eye-knob).normalize_or_zero();
            let wrist=Quat::from_rotation_arc(Vec3::Z,toward);
            pose.hand=Mat4::from_rotation_translation(wrist,knob+toward*(0.024+0.146*(1.-amount)))
                *room.task_lamp.hand.mirror();
            pose.contact=[22.,amount,0.,room.task_lamp.hand.sign()];
        }
        if let Some(hand) = room.hand.as_ref().filter(|_| room.motion.is_none()) {
            (pose.hand,pose.contact)=hand.pose(room);
        }
        // Grip is authored on +X at the handle. CupGrip hugs the wall opposite
        // the handle. Keep the wrist facing the player on either side of the table.
        let handle=room.drink.handle_side;
        let on_handle=room.drink.hand==handle;
        let mug_part=if on_handle { 8. } else { 60. };
        let mug_hand=|amount:f32| {
            cup*Mat4::from_scale(vec3(if on_handle { 1. } else { -1. },1.,handle.sign()))
                *Mat4::from_translation(vec3(0.072,-0.035,0.094)*(1.-amount))
        };
        if room.drink.held {
            pose.hand=mug_hand(1.);
            pose.contact=[mug_part,1.,0.,room.drink.hand.sign()];
        }
        if room.kit.in_hand() {
            pose.hand=cigarette*room.kit.hand.mirror()*Mat4::from_translation(vec3(0.,0.,-0.014));
            pose.contact=[58.,1.,0.,room.kit.hand.sign()];
        }
        if room.remote.held {
            pose.hand=pose.remote*room.remote.hand.mirror();
            pose.contact=[53.,1.,room.remote.focus,room.remote.hand.sign()];
        }
        let Some(m) = &room.motion else { return pose };
        let t = m.time;
        let grip = super::smooth((t.min(m.duration-t)/0.25).clamp(0.,1.));
        let side=m.hand.sign();
        let wrist=room.eye+room.rotation()*vec3(0.19*side,-0.24,-0.18);
        let approach=|at:Vec3,dir:Vec3,amount:f32| {
            let frame=room.rotation();
            let axis=dir.try_normalize().unwrap_or(frame*Vec3::Z);
            let rot=Quat::from_rotation_arc(frame*Vec3::Z,axis)*frame;
            let p=at+(wrist-at).clamp_length_max(0.204)*(1.-amount);
            Mat4::from_rotation_translation(rot,p)*m.hand.mirror()
        };
        let mut point = |p:Vec3, direction:Vec3| {
            pose.hand=approach(p,direction,grip);
            pose.contact=[9.,grip,0.,side];
        };
        match m.action {
            Drink | Move | TakeCup | SetCup => {
                let grip=match m.action {
                    TakeCup=>super::smooth((t/0.25).min(1.)),
                    SetCup=>super::smooth(((m.duration-t)/0.25).min(1.)),
                    _ if room.drink.held=>1.,
                    _=>grip,
                };
                pose.hand=mug_hand(grip);
                pose.contact=[mug_part,grip,0.,side];
            }
            TakeRemote | SetRemote => {
                let u=if m.action==TakeRemote { t } else { m.duration-t };
                let hold=super::smooth((u/0.24).clamp(0.,1.));
                pose.hand=pose.remote*m.hand.mirror()
                    *Mat4::from_translation(vec3(0.09,0.07,0.025)*(1.-hold));
                pose.contact=[53.,hold,0.,side];
            }
            TakeKit | StowKit if m.object==Object::Kit(2) => {
                pose.hand=accessories[2]*m.hand.opposite().mirror()
                    *Mat4::from_translation(vec3(-0.104,0.01,0.084)*(1.-grip));
                pose.contact=[59.,grip,0.,side];
            }
            PlaceGame | StoreGame | ReadBook | TakeKit | StowKit => {
                let at=match m.object {
                    Object::Game(i)=>pose.games[i].transform_point3(vec3(-0.035,0.,0.124)),
                    Object::Book(i)=>pose.books[i].transform_point3(vec3(0.084,-0.049,0.022)),
                    Object::Kit(i)=>pose.accessories[i].transform_point3(if i==0 { vec3(0.053*side,0.027,0.) } else { vec3(0.,0.,0.008) }),
                    _=>room.eye,
                };
                pose.hand=approach(at,wrist-at,grip);
                pose.contact=[22.,grip,0.42,side];
            }
            TakeStick | Ignite | Inhale | Snuff => {
                let hold=match m.action {
                    TakeStick=>super::smooth(((t-0.78)/0.39).clamp(0.,1.)),
                    Snuff=>super::smooth(((1.035-t)/0.25).clamp(0.,1.)),
                    _=>1.,
                };
                pose.hand=cigarette*m.hand.mirror()*Mat4::from_translation(vec3(0.131*(1.-hold),0.,-0.014+0.075*(1.-hold)));
                if m.action==Snuff {
                    pose.hand=Mat4::from_translation(Vec3::Y*(0.082*(1.-hold)))*pose.hand;
                }
                pose.contact=[58.,hold,0.,side];
                if m.action==TakeStick {
                    pose.support=accessories[2]*m.hand.mirror()
                        *Mat4::from_translation(vec3(-0.104,0.01,0.084)*(1.-grip));
                    pose.contact[2]=59.;
                    pose.props[3]=grip;
                } else if m.action==Ignite {
                    pose.support=accessories[1]*m.hand.mirror()
                        *Mat4::from_translation(vec3(-0.078,0.03,0.081)*(1.-grip));
                    pose.contact[2]=46.;
                    pose.props[3]=grip;
                }
            }
            Pull | Push => {
                let p = room.chair_pos()+vec3(0.129*side,0.544,0.314);
                point(p,room.eye-p);
            }
            ScootIn | ScootOut => {
                let direction = if m.action==ScootIn { 1. } else { -1. };
                pose.seated[3] = direction*(t/m.duration*std::f32::consts::PI).sin();
            }
            Open | Close => {
                let p = if let Object::Window(i)=m.object {
                    room.window_grip(i)
                } else if m.object==Object::Curtain {
                    let side = if room.eye.z < -1.6 { -1. } else { 1. };
                    vec3(-2.659,1.31,-1.6+side*(0.913-0.887*room.curtain))
                } else if let Object::Drawer(i) = m.object {
                    room.drawer(i)+Vec3::Z*0.058
                } else { vec3(2.011,1.14,0.832+room.slide) };
                point(p,room.eye-p);
            }
            On | Off if m.object == Object::Tower => {
                let press=0.004*super::smooth((1.-(t-0.27).abs()/0.084).clamp(0.,1.));
                pose.computer[1]=press;
                let p=super::POWER_BUTTON-Vec3::Z*press;
                point(p,wrist-p+Vec3::Z*0.39);
            }
            On | Off if m.object == Object::CeilingSwitch => {
                let side = if m.action == On { 1. } else { -1. };
                let press = super::smooth(((t-0.22)/0.10).clamp(0.,1.));
                pose.rocker = side*TILT*(2.*press-1.);
                let p = super::WALL_SWITCH + Quat::from_rotation_x(pose.rocker)*vec3(0.,side*0.03,-0.007);
                point(p,room.eye-p-Vec3::Z*0.35);
            }
            On | Off => {
                let press = 0.009*super::smooth((1.-(t-0.27).abs()/0.09).clamp(0.,1.));
                let p = vec3(-0.91,0.823-press,-2.31);
                point(p,room.eye-p);
                pose.contact[2] = press;
            }
            Sit | Stand if m.object==Object::Chair => {
                let u = (t/m.duration-0.56).clamp(0.,0.44)/0.44;
                pose.joints[3] = 0.024 * if matches!(m.action,Sit) {
                    super::smooth(u)+0.4*(u*std::f32::consts::TAU).sin()
                } else { 1.-super::smooth((t/0.43).min(1.)) };
            }
            _ => {}
        }
        pose
    }
}
