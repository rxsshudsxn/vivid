//! Source-piece selection alongside the production canvas. Filtering only affects visible rows.
use super::*;
use craft::ui::choice::Segmented;
use craft::ui::text::TextField;
use std::collections::BTreeSet;
use vectorcraft_doc::NodeId;
use vectorcraft_geom::Size;

pub(crate) fn name(doc: &Document, id: NodeId) -> String {
    doc.node(id).and_then(|n| n.name.clone()).unwrap_or_else(|| format!("{} {}", tl!("Piece"), id))
}

#[derive(Clone)]
pub(crate) struct Row {
    pub group: NodeId,
    pub name: String,
    pub size: Option<Size>,
    pub copies: usize,
    pub thumbnail: Option<egui::TextureHandle>,
}

/// Existing single-panel jobs keep their own linked proof and source selection.
pub(crate) fn candidates(app: &mut VectorcraftApp, ui: &mut Ui, doc: &Arc<Document>, mut placed: Vec<Row>) {
    type Listing = (Weak<Document>, cancel::CancelToken, Arc<OnceLock<Vec<Row>>>);
    let key = egui::Id::unique("output-candidate-pieces");
    let cached = ui.ctx().data_mut(|m| m.get_temp::<Listing>(key));
    let ready = match cached {
        Some((source, _, ready)) if source.ptr_eq(&Arc::downgrade(doc)) => ready,
        other => {
            if let Some((_, token, _)) = other {
                token.cancel();
            }
            let token = cancel::CancelToken::new();
            let ready = Arc::<OnceLock<Vec<Row>>>::default();
            ui.ctx().data_mut(|m| m.insert_temp(key, (Arc::downgrade(doc), token.clone(), ready.clone())));
            let source = doc.clone();
            let result = ready.clone();
            let ctx = ui.ctx().clone();
            app.jobs().spawn(
                "output-source-groups",
                Box::new(move || {
                    let mut renderer = vectorcraft_render::Renderer::new();
                    let mut rows = Vec::new();
                    for group in prepared::design::sources(&source).unwrap_or_default() {
                        if token.is_cancelled() {
                            return;
                        }
                        rows.push(Row {
                            group,
                            name: name(&source, group),
                            size: prepared::design::bounds(&source, group).ok().map(|b| b.size()),
                            copies: 1,
                            thumbnail: renderer
                                .render_thumbnail(&source, group, 80)
                                .map(|image| ctx.load_texture("Source piece", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR)),
                        });
                    }
                    let _ = result.set(rows);
                    ctx.request_repaint();
                }),
            );
            ready
        }
    };
    if let Some(rows) = ready.get() {
        if placed.is_empty() {
            show(app, ui, rows, None);
        } else {
            let known: BTreeSet<_> = placed.iter().map(|row| row.group).collect();
            placed.extend(rows.iter().filter(|r| !known.contains(&r.group)).cloned().map(|mut row| {
                row.copies = 0;
                row
            }));
            show(app, ui, &placed, None);
        }
    }
}
pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, rows: &[Row], recipe: Option<&prepared::Recipe>) {
    let Some(st) = app.session.active() else { return };
    let doc = st.doc.clone();
    let title = st.title();
    let key = egui::Id::unique(("output-piece-library", st.uid));
    let mut filter = ui.ctx().data_mut(|m| m.get_temp::<String>(key.with("query"))).unwrap_or_default();
    let mut sources = ui.ctx().data_mut(|m| m.get_temp::<bool>(key.with("sources"))).unwrap_or(false);
    let selected =
        if let Some(r) = recipe { piece_controls::canvas_selection(app, ui, &doc, r, None) } else { st.selection.objects.iter().copied().collect() };
    let mut pick = None;
    let mut contents = |ui: &mut Ui| {
        ui.add_space(10.);
        ui.heading(tl!("Job library"));
        ui.add_space(8.);
        let tabs = [Entry::new(false, format!("{} · {}", tl!("Pieces"), rows.len())), Entry::new(true, tl!("Sources").to_owned())];
        Segmented::new(tl!("Library contents"), Bind::bound(&mut sources), &tabs).show(ui);
        ui.separator();
        if sources {
            ui.strong(title.as_str());
            if let Some(board) = recipe.and_then(|r| doc.artboards.iter().find(|b| b.id == r.artboard)) {
                ui.label(&board.name);
                ui.label(size_label(board.rect.size()));
            }
            return;
        }
        use craft::ui::contract::{Props as _, Sizing};
        ui.add_space(6.);
        TextField::search(tl!("Find a piece"), Bind::bound(&mut filter)).placeholder(tl!("Find a piece")).sizing(Sizing::FillWidth).show(ui);
        ui.add_space(4.);
        ui.horizontal(|ui| {
            if Button::new(tl!("Select all")).show(ui).clicked() {
                pick = Some((rows.iter().map(|row| row.group).collect(), false));
            }
            if Button::new(tl!("Clear")).show(ui).clicked() {
                pick = Some((BTreeSet::new(), false));
            }
        });
        ui.add_space(8.);
        let query = filter.trim().to_lowercase();
        egui::ScrollArea::vertical().id_salt(key.with("rows")).show(ui, |ui| {
            let mut any = false;
            for row in rows.iter().filter(|row| row.name.to_lowercase().contains(&query)) {
                any = true;
                let detail = row
                    .size
                    .map(|size| {
                        let unit = vectorcraft_doc::Unit::Millimeters.points();
                        format!("{:.0} × {:.0} mm", size.width / unit, size.height / unit)
                    })
                    .unwrap_or_default();
                let label = format!("{}\n{}  ×{}", row.name, detail, row.copies);
                let h = ui.spacing().interact_size.y.max(28.) * 2.;
                let button = match &row.thumbnail {
                    Some(tex) => {
                        let size = tex.size_vec2();
                        egui::Button::image_and_text((tex.id(), size * (h * 0.72 / size.max_elem())), label)
                    }
                    None => egui::Button::new(label),
                };
                let response = ui
                    .push_id(row.group, |ui| {
                        ui.add(
                            button
                                .selected(selected.contains(&row.group))
                                .frame_when_inactive(selected.contains(&row.group))
                                .corner_radius(8.)
                                .min_size(egui::vec2(ui.available_width(), h)),
                        )
                    })
                    .inner;
                let response = response.on_hover_text(format!("{}  {}", row.name, row.size.map(size_label).unwrap_or_default()));
                if response.clicked() {
                    let toggle = ui.input(|i| i.modifiers.shift || i.modifiers.command);
                    pick = Some(([row.group].into_iter().collect(), toggle));
                }
            }
            if !any {
                ui.label(if rows.is_empty() { tl!("No visible artwork in Design.") } else { tl!("No matching pieces.") });
            }
        });
    };
    if ui.available_width() >= 520. {
        let width = (ui.available_width() * 0.22).clamp(176., 240.);
        egui::Panel::left(key).exact_size(width).show(ui, |ui| {
            egui::Frame::new().inner_margin(8.).show(ui, &mut contents);
        });
    } else {
        ui.menu_button(tl!("Job library"), |ui| {
            ui.set_max_height(300.);
            ui.set_width(190.);
            egui::Frame::new().inner_margin(8.).show(ui, &mut contents);
        });
    }
    ui.ctx().data_mut(|m| {
        m.insert_temp(key.with("sources"), sources);
        m.insert_temp(key.with("query"), filter);
    });
    if let Some((mut ids, toggle)) = pick {
        if let Some(r) = recipe {
            piece_controls::canvas_selection(app, ui, &doc, r, Some((ids, toggle)));
        } else {
            if toggle {
                ids = selected.symmetric_difference(&ids).copied().collect();
            }
            if let Err(e) = app.run("select.set", json!({"ids":ids})) {
                app.status(e);
            }
        }
    }
}
