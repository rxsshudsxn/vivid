//! Operator review of an immutable cutting job. Discovery and preparation cannot transmit.
mod device;
mod preview;
use crate::{VectorcraftApp, file_asks};
use craft::host::{PickRequest, Picked};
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
                    Plan { job, dimensions: [50., 50.], warnings: Vec::new(), removed: 0, colours: Vec::new() }
                } else {
                    prepare(&doc, &ids, &s).map_err(|e| e.to_string())?
                };
                cancel::check().map_err(|e| e.to_string())?;
                let bytes = Arc::from(plan.job.encode());
                Ok(Proof { plan, bytes })
            })
        });
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.strong(tl!("Material"));
        field(ui, tl!("Usable width"), &mut self.settings.width_mm, "mm", 0.025..=MAX_WIDTH_MM);
        field(ui, tl!("Available length"), &mut self.settings.length_mm, "mm", 0.025..=MAX_LENGTH_MM);
        if self.calibration {
            ui.label(tl!("Calibration uses a fixed 5 mm inset."));
            return;
        }
        field(ui, tl!("Material margin"), &mut self.settings.margin_mm, "mm", 0.0..=MAX_LENGTH_MM);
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
        ui.collapsing(tl!("Layout and cut settings"), |ui| {
            let rotations = [0, 90, 180, 270].map(|a| Entry::new(a, format!("{a}°")));
            select(ui, tl!("Rotation"), &mut s.rotation, &rotations);
            ui.checkbox(&mut s.mirror, tl!("Mirror horizontally"));
            field(ui, tl!("X from margin"), &mut s.x_mm, "mm", 0.0..=MAX_WIDTH_MM);
            field(ui, tl!("Y from margin"), &mut s.y_mm, "mm", 0.0..=MAX_LENGTH_MM);
            let mut copies = f64::from(s.copies);
            field(ui, tl!("Copies"), &mut copies, "", 1.0..=1000.);
            s.copies = copies.round() as u32;
            field(ui, tl!("Copy spacing"), &mut s.spacing_mm, "mm", 0.0..=MAX_LENGTH_MM);
            let mut passes = f64::from(s.passes);
            field(ui, tl!("Passes"), &mut passes, "", 1.0..=10.);
            s.passes = passes.round() as u32;
            field(ui, tl!("Curve tolerance"), &mut s.tolerance_mm, "mm", 0.01..=1.);
            ui.checkbox(&mut s.optimise, tl!("Optimise travel"));
            let choices = self.proof.get().and_then(|v| v.as_ref().ok()).map(|p| p.plan.colours.as_slice()).unwrap_or_default();
            let mut colours = vec![Entry::new(None, tl!("All colours"))];
            colours.extend(choices.iter().map(|&c| Entry::new(Some(c), hex(c))));
            select(ui, tl!("Colour"), &mut s.colour, &colours);
        });
    }
}

fn select<T: craft::behavior::Value>(ui: &mut Ui, label: &'static str, value: &mut T, entries: &[Entry<T>]) {
    ui.label(label);
    if let Some(next) = Select::new(label, Bind::given(value.clone()), entries).sizing(Sizing::FillWidth).show(ui).value() {
        *value = next.clone();
    }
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
    if let Some(value) = super::measurement(ui, label, *v, unit, range) {
        *v = value;
    }
}

fn export(app: &mut VectorcraftApp, proof: &Proof) {
    let request = PickRequest::save("cutter-job").file_name("Cutting job.plt").filter("CAMM-GL III", &["plt"]).suggested_extension("plt");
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
    let width = (area.x - 56.).clamp(200., 900.);
    let height = (area.y - 190.).clamp(130., 510.);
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
        let mut controls = |ui: &mut Ui| {
            ui.add_enabled_ui(!busy, |ui| {
                r.device.controls(app, ui, &mut r.settings);
                ui.separator();
                r.controls(ui);
                ui.separator();
                if ui.button(if r.calibration { tl!("Review artwork") } else { tl!("Test cut…") }).clicked() {
                    r.calibration = !r.calibration;
                }
                ui.checkbox(&mut r.travel, tl!("Show tool-up travel"));
                if r.device.consumed() && ui.button(tl!("Prepare another job")).clicked() {
                    refresh = true;
                }
            });
        };
        if width >= 600. {
            ui.allocate_ui_with_layout(egui::vec2(width, height), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(width - 282.);
                    preview::draw(ui, &old, proof.get(), height, was_test, travel);
                });
                ui.add_space(8.);
                ui.vertical(|ui| {
                    ui.set_width(252.);
                    egui::ScrollArea::vertical().id_salt("cutter-options").max_height(height).show(ui, &mut controls);
                });
            });
        } else {
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                preview::draw(ui, &old, proof.get(), height * 0.6, was_test, travel);
                controls(ui);
            });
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
