//! Operator review of an immutable cutting job. Discovery and preparation cannot transmit.
mod device;
mod preview;
use crate::{VectorcraftApp, file_asks};
use craft::host::{PickRequest, Picked};
use craft::theme::ControlSize;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, Sizing};
use craft::ui::pickers::Select;
use egui::{Context, Ui};
use std::sync::{Arc, OnceLock};
use vectorcraft_cutter::{Job, MAX_LENGTH_MM, MAX_WIDTH_MM};
use vectorcraft_doc::{Document, NodeId, cancel};
use vectorcraft_engine::cmd::{
    cutter::{Plan, Settings, Source, prepare},
    production_nest::prepared,
};

type Task<T> = Arc<OnceLock<Result<T, String>>>;

fn task<T: Send + Sync + 'static>(
    app: &VectorcraftApp,
    ctx: &Context,
    name: &'static str,
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Task<T> {
    let slot: Task<T> = Arc::default();
    let result = slot.clone();
    let ctx = ctx.clone();
    app.jobs().spawn(
        name,
        Box::new(move || {
            let done = vectorcraft_engine::guard::catch_panic(f).and_then(|r| r);
            let _ = result.set(done);
            ctx.request_repaint();
        }),
    );
    // ThreadJobs drops the closure when the OS refuses to start a worker.
    if Arc::strong_count(&slot) == 1 && slot.get().is_none() {
        let _ = slot.set(Err(tl!("Could not start the cutter operation.").to_string()));
    }
    slot
}

struct Proof {
    plan: Plan,
    bytes: Arc<[u8]>,
}

pub(crate) struct Review {
    uid: u64,
    doc: Arc<Document>,
    ids: Vec<NodeId>,
    groups: Vec<NodeId>,
    settings: Settings,
    proof: Task<Proof>,
    token: cancel::CancelToken,
    calibration: bool,
    travel: bool,
    device: device::Panel,
    initial_focus: bool,
    restore: egui::Id,
}

pub(super) fn open(app: &mut VectorcraftApp, ctx: &Context, restore: egui::Id) {
    if app.cutter_review.is_some() {
        return;
    }
    let Some(st) = app.session.active() else { return };
    let ids = st.selection.objects.clone();
    let groups = prepared::recipe(&st.doc).ok().map_or_else(
        || ids.clone(),
        |recipe| {
            let pieces: std::collections::HashSet<_> = recipe.pieces.iter().map(|p| p.group).collect();
            ids.iter()
                .filter_map(|id| st.doc.ancestry(*id)?.into_iter().rev().find(|a| pieces.contains(a)))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect()
        },
    );
    let source = if ids.is_empty() {
        Source::Output
    } else if !groups.is_empty() && prepared::present(&st.doc) {
        Source::SelectedPieces
    } else {
        Source::SelectedArtwork
    };
    let mut review = Review {
        uid: st.uid,
        doc: st.doc.clone(),
        ids,
        groups,
        settings: Settings { source, length_mm: 500., margin_mm: 5., ..Settings::default() },
        proof: Arc::default(),
        token: cancel::CancelToken::new(),
        calibration: false,
        travel: false,
        device: Default::default(),
        initial_focus: true,
        restore,
    };
    review.prepare(app, ctx);
    app.cutter_review = Some(review);
}

impl Review {
    fn prepare(&mut self, app: &VectorcraftApp, ctx: &Context) {
        self.token.cancel();
        self.token = cancel::CancelToken::new();
        self.device.disarm();
        let token = self.token.clone();
        let doc = self.doc.clone();
        let ids = if self.settings.source == Source::SelectedPieces { self.groups.clone() } else { self.ids.clone() };
        let s = self.settings.clone();
        let calibration = self.calibration;
        self.proof = task(app, ctx, "cutter-preview", move || {
            cancel::scope(&token, None, || {
                let plan = if calibration {
                    // Validate the fixed 5 mm inset against the operator's actual material.
                    let paths = vectorcraft_cutter::calibration()?.paths().to_vec();
                    let job = Job::new(paths, s.width_mm, s.length_mm)?;
                    Plan { stock: None, job, dimensions: [50., 50.], warnings: Vec::new(), removed: 0, colours: Vec::new() }
                } else {
                    prepare(&doc, &ids, &s).map_err(|e| e.to_string())?
                };
                cancel::check().map_err(|e| e.to_string())?;
                let bytes = Arc::from(plan.job.encode());
                Ok(Proof { plan, bytes })
            })
        });
    }

    fn material(&mut self, ui: &mut Ui) {
        ui.strong(tl!("Material"));
        field(ui, tl!("Usable width"), &mut self.settings.width_mm, "mm", 0.025..=MAX_WIDTH_MM);
        field(ui, tl!("Available length"), &mut self.settings.length_mm, "mm", 0.025..=MAX_LENGTH_MM);
        if self.calibration {
            ui.label(tl!("Calibration uses a fixed 5 mm inset."));
        } else {
            field(ui, tl!("Material margin"), &mut self.settings.margin_mm, "mm", 0.0..=MAX_LENGTH_MM);
        }
    }

    fn artwork(&mut self, ui: &mut Ui) {
        ui.separator();
        let s = &mut self.settings;
        let scopes = [Source::Output, Source::SelectedPieces, Source::SelectedArtwork, Source::Layer].map(|source| {
            let name = scope(&source);
            Entry::new(source, name)
        });
        select(ui, tl!("Cut from"), &mut s.source, &scopes);
        if s.source == Source::Layer {
            let mut layers = vec![Entry::new(None, tl!("Choose layer"))];
            layers.extend(self.doc.layers.iter().map(|n| Entry::new(Some(n.id), n.name.clone().unwrap_or_else(|| tl!("Layer").to_string()))));
            select(ui, tl!("Layer"), &mut s.layer, &layers);
        }
        if matches!(s.source, Source::SelectedPieces | Source::SelectedArtwork) {
            let ids = if s.source == Source::SelectedPieces { &self.groups } else { &self.ids };
            if let [id] = ids.as_slice()
                && let Some(n) = self.doc.node(*id)
                && let Some(name) = &n.name
            {
                ui.label(name);
            } else {
                ui.label(format!("{} {}", ids.len(), tl!("selected")));
            }
        }
        if s.nest_to_stock && !matches!(s.source, Source::Output | Source::SelectedPieces) {
            s.nest_to_stock = false;
        }
        if s.nest_to_stock {
            return;
        }
        let choices = self.proof.get().and_then(|v| v.as_ref().ok()).map(|p| p.plan.colours.as_slice()).unwrap_or_default();
        let mut colours = vec![Entry::new(None, tl!("All colours"))];
        colours.extend(choices.iter().map(|&c| Entry::new(Some(c), hex(c))));
        select(ui, tl!("Colour"), &mut s.colour, &colours);
    }

    fn layout(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        ui.strong(tl!("Layout"));
        if prepared::present(&self.doc)
            && matches!(s.source, Source::Output | Source::SelectedPieces)
            && ui.checkbox(&mut s.nest_to_stock, tl!("Nest on cutter stock at 100%")).changed()
            && s.nest_to_stock
        {
            s.scale_percent = 100.;
            s.rotation = 0;
            s.mirror = false;
            s.mirror_vertical = false;
            s.x_mm = 0.;
            s.y_mm = 0.;
            s.colour = None;
            s.stock_sheet = 1;
        }
        if s.nest_to_stock {
            ui.checkbox(&mut s.allow_rotation, tl!("Allow rotation"));
            field(ui, tl!("Piece gap"), &mut s.spacing_mm, "mm", 0.0..=MAX_LENGTH_MM);
            let mut copies = f64::from(s.copies);
            field(ui, tl!("Copies per piece"), &mut copies, "", 1.0..=1000.);
            s.copies = copies.round() as u32;
            let report = self.proof.get().and_then(|r| r.as_ref().ok()).and_then(|p| p.plan.stock.as_ref());
            let mut sheet = s.stock_sheet as f64;
            field(ui, tl!("Cutter sheet"), &mut sheet, "", 1.0..=report.map_or(1000., |r| r.sheet_counts.len() as f64));
            s.stock_sheet = sheet.round() as usize;
            if let Some(r) = report {
                ui.label(format!("{} {} / {} · {} {}", tl!("Sheet"), r.sheet, r.sheet_counts.len(), r.placements.len(), tl!("pieces")));
                ui.label(r.placements.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "));
                if let Some(gap) = r.closest_gap_mm {
                    ui.label(format!("{} {gap:.2} mm · {} {:.2} mm", tl!("Closest gap"), tl!("edge"), r.edge_clearance_mm));
                } else {
                    ui.label(format!("{} {:.2} mm", tl!("Edge clearance"), r.edge_clearance_mm));
                }
                if !r.unplaced.is_empty() {
                    ui.label(format!("{}: {}", tl!("Unplaced"), r.unplaced.join(", ")));
                }
            }
            return;
        }
        field(ui, tl!("Scale"), &mut s.scale_percent, "%", 1.0..=1000.0);
        ui.horizontal(|ui| {
            ui.label(tl!("Rotate"));
            for angle in [0, 90, 180, 270] {
                if layout_button(ui, s.rotation == angle, format!("{angle}°")).clicked() {
                    s.rotation = angle;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(tl!("Mirror"));
            for (label, horizontal, vertical) in [(tl!("None"), false, false), (tl!("Horizontal"), true, false), (tl!("Vertical"), false, true)] {
                if layout_button(ui, (s.mirror, s.mirror_vertical) == (horizontal, vertical), label).clicked() {
                    (s.mirror, s.mirror_vertical) = (horizontal, vertical);
                }
            }
        });
        field(ui, tl!("X from margin"), &mut s.x_mm, "mm", 0.0..=MAX_WIDTH_MM);
        field(ui, tl!("Y from margin"), &mut s.y_mm, "mm", 0.0..=MAX_LENGTH_MM);
        if ui.add_enabled(s.x_mm != 0. || s.y_mm != 0., egui::Button::new(tl!("Align to margin"))).clicked() {
            s.x_mm = 0.;
            s.y_mm = 0.;
        }
        let mut copies = f64::from(s.copies);
        field(ui, tl!("Copies"), &mut copies, "", 1.0..=1000.0);
        s.copies = copies.round() as u32;
        field(ui, tl!("Copy spacing"), &mut s.spacing_mm, "mm", 0.0..=MAX_LENGTH_MM);
    }

    fn cut_settings(&mut self, ui: &mut Ui) {
        ui.strong(tl!("Cut settings"));
        let s = &mut self.settings;
        let mut passes = f64::from(s.passes);
        field(ui, tl!("Passes"), &mut passes, "", 1.0..=10.);
        s.passes = passes.round() as u32;
        field(ui, tl!("Curve tolerance"), &mut s.tolerance_mm, "mm", 0.01..=1.);
        ui.checkbox(&mut s.optimise, tl!("Optimise travel"));
    }
}

fn layout_button(ui: &mut Ui, selected: bool, label: impl Into<egui::WidgetText>) -> egui::Response {
    ui.add(egui::Button::new(label.into()).selected(selected).wrap_mode(egui::TextWrapMode::Extend))
}

fn select<T: craft::behavior::Value>(ui: &mut Ui, label: &'static str, value: &mut T, entries: &[Entry<T>]) {
    ui.horizontal(|ui| {
        ui.label(label);
        if let Some(next) = Select::new(label, Bind::given(value.clone()), entries).size(ControlSize::Sm).sizing(Sizing::FillWidth).show(ui).value() {
            *value = next.clone();
        }
    });
}

fn scope(s: &Source) -> &'static str {
    match s {
        Source::Output => tl!("Entire Output"),
        Source::SelectedPieces => tl!("Selected pieces"),
        Source::SelectedArtwork => tl!("Selected artwork"),
        Source::Layer => tl!("Document layer"),
    }
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
fn field(ui: &mut Ui, label: &'static str, v: &mut f64, unit: &'static str, range: std::ops::RangeInclusive<f64>) {
    use craft::ui::text::{NumberField, StepArrows};
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(Some(next)) = NumberField::new(label, Bind::given(Some(*v)))
                .size(ControlSize::Sm)
                .step_arrows(StepArrows::Leading)
                .step(if *range.end() <= 1. { 0.01 } else { 1. })
                .unit(unit)
                .range(range)
                .show(ui)
                .events
                .committed()
            {
                *v = *next;
            }
        });
    });
}

fn export(app: &mut VectorcraftApp, proof: &Proof) {
    let filename = proof
        .plan
        .stock
        .as_ref()
        .map_or_else(|| "Cutting job.plt".to_owned(), |r| format!("Cutter sheet {} of {}.plt", r.sheet, r.sheet_counts.len()));
    let request = PickRequest::save("cutter-job").file_name(filename).filter("CAMM-GL III", &["plt"]).suggested_extension("plt");
    let bytes = proof.bytes.clone();
    file_asks::ask(app, request, file_asks::Owner::Document, move |app, picked| {
        let path = match picked {
            Picked::Saved { path, .. } => path,
            Picked::Failed(e) | Picked::Unavailable(e) => return Err(e),
            _ => return Ok(serde_json::Value::Null),
        };
        if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("plt")) {
            return Err(tl!("Choose a .plt destination for the cutting job.").into());
        }
        let st = app.session.active().ok_or(tl!("No open drawing."))?;
        let resolved = path.canonicalize().ok();
        for src in [&st.path, &st.imported_from, &st.links_from].into_iter().filter_map(Option::as_deref) {
            let src = std::path::Path::new(src);
            if path == src || resolved.as_ref().is_some_and(|p| src.canonicalize().ok().as_ref() == Some(p)) {
                return Err(tl!("Choose a destination separate from the source artwork.").into());
            }
        }
        let path = path.to_str().ok_or(tl!("Choose a valid destination path."))?.to_owned();
        vectorcraft_engine::file_access::check_write(&path)?;
        crate::background::run(
            app,
            true,
            tl!("Export cutting job").into(),
            Some(st.uid),
            move |write| {
                write(&path, &bytes)?;
                Ok(serde_json::json!({"path":path,"bytes":bytes.len()}))
            },
            |app, result| {
                app.status(match &result {
                    Ok(_) => tl!("Exported cutting job").into(),
                    Err(e) => e.clone(),
                });
                result
            },
        )
    });
}

pub(crate) fn show(app: &mut VectorcraftApp, ctx: &Context) {
    let Some(mut r) = app.cutter_review.take() else { return };
    r.device.poll(app);
    let current = app.session.active().is_some_and(|st| st.uid == r.uid && Arc::ptr_eq(&r.doc, &st.doc) && st.selection.objects == r.ids);
    if !current && !r.device.sending() {
        r.token.cancel();
        app.status(tl!("Drawing or selection changed. Reopen Send to Cutter to review it."));
        return;
    }
    let area = ctx.content_rect().size();
    let width = (area.x - 40.).clamp(240., 1060.);
    let short = area.y < 650.;
    let height = if short { (area.y - 365.).clamp(90., 200.) } else { (area.y - 250.).clamp(200., 420.) };
    let frame =
        egui::Frame::window(&ctx.global_style()).inner_margin(ctx.global_style().spacing.window_margin + ctx.global_style().spacing.window_margin);
    let modal = egui::Modal::new(egui::Id::unique("output.cutter.review")).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        ui.heading(tl!("Send to Cutter"));
        ui.separator();
        let old = r.settings.clone();
        let was_test = r.calibration;
        let busy = r.device.sending();
        let proof = r.proof.clone();
        let mut refresh = false;
        let travel = r.travel;
        ui.add_enabled_ui(!busy, |ui| {
            ui.columns_const(|[preview, material, layout]| {
                preview::draw(preview, &old, proof.get(), height, was_test, travel);
                preview.checkbox(&mut r.travel, tl!("Show tool-up travel"));
                if preview.button(if r.calibration { tl!("Review artwork") } else { tl!("Test cut…") }).clicked() {
                    r.calibration = !r.calibration;
                }
                if r.device.consumed() && preview.button(tl!("Prepare another job")).clicked() {
                    refresh = true;
                }
                if short {
                    preview.separator();
                    preview.add_enabled_ui(!r.calibration, |ui| r.cut_settings(ui));
                }
                r.device.controls(app, material, &mut r.settings);
                material.separator();
                r.material(material);
                material.add_enabled_ui(!r.calibration, |ui| r.artwork(ui));
                layout.add_enabled_ui(!r.calibration, |ui| {
                    r.layout(ui);
                    if !short {
                        ui.separator();
                        r.cut_settings(ui);
                    }
                });
            });
        });
        if r.settings.nest_to_stock && old != r.settings && old.stock_sheet == r.settings.stock_sheet {
            r.settings.stock_sheet = 1;
        }
        if old != r.settings || was_test != r.calibration || refresh {
            r.prepare(app, ctx);
        }
        ui.separator();
        let p = r.proof.get().and_then(|v| v.as_ref().ok());
        r.device.actions(app, ui, p, &r.settings, r.calibration);
        ui.horizontal(|ui| {
            let close = ui.add_enabled(!busy, egui::Button::new(tl!("Close")));
            if r.initial_focus {
                close.request_focus();
                r.initial_focus = false;
            }
            if close.clicked() {
                ui.close();
            }
            if ui.add_enabled(p.is_some() && !busy, egui::Button::new(tl!("Export cutting job…"))).clicked()
                && let Some(p) = p
            {
                export(app, p);
            }
        });
    });
    if modal.should_close() && !r.device.sending() {
        r.token.cancel();
        ctx.memory_mut(|m| m.request_focus(r.restore));
    } else {
        app.cutter_review = Some(r);
    }
}
