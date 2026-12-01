//! An Output-only print preview. Each result belongs to exactly one immutable source.
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::display::Text;
use craft::ui::text::NumberField;
use egui::{Context, Ui};
use serde_json::json;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::{Document, cancel};
use vectorcraft_engine::cmd::{production_bleed as bleed, production_cut as cut};

type Preview = Result<Arc<bleed::Proof>, String>;

#[derive(Clone)]
struct Job {
    source: Weak<Document>,
    cancel: cancel::CancelToken,
    result: Arc<OnceLock<Preview>>,
}

fn preview(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>) -> Option<Preview> {
    let key = egui::Id::unique("vivid-bleed-preview");
    let old = ctx.data_mut(|d| d.get_temp::<Job>(key));
    if let Some(job) = &old {
        if job.source.ptr_eq(&Arc::downgrade(doc)) {
            return job.result.get().cloned();
        }
        job.cancel.cancel();
        ctx.data_mut(|d| d.remove::<Job>(key));
    }
    if cut::bleed_mm(doc).ok()? == 0.0 {
        return None;
    }
    let job = Job { source: Arc::downgrade(doc), cancel: cancel::CancelToken::new(), result: Arc::default() };
    ctx.data_mut(|d| d.insert_temp(key, job.clone()));
    let source = doc.clone();
    let ctx = ctx.clone();
    app.jobs().spawn(
        "vivid-bleed-preview",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| cancel::scope(&job.cancel, None, || bleed::prepare(&source)))
                .map_err(|_| "Could not calculate the bleed preview.".to_owned())
                .and_then(|p| p.map(Arc::new).map_err(|e| e.to_string()));
            let _ = job.result.set(result);
            ctx.request_repaint();
        }),
    );
    None
}

pub(crate) fn canvas(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>) -> Option<Arc<Document>> {
    if app.ui.workspaces.set.current != crate::workspaces::OUTPUT
        || app.ui.output_stage != vectorcraft_engine::cmd::production_nest::prepared::Stage::Bleed
    {
        return None;
    }
    Some(preview(app, ctx, doc)?.ok()?.document.clone())
}

/// Live inspection shares the preview task, including when the client is in Design.
pub(crate) fn inspect(app: &VectorcraftApp) -> Result<serde_json::Value, String> {
    let doc = &app.session.active().ok_or("No open drawing.")?.doc;
    use vectorcraft_engine::cmd::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::piece_settings(doc, prepared::Stage::Bleed).map_err(|e| e.to_string());
    }
    let mm = cut::bleed_mm(doc).map_err(|e| e.to_string())?;
    if mm == 0.0 {
        return Ok(json!({"mm":mm,"method":cut::bleed_method(doc).map_err(|e| e.to_string())?,"enabled":false}));
    }
    let ctx = app.ui_ctx.as_ref().ok_or("The desktop preview is not ready.")?;
    match preview(app, ctx, doc) {
        Some(result) => result.map(|p| p.report(mm)),
        None => Ok(json!({"mm":mm,"enabled":true,"pending":true})),
    }
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(doc) = app.session.active().map(|s| s.doc.clone()) else { return };
    let Ok(mm) = cut::bleed_mm(&doc) else { return };
    if mm == 0.0 && !cut::clipping_link(&doc).unwrap_or(false) {
        return;
    }
    ui.separator();
    let Ok(method) = cut::bleed_method(&doc) else { return };
    let continuation = method == cut::BleedMethod::VectorContinuation;
    if let Some(&on) = Checkbox::new(Bind::given(continuation)).label(tl!("Vector continuation").to_owned()).show(ui).events.landed() {
        let method = if on { cut::BleedMethod::VectorContinuation } else { cut::BleedMethod::Reveal };
        if let Err(e) = app.run("bleed.set", json!({"mm":mm,"method":method})) {
            app.status(e);
        }
        return;
    }
    let field = NumberField::new(tl!("Bleed distance"), Bind::given(Some(mm))).unit("mm").range(0.0..=f64::MAX);
    let value = ui
        .horizontal(|ui| {
            Text::new(tl!("Bleed distance")).show(ui);
            field.show(ui).events.committed().copied().flatten()
        })
        .inner;
    if let Some(value) = value
        && value != mm
    {
        if let Err(e) = app.run("bleed.set", json!({"mm":value})) {
            app.status(e);
        }
        return;
    }
    if mm == 0.0 {
        return;
    }
    let ready = match preview(app, ui.ctx(), &doc) {
        Some(Ok(p)) => {
            if let Some(b) = p.uncovered {
                Text::new(format!("{} ({:.1}, {:.1})–({:.1}, {:.1}) pt", tl!("Missing bleed artwork in"), b.x0, b.y0, b.x1, b.y1)).show(ui);
                false
            } else {
                Text::new(tl!("Artwork covers the bleed")).show(ui);
                true
            }
        }
        Some(Err(e)) => {
            Text::new(crate::i18n::msg(&e)).show(ui);
            false
        }
        None => {
            Text::new(tl!("Checking bleed coverage…")).show(ui);
            false
        }
    };
    if Button::new(tl!("Export bleed PDF…")).enabled(ready).show(ui).clicked()
        && let Err(e) = app.run("bleed.export", json!({}))
    {
        app.status(e);
    }
}
