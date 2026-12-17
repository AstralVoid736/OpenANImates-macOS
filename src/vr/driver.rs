use super::lifecycle::{Backend, Phase, SessionAction, EXIT_LIMIT, POLL, READY_LIMIT};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

enum Command {
    Stop(Instant),
    Abort,
}
struct Worker {
    handle: JoinHandle<Result<(), String>>,
    commands: Sender<Command>,
    started: Receiver<()>,
    stopping: Option<Instant>,
    warned: bool,
    ready_by: Option<Instant>,
}

#[derive(Default)]
pub(crate) struct Driver {
    worker: Option<Worker>,
    startup_checked: bool,
}

impl Driver {
    pub(super) fn active(&self) -> bool {
        self.worker.is_some()
    }

    pub(super) fn request_shutdown(&mut self, now: Instant) {
        if let Some(worker) = &mut self.worker {
            if worker.stopping.is_none() {
                let deadline = now + EXIT_LIMIT;
                worker.stopping = Some(deadline);
                let _ = worker.commands.send(Command::Stop(deadline));
            }
        }
    }

    pub(crate) fn leave(&mut self) {
        self.startup_checked = false;
        self.request_shutdown(Instant::now());
    }

    pub(super) fn force_shutdown(&mut self) {
        if let Some(worker) = &self.worker {
            let _ = worker.commands.send(Command::Abort);
        }
    }

    pub(super) fn update<B, F, E>(
        &mut self,
        toggle: bool,
        auto: bool,
        now: Instant,
        create: F,
    ) -> Result<Option<&'static str>, String>
    where
        B: Backend,
        B::Error: std::fmt::Display,
        E: std::fmt::Display,
        F: FnOnce() -> Result<B, E> + Send + 'static,
    {
        let start = toggle || (!self.startup_checked && auto);
        // A quick re-entry may still be waiting for the old session to close.
        if toggle || self.worker.is_none() {
            self.startup_checked = true;
        }
        if self.worker.as_ref().is_some_and(|w| w.handle.is_finished()) {
            let worker = self.worker.take().unwrap();
            let result = worker
                .handle
                .join()
                .map_err(|_| "Session worker panicked".to_owned())?;
            if !start {
                result?;
                return Ok(Some("Session closed"));
            }
            if let Err(e) = result {
                eprintln!("OpenXR: {e}");
            }
        }
        let Some(worker) = &mut self.worker else {
            if !start {
                return Ok(None);
            }
            let (commands, rx) = mpsc::channel();
            let (tx, started) = mpsc::channel();
            let limit = now + READY_LIMIT;
            // Only the factory crosses threads. WGL handles stay on their owner thread.
            let handle = thread::Builder::new()
                .name("openxr".into())
                .spawn(move || {
                    let backend = create().map_err(|e| e.to_string())?;
                    run(backend, rx, tx, limit)
                })
                .map_err(|e| e.to_string())?;
            self.startup_checked = true;
            self.worker = Some(Worker {
                handle,
                commands,
                started,
                stopping: None,
                warned: false,
                ready_by: Some(limit),
            });
            return Ok(Some("Connecting… F9 to cancel"));
        };
        if let Some(deadline) = worker.stopping {
            if now >= deadline && !worker.warned {
                worker.warned = true;
                return Ok(Some(
                    "Runtime still busy. Desktop controls remain available.",
                ));
            }
            return Ok(toggle.then_some("Waiting for the previous session to close"));
        }
        if toggle {
            self.request_shutdown(now);
            return Ok(Some("Closing…"));
        }
        if worker.started.try_recv().is_ok() {
            worker.ready_by = None;
            return Ok(Some("Session running"));
        }
        if worker.ready_by.is_some_and(|t| now >= t) {
            self.request_shutdown(now);
            return Ok(Some("Headset connection timed out"));
        }
        Ok(None)
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.force_shutdown();
    }
}

fn run<B: Backend>(
    mut backend: B,
    rx: Receiver<Command>,
    started: Sender<()>,
    ready_by: Instant,
) -> Result<(), String>
where
    B::Error: std::fmt::Display,
{
    let mut started = Some(started);
    let mut phase = Phase::Waiting;
    let mut delay = Duration::ZERO;
    let mut deadline = None;
    loop {
        match rx.recv_timeout(delay) {
            Ok(Command::Abort) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Ok(Command::Stop(t)) => deadline = Some(t),
            Err(RecvTimeoutError::Timeout) => {}
        }
        let now = Instant::now();
        if started.is_some() && deadline.is_none() && now >= ready_by {
            return Err("Headset connection timed out".into());
        }
        let action = phase
            .tick(&mut backend, deadline, now)
            .map_err(|e| e.to_string())?;
        delay = match action {
            SessionAction::Close => return Ok(()),
            SessionAction::PollLater => POLL,
            SessionAction::PollAgain => Duration::ZERO,
            SessionAction::NextFrame => {
                backend.frame().map_err(|e| e.to_string())?;
                if let Some(tx) = started.take() {
                    let _ = tx.send(());
                }
                Duration::ZERO
            }
        };
    }
}
