//! Frame-local head tracking. No XR handles or stale poses cross into desktop input.
use super::xr;
use glam::{Quat, Vec3};
use std::time::{Duration, Instant};
use xr::{ReferenceSpaceType as Space, SpaceLocationFlags as Flags};

pub(super) struct Tracking {
    view: xr::Space,
    base: xr::Space,
    origin: Space,
    next_trace: Option<Instant>,
}

#[derive(Debug, PartialEq)]
struct HeadPose {
    position: Vec3,
    orientation: Quat,
    tracked: bool,
}

fn head_pose(location: xr::SpaceLocation) -> Option<HeadPose> {
    let flags = location.location_flags;
    if !flags.contains(Flags::POSITION_VALID | Flags::ORIENTATION_VALID) {
        return None;
    }
    // Both coordinate systems are right-handed, +Y up, -Z forward. Keep metres.
    let p = location.pose.position;
    let q = location.pose.orientation;
    let position = Vec3::new(p.x, p.y, p.z);
    let orientation = Quat::from_xyzw(q.x, q.y, q.z, q.w);
    if !position.is_finite() || !orientation.is_normalized() {
        return None;
    }
    Some(HeadPose {
        position,
        orientation,
        tracked: flags.contains(Flags::POSITION_TRACKED | Flags::ORIENTATION_TRACKED),
    })
}

fn create_base<T>(mut create: impl FnMut(Space) -> xr::Result<T>) -> xr::Result<(Space, T)> {
    match create(Space::STAGE) {
        Ok(base) => Ok((Space::STAGE, base)),
        Err(xr::sys::Result::ERROR_REFERENCE_SPACE_UNSUPPORTED) => {
            Ok((Space::LOCAL, create(Space::LOCAL)?))
        }
        Err(error) => Err(error),
    }
}

impl Tracking {
    pub(super) fn new(session: &xr::Session<xr::OpenGL>) -> xr::Result<Self> {
        let create = |space| session.create_reference_space(space, xr::Posef::IDENTITY);
        let view = create(Space::VIEW)?;
        let (origin, base) = create_base(create)?;
        eprintln!("OpenXR: head reference space {origin:?}");
        let next_trace =
            (std::env::var("OPENANIMATES_XR_TRACE_HEAD").as_deref() == Ok("1")).then(Instant::now);
        Ok(Self {
            view,
            base,
            origin,
            next_trace,
        })
    }

    pub(super) fn sample(&mut self, time: xr::Time) -> xr::Result<()> {
        let pose = head_pose(self.view.locate(&self.base, time)?);
        if let Some(next) = &mut self.next_trace {
            let now = Instant::now();
            if now >= *next {
                *next = now + Duration::from_secs(1);
                eprintln!(
                    "OpenXR: head {:?} at {} ns: {pose:?}",
                    self.origin,
                    time.as_nanos()
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xr::sys::Result as Error;

    #[test]
    fn prefer_floor_and_only_fall_back_for_unsupported_stage() {
        assert_eq!(create_base(Ok), Ok((Space::STAGE, Space::STAGE)));
        let fallback = create_base(|space| {
            if space == Space::STAGE {
                Err(Error::ERROR_REFERENCE_SPACE_UNSUPPORTED)
            } else {
                Ok(space)
            }
        });
        assert_eq!(fallback, Ok((Space::LOCAL, Space::LOCAL)));
        assert_eq!(
            create_base::<()>(|space| {
                assert_eq!(space, Space::STAGE);
                Err(Error::ERROR_SESSION_LOST)
            }),
            Err(Error::ERROR_SESSION_LOST)
        );
    }

    fn location() -> xr::SpaceLocation {
        xr::SpaceLocation {
            location_flags: Flags::POSITION_VALID | Flags::ORIENTATION_VALID,
            pose: xr::Posef {
                position: xr::Vector3f {
                    x: 0.25,
                    y: 1.75,
                    z: -0.5,
                },
                orientation: xr::Quaternionf {
                    x: 0.,
                    y: 1.,
                    z: 0.,
                    w: 0.,
                },
            },
        }
    }

    #[test]
    fn preserve_axes_metres_and_valid_inferred_pose() {
        let mut sample = location();
        let pose = head_pose(sample).unwrap();
        assert_eq!(pose.position, Vec3::new(0.25, 1.75, -0.5));
        assert_eq!(pose.orientation * Vec3::NEG_Z, Vec3::Z);
        assert!(!pose.tracked);
        sample.location_flags |= Flags::POSITION_TRACKED | Flags::ORIENTATION_TRACKED;
        assert!(head_pose(sample).unwrap().tracked);
    }

    #[test]
    fn missing_components_and_bad_numbers_do_not_become_camera_poses() {
        let mut sample = location();
        for flags in [
            Flags::POSITION_VALID,
            Flags::ORIENTATION_VALID,
            Flags::EMPTY,
        ] {
            sample.location_flags = flags;
            assert_eq!(head_pose(sample), None);
        }
        let mut sample = location();
        sample.pose.orientation.y = 0.;
        assert_eq!(head_pose(sample), None);
        let mut sample = location();
        sample.pose.position.y = f32::NAN;
        assert_eq!(head_pose(sample), None);
        assert!(head_pose(location()).is_some());
    }
}
