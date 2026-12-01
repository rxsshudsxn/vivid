//! Output controls and the canvas proof of the engine's linked cut centreline.
use crate::{VectorcraftApp, background, file_asks};
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _};
use craft::ui::display::Text;
use egui::{Context, Ui};
use serde_json::{Value, json};
use std::sync::{Arc, Weak};
use vectorcraft_doc::{Document, NodeKind};
use vectorcraft_engine::cmd::{
    fileio::progress::{self, Progress},
    production_cut as cut,
};
use vectorcraft_geom::{BezPath, Rect};
use vectorcraft_tools::Overlay;

struct Preview {
    path: BezPath,
    bounds: Rect,
    name: String,
}
type Cached = (Weak<Document>, Result<Arc<Preview>, String>);

fn preview(app: &VectorcraftApp, ctx: &Context) -> Option<Result<Arc<Preview>, String>> {
    let doc = &app.session.active()?.doc;
    if !cut::linked(doc) {
        return None;
    }
    let key = egui::Id::unique("vivid-cut-preview");
    if let Some((previous, result)) = ctx.data_mut(|d| d.get_temp::<Cached>(key))
        && previous.ptr_eq(&Arc::downgrade(doc))
    {
        return Some(result);
    }
    let result = cut::resolve(doc)
        .map(|c| {
            Arc::new(Preview {
                path: c.path.to_bezpath(),
                bounds: c.bounds,
                name: c.source.name.clone().unwrap_or_else(|| format!("{} {}", tl!("Path"), c.source.id.0)),
            })
        })
        .map_err(|e| e.to_string());
    ctx.data_mut(|d| d.insert_temp(key, (Arc::downgrade(doc), result.clone())));
    Some(result)
}

pub(crate) fn overlay(app: &VectorcraftApp, ctx: &Context) -> Option<Overlay> {
    let p = preview(app, ctx)?.ok()?;
    Some(Overlay::Path { path: p.path.clone(), color: cut::PREVIEW_RGB, width: 2.5, dashed: false })
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    Text::new(tl!("Cut contour")).show(ui);
    let mut action = None;
    match preview(app, ui.ctx()) {
        None => {
            let group = app.session.active().is_some_and(|st| matches!(st.selection.objects.as_slice(), [id] if st.doc.node(*id).is_some_and(|n| matches!(n.kind, NodeKind::Group { clip: true, .. }))));
            let (label, command) =
                if group { (tl!("Use clipping boundary"), "cut.linkClippingBoundary") } else { (tl!("Link selected boundary"), "cut.link") };
            if Button::new(label).show(ui).clicked() {
                let params = app.view().map_or(json!({}), |v| json!({"artboard":v.artboard}));
                action = Some((command, params));
            }
        }
        Some(result) => {
            if let Ok(p) = &result {
                let unit = app.session.general_unit();
                Text::new(format!("{} · {} × {}", p.name, unit.number(p.bounds.width()), unit.format(p.bounds.height()))).show(ui);
            } else if let Err(e) = &result {
                Text::new(crate::i18n::msg(e)).show(ui);
            }
            ui.horizontal_wrapped(|ui| {
                if Button::new(tl!("Export cut plate…")).enabled(result.is_ok()).show(ui).clicked() {
                    action = Some(("cut.export", json!({})));
                }
                if Button::new(tl!("Unlink contour")).show(ui).clicked() {
                    action = Some(("cut.unlink", json!({})));
                }
            });
        }
    }
    if let Some((id, params)) = action
        && let Err(e) = app.run(id, params)
    {
        app.status(e);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Export {
    Cut,
    Bleed,
    Sheet,
}

pub(crate) fn export(app: &mut VectorcraftApp, path: Option<String>, kind: Export) -> Result<Value, String> {
    let (key, filename, label, done) = match kind {
        Export::Cut => ("cut-plate", "Cut plate.pdf", tl!("Export cut plate"), tl!("Exported cut plate")),
        Export::Bleed => ("bleed-pdf", "Artwork with bleed.pdf", tl!("Export bleed PDF"), tl!("Exported bleed PDF")),
        Export::Sheet => ("sheet-pdf", "Nested sheet.pdf", tl!("Export sheet PDF"), tl!("Exported sheet PDF")),
    };
    let Some(path) = path else {
        let request = craft::host::PickRequest::save(key).file_name(filename).filter("PDF", &["pdf"]).suggested_extension("pdf");
        return Ok(file_asks::ask(app, request, file_asks::Owner::Document, move |app, picked| match picked {
            craft::host::Picked::Saved { path, .. } => export(app, Some(path.to_string_lossy().into_owned()), kind),
            craft::host::Picked::Failed(reason) => Err(reason),
            _ => Err("cancelled".into()),
        }));
    };
    let st = app.session.active().ok_or("No open drawing.")?;
    vectorcraft_engine::file_access::check_write(&path)?;
    cut::check_destination(&path, st).map_err(|e| e.to_string())?;
    let doc = st.doc.clone();
    let progress = Progress::new();
    let reporting = progress.clone();
    let work = move |write: background::Writer| {
        progress::scope(&reporting, || {
            let bytes = match kind {
                Export::Bleed => vectorcraft_engine::cmd::production_bleed::pdf(&doc),
                Export::Cut => cut::plate(&doc),
                Export::Sheet => vectorcraft_engine::cmd::production_nest::sheet_pdf(&doc),
            }
            .map_err(|e| e.to_string())?;
            vectorcraft_doc::cancel::check().map_err(|e| e.to_string())?;
            write(&path, &bytes)?;
            let mut result = json!({"path":path,"bytes":bytes.len()});
            if kind != Export::Bleed {
                vectorcraft_engine::cmd::production_nest::prepared::export_inks(&doc, kind == Export::Sheet, &mut result)
                    .map_err(|e| e.to_string())?;
            }
            Ok(result)
        })
    };
    background::run_with_progress(app, true, label.into(), None, Some(progress), work, move |app, r| {
        match &r {
            Ok(v) => app.status(format!("{} {}", done, v["path"].as_str().unwrap_or_default())),
            Err(e) => app.status(e.clone()),
        }
        r
    })
}
