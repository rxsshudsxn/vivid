//! One saved, fixed-orientation repeat sheet. Copies are addressed by source link
//! and one-based ordinal. Only stock settings and identities enter undo/native save.
mod pdf;
pub use pdf::sheet_pdf;

use super::{CommandSpec, Result, Session, cmd, has_doc, production_bleed as bleed, production_cut as cut};
use crate::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_doc::{Document, NodeId, Unit, cancel};
use vectorcraft_geom::Rect;

const KEY: &str = "vividNest";
pub const LIMIT: u32 = 1000;

fn issue(s: &str) -> EngineError {
    EngineError::Other(s.into())
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Stock {
    pub width_mm: f64,
    pub height_mm: f64,
    pub spacing_mm: f64,
    pub margin_mm: f64,
    pub quantity: u32,
}

impl Default for Stock {
    fn default() -> Self {
        Self { width_mm: 170., height_mm: 105., spacing_mm: 3., margin_mm: 5., quantity: 6 }
    }
}

impl Stock {
    fn validate(&self) -> Result<()> {
        if !(1..=LIMIT).contains(&self.quantity) {
            return Err(issue("Choose between 1 and 1000 linked copies."));
        }
        for mm in [self.width_mm, self.height_mm, self.margin_mm, self.spacing_mm] {
            if !(0.0..=100_000.).contains(&mm) {
                return Err(issue("Sheet dimensions and clearances must be finite and between 0 and 100000 mm."));
            }
        }
        if self.width_mm <= 0. || self.height_mm <= 0. {
            return Err(issue("Sheet width and height must be positive."));
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sheet {
    version: u32,
    source: NodeId,
    group: NodeId,
    artboard: u32,
    pub stock: Stock,
}

pub fn settings(doc: &Document) -> Result<Option<Sheet>> {
    let Some(value) = doc.extra.get(KEY) else { return Ok(None) };
    let sheet: Sheet =
        serde_json::from_value(value.clone()).map_err(|_| issue("Unrecognised nesting settings. Open the drawing in a compatible Vivid version."))?;
    if sheet.version != 1 {
        return Err(issue("Unsupported nesting settings version."));
    }
    sheet.stock.validate()?;
    Ok(Some(sheet))
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    let doc = &s.doc()?.doc;
    let existing = settings(doc)?;
    let mut sheet = match &existing {
        Some(sheet) => sheet.clone(),
        None => {
            let c = cut::resolve(doc)?;
            Sheet {
                version: 1,
                source: c.source.id,
                group: c.clip_group.ok_or_else(|| issue("Link a clipping boundary before nesting copies."))?,
                artboard: c.board.id,
                stock: Stock::default(),
            }
        }
    };
    let mut stock = json!(sheet.stock);
    for (k, v) in p.as_object().ok_or_else(|| issue("Supply sheet settings as an object."))? {
        stock[k] = v.clone();
    }
    sheet.stock = serde_json::from_value(stock).map_err(|_| issue("Invalid sheet settings. Use millimetres and a whole quantity."))?;
    sheet.stock.validate()?;
    if existing.as_ref() != Some(&sheet) {
        s.edit("Set nested sheet", |doc, _| {
            doc.extra.insert(KEY.into(), json!(sheet));
            Ok(())
        })?;
    }
    Ok(json!(sheet))
}

#[derive(Serialize)]
pub struct Placement {
    pub copy: u32,
    pub bounds: Rect,
}

pub struct Layout {
    pub artwork: Arc<Document>,
    pub source_bounds: Rect,
    pub copies: Vec<Placement>,
    pub sheet: Sheet,
}

impl Layout {
    pub fn report(&self) -> Value {
        json!({"units":"pt","settings":self.sheet,"sourceBounds":self.source_bounds,"placements":self.copies,
               "placed":self.copies.len(),"unplaced":self.sheet.stock.quantity as usize-self.copies.len()})
    }
}

pub fn layout(doc: &Document) -> Result<Layout> {
    cancel::check()?;
    let sheet = settings(doc)?.ok_or_else(|| issue("Create a nested sheet first."))?;
    let c = cut::resolve(doc)?;
    if (c.source.id, c.clip_group, c.board.id) != (sheet.source, Some(sheet.group), sheet.artboard) {
        return Err(issue("The sheet's original clipping boundary is no longer linked. Restore it or remove the sheet and start again."));
    }
    let panel = bleed::prepare_panel(doc, cut::bleed_mm(doc)?)?;
    if panel.uncovered.is_some() {
        return Err(issue("The panel artwork does not cover its bleed. Extend the artwork or reduce the bleed."));
    }
    let b = panel.bounds;
    let stock = sheet.stock;
    let pt = Unit::Millimeters.points();
    let margin = stock.margin_mm * pt;
    let gap = stock.spacing_mm * pt;
    let mut copies = Vec::new();
    let mut column = 0u32;
    let mut row = 0u32;
    // Identical upright envelopes fill rows from the top left. Compute positions
    // from integer indices to avoid accumulating error across long runs.
    let x = |i: u32| margin + f64::from(i) * (b.width() + gap);
    let y = |i: u32| margin + f64::from(i) * (b.height() + gap);
    let right = stock.width_mm * pt - margin;
    let bottom = stock.height_mm * pt - margin;
    for copy in 1..=stock.quantity {
        cancel::check()?;
        if x(column) + b.width() > right + 1e-9 {
            column = 0;
            row += 1;
        }
        if x(column) + b.width() > right + 1e-9 || y(row) + b.height() > bottom + 1e-9 {
            break;
        }
        copies.push(Placement { copy, bounds: Rect::new(x(column), y(row), x(column) + b.width(), y(row) + b.height()) });
        cancel::progress(u64::from(copy), u64::from(stock.quantity), "Nested copies");
        column += 1;
    }
    cancel::check()?;
    Ok(Layout { artwork: bleed::isolated_panel(panel.document, sheet.group)?, source_bounds: b, copies, sheet })
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "nest.set",
            "Set nested sheet",
            [],
            None,
            "{widthMm?,heightMm?,spacingMm?,marginMm?,quantity?} create or adjust the linked upright sheet",
            has_doc,
            set
        ),
        cmd!(query "nest.inspect","Inspect nested sheet",[],None,"{} get sheet settings, per-copy envelopes in points and unplaced count",has_doc,|s,_| Ok(layout(&s.doc()?.doc)?.report())),
        cmd!(query "nest.export","Export sheet PDF",[],None,"{path:PDF filename} export the complete nested sheet with printed bleed and the CutContour spot ink",has_doc,pdf::export),
        cmd!("nest.remove", "Remove nested sheet", [], None, "{} remove the stock settings and linked repeats", has_doc, |s, _| {
            if settings(&s.doc()?.doc)?.is_some() {
                s.edit("Remove nested sheet", |doc, _| {
                    doc.extra.remove(KEY);
                    Ok(())
                })?;
            }
            Ok(Value::Null)
        }),
    ]
}
