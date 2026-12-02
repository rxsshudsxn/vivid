use super::*;
use craft::ui::choice::Checkbox;
use craft::ui::contract::Props as _;
use craft::ui::pickers::Select;
use craft::ui::text::{NumberField, TextField};
use prepared::tools::{Bleed, Cut, Method, Roll};
use std::collections::BTreeSet;
use vectorcraft_doc::NodeId;

#[derive(Clone)]
struct Draft {
    source: Weak<Document>,
    selected: BTreeSet<NodeId>,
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
            gap_mm: 5.,
            quarter_turns: false,
            copies: 1,
        });
        let mut d =
            Self { source: Arc::downgrade(doc), selected: roll.groups.iter().copied().collect(), cut: Cut::default(), bleed: default_bleed(), roll };
        d.read_selection(r);
        d
    }
    fn read_selection(&mut self, r: &prepared::Recipe) {
        if let Some(p) = r.pieces.iter().find(|p| self.selected.contains(&p.group)) {
            self.cut = p.cut.clone().unwrap_or_default();
            self.bleed = p.bleed.clone().unwrap_or_else(default_bleed);
        }
    }
}
fn number(ui: &mut Ui, label: &'static str, value: &mut f64, unit: &'static str, min: f64, max: f64) {
    ui.horizontal(|ui| {
        Text::new(label).show(ui);
        if let Some(v) = NumberField::new(label, Bind::given(Some(*value))).unit(unit).range(min..=max).show(ui).events.committed().copied().flatten()
        {
            *value = v;
        }
    });
}
fn flag(ui: &mut Ui, label: &'static str, value: &mut bool) {
    if let Some(v) = Checkbox::new(Bind::given(*value)).label(label.to_owned()).show(ui).events.landed() {
        *value = *v;
    }
}
fn text_field(ui: &mut Ui, label: &'static str, value: &mut String) {
    Text::new(label).show(ui);
    TextField::new(label, Bind::bound(value)).show(ui);
}
fn draft(app: &VectorcraftApp, ctx: &Context, doc: &Arc<Document>, r: &prepared::Recipe) -> (egui::Id, Draft) {
    let key = egui::Id::unique(("piece-tool-draft", app.session.active().map(|s| s.uid)));
    let mut d = ctx.data_mut(|m| m.get_temp::<Draft>(key)).unwrap_or_else(|| Draft::new(doc, r));
    if !d.source.ptr_eq(&Arc::downgrade(doc)) {
        let mut fresh = Draft::new(doc, r);
        fresh.selected = d.selected.intersection(&r.pieces.iter().map(|p| p.group).collect()).copied().collect();
        fresh.read_selection(r);
        d = fresh;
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
    if !prepared::present(&doc) {
        return None;
    }
    let r = match prepared::recipe(&doc) {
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
        select_sources(app, &d.selected);
        ui.ctx().data_mut(|m| m.insert_temp(key, d.clone()));
    }
    d.selected
}
pub(super) fn show(app: &mut VectorcraftApp, ui: &mut Ui, doc: &Arc<Document>, r: &prepared::Recipe) {
    let (key, mut d) = draft(app, ui.ctx(), doc, r);
    let before = d.selected.clone();
    ui.horizontal(|ui| {
        Text::new(format!("{} / {} {}", d.selected.len(), r.pieces.len(), tl!("pieces"))).show(ui);
        if Button::new(tl!("Select all")).show(ui).clicked() {
            d.selected = r.pieces.iter().map(|p| p.group).collect();
        }
        if Button::new(tl!("Clear")).show(ui).clicked() {
            d.selected.clear();
        }
    });
    let names =
        r.pieces.iter().filter(|p| d.selected.contains(&p.group)).filter_map(|p| doc.node(p.group)?.name.as_deref()).collect::<Vec<_>>().join(", ");
    if !names.is_empty() {
        Text::new(names).show(ui);
    }
    Section::new(tl!("Choose pieces")).initially_open(false).show(ui, |ui, _| {
        egui::ScrollArea::vertical().id_salt("output-piece-list").max_height(110.).show(ui, |ui| {
            for p in &r.pieces {
                let name = doc.node(p.group).and_then(|n| n.name.clone()).unwrap_or_else(|| format!("{} {}", tl!("Piece"), p.group));
                if let Some(&yes) = Checkbox::new(Bind::given(d.selected.contains(&p.group))).label(name).show(ui).events.landed() {
                    if yes {
                        d.selected.insert(p.group);
                    } else {
                        d.selected.remove(&p.group);
                    }
                }
            }
        });
    });
    if d.selected != before {
        d.read_selection(r);
        select_sources(app, &d.selected);
    }
    super::palette::show(app, ui, doc, &d.selected);
    for (stage, title) in [(Stage::Cut, tl!("Cut")), (Stage::Bleed, tl!("Bleed")), (Stage::Nest, tl!("Nest"))] {
        let open = if r.has_sheet() { stage == Stage::Nest } else { stage == Stage::Cut };
        Section::new(title).initially_open(open).show(ui, |ui, _| {
            tool(app, ui, &mut d, stage);
            let (label, cmd) = match stage {
                Stage::Cut => (tl!("Export cut plate…"), "cut.export"),
                Stage::Bleed => (tl!("Export bleed PDF…"), "bleed.export"),
                Stage::Nest => (tl!("Export sheet PDF…"), "nest.export"),
            };
            if Button::new(label).enabled(stage != Stage::Nest || r.has_sheet()).show(ui).clicked()
                && let Err(e) = app.run(cmd, json!({}))
            {
                app.status(e);
            }
            if stage == Stage::Nest
                && r.has_sheet()
                && Button::new(tl!("Remove sheet")).show(ui).clicked()
                && let Err(e) = app.run("nest.remove", json!({}))
            {
                app.status(e);
            }
        });
    }
    ui.ctx().data_mut(|m| m.insert_temp(key, d));
}

fn tool(app: &mut VectorcraftApp, ui: &mut Ui, d: &mut Draft, stage: Stage) {
    let (label, cmd, mut args) = match stage {
        Stage::Cut => {
            flag(ui, tl!("Cut perimeter"), &mut d.cut.enabled);
            flag(ui, tl!("Include approved holes"), &mut d.cut.holes);
            text_field(ui, tl!("Spot ink"), &mut d.cut.ink);
            number(ui, tl!("Cut offset"), &mut d.cut.offset_mm, "mm", -100., 100.);
            (tl!("Apply cut"), "cut.setPieces", json!(d.cut))
        }
        Stage::Bleed => {
            number(ui, tl!("Bleed amount"), &mut d.bleed.mm, "mm", 0., 100.);
            let methods = [
                Entry::new(Method::Auto, tl!("Auto · use existing artwork")),
                Entry::new(Method::Solid, tl!("Solid colour")),
                Entry::new(Method::Mirror, tl!("Mirror edges")),
                Entry::new(Method::VectorContinuation, tl!("Vector continuation")),
            ];
            if let Some(m) = Select::new(tl!("Bleed method"), Bind::given(d.bleed.method), &methods).show(ui).value() {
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
            number(ui, tl!("Edge margin"), &mut d.roll.margin_mm, "mm", 0., 10000.);
            number(ui, tl!("Gap between pieces"), &mut d.roll.gap_mm, "mm", 0., 1000.);
            let mut copies = f64::from(d.roll.copies);
            number(ui, tl!("Copies per piece"), &mut copies, "", 1., 1000.);
            d.roll.copies = copies.round() as u32;
            flag(ui, tl!("Allow quarter turns"), &mut d.roll.quarter_turns);
            (tl!("Re-nest selected pieces"), "nest.repack", json!(d.roll))
        }
    };
    args["groups"] = json!(d.selected);
    if Button::new(label).enabled(!d.selected.is_empty()).show(ui).clicked() {
        match app.run(cmd, args) {
            Ok(_) => (),
            Err(e) => app.status(e),
        }
    }
}
