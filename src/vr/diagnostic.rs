//! Color-only diagnostic on the worker's private, current WGL context.
use super::{xr, Result};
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
    fbo: glow::NativeFramebuffer,
    failure: Option<(usize, u32, u32)>,
}

impl Diagnostic {
    pub(super) fn new() -> Result<Self> {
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
            Ok(Self {
                gl,
                fbo,
                failure: None,
            })
        }
    }

    pub(super) fn clear(
        &mut self,
        eye: usize,
        texture: u32,
        extent: xr::Extent2Di,
        srgb: bool,
    ) -> xr::Result<()> {
        let error = xr::sys::Result::ERROR_RUNTIME_FAILURE;
        let texture = glow::NativeTexture(NonZeroU32::new(texture).ok_or(error)?);
        let gl = &self.gl;
        // Only the acquired image is attached. No references survive release_image.
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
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
                if eye == 0 {
                    gl.clear_color(0.02, 0.12, 0.24, 1.0);
                } else {
                    gl.clear_color(0.24, 0.09, 0.02, 1.0);
                }
                gl.clear(glow::COLOR_BUFFER_BIT);
            }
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
