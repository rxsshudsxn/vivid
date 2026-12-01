//! Output views share the open document. A prepared kit is projected onto stock only in Nest.
mod piece_controls;
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::choice::Segmented;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use craft::ui::display::Text;
use egui::{Context, Ui};
use serde_json::json;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::{Document, cancel};
use vectorcraft_engine::cmd::production_nest::prepared::{self, Stage};

pub(crate) fn tabs(app: &mut VectorcraftApp, ui: &mut Ui) {
    let entries = [Entry::new(Stage::Cut, tl!("Cut")), Entry::new(Stage::Bleed, tl!("Bleed")), Entry::new(Stage::Nest, tl!("Nest"))];
    ui.horizontal(|ui| {
        if let Some(&stage) = Segmented::new(tl!("Output tools"), Bind::given(app.ui.output_stage), &entries).show(ui).value() {
            app.ui.output_stage = stage;
        }
    });
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(doc) = app.session.active().map(|st| st.doc.clone()) else {
        return;
    };
    if prepared::present(&doc) {
        match prepared::recipe(&doc) {
            Ok(r) => {
                piece_controls::show(app, ui, &doc, &r);
                let (label, cmd) = match app.ui.output_stage {
                    Stage::Cut => (tl!("Export cut plate…"), "cut.export"),
                    Stage::Bleed => (tl!("Export bleed PDF…"), "bleed.export"),
                    Stage::Nest => {
                        if r.version == 1 {
                            Text::new(format!("{} × {} mm", r.width_mm, r.height_mm)).show(ui);
                        }
                        (tl!("Export sheet PDF…"), "nest.export")
                    }
                };
                if Button::new(label).enabled(app.ui.output_stage != Stage::Nest || r.version == 1 || r.roll.is_some()).show(ui).clicked()
                    && let Err(e) = app.run(cmd, json!({}))
                {
                    app.status(e);
                }
                if app.ui.output_stage == Stage::Nest
                    && (r.version == 1 || r.roll.is_some())
                    && Button::new(tl!("Remove sheet")).show(ui).clicked()
                    && let Err(e) = app.run("nest.remove", json!({}))
                {
                    app.status(e);
                }
            }
            Err(e) => {
                Text::new(crate::i18n::msg(&e.to_string())).show(ui);
            }
        }
        return;
    }
    if app.ui.output_stage == Stage::Cut
        && app
            .session
            .active()
            .is_some_and(|s| !s.selection.objects.is_empty() && s.selection.objects.iter().all(|id| doc.node(*id).is_some_and(|n| n.clips())))
        && Button::new(tl!("Prepare selected pieces")).show(ui).clicked()
        && let Err(e) = app.run("cut.preparePieces", json!({}))
    {
        app.status(e);
    }
    let linked = vectorcraft_engine::cmd::production_cut::clipping_link(&doc).unwrap_or(false);
    match app.ui.output_stage {
        Stage::Cut => crate::production_cut::controls(app, ui),
        Stage::Bleed if linked => crate::production_bleed::controls(app, ui),
        Stage::Nest if linked || vectorcraft_engine::cmd::production_nest::settings(&doc).ok() != Some(None) => {
            crate::production_nest::controls(app, ui)
        }
        _ => {
            Text::new(tl!("Link a clipping boundary in Cut to use this tool.")).show(ui);
        }
    }
}

struct Proof {
    texture: egui::TextureHandle,
    bounds: vectorcraft_geom::Rect,
    recipe: prepared::Recipe,
    hits: Vec<(vectorcraft_doc::NodeId, vectorcraft_geom::BezPath)>,
}
#[derive(Clone)]
struct Job {
    source: Weak<Document>,
    stage: Stage,
    token: cancel::CancelToken,
    result: Arc<OnceLock<Result<Proof, String>>>,
}
fn preview(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>, stage: Stage) -> Job {
    let key = egui::Id::unique("prepared-output-preview");
    if let Some(old) = ctx.data_mut(|d| d.get_temp::<Job>(key)) {
        if old.source.ptr_eq(&Arc::downgrade(doc)) && old.stage == stage {
            return old;
        }
        old.token.cancel();
    }
    let job = Job { source: Arc::downgrade(doc), stage, token: cancel::CancelToken::new(), result: Arc::default() };
    ctx.data_mut(|d| d.insert_temp(key, job.clone()));
    let task = job.clone();
    let source = doc.clone();
    let ctx = ctx.clone();
    app.jobs().spawn(
        "vivid-output-proof",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| {
                cancel::scope(&task.token, None, || {
                    let mut proof = prepared::drawing(&source, stage).map_err(|e| e.to_string())?;
                    let b = proof.artboards[0].rect;
                    // Keep hairline cuts legible on a fitted source artboard. Only this screen preview is thickened.
                    if stage == Stage::Cut {
                        let width = b.width().max(b.height()) / 850.;
                        for cut in prepared::recipe(&source).map_err(|e| e.to_string())?.pieces.into_iter().flat_map(|p| p.cuts) {
                            if let Some(stroke) = proof.node_mut(cut).and_then(|n| n.appearance.stroke_mut()) {
                                stroke.width = stroke.width.max(width);
                            }
                        }
                    }
                    let image = vectorcraft_render::Renderer::new().render_region(&proof, b, 2048. / b.width().max(b.height()), true);
                    cancel::check().map_err(|e| e.to_string())?;
                    let recipe = prepared::recipe(&source).map_err(|e| e.to_string())?;
                    let hits = prepared::tools::silhouettes(&source, &recipe, stage).map_err(|e| e.to_string())?;
                    Ok(Proof {
                        texture: ctx.load_texture("Output proof", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR),
                        bounds: b,
                        recipe,
                        hits,
                    })
                })
            })
            .unwrap_or_else(|_| Err("Could not render the Output proof.".into()));
            let _ = task.result.set(result);
            ctx.request_repaint();
        }),
    );
    job
}

pub(crate) fn canvas(app: &VectorcraftApp, ui: &mut Ui) -> bool {
    let Some(st) = app.session.active() else {
        return false;
    };
    let stage = app.ui.output_stage;
    if !prepared::present(&st.doc) {
        return stage == Stage::Nest && crate::production_nest::canvas(app, ui);
    }
    let j = preview(app, ui.ctx(), &st.doc, stage);
    let Some(result) = j.result.get() else {
        Text::new(tl!("Preparing Output preview…")).show(ui);
        if Button::new(tl!("Cancel")).show(ui).clicked() {
            j.token.cancel();
        }
        return true;
    };
    match result {
        Ok(proof) => {
            use vectorcraft_geom::{Point, Shape};
            let texture = &proof.texture;
            if stage == Stage::Nest {
                let pt = vectorcraft_doc::Unit::Millimeters.points();
                Text::new(format!(
                    "{:.0} × {:.0} mm · {} {}",
                    proof.bounds.width() / pt,
                    proof.bounds.height() / pt,
                    proof.hits.len(),
                    tl!("placed")
                ))
                .show(ui);
            }
            let area = ui.available_rect_before_wrap().shrink(8.);
            if area.is_positive() {
                let size = texture.size_vec2();
                let scale = (area.width() / size.x).min(area.height() / size.y);
                let rect = egui::Rect::from_center_size(area.center(), size * scale);
                let label = match stage {
                    Stage::Cut => tl!("Cut plate"),
                    Stage::Bleed => tl!("Artwork with bleed"),
                    Stage::Nest => tl!("Nested sheet"),
                };
                let response = ui.put(rect, egui::Image::new(texture).fit_to_exact_size(rect.size()).alt_text(label).sense(egui::Sense::click()));
                let b = proof.bounds;
                let pick = response.interact_pointer_pos().filter(|_| response.clicked()).map(|pos| {
                    let pt = Point::new(
                        b.x0 + f64::from((pos.x - rect.left()) / rect.width()) * b.width(),
                        b.y0 + f64::from((pos.y - rect.top()) / rect.height()) * b.height(),
                    );
                    (
                        proof.hits.iter().rev().find(|(_, path)| path.contains(pt)).map(|(id, _)| *id),
                        ui.input(|i| i.modifiers.shift || i.modifiers.command),
                    )
                });
                let selected = piece_controls::canvas_selection(app, ui, &st.doc, &proof.recipe, pick);
                if selected.len() < proof.recipe.pieces.len() {
                    let screen = |p: Point| {
                        egui::pos2(
                            rect.left() + ((p.x - b.x0) / b.width()) as f32 * rect.width(),
                            rect.top() + ((p.y - b.y0) / b.height()) as f32 * rect.height(),
                        )
                    };
                    for (_, curve) in proof.hits.iter().filter(|(id, _)| selected.contains(id)) {
                        let mut line = Vec::new();
                        vectorcraft_geom::flatten(curve.clone(), b.width() / 2000., |e| match e {
                            vectorcraft_geom::PathEl::MoveTo(p) | vectorcraft_geom::PathEl::LineTo(p) => line.push(screen(p)),
                            vectorcraft_geom::PathEl::ClosePath => {
                                if let Some(&p) = line.first() {
                                    line.push(p)
                                }
                            }
                            _ => {}
                        });
                        ui.painter().add(egui::Shape::line(line, ui.visuals().selection.stroke));
                    }
                }
            }
        }
        Err(e) => {
            Text::new(crate::i18n::msg(e)).show(ui);
            if Button::new(tl!("Retry")).show(ui).clicked() {
                ui.ctx().data_mut(|d| d.remove::<Job>(egui::Id::unique("prepared-output-preview")));
            }
        }
    }
    true
}

pub(crate) fn change(app: &mut VectorcraftApp, stage: Stage, args: &serde_json::Value) -> Result<serde_json::Value, String> {
    use crate::background;
    use vectorcraft_engine::cmd::fileio::progress::{self, Progress};
    let st = app.session.active().ok_or("No open drawing.")?;
    let uid = st.uid;
    let doc = st.doc.clone();
    let args = args.clone();
    let done = Arc::new(OnceLock::new());
    let result = done.clone();
    let progress = Progress::new();
    let reporting = progress.clone();
    let work = move |_: background::Writer| {
        progress::scope(&reporting, || {
            let checked = prepared::tools::plan(&doc, &args, stage).map_err(|e| e.to_string())?;
            let _ = done.set(checked);
            Ok(serde_json::Value::Null)
        })
    };
    background::run_with_progress(app, true, tl!("Preparing Output").into(), Some(uid), Some(progress), work, move |app, r| {
        let applied = r.and_then(|_| {
            if app.session.active().map(|s| s.uid) != Some(uid) {
                return Err(tl!("Return to the original drawing and apply the settings again.").into());
            }
            result.get().ok_or("Missing Output calculation.")?.commit(&mut app.session).map_err(|e| e.to_string())
        });
        match &applied {
            Ok(v) if v.get("placed").is_some() => app.status(format!("{} {} · {} × {} mm", v["placed"], tl!("placed"), v["widthMm"], v["heightMm"])),
            Ok(_) => app.status(tl!("Output settings applied.")),
            Err(e) => app.status(e.clone()),
        }
        applied
    })
}
