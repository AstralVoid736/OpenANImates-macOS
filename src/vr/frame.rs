//! Order the native frame calls independently of the session lifecycle.
use super::{tracking::HeadPose, xr};

pub(super) trait FrameTarget {
    fn begin_frame(&mut self) -> xr::Result<()>;
    fn sample_head(&mut self, time: xr::Time) -> xr::Result<Option<HeadPose>>;
    fn end_frame(&mut self, time: xr::Time) -> xr::Result<()>;
    fn trace_head(&mut self, time: xr::Time, pose: Option<HeadPose>);

    fn submit_frame(&mut self, time: xr::Time, should_render: bool) -> xr::Result<()> {
        self.begin_frame()?;
        // A locate error must not skip end_frame. Keep stderr outside the frame.
        let sample = should_render.then(|| self.sample_head(time));
        self.end_frame(time)?;
        if let Some(result) = sample {
            self.trace_head(time, result?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xr::sys::Result as Error;

    #[derive(Debug, Copy, Clone, PartialEq)]
    enum Call {
        Begin,
        Sample(xr::Time),
        End(xr::Time),
        Trace(xr::Time),
    }
    use Call::*;

    #[derive(Default)]
    struct Target {
        calls: Vec<Call>,
        fail: Option<Call>,
    }

    impl Target {
        fn record(&mut self, call: Call) -> xr::Result<()> {
            self.calls.push(call);
            if self.fail == Some(call) {
                return Err(Error::ERROR_RUNTIME_FAILURE);
            }
            Ok(())
        }
    }

    impl FrameTarget for Target {
        fn begin_frame(&mut self) -> xr::Result<()> {
            self.record(Begin)
        }
        fn sample_head(&mut self, time: xr::Time) -> xr::Result<Option<HeadPose>> {
            self.record(Sample(time))?;
            Ok(None)
        }
        fn end_frame(&mut self, time: xr::Time) -> xr::Result<()> {
            self.record(End(time))
        }
        fn trace_head(&mut self, time: xr::Time, _: Option<HeadPose>) {
            self.calls.push(Trace(time));
        }
    }

    #[test]
    fn same_display_time_and_trace_only_after_end() {
        let t = xr::Time::from_nanos(123456);
        let mut target = Target::default();
        target.submit_frame(t, true).unwrap();
        assert_eq!(target.calls, [Begin, Sample(t), End(t), Trace(t)]);
    }

    #[test]
    fn skipped_render_still_ends_without_tracking() {
        let t = xr::Time::from_nanos(123456);
        let mut target = Target::default();
        target.submit_frame(t, false).unwrap();
        assert_eq!(target.calls, [Begin, End(t)]);
    }

    #[test]
    fn each_successful_begin_has_one_end_even_when_locate_fails() {
        let t = xr::Time::from_nanos(123456);
        for fail in [Begin, Sample(t), End(t)] {
            let mut target = Target {
                fail: Some(fail),
                ..Default::default()
            };
            assert_eq!(
                target.submit_frame(t, true),
                Err(Error::ERROR_RUNTIME_FAILURE)
            );
            if fail == Begin {
                assert_eq!(target.calls, [Begin]);
            } else {
                assert_eq!(target.calls, [Begin, Sample(t), End(t)]);
            }
        }
    }
}
