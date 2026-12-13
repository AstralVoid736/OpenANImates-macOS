//! Only the development build looks at the source tree. No polling outside Room::show.
use super::{actions, interior, render, russian, settings::Settings, Room};
use std::{
    fs,
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime},
};

type Stamp = (SystemTime, u64);
const MODEL: &str = "assets/studio.glb";
const ATLASES: [&str;4] = ["assets/studio.png","assets/finishes.png","assets/editions.png","assets/kitchen.png"];

#[derive(Clone, PartialEq)]
struct Snapshot {
    model: Stamp,
    furniture: Option<Stamp>,
    atlases: [Stamp;4],
    shaders: [Stamp; 2],
    settings: Stamp,
    actions: Vec<(PathBuf, Stamp)>,
}

impl Snapshot {
    fn scan(root: &Path) -> Result<Self, String> {
        let stamp = |path: &Path| {
            root.join(path).metadata().and_then(|m| Ok((m.modified()?, m.len())))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        let mut actions = Vec::new();
        for entry in fs::read_dir(root.join("actions")).map_err(|e| format!("actions: {e}"))? {
            let item = entry.map_err(|e| e.to_string())?;
            let path = Path::new("actions").join(item.file_name());
            if path.extension().is_some_and(|ext| ext == "json") && item.file_type().map_err(|e| e.to_string())?.is_file() {
                let info = stamp(&path)?;
                actions.push((path, info));
            }
        }
        actions.sort();
        let [studio,finishes,editions,kitchen]=ATLASES.map(|file| stamp(Path::new(file)));
        Ok(Self {
            model: stamp(Path::new(MODEL))?, atlases: [studio?,finishes?,editions?,kitchen?],
            furniture:root.join("furniture.json").exists().then(||stamp(Path::new("furniture.json"))).transpose()?,
            shaders: [stamp(Path::new("room.vert"))?, stamp(Path::new("room.frag"))?],
            settings: stamp(Path::new("room.json"))?, actions,
        })
    }

    fn load(&self, root: &Path, old: Option<&Self>) -> Result<Batch, String> {
        let read = |file: &Path| fs::read(root.join(file)).map_err(|e| format!("{}: {e}", file.display()));
        let mut batch = Batch::default();
        if old.is_none_or(|o| o.settings != self.settings) {
            batch.settings = Some(Settings::parse(&read(Path::new("room.json"))?)
                .map_err(|e| format!("room.json: {e}"))?);
        }
        if old.is_none_or(|o| o.actions != self.actions) {
            let mut scripts = Vec::new();
            for (file, _) in &self.actions {
                actions::append(&mut scripts, &read(file)?).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            batch.scripts = Some(scripts);
        }
        if old.is_none_or(|o| o.shaders != self.shaders) {
            let shader = |file: &str| fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
            batch.assets.shaders = Some((shader("room.vert")?, shader("room.frag")?));
        }
        if old.is_none_or(|o| o.model != self.model || o.furniture!=self.furniture) {
            let furniture=if self.furniture.is_some() {read(Path::new("furniture.json"))?} else {b"{}".to_vec()};
            batch.assets.scene = Some(interior::Scene::load(&read(Path::new(MODEL))?,&furniture)
                .map_err(|e| format!("{MODEL}: {e}"))?);
        }
        for (i,path) in ATLASES.into_iter().enumerate() {
            if old.is_none_or(|o| o.atlases[i] != self.atlases[i]) {
                batch.assets.atlases[i] = Some(render::Update::texture(&read(Path::new(path))?)
                    .map_err(|e| format!("{path}: {e}"))?);
            }
        }
        Ok(batch)
    }
}

#[derive(Default)]
struct Batch {
    settings: Option<Settings>,
    scripts: Option<Vec<actions::Script>>,
    assets: render::Update,
}

pub(super) struct Watcher {
    root: PathBuf,
    next_scan: Instant,
    observed: Option<Snapshot>,
    attempted: Option<Snapshot>,
    applied: Option<Snapshot>,
    loading: Option<JoinHandle<Result<Batch, String>>>,
    force: bool,
    error: Option<String>,
}

impl Default for Watcher {
    fn default() -> Self {
        let root = std::env::var_os("OPENANIMATES_ROOM_DIR").map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desktop/game"));
        Self { root, next_scan: Instant::now(), observed: None, attempted: None, applied: None,
            loading: None, force: false, error: None }
    }
}

impl Watcher {
    fn poll(&mut self, force: bool) -> Result<Option<Batch>, String> {
        self.force |= force;
        if let Some(worker) = &self.loading {
            if !worker.is_finished() { return Ok(None); }
        } else if !self.force && Instant::now() < self.next_scan {
            return Ok(None);
        }
        self.next_scan = Instant::now() + Duration::from_millis(250);
        let done = self.loading.take();
        let force = std::mem::take(&mut self.force);
        let current = Snapshot::scan(&self.root).map_err(|error| {
            // A replace-by-rename can briefly remove a watched path while a load finishes.
            self.attempted = None;
            error
        })?;
        // Ignore partial saves and superseded results, including edits made while decoding a GLB.
        if !force && self.observed.as_ref() == Some(&current) {
            if let Some(worker) = done {
                return worker.join().map_err(|_| "Room asset decoder panicked".to_owned())?.map(Some);
            }
            if self.attempted.as_ref() == Some(&current) { return Ok(None); }
        } else {
            let first = self.observed.is_none();
            self.observed = Some(current.clone());
            self.attempted = None;
            if !first && !force { return Ok(None); }
        }
        let root = self.root.clone();
        let previous = if force { None } else { self.applied.clone() };
        self.attempted = Some(current.clone());
        self.loading = Some(thread::Builder::new().name("room-loader".into())
            .spawn(move || current.load(&root, previous.as_ref())).map_err(|e| e.to_string())?);
        Ok(None)
    }
}

impl Room {
    pub(super) fn reload_room(&mut self, frame: &eframe::Frame, force: bool) {
        let result = self.reload.poll(force).and_then(|batch| {
            let Some(batch) = batch else { return Ok(()) };
            let assets = batch.assets;
            if assets.shaders.is_some() || assets.atlases.iter().any(Option::is_some) || assets.scene.is_some() {
                self.renderer.install(frame.gl().ok_or("missing OpenGL context")?, assets)?;
            }
            if let Some(settings) = batch.settings { self.settings = settings; }
            if let Some(scripts) = batch.scripts {
                self.scripts = scripts;
                self.wheel = None;
            }
            let notify = self.reload.applied.is_some() || self.reload.error.is_some();
            self.reload.applied = self.reload.attempted.clone();
            self.reload.error = None;
            if notify {
                self.notice(if russian() { "Комната обновлена" } else { "Room reloaded" }.into());
            }
            Ok(())
        });
        if let Err(e) = result {
            if self.reload.error.as_ref() != Some(&e) || force {
                eprintln!("Room reload ({}): {e}", self.reload.root.display());
                let message: String = e.lines().next().unwrap_or(&e).chars().take(100).collect();
                let prefix = if russian() { "Ошибка обновления" } else { "Reload failed" };
                self.notice(format!("{prefix} · {message}"));
                self.reload.error = Some(e);
            }
        }
    }
}
