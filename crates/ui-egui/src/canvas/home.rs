//! Home has its own page in the window shell. It does not own a document or dock layout.
mod folders;

use super::{Ui, VectorcraftApp, json};
use craft::behavior::{IconId, MotionMode};
use craft::ui::buttons::{Button, ButtonOutput};
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, Sizing};
use craft::ui::pickers::Select;
use craft::ui::primitives::HAlign;
use craft::ui::runtime::env::{Env, with_env};
use craft::ui::shell::{RecentSort, RecentView};
use craft::ui::style::Variant;
use std::path::{Path, PathBuf};

pub(super) fn home(app: &mut VectorcraftApp, ui: &mut Ui, rect: egui::Rect) {
    let mut page = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let gutter = (rect.width() * 0.055).clamp(12., 64.);
    let width = (rect.width() - 2. * gutter).clamp(1., 990.);
    with_env(
        &mut page,
        |env| env.motion = Some(MotionMode::Off),
        |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("vivid-project-home", folders::current_path(ui))).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(width.min(ui.available_width()), 0.), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.add_space(gutter * 0.7);
                        if ui.available_width() >= 480. {
                            ui.horizontal(|ui| {
                                title(ui);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| actions(app, ui));
                            });
                        } else {
                            title(ui);
                            ui.horizontal_wrapped(|ui| actions(app, ui));
                        }
                        if !app.opening.pending.is_empty() {
                            ui.label(tl!("Opening project…"));
                        }
                        ui.add_space(Env::of(ui).tokens.space.gap.section);
                        if !app.session.documents().is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(tl!("Open documents"));
                                let mut active = None;
                                for (index, doc) in app.session.documents().iter().enumerate() {
                                    let title = doc.title();
                                    let label = if doc.is_dirty() { format!("{title} *") } else { title };
                                    if Button::new(label).id_salt(doc.uid).show(ui).clicked() {
                                        active = Some(index);
                                    }
                                }
                                if let Some(index) = active {
                                    crate::chrome::show_document(app, index);
                                }
                            });
                            ui.add_space(12.);
                        }
                        ui.separator();
                        if !folders::browser(app, ui) {
                            recent(app, ui);
                            if !crate::io::is_web(app) {
                                ui.add_space(Env::of(ui).tokens.space.gap.section);
                                ui.separator();
                                folders::locations(app, ui);
                            }
                        }
                        ui.add_space(28.);
                    });
                });
            });
        },
    );
}

fn title(ui: &mut Ui) {
    ui.heading(egui::RichText::new(tl!("Projects")).font(crate::theme::semibold(Env::of(ui).tokens.typography.display.size)));
}

fn actions(app: &mut VectorcraftApp, ui: &mut Ui) {
    if Button::new(tl!("New project…")).icon(IconId::new("plus")).variant(Variant::PRIMARY).show(ui).clicked() {
        let _ = app.run("file.newDialog", json!({}));
    }
    if Button::new(tl!("Open file…")).icon(IconId::new("folder-open")).show(ui).clicked() {
        let _ = app.run("file.open", json!({}));
    }
}

fn file_button(ui: &mut Ui, path: &Path, folder: bool, detail: Option<&str>) -> ButtonOutput {
    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
    let mut button = Button::new(name.to_string())
        .id_salt(path)
        .variant(if folder { Variant::SECONDARY } else { Variant::GHOST })
        .icon(IconId::new(if folder { "folder" } else { "file" }))
        .sizing(Sizing::FillWidth)
        .align(HAlign::Start)
        .tooltip(path.display().to_string());
    if let Some(detail) = detail {
        button = button.detail(detail.to_owned());
    }
    button.show(ui)
}

fn recent(app: &mut VectorcraftApp, ui: &mut Ui) {
    let mut files: Vec<PathBuf> =
        crate::io::recent_files(app).iter().filter(|p| vectorcraft_engine::file_access::check_read(p).is_ok()).map(PathBuf::from).collect();
    ui.add_space(14.);
    ui.horizontal_wrapped(|ui| {
        ui.heading(tl!("Recent projects"));
        if files.len() > 1 {
            ui.add_space(10.);
            let orders = [Entry::new(RecentSort::Opened, tl!("Last opened")), Entry::new(RecentSort::Name, tl!("Name"))];
            Select::new(tl!("Sort recent projects"), Bind::bound(&mut app.ui.home_sort), &orders).show(ui);
            ui.selectable_value(&mut app.ui.home_view, RecentView::List, tl!("List"));
            ui.selectable_value(&mut app.ui.home_view, RecentView::Grid, tl!("Grid"));
        }
    });
    ui.add_space(8.);
    if files.is_empty() {
        ui.weak(tl!("Projects you open will appear here."));
        return;
    }
    if app.ui.home_sort == RecentSort::Name {
        files.sort_by_cached_key(|p| (p.file_name().unwrap_or_default().to_string_lossy().to_lowercase(), p.clone()));
    }
    let columns = if app.ui.home_view == RecentView::Grid && ui.available_width() >= 540. { 2 } else { 1 };
    for chunk in files.chunks(columns) {
        ui.columns(columns, |cells| {
            for (cell, path) in cells.iter_mut().zip(chunk) {
                let folder = path.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
                let row = file_button(cell, path, false, Some(&folder));
                if row.clicked() {
                    let _ = crate::io::open_reporting(app, &path.to_string_lossy());
                }
                row.context_menu(|ui| {
                    if ui.button(tl!("Show in Finder")).clicked() {
                        if let Err(e) = crate::io::reveal_path(app, &path.to_string_lossy()) {
                            app.status(e);
                        }
                        ui.close();
                    }
                    if ui.button(tl!("Remove from recent projects")).clicked() {
                        app.ui.recent_files.retain(|p| Path::new(p) != path);
                        ui.close();
                    }
                    if ui.button(tl!("Clear recent projects")).clicked() {
                        let _ = app.run("file.clearRecent", json!({}));
                        ui.close();
                    }
                });
            }
        });
    }
}
