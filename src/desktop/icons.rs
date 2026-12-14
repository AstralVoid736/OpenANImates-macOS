//! Line icons, drawn as strokes with round ends. The general ones are the SL UI Library's own
//! drawings (MIT); character and room actions are drawn here to match them.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub(in crate::ui) enum Icon {
    Check,
    Chevron,
    Comment,
    Sliders,
    Close,
    Microphone,
    Send,
    Plus,
    Shirt,
    Drop,
    Pose,
    Hem,
    Music,
    Stocking,
    Hammer,
    Power,
    Dance,
    Book,
    Window,
    User,
    Palette,
    Sun,
    Moon,
    Heart,
    Armchair,
    Bed,
    Mug,
    Slide,
    Drawer,
    Curtain,
    Wardrobe,
    Display,
    Cursor,
    Mouse,
    GetUp,
    Sitting,
    Sofa,
    SharedSofa,
    DoubleBed,
    LayDown,
    Rise,
    RollIn,
    RollOut,
    DoorOpen,
    DoorClosed,
    Casement,
    TakeMug,
    SetMug,
    SipMove,
    Tea,
    Coffee,
    Clock,
    TakeRemote,
    SetRemote,
    Phone,
    Table,
    Shelf,
    UnfoldBoard,
    FoldBoard,
    Chess,
    NewChess,
    Cigarette,
    Flame,
    Inhale,
    Ashtray,
    Inspect,
    Tv,
    Cradle,
    CarryShoulder,
    Hug,
    BackHug,
    Crouch,
    Lean,
    Feet,
    BlanketLap,
    BlanketShoulders,
    CoverGuest,
    UncoverGuest,
    Cocoon,
    Uncover,
    Swap,
    Bath,
    InviteBath,
    FaceBath,
    TandemBath,
    Soap,
    Duck,
    AddDuck,
    RemoveDuck,
    Splash,
    Scenes,
    Play,
    Stop,
    Finish,
    FastForward,
    Phases,
    Return,
    ClosedWindow,
    ClosedCurtain,
    ClosedDrawer,
    OpenWardrobe,
}

enum Part {
    Path(&'static str),
    Circle(f32, f32, f32),
    Rect { x: f32, y: f32, w: f32, h: f32, r: f32 },
}
use Part::{Circle, Path};

impl Icon {
    /// The side of the drawing's square and its parts.
    fn drawing(self) -> (f32, &'static [Part]) {
        const CHAIR: Part = Path("M3 5v10a2 2 0 0 0 2 2h10M6 17v4M14 17v4M7 6v7h8");
        const SOFA: Part = Path("M6 14v-2a2 2 0 0 0-4 0v4a3 3 0 0 0 3 3h14a3 3 0 0 0 3-3v-4a2 2 0 0 0-4 0v2ZM5 19v2M19 19v2");
        const CUP: Part = Path("M3 10h11v6a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4ZM14 12h1.5a2.5 2.5 0 0 1 0 5H14");
        const REMOTE: Part = Part::Rect { x:3.,y:2.,w:10.,h:20.,r:3. };
        const REMOTE_KEYS: Part = Path("M7 6h2M6.5 16v1.5M9.5 16v1.5");
        const TUB: Part = Path("M2 12h20M3 12l1.5 5a4 4 0 0 0 4 2.5h7a4 4 0 0 0 4-2.5l1.5-5M7 20v1.5M17 20v1.5");
        const DUCK: Part = Path("M6 12a4.5 4.5 0 1 1 7-3l-1 3c3 1 6 0 9-2 0 6-2 10-9 10H9a5 5 0 0 1-3-8ZM4 8l-2 2 3 1M7.5 8h.2M10 15c1.5 1.5 4 1.5 6 0");
        match self {
            Self::Book => (
                24.,
                &[Path(
                    "M4.5 5.5A1.5 1.5 0 0 1 6 4h4.5A2.5 2.5 0 0 1 12 5.4 2.5 2.5 0 0 1 13.5 4H18a1.5 1.5 0 0 1 1.5 1.5v12A1.5 1.5 0 0 1 18 19h-4.5A1.5 1.5 0 0 0 12 20.2 1.5 1.5 0 0 0 10.5 19H6a1.5 1.5 0 0 1-1.5-1.5ZM12 5.5v14.2",
                )],
            ),
            Self::Check => (28., &[Path("m6 14.5 5.5 5.5L22.5 8.5")]),
            Self::Chevron => (28., &[Path("m8.5 11.5 5.5 5.5 5.5-5.5")]),
            Self::Comment => (
                28.,
                &[Path(
                    "M7 5.5h14a3 3 0 0 1 3 3v9.5a3 3 0 0 1-3 3h-8.5l-5.5 3.5v-4.2a3 3 0 0 1-3-2.8V8.5a3 3 0 0 1 3-3ZM9.5 11.2h9M9.5 15.2h6",
                )],
            ),
            Self::Sliders => (
                24.,
                &[
                    Path("M4 7h2.5M11.5 7H20M4 17h9.5M18.5 17H20"),
                    Circle(9., 7., 2.5),
                    Circle(16., 17., 2.5),
                ],
            ),
            Self::Close => (24., &[Path("m7 7 10 10M17 7 7 17")]),
            Self::Microphone => (
                32.,
                &[
                    Part::Rect { x: 12., y: 4.5, w: 8., h: 14., r: 4. },
                    Path("M8.5 14.5v1.5a7.5 7.5 0 0 0 15 0v-1.5M16 23.5v4M12 27.5h8"),
                ],
            ),
            Self::Send => (24., &[Path("m4 5 16 7-16 7 3-7Zm3 7h6.5")]),
            Self::Plus => (28., &[Path("M14 5.5v17M5.5 14h17")]),
            Self::Shirt => (
                24.,
                &[Path(
                    "M9 4.5a3 3 0 0 0 6 0l4.5 2.5-1.8 3.6-2.2-1v9a1.5 1.5 0 0 1-1.5 1.5h-4a1.5 1.5 0 0 1-1.5-1.5v-9l-2.2 1L4.5 7Z",
                )],
            ),
            Self::Drop => (
                24.,
                &[Path(
                    "M12 3.5c3.4 4.1 6 7.4 6 10.6a6 6 0 0 1-12 0c0-3.2 2.6-6.5 6-10.6ZM9.6 15.2a2.6 2.6 0 0 0 2.4 1.8",
                )],
            ),
            Self::Pose => (
                24.,
                &[
                    Circle(12., 5.2, 2.2),
                    Path("M6.5 10.5c1.8-1 3.7-1.3 5.5-1.3 1.8 0 3.7.3 5.5 1.3M12 9.5v5.3M12 14.8l-3 5.5M12 14.8l3 5.5"),
                ],
            ),
            Self::Hem => (
                24.,
                &[Path(
                    "M8.5 4.5h7a1 1 0 0 1 1 .8l3 12.7a1.5 1.5 0 0 1-1.5 1.8H6a1.5 1.5 0 0 1-1.5-1.8l3-12.7a1 1 0 0 1 1-.8ZM8 7.8h8M10.8 11.2 10 17.5M13.2 11.2l.8 6.3",
                )],
            ),
            Self::Music => (
                24.,
                &[
                    Path("M9.5 17.5V6.5l9.5-2v11M9.5 10l9.5-2"),
                    Circle(7.2, 17.5, 2.3),
                    Circle(16.7, 15.5, 2.3),
                ],
            ),
            Self::Stocking => (
                24.,
                &[Path(
                    "M9 3.5h6v8.2l3.4 4.8a2.4 2.4 0 0 1-2 3.8H13a2.8 2.8 0 0 1-2.5-1.6L9 15.5V3.5ZM9 6.8h6",
                )],
            ),
            Self::Hammer => (
                24.,
                &[Path(
                    "M12.7 5.7l5.6 5.6-2.2 2.2-1.65-1.65-7.4 7.4a1.63 1.63 0 0 1-2.3-2.3l7.4-7.4-1.65-1.65Z",
                )],
            ),
            Self::Power => (24., &[Path("M12 4v7.5M7.2 6.8a7.2 7.2 0 1 0 9.6 0")]),
            Self::Dance => (
                24.,
                &[
                    Circle(13.5, 4.8, 2.),
                    Path("M12.5 8.5 10.5 13.5l3.5 2.5-1.2 4.2M10.5 13.5l-4.2 1.8M12.2 9.5l4.3-.8 2.2-2.7M10.5 13.5l-2 4.2-2.8 1.3"),
                ],
            ),
            Self::Window => (
                24.,
                &[
                    Part::Rect { x: 3.5, y: 4.5, w: 17., h: 15., r: 3. },
                    Path("M3.5 9.5h17"),
                ],
            ),
            Self::User => (
                24.,
                &[
                    Circle(12., 8., 3.5),
                    Path("M5.5 19.5a6.5 6.5 0 0 1 13 0"),
                ],
            ),
            Self::Palette => (
                24.,
                &[
                    Path("M12 3.5a8.5 8.5 0 1 0 0 17h1.2a2.2 2.2 0 0 0 1.6-3.7 1.8 1.8 0 0 1 1.3-3.1H18a2.5 2.5 0 0 0 2.5-2.5C20.5 6.9 16.7 3.5 12 3.5Z"),
                    Circle(8.2, 10.2, 1.0),
                    Circle(11.4, 7.6, 1.0),
                    Circle(15.2, 8.6, 1.0),
                ],
            ),
            Self::Sun => (
                24.,
                &[
                    Circle(12., 12., 4.0),
                    Path("M12 3.5v2M12 18.5v2M3.5 12h2M18.5 12h2M6 6l1.4 1.4M16.6 16.6 18 18M18 6l-1.4 1.4M7.4 16.6 6 18"),
                ],
            ),
            Self::Moon => (
                24.,
                &[Path("M18.5 14.5A7.2 7.2 0 0 1 9.5 5.5a7.5 7.5 0 1 0 9 9Z")],
            ),
            Self::Heart => (
                24.,
                &[Path("M12 19.5c0 0-6.5-4.3-8.1-8.1a4.6 4.6 0 0 1 8.1-3.6 4.6 4.6 0 0 1 8.1 3.6c-1.6 3.8-8.1 8.1-8.1 8.1Z")],
            ),
            Self::Armchair => (24., &[
                Path("M6 11V6a3 3 0 0 1 3-3h6a3 3 0 0 1 3 3v5M7 15v-3a2 2 0 0 0-4 0v4a3 3 0 0 0 3 3h12a3 3 0 0 0 3-3v-4a2 2 0 0 0-4 0v3ZM6 19v2M18 19v2"),
            ]),
            Self::Bed => (24., &[
                Path("M3 5v15M3 16h18v4M3 12h8V8h6a4 4 0 0 1 4 4v4M6 9h2"),
            ]),
            Self::Mug => (24., &[
                Path("M4 9h13v7a4 4 0 0 1-4 4H8a4 4 0 0 1-4-4ZM17 10h1a3 3 0 0 1 0 6h-1M8 6c2-1-2-2 0-3M13 6c2-1-2-2 0-3"),
            ]),
            Self::Slide => (24., &[Path("M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4")]),
            Self::Drawer => (24., &[
                Path("M3 10h18v9H3ZM3 10l3-6h12l3 6M10 14h4"),
            ]),
            Self::Curtain => (24., &[
                Path("M2 4h20M4 4v16h5l-2-7c3-2 4-5 4-9M20 4v16h-5l2-7c-3-2-4-5-4-9M4 13h3M17 13h3"),
            ]),
            Self::Wardrobe => (24., &[
                Part::Rect { x:4.,y:3.,w:16.,h:17.,r:1.5 },
                Path("M12 3v17M9 10v3M15 10v3M6 20v1M18 20v1"),
            ]),
            Self::Display => (24., &[
                Part::Rect { x:2.,y:4.,w:20.,h:13.,r:2. }, Path("M12 17v3M8 20h8"),
            ]),
            Self::Cursor => (24., &[Path("M5 3l15 10-7 1-3 7Z")]),
            Self::Mouse => (24., &[
                Part::Rect { x:5.5,y:2.,w:13.,h:20.,r:6.5 }, Path("M12 6v4"),
            ]),
            Self::GetUp => (24., &[Path("M5 19h14M12 15V4M7 9l5-5 5 5")]),
            Self::Sitting => (24., &[
                Circle(9., 4.6, 2.4), Path("M9 10v3a1 1 0 0 0 1 1h6l2 7h3M3 9l2 8h8M6 17v4M9 10l4 1h3"),
            ]),
            Self::Sofa => (24., &[SOFA, Path("M5 10V7a3 3 0 0 1 3-3h8a3 3 0 0 1 3 3v3M12 5v9")]),
            Self::SharedSofa => (24., &[SOFA, Circle(8., 6., 2.8), Circle(16., 6., 2.8)]),
            Self::DoubleBed => (24., &[
                Path("M4 12V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v6M6 11V8h4v3M14 11V8h4v3M2 20v-6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v6M2 17h20"),
            ]),
            Self::LayDown => (24., &[Path("M3 8v12M3 17h18v3M3 13h7M6 10h2M16 3v10M12 9l4 4 4-4")]),
            Self::Rise => (24., &[Circle(8., 7., 3.2), Path("M2 20v-2a6 5 0 0 1 12 0v2M18 15V4M14.5 7.5L18 4l3.5 3.5")]),
            Self::RollIn => (24., &[CHAIR, Path("M12 8h9M17 4l4 4-4 4")]),
            Self::RollOut => (24., &[CHAIR, Path("M21 8h-9M16 4l-4 4 4 4")]),
            Self::DoorOpen => (24., &[Path("M4 20V4h14a2 2 0 0 1 2 2v14h-4M4 4l10-2v20L4 20M10.5 12v1")]),
            Self::DoorClosed => (24., &[Path("M5 20V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v15M2 20h20M14 12h2")]),
            Self::Casement => (24., &[Path("M3 4h18v16H3ZM12 4v16M3 4l6 3v10l-6 3M12 12h9")]),
            Self::TakeMug => (24., &[CUP, Path("M18 9V2.5M15 5.5l3-3 3 3M7 7V5")]),
            Self::SetMug => (24., &[CUP, Path("M18 2.5V9M15 6l3 3 3-3M7 7V5")]),
            Self::SipMove => (24., &[CUP, Path("M7 7V4M11 5h10M18 2l3 3-3 3")]),
            Self::Tea => (24., &[
                Path("M5 18C.5 13 3 6 11 5c4-.5 7-.5 9-2 1 8-1 16-9 16-2 0-4 0-6-1ZM3 21l12-12M10 14h5"),
            ]),
            Self::Coffee => (24., &[
                Path("M6 6C11 1 17 2 20 5c3 4 1 10-3 13c-4 3-10 5-13 1C1 15 2 10 6 6ZM19 4c-9 0-5 15-14 16"),
            ]),
            Self::Clock => (24., &[Circle(12., 12., 9.), Path("M12 6v6l4 2")]),
            Self::TakeRemote => (24., &[REMOTE, REMOTE_KEYS, Circle(8., 11., 2.), Path("M19 17V6M16 9l3-3 3 3")]),
            Self::SetRemote => (24., &[REMOTE, REMOTE_KEYS, Circle(8., 11., 2.), Path("M19 6v11M16 14l3 3 3-3")]),
            Self::Phone => (24., &[Path("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2H8a2 2 0 0 1 -2 -2V4a2 2 0 0 1 2 -2ZM11 5h2M10 19h4")]),
            Self::Table => (24., &[Path("M2 13h20v3H2ZM5 16v5M19 16v5M12 2v8M8 6l4 4 4-4")]),
            Self::Shelf => (24., &[Path("M2 17h20M6 17v3M18 17v3M4 14V4h4v10M11 14V6M17 14l-3-9 4-1 3 9")]),
            Self::UnfoldBoard => (24., &[Path("M2 11l10-3 10 3v10l-10-3-10 3ZM12 8v10M3 5h6M6 2 3 5l3 3M15 5h6M18 2l3 3-3 3")]),
            Self::FoldBoard => (24., &[Path("M3 12l9-4 9 4v9l-9-4-9 4ZM12 8v9M2 5h6M5 2l3 3-3 3M22 5h-6M19 2l-3 3 3 3")]),
            Self::Chess => (24., &[Path("M5 3h3v3h3V3h2v3h3V3h3v6l-3 3 1 6H7l1-6-3-3ZM8 12h8M6 18l-2 3h16l-2-3")]),
            Self::NewChess => (24., &[
                Circle(9., 6., 3.5), Path("M5 11h8M7 11c0 3-1 5-3 7l-1 3h12l-1-3c-2-2-3-4-3-7M18 4v7M14.5 7.5h7"),
            ]),
            Self::Cigarette => (24., &[Path("M2 15h20v4H2ZM7 15v4M19 15v4M19 11c0-4-6-3-6-8M22 9c0-3-4-3-4-6")]),
            Self::Flame => (24., &[
                Path("M10 2c1 6-6 7-6 12a8 8 0 0 0 16 0c0-3-2-6-4-7 0 3-1 4-2 4 0-4-2-7-4-9ZM12 21c-4-1-3-4 0-7 2 2 4 5 0 7Z"),
            ]),
            Self::Inhale => (24., &[
                Path("M3 19c4-5 8-4 10-3h7M3 19c4 3 8 3 11 1M6 12c-2-4 3-5 2-9M12 12c-2-4 3-5 2-9M18 12c-2-3 2-4 2-7"),
            ]),
            Self::Ashtray => (24., &[Path("M2 15h20l-2 5H4ZM4 15v-3h5M12 11l7-8 3 3-7 8ZM16 7l3 3")]),
            Self::Inspect => (24., &[Circle(10., 10., 7.), Path("M15 15l6 6")]),
            Self::Tv => (24., &[Part::Rect { x:2.,y:4.,w:20.,h:14.,r:2. }, Path("M10 8l5 3-5 3ZM7 21h10")]),
            Self::Cradle => (24., &[
                Circle(12., 5., 2.8), Circle(4.5, 11., 2.3), Path("M9 10h6M3 16c3 2 7 3 10 2l6-3 2-5M8 13l5 2 4-4M7 18v3M17 16v5"),
            ]),
            Self::CarryShoulder => (24., &[
                Circle(9., 5., 2.7), Circle(19., 11.5, 2.5), Path("M3 14V9l3 2 6-2a5 5 0 0 1 4 5v7M8 21v-6l3 1 3-3M4 17v4"),
            ]),
            Self::Hug => (24., &[
                Circle(7.5, 6.5, 3.2), Circle(16.5, 6.5, 3.2), Path("M2 19v-4a4 4 0 0 1 6-3.5l8 4M22 19v-4a4 4 0 0 0-6-3.5L12 14M6 16l7 4a3 3 0 0 0 4-2"),
            ]),
            Self::BackHug => (24., &[
                Circle(9., 5., 2.8), Circle(15., 10., 3.2), Path("M3 20v-6a4 4 0 0 1 6-3.6M6 14l5 4h6M19 14a5 5 0 0 1 2 4v3M9 17v4"),
            ]),
            Self::Crouch => (24., &[Circle(14., 5., 2.7), Path("M10 9l-5 7 9-2-4 7h6M10 9l4 2h6M3 21h3")]),
            Self::Lean => (24., &[
                Circle(7., 7., 3.5), Circle(15., 9., 3.2), Path("M2 20v-2a5 5 0 0 1 5-5h1c3 0 5 2 5 6v1M14 15c5-1 8 1 8 5"),
            ]),
            Self::Feet => (24., &[Circle(18., 11., 2.8), Path("M2 7v11h20M4 11l4 3 3-3 3 3M5 18v3M19 18v3")]),
            Self::BlanketLap => (24., &[
                Circle(12., 5., 2.8), Path("M6 13v-1a3 3 0 0 1 3-2h6a3 3 0 0 1 3 2v1M3 21l2-7h14l2 7ZM9 18v3M15 18v3"),
            ]),
            Self::BlanketShoulders => (24., &[Circle(12., 5.5, 3.3), Path("M3 21l2-10 7 3 7-3 2 10ZM12 14l-2 7M15 17l1 4")]),
            Self::CoverGuest => (24., &[
                Circle(17.5, 8., 3.2), Path("M2 18l3-8 9 2 6 6ZM14 12l-3 6M2 21h20M7 2v5M4 4l3 3 3-3"),
            ]),
            Self::UncoverGuest => (24., &[
                Circle(17.5, 8., 3.2), Path("M2 18l3-8 7 2-4 6ZM11 15l4-1 5 4M2 21h20M7 7V2M4 5l3-3 3 3"),
            ]),
            Self::Cocoon => (24., &[Path("M2 20l5-13a5.5 5.5 0 0 1 10 0l5 13ZM9 16l5 4M15 16l-3 2"), Circle(12., 10., 3.)]),
            Self::Uncover => (24., &[Path("M3 7h9v6h6v8H3ZM12 7l6 6M18 10V2M14.5 5.5L18 2l3.5 3.5")]),
            Self::Swap => (24., &[Path("M3 10a9 9 0 0 1 15-4l3 3M21 3v6h-6M21 14a9 9 0 0 1-15 4l-3-3M3 21v-6h6")]),
            Self::Bath => (24., &[TUB, Circle(7., 8., 2.), Circle(12., 4., 1.4), Circle(16., 9., 2.5)]),
            Self::InviteBath => (24., &[TUB, Circle(8., 5., 2.6), Path("M3 12a5 3 0 0 1 10 0M18 3v6M15 6h6")]),
            Self::FaceBath => (24., &[TUB, Circle(5.5, 5., 2.6), Circle(18.5, 5., 2.6), Path("M5 9l4 3M19 9l-4 3")]),
            Self::TandemBath => (24., &[TUB, Circle(5., 4.5, 2.5), Circle(12., 7.5, 2.5), Path("M5 9l3 3M15 12l4-3")]),
            Self::Soap => (24., &[
                Part::Rect { x:3.,y:10.,w:18.,h:10.,r:5. }, Path("M8 15h8"), Circle(8., 6., 1.6), Circle(15., 4.5, 2.5),
            ]),
            Self::Duck => (24., &[DUCK]),
            Self::AddDuck => (24., &[DUCK, Path("M19 2v6M16 5h6")]),
            Self::RemoveDuck => (24., &[DUCK, Path("M16 5h6")]),
            Self::Splash => (24., &[
                Path("M2 19c3-4 7 3 10 0 3-3 7 4 10 0M5 15l-3-3M19 15l3-3M12 2c-2 3-4 6-4 8a4 4 0 0 0 8 0c0-2-2-5-4-8Z"),
            ]),
            Self::Scenes => (24., &[
                Path("M3 10h18v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2ZM3 10l-1-4 18-4 1 4ZM7 5l4 3M13 4l4 3M10 14l4 2-4 2Z"),
            ]),
            Self::Play => (24., &[Path("M6 3l15 9-15 9Z")]),
            Self::Stop => (24., &[Part::Rect { x:4.,y:4.,w:16.,h:16.,r:2.5 }]),
            Self::Finish => (24., &[Path("M5 21V4c6-4 9 4 16 0v10c-7 4-10-4-16 0")]),
            Self::FastForward => (24., &[Path("M4 5l7 7-7 7M13 5l7 7-7 7")]),
            Self::Phases => (24., &[
                Circle(6., 5., 2.5), Circle(18., 5., 2.5), Circle(6., 19., 2.5), Path("M6 8v8M6 15c4-5 12 0 12-7"),
            ]),
            Self::Return => (24., &[Path("M8 4l-6 6 6 6M3 10h11a7 7 0 0 1 7 7v2")]),
            Self::ClosedWindow => (24., &[Path("M3 4h18v16H3ZM12 4v16M3 12h18M2 21h20")]),
            Self::ClosedCurtain => (24., &[Path("M2 4h20M4 4v16h16V4M12 5v15M8 5 7 20M16 5l1 15")]),
            Self::ClosedDrawer => (24., &[Part::Rect { x:3.,y:5.,w:18.,h:14.,r:2. }, Path("M9 10h6")]),
            Self::OpenWardrobe => (24., &[Path("M2 3l7 3v15l-7-3ZM22 3l-7 3v15l7-3ZM3 3h18M9 18h6M6 12v2M18 12v2")]),
        }
    }

    /// The strokes of the icon in a unit square: each a run of points, closed or not.
    fn strokes(self) -> &'static [(Vec<[f32; 2]>, bool)] {
        // Only flatten an icon when it is first drawn, including icons from action packs.
        type Strokes = Vec<(Vec<[f32; 2]>, bool)>;
        static CACHE: [OnceLock<Strokes>; 256] = [const { OnceLock::new() }; 256];
        CACHE[self as usize].get_or_init(|| {
            let (side, parts) = self.drawing();
            let mut strokes = Vec::new();
            for part in parts {
                match *part {
                    Path(data) => strokes.extend(flatten(data)),
                    Circle(x, y, r) => strokes.push((
                        (0..32).map(|i| {
                            let a = i as f32 / 32. * std::f32::consts::TAU;
                            [x + r * a.cos(), y + r * a.sin()]
                        }).collect(),
                        true,
                    )),
                    Part::Rect { x, y, w, h, r } => {
                        let path = format!(
                            "M{} {}h{}a{r} {r} 0 0 1 {r} {r}v{}a{r} {r} 0 0 1 -{r} {r}h-{}a{r} {r} 0 0 1 -{r} -{r}v-{}a{r} {r} 0 0 1 {r} -{r}Z",
                            x + r, y, w - 2. * r, h - 2. * r, w - 2. * r, h - 2. * r
                        );
                        strokes.extend(flatten(&path));
                    }
                }
            }
            for (points, _) in &mut strokes {
                for p in points {
                    *p = [p[0] / side, p[1] / side];
                }
            }
            strokes
        })
    }

    /// Draw the icon inside `rect`, turned by `turn` quarter turns clockwise.
    pub fn paint(self, painter: &egui::Painter, rect: Rect, color: Color32, turn: u8) {
        let side = rect.width().min(rect.height());
        let width = (side / 12.2).clamp(1.3, 1.75);
        self.paint_stroked(painter, rect, Stroke::new(width, color), turn);
    }

    pub fn paint_stroked(self, painter: &egui::Painter, rect: Rect, stroke: Stroke, turn: u8) {
        let side = rect.width().min(rect.height());
        let origin = rect.center() - egui::vec2(side, side) * 0.5;
        let color = stroke.color;
        let cap_r = stroke.width * 0.5;
        for (points, closed) in self.strokes() {
            let points: Vec<Pos2> = points
                .iter()
                .map(|&[x, y]| {
                    let (x, y) = match turn % 4 {
                        1 => (1. - y, x),
                        2 => (1. - x, 1. - y),
                        3 => (y, 1. - x),
                        _ => (x, y),
                    };
                    origin + egui::vec2(x, y) * side
                })
                .collect();
            if *closed {
                painter.add(egui::Shape::closed_line(points, stroke));
            } else {
                if let Some(&first) = points.first() {
                    painter.circle_filled(first, cap_r, color);
                }
                if let Some(&last) = points.last() {
                    painter.circle_filled(last, cap_r, color);
                }
                painter.add(egui::Shape::line(points, stroke));
            }
        }
    }
}

/// The numbers after a path command.
fn numbers(text: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut current = String::new();
    let flush = |current: &mut String, out: &mut Vec<f32>| {
        if let Ok(value) = current.parse() {
            out.push(value);
        }
        current.clear();
    };
    for c in text.chars() {
        match c {
            '-' => {
                if !current.is_empty() && !current.ends_with('e') {
                    flush(&mut current, &mut out);
                }
                current.push(c);
            }
            '.' => {
                if current.contains('.') {
                    flush(&mut current, &mut out);
                }
                current.push(c);
            }
            '0'..='9' | 'e' => current.push(c),
            _ => flush(&mut current, &mut out),
        }
    }
    flush(&mut current, &mut out);
    out
}

/// Turn the subset of SVG path data these icons use into runs of points.
fn flatten(data: &str) -> Vec<(Vec<[f32; 2]>, bool)> {
    let mut runs: Vec<(Vec<[f32; 2]>, bool)> = Vec::new();
    let mut at = [0f32; 2];
    let mut start = at;
    let mut commands: Vec<(char, String)> = Vec::new();
    for c in data.chars() {
        if c.is_ascii_alphabetic() && c != 'e' {
            commands.push((c, String::new()));
        } else if let Some(last) = commands.last_mut() {
            last.1.push(c);
        }
    }
    let line = |runs: &mut Vec<(Vec<[f32; 2]>, bool)>, to: [f32; 2]| {
        if let Some(run) = runs.last_mut() {
            run.0.push(to);
        }
    };
    for (command, text) in commands {
        let values = numbers(&text);
        let relative = command.is_ascii_lowercase();
        let base = |at: [f32; 2]| if relative { at } else { [0., 0.] };
        match command.to_ascii_lowercase() {
            'm' => {
                for (i, pair) in values.chunks_exact(2).enumerate() {
                    let origin = base(at);
                    at = [origin[0] + pair[0], origin[1] + pair[1]];
                    if i == 0 {
                        start = at;
                        runs.push((vec![at], false));
                    } else {
                        line(&mut runs, at);
                    }
                }
            }
            'l' => {
                for pair in values.chunks_exact(2) {
                    let origin = base(at);
                    at = [origin[0] + pair[0], origin[1] + pair[1]];
                    line(&mut runs, at);
                }
            }
            'h' => {
                for &x in &values {
                    at[0] = if relative { at[0] + x } else { x };
                    line(&mut runs, at);
                }
            }
            'v' => {
                for &y in &values {
                    at[1] = if relative { at[1] + y } else { y };
                    line(&mut runs, at);
                }
            }
            'c' => {
                for six in values.chunks_exact(6) {
                    let origin = base(at);
                    let p: [[f32; 2]; 3] = std::array::from_fn(|i| [origin[0] + six[2 * i], origin[1] + six[2 * i + 1]]);
                    for step in 1..=14 {
                        let t = step as f32 / 14.;
                        let u = 1. - t;
                        let mix = |k: usize| {
                            u * u * u * at[k] + 3. * u * u * t * p[0][k] + 3. * u * t * t * p[1][k] + t * t * t * p[2][k]
                        };
                        line(&mut runs, [mix(0), mix(1)]);
                    }
                    at = p[2];
                }
            }
            'a' => {
                for seven in values.chunks_exact(7) {
                    let origin = base(at);
                    let to = [origin[0] + seven[5], origin[1] + seven[6]];
                    for point in arc(at, to, seven[0], seven[1], seven[3] != 0., seven[4] != 0.) {
                        line(&mut runs, point);
                    }
                    at = to;
                }
            }
            'z' => {
                if let Some(run) = runs.last_mut() {
                    run.1 = true;
                }
                at = start;
                // Anything drawn after closing starts a new run from the same place.
                runs.push((vec![at], false));
            }
            _ => {}
        }
    }
    for (pts, closed) in &mut runs {
        let mut clean: Vec<[f32; 2]> = Vec::with_capacity(pts.len());
        for &p in pts.iter() {
            let dup = clean.last().is_some_and(|q| {
                let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
                dx * dx + dy * dy < 1e-6
            });
            if !dup {
                clean.push(p);
            }
        }
        if *closed && clean.len() > 2 {
            let (a, b) = (clean[0], *clean.last().unwrap());
            let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
            if dx * dx + dy * dy < 1e-6 {
                clean.pop();
            }
        }
        *pts = clean;
    }
    runs.retain(|run| run.0.len() > 1);
    runs
}

/// Points along an elliptical arc without rotation, from the SVG end-point form.
fn arc(from: [f32; 2], to: [f32; 2], mut rx: f32, mut ry: f32, large: bool, sweep: bool) -> Vec<[f32; 2]> {
    let (hx, hy) = ((from[0] - to[0]) / 2., (from[1] - to[1]) / 2.);
    if rx.abs() < 1e-6 || ry.abs() < 1e-6 || (hx == 0. && hy == 0.) {
        return vec![to];
    }
    rx = rx.abs();
    ry = ry.abs();
    let scale = (hx * hx) / (rx * rx) + (hy * hy) / (ry * ry);
    if scale > 1. {
        rx *= scale.sqrt();
        ry *= scale.sqrt();
    }
    let numerator = (rx * rx * ry * ry - rx * rx * hy * hy - ry * ry * hx * hx).max(0.);
    let denominator = rx * rx * hy * hy + ry * ry * hx * hx;
    let mut factor = (numerator / denominator.max(1e-12)).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let (cx1, cy1) = (factor * rx * hy / ry, -factor * ry * hx / rx);
    let (cx, cy) = (cx1 + (from[0] + to[0]) / 2., cy1 + (from[1] + to[1]) / 2.);
    let angle = |x: f32, y: f32| y.atan2(x);
    let first = angle((hx - cx1) / rx, (hy - cy1) / ry);
    let mut delta = angle((-hx - cx1) / rx, (-hy - cy1) / ry) - first;
    if sweep && delta < 0. {
        delta += std::f32::consts::TAU;
    } else if !sweep && delta > 0. {
        delta -= std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / 0.2).ceil() as usize).max(2);
    (1..=steps)
        .map(|i| {
            let a = first + delta * i as f32 / steps as f32;
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}
