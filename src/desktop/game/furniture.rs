//! A slot owns gameplay. A skin supplies meshes in the same metre-space
//! footprint, with the same moving parts and contact points as the original.
use super::{Object,Room,Vec3,vec3};
use std::collections::{BTreeMap,HashSet};

pub(super) struct Slot {
    pub id:&'static str,
    pub kind:&'static str,
    pub object:Object,
    parts:&'static [&'static str],
    pub centre:Vec3,
    half:Vec3,
}

const fn slot(id:&'static str,kind:&'static str,object:Object,parts:&'static [&'static str],
              centre:Vec3,half:Vec3)->Slot {
    Slot {id,kind,object,parts,centre,half}
}

use Object::*;
pub(super) const TABLE_HALF:Vec3=vec3(0.427,0.238,0.394);
// The same origins drive collision boxes, approaches and support poses.
pub(super) const BED_FRAME:Vec3=vec3(-2.2,0.326,0.53);
pub(super) const SOFA:Vec3=vec3(0.78,0.59,7.45);
pub(super) const BATH:Vec3=vec3(6.052,0.302,5.808);
pub(super) const DINING:Vec3=vec3(-1.568,0.389,6.252);
pub(super) const DINING_CHAIRS:[Vec3;2]=[
    vec3(DINING.x,0.45,DINING.z-0.884),vec3(DINING.x,0.45,DINING.z+0.884),
];
const CHAIR_HALF:Vec3=vec3(0.272,0.45,0.268);
pub(super) const SLOTS:&[Slot]=&[
    slot("bed","bed",Bed,&["Bed"],BED_FRAME,vec3(0.67,BED_FRAME.y,1.13)),
    slot("bed_cabinet","cabinet",BedCabinet,&["BedCabinet"],vec3(-2.65,0.659,2.31),vec3(0.247,0.659,0.561)),
    slot("desk","desk",Desk,&["Desk","Drawer0","Drawer1","Drawer2"],super::DESK,vec3(1.23,0.044,0.45)),
    slot("chair","chair",Chair,&["Base","Seat"],vec3(0.,0.68,-1.605),vec3(0.377,0.68,0.43)),
    slot("wardrobe","wardrobe",Closet,&["Wardrobe","Slider"],vec3(2.46,1.14,1.67),vec3(0.465,1.14,1.05)),
    slot("beanbag_corner","beanbag",Beanbag(0),&["Beanbag0"],vec3(2.244,0.28,-2.222),vec3(0.64,0.28,0.61)),
    slot("beanbag","beanbag",Beanbag(1),&["Beanbag1"],vec3(2.210,0.28,-0.045),vec3(0.64,0.28,0.61)),
    slot("coffee_table","table",CoffeeTable,&["LowTable"],vec3(2.225,0.238,-1.105),TABLE_HALF),
    slot("sofa","sofa",Sofa,&["Sofa","ThrowA","ThrowB"],SOFA,vec3(0.66,SOFA.y,1.751)),
    slot("tv","television",Television,&["Television"],vec3(3.807,1.515,7.45),vec3(0.088,0.665,1.16)),
    slot("console","console",Console,&["Console"],vec3(3.587,0.344,7.45),vec3(0.217,0.186,0.449)),
    slot("tv_unit","cabinet",Solid,&["MediaUnit"],vec3(3.656,0.30,7.45),vec3(0.254,0.30,1.322)),
    slot("kitchen","kitchen",Kitchen,&["Kitchen"],vec3(-3.566,0.463,6.536),vec3(0.359,0.463,1.866)),
    slot("dining_table","table",DiningTable,&["DiningTable"],DINING,vec3(0.558,0.389,0.678)),
    slot("dining_chair_0","chair",DiningChair(0),&["DiningChair0"],DINING_CHAIRS[0],CHAIR_HALF),
    slot("dining_chair_1","chair",DiningChair(1),&["DiningChair1"],DINING_CHAIRS[1],CHAIR_HALF),
    slot("workbench","workbench",Workbench,&["Workbench"],vec3(-2.51,0.453,9.292),vec3(0.946,0.453,0.392)),
    slot("bath","bathtub",Bath,&["Bath"],BATH,vec3(0.464,BATH.y,0.982)),
    slot("toilet","toilet",Toilet,&["Toilet"],vec3(5.148,0.419,5.015),vec3(0.226,0.419,0.357)),
    slot("vanity","sink",Solid,&["Vanity"],vec3(4.881,0.472,6.658),vec3(0.481,0.472,0.269)),
];

impl Slot {
    pub fn volume(&self,room:&Room) -> (Object,Vec3,Vec3) {
        let p=match self.object {
            Chair=>room.chair_pos()+vec3(0.,0.07,0.045),
            DiningChair(i)=>room.dining_position(i),
            _=>self.centre,
        };
        (self.object,p,self.half)
    }
}

pub(super) struct Skins(BTreeMap<String,String>);

impl Skins {
    pub fn load(bytes:&[u8],doc:&gltf::Gltf) -> Result<Self,String> {
        let styles:BTreeMap<String,String>=serde_json::from_slice(bytes).map_err(|e|e.to_string())?;
        let names:HashSet<_>=doc.meshes().filter_map(|m|m.name()).collect();
        let mut selected=BTreeMap::new();
        for (id,style) in styles {
            let item=SLOTS.iter().find(|f| f.id==id).ok_or_else(||format!("Unknown furniture slot: {id}"))?;
            if style.is_empty() || style.contains('@') { return Err(format!("Invalid style for {id}")); }
            for &part in item.parts {
                let mesh=format!("{part}@{style}");
                if !names.contains(mesh.as_str()) { return Err(format!("Missing {id} mesh: {mesh}")); }
                selected.insert(part.to_owned(),style.clone());
            }
        }
        Ok(Self(selected))
    }

    pub fn binding<'a>(&self,name:&'a str) -> Option<&'a str> {
        match name.split_once('@') {
            Some((part,style))=>self.0.get(part).is_some_and(|s|s==style).then_some(part),
            None=>(!self.0.contains_key(name)).then_some(name),
        }
    }
}
