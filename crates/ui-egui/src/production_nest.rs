//! A read-only sheet view. A worker renders each source once. Its copies share
//! the texture and use placements calculated in physical document units.
use crate::VectorcraftApp;
use craft::ui::buttons::Button;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::display::Text;
use egui::{Context, Ui};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::{Document, Unit, cancel};
use vectorcraft_engine::cmd::{production_cut as cut, production_nest as nest};

struct Preview {
    layout: nest::Layout,
    textures: Vec<egui::TextureHandle>,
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
                    let mut textures = Vec::new();
                    for panel in &layout.panels {
                        cancel::check().map_err(|e| e.to_string())?;
                        let b = panel.bounds;
                        let image = vectorcraft_render::Renderer::new().render_region(&panel.artwork, b, 768. / b.width().max(b.height()), false);
                        textures.push(ctx.load_texture("Linked panel", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR));
                    }
                    Ok(Arc::new(Preview { layout, textures }))
                })
            })
            .unwrap_or_else(|_| Err("Could not prepare the nested sheet.".into()));
            let _ = task.result.set(result);
            ctx.request_repaint();
        }),
    );
    job
}

pub(crate) fn inspect(app: &mut VectorcraftApp) -> Result<Value, String> {
    let doc = &app.session.active().ok_or("No open drawing.")?.doc;
    if nest::prepared::present(doc) {
        let source = doc.clone();
        return crate::background::run(
            app,
            true,
            tl!("Inspecting sheet").into(),
            None,
            move |_| nest::prepared::inspect(&source).map_err(|e| e.to_string()),
            |_, result| result,
        );
    }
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

fn setting(ui: &mut Ui, key: &str, label: &'static str, value: f64, max: f64) -> Option<Value> {
    let (min, unit) = match key {
        "quantity" => (1., ""),
        "widthMm" | "heightMm" => (0.001, "mm"),
        _ => (0., "mm"),
    };
    let new = crate::output::measurement(ui, label, value, unit, min..=max)?;
    (new != value).then(|| if key == "quantity" { json!(new.round() as u32) } else { json!(new) })
}

pub(crate) fn stock_fields(app: &mut VectorcraftApp, ui: &mut Ui, stock: nest::Stock) {
    for (key, label, value) in [("widthMm", tl!("Sheet width"), stock.width_mm), ("heightMm", tl!("Sheet height"), stock.height_mm)] {
        if let Some(arg) = setting(ui, key, label, value, 100000.) {
            run(app, "nest.set", json!({(key):arg}));
        }
    }
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(st) = app.session.active() else { return };
    match nest::settings(&st.doc) {
        Ok(Some(sheet)) => {
            Text::new(tl!("Nested sheet")).show(ui);
            if !sheet.uses_contours() && Button::new(tl!("Nest by shape")).show(ui).clicked() {
                run(app, "nest.set", json!({"packing":"contour"}));
            }
            let s = sheet.stock;
            stock_fields(app, ui, s);
            for (key, label, value, max) in [
                (
                    "quantity",
                    if sheet.second_panel.is_some() { tl!("First panel copies") } else { tl!("Copies") },
                    f64::from(s.quantity),
                    f64::from(nest::LIMIT),
                ),
                ("spacingMm", tl!("Copy spacing"), s.spacing_mm, 100000.),
                ("marginMm", tl!("Edge margin"), s.margin_mm, 100000.),
            ] {
                if let Some(arg) = setting(ui, key, label, value, max) {
                    run(app, "nest.set", json!({(key):arg}));
                }
            }
            if let Some(panel) = sheet.second_panel {
                let name = app.session.active().and_then(|s| s.doc.node(panel.group)).and_then(|n| n.name.as_deref());
                Text::new(format!("{} · {} {}", tl!("Second panel"), name.unwrap_or(""), panel.group)).show(ui);
                for (key, label, value, max) in [
                    ("quantity", tl!("Second panel copies"), f64::from(panel.quantity), f64::from(nest::LIMIT)),
                    ("bleedMm", tl!("Second panel bleed"), panel.bleed_mm, f64::MAX),
                ] {
                    if let Some(arg) = setting(ui, key, label, value, max) {
                        run(app, "nest.set", json!({"secondPanel":{(key):arg}}));
                    }
                }
                let on = panel.method == cut::BleedMethod::VectorContinuation;
                if let Some(&new) = Checkbox::new(Bind::given(on)).label(tl!("Second panel vector continuation").to_owned()).show(ui).events.landed()
                {
                    let method = if new { cut::BleedMethod::VectorContinuation } else { cut::BleedMethod::Reveal };
                    run(app, "nest.set", json!({"secondPanel":{"method":method}}));
                }
                if Button::new(tl!("Remove second panel")).show(ui).clicked() {
                    run(app, "nest.set", json!({"secondPanel":null}));
                }
            } else {
                let selection = app.session.active().and_then(|s| match s.selection.objects.as_slice() {
                    [id] if *id != sheet.group
                        && s.doc.node(*id).is_some_and(|n| matches!(n.kind, vectorcraft_doc::NodeKind::Group { clip: true, .. })) =>
                    {
                        Some(*id)
                    }
                    _ => None,
                });
                if Button::new(tl!("Add selected clipping group")).enabled(selection.is_some()).show(ui).clicked()
                    && let Some(group) = selection
                {
                    run(app, "nest.set", json!({"secondPanel":{"group":group}}));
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

pub(crate) fn canvas(app: &mut VectorcraftApp, ui: &mut Ui) -> bool {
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
    let doc = app.session.active().map(|st| st.doc.clone());
    if let Some(doc) = doc {
        let rows = layout
            .panels
            .iter()
            .enumerate()
            .map(|(i, panel)| crate::output::library::Row {
                group: panel.group,
                name: crate::output::library::name(&doc, panel.group),
                size: Some(panel.bounds.size()),
                copies: layout.copies.iter().filter(|c| c.group == panel.group).count(),
                thumbnail: p.textures.get(i).cloned(),
            })
            .collect::<Vec<_>>();
        crate::output::library::candidates(app, ui, &doc, rows);
    }
    crate::output::viewport::bounds_toggle(ui);
    Text::new(format!(
        "{}  ·  {} × {} mm  ·  {} / {} {}",
        tl!("Nested sheet"),
        stock.width_mm,
        stock.height_mm,
        placed,
        layout.sheet.quantity(),
        tl!("placed")
    ))
    .show(ui);
    for (group, missing) in layout.missing() {
        Text::new(format!("{} {} · {} {}", tl!("Panel"), group, missing, tl!("copies do not fit on this sheet."))).show(ui);
    }
    let pt = Unit::Millimeters.points();
    let stock = vectorcraft_geom::Rect::new(0., 0., stock.width_mm * pt, stock.height_mm * pt);
    let mut hits = Vec::new();
    let mut textures = Vec::new();
    for copy in &layout.copies {
        let panel = &layout.panels[copy.panel];
        let offset = copy.bounds.origin() - panel.bounds.origin();
        hits.push((panel.group, panel.trim.transformed(vectorcraft_geom::Affine::translate(offset)).to_bezpath()));
        textures.push((p.textures[copy.panel].clone(), copy.bounds));
    }
    crate::output::viewport::legacy(app, ui, stock, &hits, &textures);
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
        let visible = inspect(&mut app).unwrap();
        assert_eq!(visible, app.session.execute("nest.inspect", &json!({})).unwrap());
        assert!(visible["unplaced"].as_u64().unwrap() > 0);
    }
}
