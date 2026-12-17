use super::{
    glow,
    graphics::{self, Graphics},
    xr, Duration, Instant, Phase, Result, Step,
};

const STEREO: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;

pub(super) struct Runtime {
    pub(super) phase: Phase,
    blend: xr::EnvironmentBlendMode,
    waiter: xr::FrameWaiter,
    stream: xr::FrameStream<xr::OpenGL>,
    session: xr::Session<xr::OpenGL>,
    instance: xr::Instance,
    // Rust drops fields in declaration order. Keep WGL alive through xrDestroySession.
    graphics: Graphics,
}

impl Runtime {
    pub(super) fn new(gl: &glow::Context) -> Result<Self> {
        let entry = xr::Entry::linked(&())?;
        if !entry.enumerate_extensions()?.khr_opengl_enable {
            return Err("Runtime lacks XR_KHR_opengl_enable".into());
        }
        let mut extensions = xr::ExtensionSet::default();
        extensions.khr_opengl_enable = true;
        let instance = entry.create_instance(
            &xr::ApplicationInfo {
                application_name: "OpenANImates",
                application_version: 1,
                engine_name: "OpenANImates",
                engine_version: 1,
                api_version: xr::Version::new(1, 0, 0),
            },
            &extensions,
            &[],
            &(),
        )?;
        let system = match instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY) {
            Err(xr::sys::Result::ERROR_FORM_FACTOR_UNAVAILABLE) => {
                return Err("Connect a PC VR headset and press F9 to retry".into())
            }
            other => other?,
        };
        let modes = instance.enumerate_environment_blend_modes(system, STEREO)?;
        let blend = modes
            .iter()
            .copied()
            .find(|m| *m == xr::EnvironmentBlendMode::OPAQUE)
            .or_else(|| modes.first().copied())
            .ok_or("No stereo blend mode")?;
        let req = instance.graphics_requirements::<xr::OpenGL>(system)?;
        let graphics = Graphics::new(gl, req.min_api_version_supported)?;
        let (session, waiter, stream) = {
            let _guard = graphics.bind()?;
            let (h_dc, h_glrc) = graphics::current_handles()?;
            // Both handles belong to the current WGL context retained by Graphics or eframe.
            unsafe {
                instance.create_session::<xr::OpenGL>(
                    system,
                    &xr::opengl::SessionCreateInfo::Windows { h_dc, h_glrc },
                )?
            }
        };
        Ok(Self {
            phase: Phase::Waiting,
            blend,
            waiter,
            stream,
            session,
            instance,
            graphics,
        })
    }

    pub(super) fn tick(&mut self, toggle: bool) -> Result<bool> {
        let _guard = self.graphics.bind()?;
        let mut buffer = xr::EventDataBuffer::new();
        while let Some(event) = self.instance.poll_event(&mut buffer)? {
            let state = match event {
                xr::Event::InstanceLossPending(_) => {
                    self.phase = Phase::Waiting;
                    return Ok(false);
                }
                xr::Event::SessionStateChanged(e) => e.state(),
                _ => continue,
            };
            eprintln!("OpenXR: {state:?}");
            match self.phase.event(state) {
                Step::Start => {
                    self.session.begin(STEREO)?;
                    self.phase = Phase::Running;
                }
                Step::End => {
                    self.phase = Phase::Waiting;
                    self.session.end()?;
                    return Ok(false);
                }
                Step::Close => {
                    self.phase = Phase::Waiting;
                    return Ok(false);
                }
                _ => {}
            }
        }
        let now = Instant::now();
        match self.phase.control(toggle, now) {
            Step::RequestExit => {
                self.session.request_exit()?;
                self.phase = Phase::Exiting(now + Duration::from_secs(2));
            }
            Step::Close => return Ok(false),
            _ => {}
        }
        if self.phase != Phase::Waiting {
            // Complete each frame even when no projection layer is available yet.
            let frame = self.waiter.wait()?;
            self.stream.begin()?;
            self.stream
                .end(frame.predicted_display_time, self.blend, &[])?;
        }
        Ok(true)
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if self.phase == Phase::Running {
            let _ = self.session.request_exit();
        }
    }
}
