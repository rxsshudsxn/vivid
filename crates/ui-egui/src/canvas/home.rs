//! The Home file library has its own navigation and a single scrolling collection.
mod cards;
mod folders;

use super::{Ui, VectorcraftApp, json};
use craft::behavior::{IconId, MotionMode};
use craft::ui::buttons::{Button, ToggleButton};
use craft::ui::contract::{Bind, Entry as Choice, Props as _, Show as _, Sizing};
use craft::ui::pickers::Select;
use craft::ui::primitives::HAlign;
use craft::ui::runtime::env::{Env, with_env};
use craft::ui::shell::{RecentSort, RecentView};
use craft::ui::style::Variant;
use folders::{Directory, Entry};
use std::path::{Path, PathBuf};
use vectorcraft_engine::file_access;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
enum Section {
    #[default]
    Files,
    Recent,
    Folders,
}
impl Section {
    fn label(self) -> String {
        match self {
            Self::Files => tl!("All projects"),
            Self::Recent => tl!("Recent projects"),
            Self::Folders => tl!("Project folders"),
        }
        .to_string()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
enum Kind {
    #[default]
    All,
    Documents,
    Native,
    Pdf,
    Svg,
    Folders,
}
#[derive(Clone, Default)]
struct Library {
    section: Section,
    query: String,
    kind: Kind,
    location: Option<PathBuf>,
}

pub(super) fn home(app: &mut VectorcraftApp, ui: &mut Ui, rect: egui::Rect) {
    let mut page = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let key = egui::Id::unique("vivid-home-library");
    let mut state: Library = ui.data_mut(|d| d.get_temp(key)).unwrap_or_default();
    with_env(
        &mut page,
        |env| env.motion = Some(MotionMode::Off),
        |ui| {
            let wide = rect.width() >= 700.;
            let mut body = rect;
            if wide {
                let mut rail = rect;
                rail.max.x = rail.min.x + (rect.width() * 0.16).clamp(156., 212.);
                body.min.x = rail.right() + 1.;
                ui.painter().rect_filled(rail, 0., ui.visuals().panel_fill);
                ui.painter().vline(rail.right(), rail.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
                let mut side = region(ui, rail.shrink2(egui::vec2(10., 16.)), "navigation");
                egui::ScrollArea::vertical().id_salt("home-rail").show(&mut side, |ui| navigation(app, ui, &mut state, true));
            }
            let pad = if wide { 18. } else { 10. };
            let mut body = region(ui, body.shrink2(egui::vec2(pad, 12.)), "files");
            if !wide {
                body.horizontal_wrapped(|ui| navigation(app, ui, &mut state, false));
            }
            let dir = folders::current(&body);
            let path = dir.as_ref().map(|dir| &dir.path);
            if state.location.as_ref() != path {
                state.location = path.cloned();
                state.query.clear();
                state.kind = Kind::All;
            }
            let title = |app: &VectorcraftApp, ui: &mut Ui| {
                if let Some(dir) = &dir {
                    breadcrumbs(app, ui, dir);
                } else {
                    ui.heading(state.section.label());
                }
            };
            if body.available_width() >= 600. {
                body.horizontal(|ui| {
                    let w = (ui.available_width() - 260.).max(80.);
                    ui.allocate_ui_with_layout(egui::vec2(w, 0.), egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true), |ui| {
                        title(app, ui)
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| project_actions(app, ui));
                });
            } else {
                body.horizontal_wrapped(|ui| title(app, ui));
                body.horizontal_wrapped(|ui| project_actions(app, ui));
            }
            if !app.opening.pending.is_empty() {
                body.label(tl!("Opening project…"));
            }
            if !wide {
                open_docs(app, &mut body);
            }
            body.add_space(Env::of(&body).tokens.space.gap.section);
            tools(app, &mut body, &mut state, dir.as_ref());
            body.add_space(10.);
            content(app, &mut body, &state, dir.as_ref());
        },
    );
    ui.data_mut(|d| d.insert_temp(key, state));
}
fn project_actions(app: &mut VectorcraftApp, ui: &mut Ui) {
    if Button::new(tl!("New project…")).icon(IconId::new("plus")).variant(Variant::PRIMARY).show(ui).clicked() {
        let _ = app.run("file.newDialog", json!({}));
    }
    if Button::new(tl!("Open file…")).icon(IconId::new("folder-open")).show(ui).clicked() {
        let _ = app.run("file.open", json!({}));
    }
}
fn region(ui: &mut Ui, rect: egui::Rect, id: &str) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.shrink_clip_rect(rect);
    child
}
fn navigation(app: &mut VectorcraftApp, ui: &mut Ui, state: &mut Library, wide: bool) {
    let in_folder = folders::current(ui).is_some();
    for (section, icon) in [(Section::Files, "file"), (Section::Recent, "history"), (Section::Folders, "folder")] {
        if section == Section::Folders && crate::io::is_web(app) {
            continue;
        }
        let mut button = Button::new(section.label())
            .id_salt(("nav", section))
            .icon(IconId::new(icon))
            .variant(if section == state.section && !in_folder { Variant::SECONDARY } else { Variant::GHOST });
        if wide {
            button = button.sizing(Sizing::FillWidth).align(HAlign::Start);
        }
        if button.show(ui).clicked() {
            folders::leave(ui);
            *state = Library { section, ..Default::default() };
        }
    }
    if !crate::io::is_web(app) {
        if wide {
            ui.add_space(12.);
            ui.separator();
        }
        if Button::new(tl!("Add folder…")).icon(IconId::new("plus")).variant(Variant::GHOST).show(ui).clicked() {
            folders::add(app);
        }
    }
    if wide {
        open_docs(app, ui);
    }
}
fn open_docs(app: &mut VectorcraftApp, ui: &mut Ui) {
    if app.session.documents().is_empty() {
        return;
    }
    ui.separator();
    ui.weak(tl!("Open documents"));
    let mut activate = None;
    for (idx, doc) in app.session.documents().iter().enumerate() {
        let title = doc.title();
        let label = if doc.is_dirty() { format!("{title} *") } else { title };
        if Button::new(label).id_salt(doc.uid).variant(Variant::GHOST).show(ui).clicked() {
            activate = Some(idx);
        }
    }
    if let Some(idx) = activate {
        crate::chrome::show_document(app, idx);
    }
}
fn breadcrumbs(app: &VectorcraftApp, ui: &mut Ui, dir: &Directory) {
    if ui.link(tl!("Files")).clicked() {
        folders::leave(ui);
    }
    let mut path = dir.root.clone();
    let mut chain = vec![path.clone()];
    if let Ok(rest) = dir.path.strip_prefix(&dir.root) {
        for part in rest.components() {
            path.push(part);
            chain.push(path.clone());
        }
    }
    for path in chain {
        ui.weak("›");
        let name = cards::name(&path);
        if path == dir.path {
            ui.heading(name);
        } else if ui.link(name).clicked() {
            folders::visit(app, ui.ctx(), dir.root.clone(), path);
        }
    }
}
fn tools(app: &mut VectorcraftApp, ui: &mut Ui, state: &mut Library, dir: Option<&Directory>) {
    ui.horizontal_wrapped(|ui| {
        let kinds = [
            Choice::new(Kind::All, tl!("All types")),
            Choice::new(Kind::Documents, tl!("Documents")),
            Choice::new(Kind::Native, tl!("Vivid projects")),
            Choice::new(Kind::Pdf, "PDF"),
            Choice::new(Kind::Svg, "SVG"),
            Choice::new(Kind::Folders, tl!("Folders")),
        ];
        Select::new(tl!("File type"), Bind::bound(&mut state.kind), &kinds).show(ui);
        if ui.available_width() > 570. {
            ui.add_space(ui.available_width() - 555.);
        }
        let w = (ui.available_width() * 0.28).clamp(100., 210.);
        let (_, rect) = ui.allocate_space(egui::vec2(w, ui.spacing().interact_size.y.max(28.)));
        craft::ui::text::TextField::search(tl!("Search files"), Bind::bound(&mut state.query)).placeholder(tl!("Search files")).show_at(ui, rect);
        let orders = if dir.is_some() {
            vec![Choice::new(RecentSort::Name, tl!("Name")), Choice::new(RecentSort::Created, tl!("Last modified"))]
        } else {
            vec![Choice::new(RecentSort::Opened, tl!("Last opened")), Choice::new(RecentSort::Name, tl!("Name"))]
        };
        if dir.is_some() {
            let key = egui::Id::unique("home-folder-sort");
            let mut order = ui.data_mut(|d| d.get_temp(key)).unwrap_or(RecentSort::Name);
            Select::new(tl!("Sort"), Bind::bound(&mut order), &orders).show(ui);
            ui.data_mut(|d| d.insert_temp(key, order));
        } else {
            Select::new(tl!("Sort"), Bind::bound(&mut app.ui.home_sort), &orders).show(ui);
        }
        for (view, label, icon) in [(RecentView::Grid, tl!("Grid"), "layout-grid"), (RecentView::List, tl!("List"), "list")] {
            if ToggleButton::new(label.to_string(), Bind::given(app.ui.home_view == view))
                .icon(IconId::new(icon))
                .icon_only()
                .tooltip(label)
                .show(ui)
                .events
                .landed()
                .is_some()
            {
                app.ui.home_view = view;
            }
        }
        if let Some(dir) = dir {
            if dir.path != dir.root
                && let Some(parent) = dir.path.parent()
                && Button::new(tl!("Up one folder")).show(ui).clicked()
            {
                folders::visit(app, ui.ctx(), dir.root.clone(), parent.to_owned());
            }
            if ui.button(tl!("Refresh")).clicked() {
                folders::visit(app, ui.ctx(), dir.root.clone(), dir.path.clone());
            }
        }
    });
}
fn content(app: &mut VectorcraftApp, ui: &mut Ui, state: &Library, dir: Option<&Directory>) {
    let mut library = Vec::new();
    let entries = if let Some(dir) = dir {
        match dir.entries.get() {
            Some(Ok(entries)) => entries.as_slice(),
            Some(Err(error)) => {
                ui.label(format!("{} {error}", tl!("Couldn’t read this folder.")));
                return;
            }
            None => {
                ui.label(tl!("Reading folder…"));
                return;
            }
        }
    } else {
        if state.section != Section::Recent && !crate::io::is_web(app) {
            library.extend(folders::locations(app).into_iter().map(|path| Entry { path, folder: true, modified: None }));
        }
        if state.section != Section::Folders {
            library.extend(crate::io::recent_files(app).iter().filter(|p| file_access::check_read(p).is_ok()).map(|p| Entry {
                path: p.into(),
                folder: false,
                modified: None,
            }));
        }
        library.as_slice()
    };
    let query = state.query.trim().to_lowercase();
    let mut shown: Vec<_> = entries
        .iter()
        .filter(|e| match state.kind {
            Kind::All => true,
            Kind::Documents => !e.folder,
            Kind::Native | Kind::Pdf | Kind::Svg => {
                !e.folder
                    && e.path.extension().and_then(|x| x.to_str()).is_some_and(|ext| match state.kind {
                        Kind::Native => vectorcraft_format::is_native_ext(ext),
                        Kind::Pdf => ext.eq_ignore_ascii_case("pdf"),
                        _ => ext.eq_ignore_ascii_case("svg"),
                    })
            }
            Kind::Folders => e.folder,
        })
        .filter(|e| query.is_empty() || cards::name(&e.path).to_lowercase().contains(&query))
        .collect();
    let sort =
        if dir.is_some() { ui.data_mut(|d| d.get_temp(egui::Id::unique("home-folder-sort"))).unwrap_or(RecentSort::Name) } else { app.ui.home_sort };
    if sort == RecentSort::Created {
        shown.sort_by_key(|e| (!e.folder, std::cmp::Reverse(e.modified)));
    } else if sort == RecentSort::Name && dir.is_none() {
        shown.sort_by_cached_key(|e| (!e.folder, cards::name(&e.path).to_lowercase()));
    }
    if shown.is_empty() {
        ui.weak(if !query.is_empty() || state.kind != Kind::All {
            tl!("No matching files or folders.")
        } else if dir.is_some() {
            tl!("No subfolders or supported project files in this folder.")
        } else {
            tl!("Open a project or add a folder to get started.")
        });
        return;
    }
    let grid = app.ui.home_view == RecentView::Grid;
    let gap = ui.spacing().item_spacing.x;
    let width = (ui.available_width() - ui.spacing().scroll.allocated_width()).max(1.);
    let cols = if grid { ((width + gap) / (155. + gap)).floor().max(1.) as usize } else { 1 };
    let cell = (width - (cols - 1) as f32 * gap) / cols as f32;
    let height = if grid { (cell * 0.65).clamp(75., 155.) + 44. } else { 34. };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt(("home-items", dir.map(|d| &d.path), state.section, state.kind, &query, grid))
        .show_rows(ui, height, shown.len().div_ceil(cols), |ui, range| {
            for row in range {
                ui.columns(cols, |cells| {
                    for (cell, entry) in cells.iter_mut().zip(shown.iter().skip(row * cols)) {
                        if file_access::check_read(&entry.path.to_string_lossy()).is_err() {
                            continue;
                        }
                        let item = cards::item(cell, entry, grid, height);
                        if item.clicked() {
                            if entry.folder {
                                folders::visit(app, cell.ctx(), dir.map_or_else(|| entry.path.clone(), |d| d.root.clone()), entry.path.clone());
                            } else {
                                let _ = crate::io::open_reporting(app, &entry.path.to_string_lossy());
                            }
                        }
                        item.context_menu(|ui| {
                            if ui.button(tl!("Show in Finder")).clicked() {
                                if let Err(e) = crate::io::reveal_path(app, &entry.path.to_string_lossy()) {
                                    app.status(e);
                                }
                                ui.close();
                            }
                            if entry.folder && app.ui.project_folders.contains(&entry.path) && ui.button(tl!("Unpin folder")).clicked() {
                                app.ui.project_folders.retain(|p| p != &entry.path);
                                ui.close();
                            }
                            if !entry.folder && dir.is_none() {
                                if ui.button(tl!("Remove from recent projects")).clicked() {
                                    app.ui.recent_files.retain(|p| Path::new(p) != entry.path);
                                    ui.close();
                                }
                                if ui.button(tl!("Clear recent projects")).clicked() {
                                    let _ = app.run("file.clearRecent", json!({}));
                                    ui.close();
                                }
                            }
                        });
                    }
                });
            }
        });
}
