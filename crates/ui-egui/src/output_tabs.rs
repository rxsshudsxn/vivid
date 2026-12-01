//! Output views share the open document. A prepared kit is projected onto stock only in Nest.
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::choice::Segmented;
use craft::ui::contract::{Bind, Entry, Show as _};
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
                let (label, cmd) = match app.ui.output_stage {
                    Stage::Cut => (tl!("Export cut plate…"), "cut.export"),
                    Stage::Bleed => (tl!("Export bleed PDF…"), "bleed.export"),
                    Stage::Nest => {
                        Text::new(format!("{} × {} mm · {} {}", r.width_mm, r.height_mm, r.pieces.len(), tl!("pieces"))).show(ui);
                        (tl!("Export sheet PDF…"), "nest.export")
                    }
                };
                if Button::new(label).show(ui).clicked()
                    && let Err(e) = app.run(cmd, json!({}))
                {
                    app.status(e);
                }
                if app.ui.output_stage == Stage::Nest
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

#[derive(Clone)]
struct Job {
    source: Weak<Document>,
    stage: Stage,
    token: cancel::CancelToken,
    result: Arc<OnceLock<Result<egui::TextureHandle, String>>>,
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
                    Ok(ctx.load_texture("Output proof", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR))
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
        Ok(texture) => {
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
                ui.put(rect, egui::Image::new(texture).fit_to_exact_size(rect.size()).alt_text(label));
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
