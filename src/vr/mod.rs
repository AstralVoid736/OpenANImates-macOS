//! Windows OpenXR session integration. The desktop keeps its camera and input.
use super::{pressed, Room};
use eframe::egui;
use openxr as xr;
use std::time::Instant;

mod camera;
mod diagnostic;
mod driver;
mod frame;
mod graphics;
mod grid;
mod lifecycle;
mod runtime;
mod swapchain;
mod tracking;
pub(super) use driver::Driver;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

impl Room {
    pub(in crate::ui) fn xr_update(&mut self, ctx: &egui::Context) {
        if ctx.output(|o| o.num_completed_passes != 0) {
            return;
        }
        let toggle = ctx.input(|i| i.focused && pressed(i, egui::Key::F9));
        let auto = std::env::var("OPENANIMATES_VR").as_deref() == Ok("1");
        match self
            .xr
            .update(toggle, auto, Instant::now(), runtime::Runtime::new)
        {
            Ok(Some(status)) => self.notice(format!("OpenXR: {status}")),
            Ok(None) => {}
            Err(error) => {
                eprintln!("OpenXR: {error}");
                self.notice(format!("OpenXR: {error}"));
            }
        }
        if self.xr.active() {
            ctx.request_repaint_after(lifecycle::POLL);
        }
    }

    pub(in crate::ui) fn xr_shutdown(&mut self) {
        self.xr.force_shutdown();
    }
}
