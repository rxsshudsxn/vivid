//! One production canvas and independent tool sections for the active document.
pub(crate) mod cutter;
mod sheet;
pub(crate) use sheet::{sheet_actions, sheet_panel, sheet_size, size_label};
pub(crate) mod library;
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
    use craft::ui::text::NumberField;
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            NumberField::new(label, Bind::given(Some(value))).unit(unit).range(range).show(ui).events.committed().copied().flatten()
        })
        .inner
    })
    .inner
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Inspector {
    Inspect,
    Colour,
    Cut,
    Bleed,
    Nest,
    Export,
}

impl Inspector {
    fn picker(ui: &mut Ui, uid: u64) -> Self {
        let key = egui::Id::unique(("output-inspector-tool", uid));
        let mut active = ui.ctx().data_mut(|m| m.get_temp(key)).unwrap_or(Self::Inspect);
        use craft::behavior::IconId;
        use craft::ui::buttons::{Arrangement, ToggleButton};
        use craft::ui::contract::Props as _;
        let choices = [
            (Self::Inspect, tl!("Inspect"), "frame"),
            (Self::Colour, tl!("Colour"), "palette"),
            (Self::Cut, tl!("Cut"), "scissors"),
            (Self::Bleed, tl!("Bleed"), "layers"),
            (Self::Nest, tl!("Nest"), "layout-grid"),
            (Self::Export, tl!("Export"), "external-link"),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = ui.spacing().item_spacing.x.min(3.);
            for (tool, title, icon) in choices {
                if ToggleButton::new(title, Bind::given(active == tool))
                    .icon(IconId::new(icon))
                    .size(craft::theme::ControlSize::Sm)
                    .arrangement(Arrangement::Stacked)
                    .show(ui)
                    .events
                    .landed()
                    .is_some()
                {
                    active = tool;
                }
            }
        });
        ui.separator();
        ui.ctx().data_mut(|m| m.insert_temp(key, active));
        active
    }
}

pub(crate) fn controls(app: &mut VectorcraftApp, ui: &mut Ui) {
    let Some(st) = app.session.active() else { return };
    let doc = st.doc.clone();
    let active = Inspector::picker(ui, st.uid);
    if prepared::present(&doc) {
        match prepared::recipe(&doc) {
            Ok(r) => piece_controls::show(app, ui, &doc, &r, active),
            Err(e) => {
                Text::new(crate::i18n::msg(&e.to_string())).show(ui);
            }
        }
        return;
    }
    let groups = st.selection.objects.iter().copied().collect::<std::collections::BTreeSet<_>>();
    let linked = vectorcraft_engine::cmd::production_cut::clipping_link(&doc).unwrap_or(false);
    match active {
        Inspector::Inspect => {
            Text::new(format!("{} {}", groups.len(), tl!("selected"))).show(ui);
            for id in &groups {
                if let Some(node) = doc.node(*id) {
                    ui.label(node.name.clone().unwrap_or_else(|| format!("{} {}", tl!("Object"), id)));
                    if let Some(bounds) = node.geometric_bounds() {
                        ui.label(size_label(bounds.size()));
                    }
                }
            }
            if groups.is_empty() {
                ui.label(tl!("Select a piece on the canvas."));
            }
        }
        Inspector::Colour if groups.is_empty() => {
            ui.label(tl!("Select artwork to inspect its colours."));
        }
        Inspector::Colour => palette::show(app, ui, &doc, &groups),
        Inspector::Cut => {
            if !groups.is_empty()
                && groups.iter().all(|id| doc.node(*id).is_some_and(|n| n.clips()))
                && Button::new(tl!("Prepare selected pieces")).show(ui).clicked()
                && let Err(e) = app.run("cut.preparePieces", json!({}))
            {
                app.status(e);
            }
            crate::production_cut::controls(app, ui);
        }
        Inspector::Bleed if linked => crate::production_bleed::controls(app, ui),
        Inspector::Nest if linked || vectorcraft_engine::cmd::production_nest::settings(&doc).ok() != Some(None) => {
            crate::production_nest::controls(app, ui)
        }
        Inspector::Bleed | Inspector::Nest => {
            ui.label(tl!("Link a clipping boundary in Cut to use this tool."));
        }
        Inspector::Export => {
            exports(
                app,
                ui,
                [
                    vectorcraft_engine::cmd::production_cut::linked(&doc),
                    vectorcraft_engine::cmd::production_cut::bleed_mm(&doc).is_ok_and(|mm| mm > 0.),
                    vectorcraft_engine::cmd::production_nest::settings(&doc).ok().flatten().is_some(),
                ],
            );
        }
    }
}

fn exports(app: &mut VectorcraftApp, ui: &mut Ui, enabled: [bool; 3]) {
    use craft::ui::contract::Props as _;
    let cutter = ui.button(tl!("Send to Cutter…"));
    if cutter.clicked() {
        cutter::open(app, ui.ctx(), cutter.id);
    }
    for ((label, cmd), enabled) in
        [(tl!("Export cut plate…"), "cut.export"), (tl!("Export bleed PDF…"), "bleed.export"), (tl!("Export sheet PDF…"), "nest.export")]
            .into_iter()
            .zip(enabled)
    {
        if Button::new(label).enabled(enabled).show(ui).clicked()
            && let Err(e) = app.run(cmd, json!({}))
        {
            app.status(e);
        }
    }
    Section::new(tl!("Preflight")).initially_open(false).show(ui, |ui, _| crate::panels::preflight::checks(app, ui));
}

struct Picture {
    drawing: Arc<Document>,
    texture: egui::TextureHandle,
}
struct Proof {
    picture: Picture,
    rows: Vec<library::Row>,
    bounds: vectorcraft_geom::Rect,
    recipe: prepared::Recipe,
    hits: Vec<(vectorcraft_doc::NodeId, vectorcraft_geom::BezPath)>,
}
impl Picture {
    fn render(ctx: &Context, doc: Document, bounds: vectorcraft_geom::Rect) -> Self {
        let image = vectorcraft_render::Renderer::new().render_region(&doc, bounds, 2048. / bounds.width().max(bounds.height()), true);
        Self {
            drawing: Arc::new(doc),
            texture: ctx.load_texture("Output proof", crate::canvas::color_image_owned(image), egui::TextureOptions::LINEAR),
        }
    }
}

#[derive(Clone)]
struct Filtered {
    source: Weak<Document>,
    layers: prepared::ProofLayers,
    token: cancel::CancelToken,
    result: Arc<OnceLock<Result<Picture, String>>>,
}

fn filtered_picture(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>, proof: &Proof, layers: prepared::ProofLayers) -> Filtered {
    let key = egui::Id::unique("output-filtered-picture");
    if let Some(old) = ctx.data_mut(|m| m.get_temp::<Filtered>(key)) {
        if old.layers == layers && old.source.ptr_eq(&Arc::downgrade(doc)) {
            return old;
        }
        old.token.cancel();
    }
    let job = Filtered { source: Arc::downgrade(doc), layers, token: cancel::CancelToken::new(), result: Arc::default() };
    ctx.data_mut(|m| m.insert_temp(key, job.clone()));
    let task = job.clone();
    let source = doc.clone();
    let recipe = proof.recipe.clone();
    let bounds = proof.bounds;
    let ctx = ctx.clone();
    app.jobs().spawn(
        "output-proof-layers",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| {
                cancel::scope(&task.token, None, || {
                    let drawing = prepared::output_preview(&source, &recipe, layers).map_err(|e| e.to_string())?;
                    cancel::check().map_err(|e| e.to_string())?;
                    Ok(Picture::render(&ctx, drawing, bounds))
                })
            })
            .unwrap_or_else(|_| Err("Could not render the Output proof.".into()));
            let _ = task.result.set(result);
            ctx.request_repaint();
        }),
    );
    job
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
                    let picture = Picture::render(&ctx, proof, b);
                    let hits = prepared::tools::silhouettes(&source, &recipe, Stage::Nest).map_err(|e| e.to_string())?;
                    let mut renderer = vectorcraft_render::Renderer::new();
                    let mut rows = Vec::with_capacity(recipe.pieces.len());
                    for p in &recipe.pieces {
                        cancel::check().map_err(|e| e.to_string())?;
                        let thumbnail = renderer
                            .render_thumbnail(&source, p.group, 80)
                            .map(|img| ctx.load_texture("Source piece", crate::canvas::color_image_owned(img), egui::TextureOptions::LINEAR));
                        rows.push(library::Row {
                            group: p.group,
                            name: library::name(&source, p.group),
                            size: source.node(p.frame).and_then(|n| n.geometric_bounds()).map(|b| b.size()),
                            copies: hits.iter().filter(|(id, _)| *id == p.group).count(),
                            thumbnail,
                        });
                    }
                    Ok(Proof { picture, rows, bounds: b, recipe, hits })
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
        let doc = st.doc.clone();
        if crate::production_nest::canvas(app, ui) {
            return true;
        }
        library::candidates(app, ui, &doc);
        return false;
    }
    let source = st.doc.clone();
    let j = preview(app, ui.ctx(), &source);
    let Some(result) = j.result.get() else {
        Text::new(tl!("Preparing Output preview…")).show(ui);
        if Button::new(tl!("Cancel")).show(ui).clicked() {
            j.token.cancel();
        }
        return true;
    };
    match result {
        Ok(proof) => {
            library::show(app, ui, &proof.rows, Some(&proof.recipe));
            let key = egui::Id::unique(("output-proof-layers", app.session.active().map(|s| s.uid)));
            let mut layers = ui.ctx().data_mut(|m| m.get_temp(key)).unwrap_or(prepared::ProofLayers::ALL);
            ui.horizontal_wrapped(|ui| {
                ui.strong(if proof.recipe.has_sheet() { tl!("Sheet") } else { tl!("Artwork") });
                ui.label(format!("{} · {} {}", size_label(proof.bounds.size()), proof.hits.len(), tl!("pieces placed")));
                ui.separator();
                ui.checkbox(&mut layers.artwork, tl!("Artwork"));
                ui.checkbox(&mut layers.cuts, tl!("Cut paths"));
                ui.add_enabled(proof.recipe.version == 2 && layers.artwork, egui::Checkbox::new(&mut layers.bleed, tl!("Bleed")));
                viewport::bounds_toggle(ui);
            });
            ui.ctx().data_mut(|m| m.insert_temp(key, layers));
            if layers == prepared::ProofLayers::ALL {
                viewport::show(app, ui, proof, &proof.picture);
            } else {
                let filtered = filtered_picture(app, ui.ctx(), &source, proof, layers);
                match filtered.result.get() {
                    Some(Ok(pic)) => viewport::show(app, ui, proof, pic),
                    Some(Err(msg)) => {
                        ui.label(crate::i18n::msg(msg));
                    }
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(tl!("Updating sheet preview…"));
                        });
                        viewport::show(app, ui, proof, &proof.picture);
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
