//! One production canvas and independent tool sections for the active document.
mod sheet;
pub(crate) use sheet::{sheet_actions, sheet_panel, sheet_size, size_label};
mod palette;
mod piece_controls;
pub(crate) use piece_controls::select_all;
pub(crate) mod viewport;
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Entry, Show as _, ShowContainer as _};
use craft::ui::display::Text;
use craft::ui::sections::Section;
use egui::{Context, Ui};
use serde_json::json;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::{Document, cancel};
use vectorcraft_engine::cmd::production_nest::prepared::{self, Stage};

/// The same labelled, scrubbable measurement row for prepared kits and individual panels.
pub(crate) fn measurement(ui: &mut Ui, label: &'static str, value: f64, unit: &'static str, range: std::ops::RangeInclusive<f64>) -> Option<f64> {
    use craft::ui::{contract::FieldLayout, form::Field, text::NumberField};
    let mut committed = None;
    Field::new(label).layout(FieldLayout::Line).show(ui, |ui, _| {
        committed = NumberField::new(label, Bind::given(Some(value))).unit(unit).range(range.clone()).show(ui).events.committed().copied().flatten();
    });
    committed
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(doc) = app.session.active().map(|st| st.doc.clone()) else {
        return;
    };
    if prepared::present(&doc) {
        match prepared::recipe(&doc) {
            Ok(r) => piece_controls::show(app, ui, &doc, &r),
            Err(e) => {
                Text::new(crate::i18n::msg(&e.to_string())).show(ui);
            }
        }
        return;
    }
    let groups: std::collections::BTreeSet<_> = app.session.active().into_iter().flat_map(|st| st.selection.objects.iter().copied()).collect();
    if !groups.is_empty() {
        let names = groups
            .iter()
            .filter_map(|id| doc.node(*id))
            .map(|n| n.name.clone().unwrap_or_else(|| format!("{} {}", tl!("Object"), n.id)))
            .collect::<Vec<_>>();
        Text::new(names.join(", ")).show(ui);
        palette::show(app, ui, &doc, &groups);
    }
    let linked = vectorcraft_engine::cmd::production_cut::clipping_link(&doc).unwrap_or(false);
    Section::new(tl!("Cut")).show(ui, |ui, _| {
        if app
            .session
            .active()
            .is_some_and(|s| !s.selection.objects.is_empty() && s.selection.objects.iter().all(|id| doc.node(*id).is_some_and(|n| n.clips())))
            && Button::new(tl!("Prepare selected pieces")).show(ui).clicked()
            && let Err(e) = app.run("cut.preparePieces", json!({}))
        {
            app.status(e);
        }
        crate::production_cut::controls(app, ui);
    });
    Section::new(tl!("Bleed")).initially_open(false).show(ui, |ui, _| {
        if linked {
            crate::production_bleed::controls(app, ui);
        } else {
            Text::new(tl!("Link a clipping boundary in Cut to use this tool.")).show(ui);
        }
    });
    Section::new(tl!("Nest")).initially_open(false).show(ui, |ui, _| {
        if linked || vectorcraft_engine::cmd::production_nest::settings(&doc).ok() != Some(None) {
            crate::production_nest::controls(app, ui);
        } else {
            Text::new(tl!("Link a clipping boundary in Cut to use this tool.")).show(ui);
        }
    });
}

struct Proof {
    drawing: Arc<Document>,
    texture: egui::TextureHandle,
    bounds: vectorcraft_geom::Rect,
    recipe: prepared::Recipe,
    hits: Vec<(vectorcraft_doc::NodeId, vectorcraft_geom::BezPath)>,
}
#[derive(Clone)]
struct Job {
    source: Weak<Document>,
    token: cancel::CancelToken,
    result: Arc<OnceLock<Result<Proof, String>>>,
}
fn preview(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>) -> Job {
    let key = egui::Id::unique("prepared-output-preview");
    if let Some(old) = ctx.data_mut(|d| d.get_temp::<Job>(key)) {
        if old.source.ptr_eq(&Arc::downgrade(doc)) {
            return old;
        }
        old.token.cancel();
    }
    let job = Job { source: Arc::downgrade(doc), token: cancel::CancelToken::new(), result: Arc::default() };
    ctx.data_mut(|d| d.insert_temp(key, job.clone()));
    let task = job.clone();
    let source = doc.clone();
    let ctx = ctx.clone();
    app.jobs().spawn(
        "vivid-output-proof",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| {
                cancel::scope(&task.token, None, || {
                    let recipe = prepared::recipe(&source).map_err(|e| e.to_string())?;
                    let proof = prepared::output_drawing(&source, &recipe).map_err(|e| e.to_string())?;
                    let b = proof.artboards[0].rect;
                    let image = vectorcraft_render::Renderer::new().render_region(&proof, b, 2048. / b.width().max(b.height()), true);
                    cancel::check().map_err(|e| e.to_string())?;
                    let hits = prepared::tools::silhouettes(&source, &recipe, Stage::Nest).map_err(|e| e.to_string())?;
                    Ok(Proof {
                        drawing: Arc::new(proof),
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

pub(crate) fn canvas(app: &mut VectorcraftApp, ui: &mut Ui) -> bool {
    let Some(st) = app.session.active() else {
        return false;
    };
    if !prepared::present(&st.doc) {
        return crate::production_nest::canvas(app, ui);
    }
    let j = preview(app, ui.ctx(), &st.doc);
    let Some(result) = j.result.get() else {
        Text::new(tl!("Preparing Output preview…")).show(ui);
        if Button::new(tl!("Cancel")).show(ui).clicked() {
            j.token.cancel();
        }
        return true;
    };
    match result {
        Ok(proof) => {
            if proof.recipe.has_sheet() {
                Text::new(format!("{} · {} {}", size_label(proof.bounds.size()), proof.hits.len(), tl!("placed"))).show(ui);
            }
            viewport::show(app, ui, proof);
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

pub(crate) fn replace_color(app: &mut VectorcraftApp, args: &serde_json::Value) -> Result<serde_json::Value, String> {
    use vectorcraft_engine::cmd::fileio::progress::{self, Progress};
    let st = app.session.active().ok_or("Open a drawing first.")?;
    let uid = st.uid;
    let source = st.doc.clone();
    let args = args.clone();
    let ready = Arc::new(OnceLock::new());
    let worker = ready.clone();
    let progress = Progress::new();
    let task = progress.clone();
    crate::background::run_with_progress(
        app,
        true,
        tl!("Replace piece colour").into(),
        Some(uid),
        Some(progress),
        move |_| {
            progress::scope(&task, || {
                let change = prepared::colors::replacement(&source, &args).map_err(|e| e.to_string())?;
                let _ = worker.set(change);
                Ok(serde_json::Value::Null)
            })
        },
        move |app, result| {
            let result = result.and_then(|_| ready.get().ok_or("Missing colour edit.")?.commit(&mut app.session).map_err(|e| e.to_string()));
            match &result {
                Ok(_) => app.status(tl!("Recoloured linked artwork.")),
                Err(e) => app.status(e.clone()),
            }
            result
        },
    )
}
