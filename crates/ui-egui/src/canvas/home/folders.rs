//! The library holds shortcuts to real folders. Only the directory the user visits is read.
use super::{Path, PathBuf, Ui, VectorcraftApp};
use craft::host::PickRequest;
use std::sync::{Arc, OnceLock};
use vectorcraft_engine::{cmd::fileio, file_access};

#[derive(Clone)]
pub(super) struct Directory {
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) entries: Arc<OnceLock<Result<Vec<Entry>, String>>>,
}

pub(super) struct Entry {
    pub(super) path: PathBuf,
    pub(super) folder: bool,
    pub(super) modified: Option<std::time::SystemTime>,
}

fn key() -> egui::Id {
    egui::Id::unique("vivid-home-directory")
}

pub(super) fn current(ui: &Ui) -> Option<Directory> {
    ui.data_mut(|m| m.get_temp::<Directory>(key())).filter(|d| file_access::check_read(&d.path.to_string_lossy()).is_ok())
}

pub(super) fn visit(app: &VectorcraftApp, ctx: &egui::Context, root: PathBuf, path: PathBuf) {
    let dir = Directory { root, path, entries: Arc::default() };
    let read_path = dir.path.clone();
    let result_slot = Arc::downgrade(&dir.entries);
    ctx.data_mut(|m| m.insert_temp(key(), dir));
    let wake = ctx.clone();
    let scope = file_access::ScopeHandle::capture();
    app.jobs().spawn(
        "home-project-folder",
        Box::new(move || {
            let result = scope.run(|| list(&read_path, || result_slot.strong_count() == 0));
            if let Some(slot) = result_slot.upgrade() {
                let _ = slot.set(result);
                wake.request_repaint();
            }
        }),
    );
}

fn list(path: &Path, cancelled: impl Fn() -> bool) -> Result<Vec<Entry>, String> {
    file_access::check_read(&path.to_string_lossy())?;
    let extensions = fileio::open_extensions();
    let mut rows = Vec::new();
    for e in std::fs::read_dir(path).map_err(|e| e.to_string())? {
        if cancelled() {
            break;
        }
        let e = e.map_err(|e| e.to_string())?;
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = e.path();
        if file_access::check_read(&path.to_string_lossy()).is_err() {
            continue;
        }
        let Ok(meta) = path.metadata() else { continue };
        if meta.is_dir()
            || (meta.is_file() && path.extension().and_then(|x| x.to_str()).is_some_and(|x| extensions.iter().any(|ext| x.eq_ignore_ascii_case(ext))))
        {
            rows.push(Entry { path, folder: meta.is_dir(), modified: meta.modified().ok() });
        }
    }
    rows.sort_by_cached_key(|e| (!e.folder, e.path.file_name().unwrap_or_default().to_string_lossy().to_lowercase(), e.path.clone()));
    Ok(rows)
}

pub(super) fn leave(ui: &Ui) {
    ui.data_mut(|m| m.remove::<Directory>(key()));
}

pub(super) fn add(app: &mut VectorcraftApp) {
    crate::file_asks::ask(app, PickRequest::folder("home-project-folder"), crate::file_asks::Owner::Free, |app, answer| {
        if let Some(path) = answer.first_path() {
            file_access::check_read(&path.to_string_lossy())?;
            if !app.ui.project_folders.contains(&path) {
                app.ui.project_folders.push(path);
            }
        }
        Ok(serde_json::Value::Null)
    });
}

pub(super) fn locations(app: &VectorcraftApp) -> Vec<PathBuf> {
    let mut locations = app.ui.project_folders.clone();
    for p in crate::io::recent_files(app) {
        if let Some(parent) = Path::new(p).parent().filter(|p| p.is_absolute())
            && !locations.iter().any(|p| p == parent)
        {
            locations.push(parent.to_owned());
        }
    }
    locations.retain(|p| file_access::check_read(&p.to_string_lossy()).is_ok());
    locations
}
