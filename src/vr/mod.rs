//! Optional Windows OpenXR session. The desktop keeps its camera and input.
use super::{pressed, Room};
use eframe::{
    egui,
    glow::{self, HasContext},
};
use openxr as xr;
use std::time::{Duration, Instant};

mod graphics;
mod runtime;
use runtime::Runtime;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub(super) struct Driver {
    runtime: Option<Runtime>,
    entered: bool,
}

impl Room {
    pub(in crate::ui) fn xr_update(&mut self, ctx: &egui::Context, gl: Option<&glow::Context>) {
        // egui can repeat layout within one frame. Advance the XR clock only once.
        if ctx.output(|o| o.num_completed_passes != 0) {
            return;
        }
        let toggle = ctx.input(|i| i.focused && pressed(i, egui::Key::F9));
        let startup = !self.xr.entered && std::env::var("OPENANIMATES_VR").as_deref() == Ok("1");
        self.xr.entered = true;
        match self.xr.tick(gl, toggle || startup) {
            Ok(Some(status)) => self.notice(format!("OpenXR: {status}")),
            Ok(None) => {}
            Err(error) => {
                self.xr.runtime = None;
                eprintln!("OpenXR: {error}");
                self.notice(format!("OpenXR: {error}"));
            }
        }
        if self.xr.runtime.is_some() {
            ctx.request_repaint();
        }
    }

    pub(in crate::ui) fn xr_shutdown(&mut self) {
        self.xr = Driver::default();
    }
}

impl Driver {
    fn tick(&mut self, gl: Option<&glow::Context>, toggle: bool) -> Result<Option<&'static str>> {
        let Some(runtime) = &mut self.runtime else {
            if !toggle {
                return Ok(None);
            }
            self.runtime = Some(Runtime::new(gl.ok_or("Desktop OpenGL unavailable")?)?);
            return Ok(Some("Connecting…"));
        };
        let was_waiting = runtime.phase == Phase::Waiting;
        if !runtime.tick(toggle)? {
            self.runtime = None;
            return Ok(Some("Session closed"));
        }
        Ok((was_waiting && runtime.phase == Phase::Running).then_some("Session running"))
    }
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
enum Phase {
    #[default]
    Waiting,
    Running,
    Exiting(Instant),
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Start,
    RequestExit,
    End,
    Close,
    Continue,
}

impl Phase {
    fn event(self, state: xr::SessionState) -> Step {
        use xr::SessionState as S;
        match state {
            S::READY if self == Self::Waiting => Step::Start,
            S::STOPPING if self != Self::Waiting => Step::End,
            S::STOPPING | S::EXITING | S::LOSS_PENDING => Step::Close,
            _ => Step::Continue,
        }
    }

    fn control(self, toggle: bool, now: Instant) -> Step {
        match self {
            Self::Waiting if toggle => Step::Close,
            Self::Running if toggle => Step::RequestExit,
            Self::Exiting(deadline) if now >= deadline => Step::Close,
            _ => Step::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idle_and_failed_start_do_not_require_a_gl_context() {
        let mut driver = Driver::default();
        assert_eq!(driver.tick(None, false).unwrap(), None);
        assert!(driver.tick(None, true).is_err());
        assert!(driver.runtime.is_none());
        assert_eq!(driver.tick(None, false).unwrap(), None);
    }

    #[test]
    fn exit_only_once_and_end_only_on_stopping() {
        use xr::SessionState as S;
        let now = Instant::now();
        assert_eq!(Phase::Waiting.control(true, now), Step::Close);
        assert_eq!(Phase::Waiting.event(S::READY), Step::Start);
        assert_eq!(Phase::Running.event(S::READY), Step::Continue);
        assert_eq!(Phase::Running.control(true, now), Step::RequestExit);
        let stopping = Phase::Exiting(now + Duration::from_secs(2));
        assert_eq!(stopping.control(true, now), Step::Continue);
        assert_eq!(stopping.event(S::STOPPING), Step::End);
        assert_eq!(
            stopping.control(false, now + Duration::from_secs(3)),
            Step::Close
        );
        for state in [S::LOSS_PENDING, S::EXITING] {
            for phase in [Phase::Waiting, Phase::Running, stopping] {
                assert_eq!(phase.event(state), Step::Close);
            }
        }
    }
}
