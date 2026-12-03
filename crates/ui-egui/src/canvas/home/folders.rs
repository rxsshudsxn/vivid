//! The library holds shortcuts to real folders. Only the directory the user visits is read.
use super::{Path, PathBuf, Ui, VectorcraftApp, file_button};
use craft::behavior::IconId;
use craft::host::PickRequest;
use craft::ui::buttons::Button;
use craft::ui::contract::Show as _;
use std::sync::{Arc, OnceLock};
use vectorcraft_engine::{cmd::fileio, file_access};

#[derive(Clone)]
struct Directory {
    root: PathBuf,
    path: PathBuf,
    entries: Arc<OnceLock<Result<Vec<Entry>, String>>>,
}

struct Entry {
    path: PathBuf,
    folder: bool,
}

fn key() -> egui::Id {
    egui::Id::unique("vivid-home-directory")
}

fn visit(app: &VectorcraftApp, ctx: &egui::Context, root: PathBuf, path: PathBuf) {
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
            rows.push(Entry { path, folder: meta.is_dir() });
        }
    }
    rows.sort_by_cached_key(|e| (!e.folder, e.path.file_name().unwrap_or_default().to_string_lossy().to_lowercase(), e.path.clone()));
    Ok(rows)
}

pub(super) fn locations(app: &mut VectorcraftApp, ui: &mut Ui) {
    ui.add_space(14.);
    ui.horizontal_wrapped(|ui| {
        ui.heading(tl!("Project folders"));
        if Button::new(tl!("Add folder…")).icon(IconId::new("plus")).show(ui).clicked() {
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
    });
    ui.add_space(8.);
    let mut locations = app.ui.project_folders.clone();
    for p in crate::io::recent_files(app) {
        if let Some(parent) = Path::new(p).parent().filter(|p| p.is_absolute())
            && !locations.iter().any(|p| p == parent)
        {
            locations.push(parent.to_owned());
        }
    }
    locations.retain(|p| file_access::check_read(&p.to_string_lossy()).is_ok());
    if locations.is_empty() {
        ui.weak(tl!("Add a folder to browse its projects here."));
    }
    let columns = if ui.available_width() >= 600. { 2 } else { 1 };
    for chunk in locations.chunks(columns) {
        ui.columns(columns, |cells| {
            for (cell, path) in cells.iter_mut().zip(chunk) {
                let detail = path.parent().map(|p| p.to_string_lossy());
                let row = file_button(cell, path, true, detail.as_deref());
                if row.clicked() {
                    visit(app, cell.ctx(), path.clone(), path.clone());
                }
                if app.ui.project_folders.contains(path) {
                    row.context_menu(|ui| {
                        if ui.button(tl!("Unpin folder")).clicked() {
                            app.ui.project_folders.retain(|p| p != path);
                            ui.close();
                        }
                    });
                }
            }
        });
    }
}

pub(super) fn browser(app: &mut VectorcraftApp, ui: &mut Ui) -> bool {
    let Some(dir) = ui.data_mut(|m| m.get_temp::<Directory>(key())) else { return false };
    if file_access::check_read(&dir.path.to_string_lossy()).is_err() {
        return false;
    }
    ui.add_space(14.);
    ui.horizontal_wrapped(|ui| {
        if ui.button(tl!("All projects")).clicked() {
            ui.data_mut(|m| m.remove::<Directory>(key()));
        }
        if dir.path != dir.root
            && let Some(parent) = dir.path.parent()
            && ui.button(tl!("Up one folder")).clicked()
        {
            visit(app, ui.ctx(), dir.root.clone(), parent.to_owned());
        }
        if ui.button(tl!("Refresh")).clicked() {
            visit(app, ui.ctx(), dir.root.clone(), dir.path.clone());
        }
    });
    ui.add_space(12.);
    ui.heading(dir.path.file_name().unwrap_or(dir.path.as_os_str()).to_string_lossy());
    ui.weak(dir.path.to_string_lossy());
    ui.add_space(10.);
    match dir.entries.get() {
        None => {
            ui.label(tl!("Reading folder…"));
        }
        Some(Err(error)) => {
            ui.label(format!("{} {error}", tl!("Couldn’t read this folder.")));
        }
        Some(Ok(rows)) if rows.is_empty() => {
            ui.weak(tl!("No subfolders or supported project files in this folder."));
        }
        Some(Ok(rows)) => {
            egui::ScrollArea::vertical().id_salt((&dir.path, "entries")).max_height(ui.available_height().max(128.)).show_rows(
                ui,
                ui.spacing().interact_size.y,
                rows.len(),
                |ui, range| {
                    for e in &rows[range] {
                        if file_access::check_read(&e.path.to_string_lossy()).is_ok() && file_button(ui, &e.path, e.folder, None).clicked() {
                            if e.folder {
                                visit(app, ui.ctx(), dir.root.clone(), e.path.clone());
                            } else {
                                let _ = crate::io::open_reporting(app, &e.path.to_string_lossy());
                            }
                        }
                    }
                },
            );
        }
    }
    true
}
