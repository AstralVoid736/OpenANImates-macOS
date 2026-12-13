use crate::profile::LedgeSettings;
use eframe::egui::{Pos2, Rect};
#[cfg(target_os = "windows")]
use eframe::egui::Vec2;

/// Maximum distance between the hip anchor and the edge on release.
#[cfg(target_os = "windows")]
const PROBE_RADIUS: f32 = 56.;
/// Accept a drop on the visible title bar even when the held torso is above the anchor.
#[cfg(target_os = "windows")]
const POINTER_RADIUS: f32 = 32.;
/// Horizontal margin inside the ledge edges so the character doesn't float off a corner.
const EDGE_INSET: f32 = 24.;

#[derive(Clone, Debug)]
pub(super) struct Surface {
    pub id: String,
    pub rect: Rect,
    pub z: i64,
    pub is_self: bool,
    pub is_dock: bool,
    pub visible: bool,
    pub fullscreen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LedgePosture {
    /// Sitting on a regular window's upper titlebar/edge.
    Sit,
    /// Lounging / lying along a bottom hotbar or dock.
    Lounge,
}

#[derive(Clone, Debug)]
pub(super) struct LedgeSnap {
    pub surface_id: String,
    pub posture: LedgePosture,
    /// Target logical outer window position `(x, y)` to rest on the ledge.
    pub target_pos: Pos2,
    /// Anchor point on the ledge surface (used to keep the compositor dock visible).
    pub probe: Pos2,
}

#[derive(Default)]
pub(super) struct LedgeTracker {
    active: Option<ActiveLedge>,
}

#[derive(Clone, Debug)]
struct ActiveLedge {
    surface_id: String,
    posture: LedgePosture,
    /// Horizontal offset from the surface left edge where the character rests.
    offset_x: f32,
}

impl LedgeTracker {
    pub fn posture(&self) -> Option<LedgePosture> {
        self.active.as_ref().map(|a| a.posture)
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active.as_ref().map(|a| a.surface_id.as_str())
    }

    pub fn clear(&mut self) {
        self.active = None;
    }

    #[cfg(not(target_os = "windows"))]
    pub fn update(
        &mut self,
        settings: LedgeSettings,
        window_rect: Rect,
        dragging: bool,
        foot_y_frac: f32,
        surfaces: &[Surface],
    ) -> Option<LedgeSnap> {
        if !settings.enabled || surfaces.is_empty() {
            self.active = None;
            return None;
        }
        let anchor_x = window_rect.center().x;
        let contact_y = window_rect.top() + window_rect.height() * foot_y_frac.clamp(0.5, 1.0);
        if dragging {
            if let Some(current) = &self.active {
                let kept = surfaces.iter().find(|s| s.id == current.surface_id && s.visible && !s.fullscreen);
                let still_close = kept.is_some_and(|s| {
                    let tol = if s.is_dock { 64. * 1.35 } else { 48. * 1.35 };
                    (contact_y - s.rect.top()).abs() <= tol
                        && anchor_x >= s.rect.left() - EDGE_INSET
                        && anchor_x <= s.rect.right() + EDGE_INSET
                });
                if !still_close {
                    self.active = None;
                }
            }
            return None;
        }
        if let Some(current) = self.active.clone() {
            if let Some(surface) = surfaces
                .iter()
                .find(|s| s.id == current.surface_id && s.visible && !s.fullscreen && !s.is_self)
            {
                let allowed = if surface.is_dock { settings.snap_to_dock } else { settings.snap_to_windows };
                if allowed && surface.rect.width() >= EDGE_INSET * 2. {
                    let x = surface.rect.left() + current.offset_x.clamp(EDGE_INSET, (surface.rect.width() - EDGE_INSET).max(EDGE_INSET));
                    let probe = Pos2::new(x, surface.rect.top());
                    return Some(LedgeSnap {
                        surface_id: surface.id.clone(), posture: current.posture,
                        target_pos: Pos2::new(x - window_rect.width() * 0.5, probe.y - window_rect.height() * foot_y_frac.clamp(0.5, 1.0)),
                        probe,
                    });
                }
            }
            self.active = None;
        }
        let mut best: Option<(&Surface, f32)> = None;
        for surface in surfaces {
            if surface.is_self || !surface.visible || surface.fullscreen {
                continue;
            }
            if surface.is_dock && !settings.snap_to_dock {
                continue;
            }
            if !surface.is_dock && !settings.snap_to_windows {
                continue;
            }
            if surface.rect.width() < EDGE_INSET * 2. || surface.rect.height() <= 0. {
                continue;
            }
            if anchor_x < surface.rect.left() + EDGE_INSET * 0.5
                || anchor_x > surface.rect.right() - EDGE_INSET * 0.5
            {
                continue;
            }
            let tol = if surface.is_dock { 64. } else { 48. };
            let dy = (contact_y - surface.rect.top()).abs();
            if dy > tol {
                continue;
            }
            // Prefer docks slightly over overlapping background windows, then higher z, then closer y.
            let score = dy - if surface.is_dock { 12. } else { 0. };
            let replace = match best {
                None => true,
                Some((prev, prev_score)) => {
                    if surface.z != prev.z && surface.is_dock == prev.is_dock {
                        surface.z > prev.z
                    } else {
                        score < prev_score
                    }
                }
            };
            if replace {
                best = Some((surface, score));
            }
        }

        let (surface, _) = best?;
        let posture = if surface.is_dock {
            LedgePosture::Lounge
        } else {
            LedgePosture::Sit
        };
        let offset_x = (anchor_x - surface.rect.left())
            .clamp(EDGE_INSET, (surface.rect.width() - EDGE_INSET).max(EDGE_INSET));
        self.active = Some(ActiveLedge {
            surface_id: surface.id.clone(),
            posture,
            offset_x,
        });
        let probe = Pos2::new(surface.rect.left() + offset_x, surface.rect.top());
        Some(LedgeSnap {
            surface_id: surface.id.clone(), posture,
            target_pos: Pos2::new(probe.x - window_rect.width() * 0.5, probe.y - window_rect.height() * foot_y_frac.clamp(0.5, 1.0)),
            probe,
        })
    }

    #[cfg(target_os = "windows")]
    pub fn update_at_probe(
        &mut self,
        settings: LedgeSettings,
        origin: Pos2,
        probe_offset: Vec2,
        dropped: bool,
        release_cursor: Option<Pos2>,
        surfaces: &[Surface],
    ) -> Option<LedgeSnap> {
        if !settings.enabled {
            self.active = None;
            return None;
        }

        let mut available = surfaces.iter().filter(|s| {
            let enabled = if s.is_dock { settings.snap_to_dock } else { settings.snap_to_windows };
            enabled && s.visible && !s.is_self && !s.fullscreen
                && s.rect.width() >= EDGE_INSET * 2. && s.rect.height() > 0.
        });
        let anchor = origin + probe_offset;
        let (surface, offset_x) = if dropped {
            self.active = None;
            let surface = release_cursor
                .and_then(|cursor| closest_edge(available.clone(), cursor, POINTER_RADIUS))
                .or_else(|| closest_edge(available, anchor, PROBE_RADIUS))?;
            (surface, anchor.x - surface.rect.left())
        } else {
            let current = self.active.take()?;
            let surface = available.find(|s| s.id == current.surface_id)?;
            (surface, current.offset_x)
        };
        let posture = if surface.is_dock { LedgePosture::Lounge } else { LedgePosture::Sit };
        let offset_x = offset_x.clamp(EDGE_INSET, surface.rect.width() - EDGE_INSET);
        let probe = Pos2::new(surface.rect.left() + offset_x, surface.rect.top());
        self.active = Some(ActiveLedge {
            surface_id: surface.id.clone(),
            posture,
            offset_x,
        });
        Some(LedgeSnap {
            surface_id: surface.id.clone(),
            posture,
            target_pos: probe - probe_offset,
            probe,
        })
    }
}

#[cfg(target_os = "windows")]
fn closest_edge<'a>(
    surfaces: impl Iterator<Item = &'a Surface>,
    point: Pos2,
    radius: f32,
) -> Option<&'a Surface> {
    surfaces.filter_map(|surface| {
        let rect = surface.rect;
        let distance = (point.y - rect.top()).abs();
        (distance <= radius && point.x >= rect.left() && point.x <= rect.right())
            .then_some((surface, distance))
    }).min_by(|(a, da), (b, db)| da.total_cmp(db).then_with(|| b.z.cmp(&a.z)))
        .map(|(surface, _)| surface)
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn surface(id: &str, left: f32, top: f32, is_dock: bool) -> Surface {
        Surface {
            id: id.into(),
            rect: Rect::from_min_size(pos2(left, top), vec2(600., 200.)),
            z: 0,
            is_self: false,
            is_dock,
            visible: true,
            fullscreen: false,
        }
    }

    #[test]
    fn drop_attaches_to_the_nearest_edge_and_follows_its_window() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(-700., 100.);
        let offset = vec2(200., 300.);
        let mut window = surface("window", -610., 410., false);
        let mut other = surface("foreground", -600., 430., false);
        other.z = 1;
        let sources = [other, window.clone()];

        assert!(tracker.update_at_probe(settings, origin, offset, false, None, &sources).is_none());
        let snap = tracker.update_at_probe(settings, origin, offset, true, None, &sources).unwrap();
        assert_eq!(snap.surface_id, "window");
        assert_eq!(snap.target_pos, pos2(-700., 110.));
        assert_eq!(snap.posture, LedgePosture::Sit);

        window.rect = window.rect.translate(vec2(30., 25.));
        let moved = tracker.update_at_probe(settings, snap.target_pos, offset, false, None, &[window]).unwrap();
        assert_eq!(moved.probe, snap.probe + vec2(30., 25.));

        assert!(tracker.update_at_probe(settings, moved.target_pos, offset, false, None, &[]).is_none());
        assert!(tracker.active_id().is_none());
    }

    #[test]
    fn drop_respects_enabled_surfaces_and_edge_distance() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(0., 730.);
        let offset = vec2(10., 150.);
        let mut fullscreen = surface("fullscreen", 0., 880., false);
        fullscreen.fullscreen = true;
        let dock = surface("taskbar", 0., 900., true);
        let sources = [fullscreen, dock];

        let windows_only = LedgeSettings { snap_to_dock: false, ..settings };
        assert!(tracker.update_at_probe(windows_only, origin, offset, true, None, &sources).is_none());
        assert!(tracker.update_at_probe(settings, pos2(0., 600.), offset, true, None, &sources).is_none());

        let snap = tracker.update_at_probe(settings, origin, offset, true, None, &sources).unwrap();
        assert_eq!(snap.posture, LedgePosture::Lounge);
        assert_eq!(snap.probe, pos2(EDGE_INSET, 900.));
        assert!(tracker.update_at_probe(windows_only, snap.target_pos, offset, false, None, &sources).is_none());
        assert!(tracker.active_id().is_none());
    }

    #[test]
    fn cursor_drop_uses_the_targeted_edge_when_the_hips_are_below_it() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(0., 390.);
        let offset = vec2(200., 300.);
        let window = surface("window", 0., 590., false);
        let other = surface("other", 0., 700., false);
        let cursor = Some(pos2(200., 605.));
        assert!(tracker.update_at_probe(settings, origin, offset, true, None, &[window.clone()]).is_none());

        let snap = tracker.update_at_probe(settings, origin, offset, true, cursor, &[other, window]).unwrap();
        assert_eq!(snap.surface_id, "window");
        assert_eq!(snap.target_pos, pos2(0., 290.));
    }
}
