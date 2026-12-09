use super::*;
use craft::ui::choice::Checkbox;
use craft::ui::contract::Props as _;
use craft::ui::pickers::Select;
use craft::ui::{contract::Sizing, style::Variant, text::TextField};
use prepared::tools::{Bleed, Cut, Method, Roll};
use std::collections::BTreeSet;
use vectorcraft_doc::NodeId;

#[derive(Clone)]
struct Draft {
    source: Weak<Document>,
    selected: BTreeSet<NodeId>,
    all_colours: bool,
    cut: Cut,
    bleed: Bleed,
    roll: Roll,
}
fn default_bleed() -> Bleed {
    Bleed { method: Method::Auto, mm: 3., color: "#ffffff".into() }
}
impl Draft {
    fn new(doc: &Arc<Document>, r: &prepared::Recipe) -> Self {
        let roll = r.roll.clone().unwrap_or_else(|| Roll {
            groups: r.pieces.iter().map(|p| p.group).collect(),
            width_mm: r.width_mm,
            margin_mm: 10.,
            end_margin_mm: None,
            gap_mm: 5.,
            quarter_turns: false,
            copies: 1,
        });
        Self { source: Arc::downgrade(doc), selected: BTreeSet::new(), all_colours: false, cut: Cut::default(), bleed: default_bleed(), roll }
    }
    fn read_selection(&mut self, r: &prepared::Recipe) {
        if let Some(p) = r.pieces.iter().find(|p| self.selected.contains(&p.group)) {
            self.cut = p.cut.clone().unwrap_or_default();
            self.bleed = p.bleed.clone().unwrap_or_else(default_bleed);
        }
    }
}
fn number(ui: &mut Ui, label: &'static str, value: &mut f64, unit: &'static str, min: f64, max: f64) {
    ui.label(label);
    if let Some(v) = craft::ui::text::NumberField::new(label, Bind::given(Some(*value)))
        .sizing(Sizing::FillWidth)
        .unit(unit)
        .range(min..=max)
        .show(ui)
        .events
        .committed()
        .copied()
        .flatten()
    {
        *value = v;
    }
}
fn flag(ui: &mut Ui, label: &'static str, value: &mut bool) {
    if let Some(v) = Checkbox::new(Bind::given(*value)).label(label.to_owned()).show(ui).events.landed() {
        *value = *v;
    }
}
fn text_field(ui: &mut Ui, label: &'static str, value: &mut String) {
    ui.label(label);
    TextField::new(label, Bind::bound(value)).sizing(Sizing::FillWidth).show(ui);
}
pub(super) fn selected(app: &VectorcraftApp, doc: &Document, r: &prepared::Recipe) -> BTreeSet<NodeId> {
    let pieces: BTreeSet<_> = r.pieces.iter().map(|p| p.group).collect();
    app.session
        .active()
        .into_iter()
        .flat_map(|st| &st.selection.objects)
        .filter_map(|id| std::iter::successors(Some(*id), |id| doc.parent_of(*id)).find(|id| pieces.contains(id)))
        .collect()
}
fn draft(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>, r: &prepared::Recipe) -> (egui::Id, Draft) {
    let key = egui::Id::unique(("piece-tool-draft", app.session.active().map(|s| s.uid)));
    let mut d = ctx.data_mut(|m| m.get_temp::<Draft>(key)).unwrap_or_else(|| Draft::new(doc, r));
    if !d.source.ptr_eq(&Arc::downgrade(doc)) {
        d = Draft::new(doc, r);
    }
    let selected = selected(app, doc, r);
    if d.selected != selected {
        d.all_colours = false;
        d.selected = selected;
        d.read_selection(r);
    }
    (key, d)
}
fn select_sources(app: &mut VectorcraftApp, ids: &BTreeSet<NodeId>) {
    if let Err(e) = app.run("select.set", json!({"ids":ids})) {
        app.status(e);
    }
}
pub(crate) fn select_all(app: &mut VectorcraftApp, all: bool) -> Option<Result<serde_json::Value, String>> {
    let doc = app.session.active()?.doc.clone();
    let ctx = app.ui_ctx.clone()?;
    if super::legacy(&doc) {
        return None;
    }
    let r = match prepared::design::workspace(&doc) {
        Ok(r) => r,
        Err(e) => return Some(Err(e.to_string())),
    };
    let (key, mut d) = draft(app, &ctx, &doc, &r);
    d.selected = r.pieces.iter().filter(|_| all).map(|p| p.group).collect();
    let result = app.run("select.set", json!({"ids":d.selected}));
    if result.is_ok() {
        d.read_selection(&r);
        ctx.data_mut(|m| m.insert_temp(key, d));
        ctx.request_repaint();
    }
    Some(result)
}
pub(super) fn canvas_selection(
    app: &mut VectorcraftApp,
    ui: &Ui,
    doc: &Arc<Document>,
    r: &prepared::Recipe,
    pick: Option<(BTreeSet<NodeId>, bool)>,
) -> BTreeSet<NodeId> {
    let (key, mut d) = draft(app, ui.ctx(), doc, r);
    if let Some((ids, toggle)) = pick {
        if !toggle {
            d.selected.clear();
        }
        for id in ids {
            if !toggle || !d.selected.remove(&id) {
                d.selected.insert(id);
            }
        }
        d.read_selection(r);
        d.all_colours = false;
        select_sources(app, &d.selected);
        ui.ctx().data_mut(|m| m.insert_temp(key, d.clone()));
    }
    d.selected
}
pub(super) fn show(app: &mut VectorcraftApp, ui: &mut Ui, doc: &Arc<Document>, r: &prepared::Recipe, active: Inspector) {
    let (key, mut d) = draft(app, ui.ctx(), doc, r);
    let all = r.pieces.iter().map(|p| p.group).collect::<BTreeSet<_>>();
    super::card(ui, |ui| match active {
        Inspector::Inspect => {
            let Some(p) = r.pieces.iter().find(|p| d.selected.contains(&p.group)) else {
                ui.strong(format!("{} {}", r.pieces.len(), tl!("artwork pieces")));
                ui.label(tl!("Choose artwork on the canvas or in the library to see its details."));
                return;
            };
            ui.strong(format!("{} {}", d.selected.len(), tl!("pieces selected")));
            if d.selected.len() > 1 {
                ui.weak(tl!("First selected piece"));
            }
            ui.heading(library::name(doc, p.group));
            let job = preview(app, ui.ctx(), doc);
            if let Some(Ok(proof)) = job.result.get() {
                use vectorcraft_geom::Shape as _;
                let mut hits = proof.hits.iter().filter(|(id, _)| *id == p.group);
                if let Some((_, path)) = hits.next() {
                    let b = path.bounding_box();
                    ui.weak(tl!("Placed size"));
                    ui.heading(size_label(b.size()));
                    ui.columns(2, |cols| {
                        let mm = vectorcraft_doc::Unit::Millimeters.points();
                        cols[0].weak(tl!("X position"));
                        cols[0].label(format!("{:.2} mm", (b.x0 - proof.bounds.x0) / mm));
                        cols[1].weak(tl!("Y position"));
                        cols[1].label(format!("{:.2} mm", (b.y0 - proof.bounds.y0) / mm));
                    });
                    ui.label(format!("{}  ×{}", tl!("On canvas"), hits.count() + 1));
                } else {
                    ui.label(tl!("Not on this sheet. Select and re-nest to include it."));
                }
            }
            ui.separator();
            ui.weak(tl!("Boundary"));
            ui.label(if !p.is_design() {
                tl!("Prepared contour")
            } else if doc.node(p.group).is_some_and(|n| n.clips()) {
                tl!("Clipping mask")
            } else {
                tl!("Artwork outline")
            });
            ui.label(if p.cuts_enabled() { tl!("Cut enabled") } else { tl!("No generated cut") });
            if let Some(b) = &p.bleed {
                ui.label(format!("{}  {} mm", tl!("Bleed"), b.mm));
            }
        }
        Inspector::Colour => {
            ui.label(tl!("Document colour mode"));
            let entries = [Entry::new("rgb", tl!("RGB")), Entry::new("cmyk", tl!("CMYK"))];
            let mode = if doc.color_mode == vectorcraft_doc::ColorMode::Cmyk { "cmyk" } else { "rgb" };
            if let Some(new) = Select::new(tl!("Document colour mode"), Bind::given(mode), &entries).sizing(Sizing::FillWidth).show(ui).value()
                && *new != mode
                && let Err(e) = app.run("file.documentColorMode", json!({"mode":new}))
            {
                app.status(e);
            }
            ui.separator();
            let scopes = [Entry::new(false, tl!("Selected pieces")), Entry::new(true, tl!("All pieces"))];
            ui.label(tl!("Replace in"));
            if let Some(v) = Select::new(tl!("Replace in"), Bind::given(d.all_colours), &scopes).sizing(Sizing::FillWidth).show(ui).value() {
                d.all_colours = *v;
            }
            let targets = if d.all_colours { &all } else { &d.selected };
            if targets.is_empty() {
                ui.label(tl!("Select artwork to inspect its colours."));
            } else {
                super::palette::show(app, ui, doc, targets);
            }
        }
        Inspector::Cut => {
            ui.strong(tl!("Cut contour"));
            ui.weak(tl!("Creates a separate spot path around each selected piece."));
            tool(app, ui, &mut d, Stage::Cut, &all);
            if !prepared::present(doc) {
                Section::new(tl!("Existing boundaries")).initially_open(false).show(ui, |ui, _| {
                    if !d.selected.is_empty()
                        && d.selected.iter().all(|id| doc.node(*id).is_some_and(|n| n.clips()))
                        && Button::new(tl!("Prepare selected pieces")).show(ui).clicked()
                        && let Err(e) = app.run("cut.preparePieces", json!({}))
                    {
                        app.status(e);
                    }
                    crate::production_cut::controls(app, ui);
                });
            }
        }
        Inspector::Bleed => {
            ui.strong(tl!("Bleed"));
            ui.weak(tl!("Extends colour beneath the artwork. A cut path is optional."));
            tool(app, ui, &mut d, Stage::Bleed, &all);
        }
        Inspector::Nest => {
            ui.strong(tl!("Nesting"));
            ui.weak(if d.selected.is_empty() { tl!("All pieces") } else { tl!("Selected pieces only") });
            tool(app, ui, &mut d, Stage::Nest, &all);
            if r.has_sheet()
                && Button::new(tl!("Remove sheet")).variant(Variant::DANGER).show(ui).clicked()
                && let Err(e) = app.run("nest.remove", json!({}))
            {
                app.status(e);
            }
        }
        Inspector::Export => exports(app, ui, [r.pieces.iter().any(|p| p.cuts_enabled()), prepared::present(doc), r.has_sheet()]),
    });
    ui.ctx().data_mut(|m| m.insert_temp(key, d));
}

fn tool(app: &mut VectorcraftApp, ui: &mut Ui, d: &mut Draft, stage: Stage, all: &BTreeSet<NodeId>) {
    let (label, cmd, mut args) = match stage {
        Stage::Cut => {
            flag(ui, tl!("Cut perimeter"), &mut d.cut.enabled);
            flag(ui, tl!("Include internal holes"), &mut d.cut.holes);
            text_field(ui, tl!("Spot ink"), &mut d.cut.ink);
            number(ui, tl!("Cut offset"), &mut d.cut.offset_mm, "mm", -100., 100.);
            ui.weak(tl!("Use a positive offset for an outer cut or a negative offset for an inset."));
            (tl!("Apply cut"), "cut.setPieces", json!(d.cut))
        }
        Stage::Bleed => {
            number(ui, tl!("Bleed amount"), &mut d.bleed.mm, "mm", 0., 100.);
            let methods = [
                Entry::new(Method::Auto, tl!("Automatic")),
                Entry::new(Method::Solid, tl!("Solid colour")),
                Entry::new(Method::Mirror, tl!("Mirror edges")),
                Entry::new(Method::VectorContinuation, tl!("Vector continuation")),
            ];
            ui.label(tl!("Bleed method"));
            if let Some(m) = Select::new(tl!("Bleed method"), Bind::given(d.bleed.method), &methods).sizing(Sizing::FillWidth).show(ui).value() {
                d.bleed.method = *m;
            }
            if d.bleed.method == Method::Solid {
                text_field(ui, tl!("Colour (hex)"), &mut d.bleed.color);
            }
            if d.bleed.method == Method::Mirror {
                Text::new(tl!("Review mirrored corners and narrow tips before printing.")).show(ui);
            }
            (tl!("Apply bleed"), "bleed.setPieces", json!(d.bleed))
        }
        Stage::Nest => {
            number(ui, tl!("Stock width"), &mut d.roll.width_mm, "mm", 1., 100000.);
            let mut end = d.roll.end_margin_mm.unwrap_or(d.roll.margin_mm);
            ui.columns(2, |cols| {
                number(&mut cols[0], tl!("Side margins"), &mut d.roll.margin_mm, "mm", 0., 10000.);
                number(&mut cols[1], tl!("End margins"), &mut end, "mm", 0., 10000.);
            });
            d.roll.end_margin_mm = (end != d.roll.margin_mm).then_some(end);
            number(ui, tl!("Gap between pieces"), &mut d.roll.gap_mm, "mm", 0., 1000.);
            let mut copies = f64::from(d.roll.copies);
            number(ui, tl!("Copies per piece"), &mut copies, "", 1., 1000.);
            d.roll.copies = copies.round() as u32;
            flag(ui, tl!("Allow quarter turns"), &mut d.roll.quarter_turns);
            (tl!("Auto nest"), "nest.repack", json!(d.roll))
        }
    };
    let targets = if stage == Stage::Nest && d.selected.is_empty() { all } else { &d.selected };
    args["groups"] = json!(targets);
    let env = craft::ui::runtime::env::Env::of(ui);
    let cx = craft::ui::style::StyleCx::of_env(ui.ctx(), &env);
    let colors = &env.tokens.color;
    let action = egui::Button::new(egui::RichText::new(label).strong().color(cx.color(colors.text.on_accent).egui()))
        .fill(cx.color(colors.accent.solid).egui())
        .corner_radius(8.)
        .min_size(egui::vec2(ui.available_width(), ui.spacing().interact_size.y.max(36.)));
    if ui.add_enabled(!targets.is_empty(), action).clicked()
        && let Err(e) = app.run(cmd, args)
    {
        app.status(e);
    }
}
