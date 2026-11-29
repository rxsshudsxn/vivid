//! A read-only sheet view. A worker renders one linked panel. All instances
//! share its texture and use placements calculated in physical document units.
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Show as _};
use craft::ui::display::Text;
use craft::ui::text::NumberField;
use egui::{Context, Ui};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::{Document, Unit, cancel};
use vectorcraft_engine::cmd::{production_cut as cut, production_nest as nest};

struct Preview {
    layout: nest::Layout,
    texture: egui::TextureHandle,
}
type ResultView = Result<Arc<Preview>, String>;
#[derive(Clone)]
struct Job {
    source: Weak<Document>,
    token: cancel::CancelToken,
    result: Arc<OnceLock<ResultView>>,
}

fn job(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>) -> Job {
    let key = egui::Id::unique("vivid-nesting-job");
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
        "vivid-nested-sheet",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| {
                cancel::scope(&task.token, None, || {
                    let layout = nest::layout(&source).map_err(|e| e.to_string())?;
                    let b = layout.source_bounds;
                    let image = vectorcraft_render::Renderer::new().render_region(&layout.artwork, b, 768. / b.width().max(b.height()), false);
                    cancel::check().map_err(|e| e.to_string())?;
                    let texture = ctx.load_texture("Linked panel", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR);
                    Ok(Arc::new(Preview { layout, texture }))
                })
            })
            .unwrap_or_else(|_| Err("Could not prepare the nested sheet.".into()));
            let _ = task.result.set(result);
            ctx.request_repaint();
        }),
    );
    job
}

pub(crate) fn inspect(app: &VectorcraftApp) -> Result<Value, String> {
    let doc = &app.session.active().ok_or("No open drawing.")?.doc;
    nest::settings(doc).map_err(|e| e.to_string())?.ok_or("Create a nested sheet first.")?;
    let job = job(app, app.ui_ctx.as_ref().ok_or("The desktop preview is not ready.")?, doc);
    match job.result.get() {
        Some(Ok(p)) => Ok(p.layout.report()),
        Some(Err(e)) => Err(e.clone()),
        None => Ok(json!({"pending":true})),
    }
}

fn run(app: &mut VectorcraftApp, cmd: &str, args: Value) {
    if let Err(e) = app.run(cmd, args) {
        app.status(e);
    }
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(st) = app.session.active() else { return };
    match nest::settings(&st.doc) {
        Ok(Some(sheet)) => {
            Text::new(tl!("Nested sheet")).show(ui);
            let s = sheet.stock;
            for (key, label, value, max) in [
                ("widthMm", tl!("Sheet width"), s.width_mm, 100000.),
                ("heightMm", tl!("Sheet height"), s.height_mm, 100000.),
                ("quantity", tl!("Copies"), f64::from(s.quantity), f64::from(nest::LIMIT)),
                ("spacingMm", tl!("Copy spacing"), s.spacing_mm, 100000.),
                ("marginMm", tl!("Edge margin"), s.margin_mm, 100000.),
            ] {
                let edit = ui
                    .horizontal(|ui| {
                        Text::new(label).show(ui);
                        let (min, unit) = match key {
                            "quantity" => (1.0, ""),
                            "widthMm" | "heightMm" => (0.001, "mm"),
                            _ => (0.0, "mm"),
                        };
                        NumberField::new(label, Bind::given(Some(value))).unit(unit).range(min..=max).show(ui).events.committed().copied().flatten()
                    })
                    .inner;
                if let Some(new) = edit
                    && value != new
                {
                    let arg = if key == "quantity" { json!(new.round() as u32) } else { json!(new) };
                    run(app, "nest.set", json!({(key):arg}));
                }
            }
            if Button::new(tl!("Export sheet PDF…")).show(ui).clicked() {
                run(app, "nest.export", json!({}));
            }
            if Button::new(tl!("Remove sheet")).show(ui).clicked() {
                run(app, "nest.remove", json!({}));
            }
            ui.separator();
        }
        Ok(None) if cut::clipping_link(&st.doc).unwrap_or(false) => {
            if Button::new(tl!("Nest panel on sheet")).show(ui).clicked() {
                run(app, "nest.set", json!({}));
            }
            ui.separator();
        }
        Err(e) => {
            Text::new(crate::i18n::msg(&e.to_string())).show(ui);
        }
        _ => {}
    }
}

pub(crate) fn canvas(app: &VectorcraftApp, ui: &mut Ui) -> bool {
    if app.ui.workspaces.set.current != crate::workspaces::OUTPUT {
        return false;
    }
    let Some(st) = app.session.active() else {
        return false;
    };
    if matches!(nest::settings(&st.doc), Ok(None)) {
        return false;
    }
    let j = job(app, ui.ctx(), &st.doc);
    let Some(result) = j.result.get() else {
        Text::new(tl!("Arranging linked copies…")).show(ui);
        if Button::new(tl!("Cancel layout")).show(ui).clicked() {
            j.token.cancel();
        }
        return true;
    };
    let p = match result {
        Ok(p) => p,
        Err(e) => {
            Text::new(crate::i18n::msg(e)).show(ui);
            if Button::new(tl!("Retry layout")).show(ui).clicked() {
                ui.ctx().data_mut(|d| d.remove::<Job>(egui::Id::unique("vivid-nesting-job")));
            }
            return true;
        }
    };
    let layout = &p.layout;
    let stock = layout.sheet.stock;
    let placed = layout.copies.len();
    Text::new(format!(
        "{}  ·  {} × {} mm  ·  {} / {} {}",
        tl!("Nested sheet"),
        stock.width_mm,
        stock.height_mm,
        placed,
        stock.quantity,
        tl!("placed")
    ))
    .show(ui);
    if placed < stock.quantity as usize {
        Text::new(format!("{} {}", stock.quantity as usize - placed, tl!("copies do not fit on this sheet."))).show(ui);
    }
    let area = ui.available_rect_before_wrap().shrink(12.);
    if !area.is_positive() {
        return true;
    }
    let scale = (area.width() / stock.width_mm as f32).min(area.height() / stock.height_mm as f32);
    let rect = egui::Rect::from_center_size(area.center(), scale * egui::vec2(stock.width_mm as f32, stock.height_mm as f32));
    ui.painter().rect_filled(rect, 0., egui::Color32::WHITE);
    ui.painter().rect_stroke(rect, 0., ui.visuals().widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
    let scale = scale as f64 / Unit::Millimeters.points();
    for copy in &layout.copies {
        let b = copy.bounds;
        let target = egui::Rect::from_min_size(
            rect.min + egui::vec2((b.x0 * scale) as f32, (b.y0 * scale) as f32),
            egui::vec2((b.width() * scale) as f32, (b.height() * scale) as f32),
        );
        ui.put(target, egui::Image::new(&p.texture).fit_to_exact_size(target.size()).alt_text(format!("{} {}", tl!("Linked copy"), copy.copy)));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft::host::{Host, ManualJobs};
    use vectorcraft_engine::Session;

    #[test]
    fn source_edit_replaces_an_unfinished_sheet_preview() {
        let mut session = Session::new();
        let doc = vectorcraft_format::load(include_bytes!("../../../docs/vivid/media/m5-bleed-3mm.vivid")).unwrap();
        session.add_document(doc, None);
        session.execute("nest.set", &json!({})).unwrap();
        let mut app = VectorcraftApp::new(session, Default::default());
        let ctx = Context::default();
        let workers = Arc::new(ManualJobs::new());
        app.ui_ctx = Some(ctx.clone());
        app.host = Arc::new(Host::builder(app.host.app().clone()).jobs(workers.clone()).build());
        let first = job(&app, &ctx, &app.session.doc().unwrap().doc);
        app.session.execute("select.anchors", &json!({"id":5,"anchors":[[0,5],[0,6]]})).unwrap();
        app.session.execute("path.moveAnchors", &json!({"dx":22,"dy":0})).unwrap();
        let current = job(&app, &ctx, &app.session.doc().unwrap().doc);
        assert!(first.token.is_cancelled());
        assert!(workers.run_next());
        assert!(first.result.get().unwrap().is_err());
        assert!(current.result.get().is_none());
        assert!(workers.run_next());
        let visible = inspect(&app).unwrap();
        assert_eq!(visible, app.session.execute("nest.inspect", &json!({})).unwrap());
        assert!(visible["unplaced"].as_u64().unwrap() > 0);
    }
}
