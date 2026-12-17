//! Stereo diagnostics on the worker's private, current WGL context.
use super::{grid::Grid, xr, Result};
use eframe::glow::{self, HasContext};
use std::{io::Write, num::NonZeroU32, ptr};
use windows_sys::{
    core::w,
    Win32::{
        Graphics::OpenGL::{wglGetCurrentContext, wglGetProcAddress},
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
    },
};

pub(super) struct Diagnostic {
    gl: glow::Context,
    grid: Option<Grid>,
    fbo: glow::NativeFramebuffer,
    failure: Option<(usize, u32, u32)>,
}

impl Diagnostic {
    pub(super) fn new(show_grid: bool) -> Result<Self> {
        // opengl32 is already linked. WGL only resolves extension / newer entry points.
        unsafe {
            let dll = GetModuleHandleW(w!("opengl32.dll"));
            if dll.is_null() || wglGetCurrentContext().is_null() {
                return Err("Missing current WGL context".into());
            }
            let gl = glow::Context::from_loader_function_cstr(|name| {
                let name = name.as_ptr().cast();
                wglGetProcAddress(name)
                    .filter(|f| !matches!(*f as usize as isize, -1..=3))
                    .or_else(|| GetProcAddress(dll, name))
                    .map_or(ptr::null(), |f| f as *const _)
            });
            let fbo = gl.create_framebuffer()?;
            let mut diagnostic = Self {
                grid: None,
                gl,
                fbo,
                failure: None,
            };
            if show_grid {
                diagnostic.grid = Some(Grid::new(&diagnostic.gl)?);
            }
            Ok(diagnostic)
        }
    }

    pub(super) fn uses_camera(&self) -> bool {
        self.grid.is_some()
    }

    pub(super) fn render(
        &mut self,
        eye: usize,
        texture: u32,
        extent: xr::Extent2Di,
        srgb: bool,
        vp: glam::Mat4,
    ) -> xr::Result<()> {
        let error = xr::sys::Result::ERROR_RUNTIME_FAILURE;
        let texture = glow::NativeTexture(NonZeroU32::new(texture).ok_or(error)?);
        let gl = &self.gl;
        // Only the acquired image is attached. No references survive release_image.
        unsafe {
            let depth = self
                .grid
                .as_mut()
                .map(|grid| grid.depth(gl, eye, extent))
                .transpose()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                depth,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            );
            let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if status == glow::FRAMEBUFFER_COMPLETE {
                gl.viewport(0, 0, extent.width, extent.height);
                gl.disable(glow::SCISSOR_TEST);
                gl.color_mask(true, true, true, true);
                if srgb {
                    gl.enable(glow::FRAMEBUFFER_SRGB)
                } else {
                    gl.disable(glow::FRAMEBUFFER_SRGB)
                }
                if let Some(grid) = &self.grid {
                    grid.draw(gl, vp);
                } else {
                    if eye == 0 {
                        gl.clear_color(0.02, 0.12, 0.24, 1.0);
                    } else {
                        gl.clear_color(0.24, 0.09, 0.02, 1.0);
                    }
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
            }
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::DEPTH_ATTACHMENT,
                glow::RENDERBUFFER,
                None,
            );
            gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                None,
                0,
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.flush();
            let code = gl.get_error();
            if code != glow::NO_ERROR || status != glow::FRAMEBUFFER_COMPLETE {
                self.failure = Some((eye, code, status));
                return Err(error);
            }
        }
        Ok(())
    }
}

impl Drop for Diagnostic {
    fn drop(&mut self) {
        // Wait for outstanding writes before destroying the runtime's swapchains.
        unsafe {
            self.gl.finish();
            if let Some(grid) = self.grid.take() {
                grid.destroy(&self.gl);
            }
            self.gl.delete_framebuffer(self.fbo);
        }
        if let Some((eye, code, status)) = self.failure {
            let _ = writeln!(
                std::io::stderr(),
                "OpenXR: eye {eye}, GL error {code:#x}, framebuffer status {status:#x}"
            );
        }
    }
}
