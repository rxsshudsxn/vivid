//! Read source paints on a worker. Only the visible image colour rows allocate widgets.
use super::{Bind, Button, Document, Section, Text, Ui, VectorcraftApp, cancel, prepared};
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _};
use serde_json::Value;
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock, Weak};
use vectorcraft_doc::NodeId;

#[derive(Clone)]
struct Palette {
    source: Weak<Document>,
    groups: BTreeSet<NodeId>,
    result: Arc<OnceLock<Result<Value, String>>>,
    cancel: cancel::CancelToken,
}
fn palette(app: &VectorcraftApp, ui: &Ui, doc: &Arc<Document>, groups: &BTreeSet<NodeId>, pixels: bool) -> Palette {
    let key = egui::Id::unique(("output-palette", pixels));
    if let Some(old) = ui.ctx().data_mut(|d| d.get_temp::<Palette>(key)) {
        if old.source.ptr_eq(&Arc::downgrade(doc)) && old.groups == *groups {
            return old;
        }
        old.cancel.cancel();
    }
    let job = Palette { source: Arc::downgrade(doc), groups: groups.clone(), result: Arc::default(), cancel: cancel::CancelToken::new() };
    ui.ctx().data_mut(|d| d.insert_temp(key, job.clone()));
    let task = job.clone();
    let source = doc.clone();
    let ctx = ui.ctx().clone();
    app.jobs().spawn(
        "vivid-selection-colours",
        Box::new(move || {
            let result = vectorcraft_engine::guard::catch_panic(|| {
                cancel::scope(&task.cancel, None, || {
                    cancel::check().map_err(|e| e.to_string())?;
                    prepared::colors::inspect(&source, &json!({"groups":task.groups,"pixels":pixels})).map_err(|e| e.to_string())
                })
            })
            .unwrap_or_else(|_| Err("Could not read the selected colours.".into()));
            let _ = task.result.set(result);
            ctx.request_repaint();
        }),
    );
    job
}
#[derive(Clone)]
struct Choice {
    from: String,
    to: String,
    rgb: [u8; 3],
    pixels: bool,
    swatch: bool,
}
pub(super) fn show(app: &mut VectorcraftApp, ui: &mut Ui, doc: &Arc<Document>, groups: &BTreeSet<NodeId>) {
    if groups.is_empty() {
        return;
    }
    Section::new(tl!("Artwork colours")).show(ui, |ui, _| {
        let id = ui.unique_id().with(("output-replacement", app.session.active().map(|s| s.uid), groups, Arc::as_ptr(doc) as usize));
        let mut choice = ui.ctx().data_mut(|m| m.get_temp::<Choice>(id));
        let has_images = rows(app, ui, doc, groups, false, &mut choice);
        if has_images {
            Section::new(tl!("Image colours")).initially_open(false).show(ui, |ui, _| {
                rows(app, ui, doc, groups, true, &mut choice);
            });
        }
        if let Some(ch) = &mut choice {
            Text::new(format!("{} · {}", tl!("Replace"), ch.from)).show(ui);
            ui.horizontal(|ui| {
                if ui.color_edit_button_srgb(&mut ch.rgb).on_hover_text(tl!("Replacement colour")).changed() {
                    ch.to = format!("#{:02X}{:02X}{:02X}", ch.rgb[0], ch.rgb[1], ch.rgb[2]);
                }
                craft::ui::text::TextField::new(tl!("Replacement hex colour"), Bind::bound(&mut ch.to)).show(ui);
                if let Some(c) = vectorcraft_color::Color::from_hex(&ch.to) {
                    let [r, g, b, _] = c.to_rgba8(1.);
                    ch.rgb = [r, g, b];
                }
            });
            if ch.swatch {
                Text::new(tl!("Replacing this swatch applies a local process colour to the selected artwork.")).show(ui);
            }
            Text::new(tl!("Updates the Design source and every linked copy.")).show(ui);
            if Button::new(tl!("Replace colour")).enabled(vectorcraft_color::Color::from_hex(&ch.to).is_some()).show(ui).clicked()
                && let Err(e) = app.run("output.replaceColor", json!({"groups":groups,"from":ch.from,"to":ch.to,"pixels":ch.pixels}))
            {
                app.status(e);
            }
        }
        if let Some(ch) = choice {
            ui.ctx().data_mut(|m| m.insert_temp(id, ch));
        }
    });
}
fn rows(app: &VectorcraftApp, ui: &mut Ui, doc: &Arc<Document>, groups: &BTreeSet<NodeId>, pixels: bool, choice: &mut Option<Choice>) -> bool {
    let job = palette(app, ui, doc, groups, pixels);
    let Some(result) = job.result.get() else {
        Text::new(tl!("Reading colours…")).show(ui);
        return false;
    };
    let v = match result {
        Ok(v) => v,
        Err(e) => {
            Text::new(crate::i18n::msg(e)).show(ui);
            return false;
        }
    };
    for note in v["notes"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        Text::new(crate::i18n::msg(note)).show(ui);
    }
    if let Some(colors) = v["colors"].as_array() {
        ui.weak(format!("{} {}", colors.len(), tl!("colours used")));
        let h = ui.spacing().interact_size.y.max(32.);
        egui::ScrollArea::vertical().id_salt(("source-colours", pixels)).max_height(h * 5.).show_rows(ui, h, colors.len(), |ui, range| {
            for row in &colors[range] {
                let (Some(key), Some(hex)) = (row["key"].as_str(), row["hex"].as_str()) else {
                    continue;
                };
                let Some(c) = vectorcraft_color::Color::from_hex(hex) else {
                    continue;
                };
                let [r, g, b, _] = c.to_rgba8(1.);
                ui.horizontal(|ui| {
                    let (rect, chip) = ui.allocate_exact_size(egui::vec2(h * 0.8, h * 0.8), egui::Sense::click());
                    ui.painter().rect_filled(rect, 2., egui::Color32::from_rgb(r, g, b));
                    ui.painter().rect_stroke(rect, 2., ui.visuals().widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
                    let label = row["swatch"].as_str().unwrap_or(hex);
                    let env = craft::ui::runtime::env::Env::of(ui);
                    let ink = craft::ui::style::StyleCx::of_env(ui.ctx(), &env).color(env.tokens.color.text.normal).egui();
                    if ui
                        .selectable_label(
                            choice.as_ref().is_some_and(|ch| ch.from == key && ch.pixels == pixels),
                            egui::RichText::new(label).color(ink),
                        )
                        .on_hover_text(format!("{key} · {hex}"))
                        .clicked()
                        || chip.on_hover_text(key).clicked()
                    {
                        *choice = Some(Choice { from: key.into(), to: hex.into(), rgb: [r, g, b], pixels, swatch: row["swatch"].is_string() });
                    }
                    if let Some(count) = row["count"].as_u64() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.weak(format!("×{count}"));
                        });
                    }
                });
            }
        });
    }
    v["embeddedImages"].as_u64().unwrap_or(0) > 0
}
