//! One saved, fixed-orientation repeat sheet. Copies are addressed by source link
//! and one-based ordinal. Only stock settings and identities enter undo/native save.
pub(super) mod contours;
mod pdf;
pub mod prepared;
pub use pdf::sheet_pdf;

use super::{CommandSpec, Result, Session, cmd, has_doc, production_bleed as bleed, production_cut as cut};
use crate::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_doc::{Document, NodeId, Unit, cancel};
use vectorcraft_geom::{PathData, PathEl, Point, Rect};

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
    pub group: NodeId,
    artboard: u32,
    pub stock: Stock,
    #[serde(default, rename = "secondPanel", skip_serializing_if = "Option::is_none")]
    pub second_panel: Option<SheetPanel>,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SheetPanel {
    pub group: NodeId,
    source: NodeId,
    artboard: u32,
    pub bleed_mm: f64,
    pub method: cut::BleedMethod,
    pub quantity: u32,
}

impl Sheet {
    pub fn uses_contours(&self) -> bool {
        self.version == 3
    }

    pub fn quantity(&self) -> u32 {
        self.stock.quantity.saturating_add(self.second_panel.map_or(0, |p| p.quantity))
    }

    fn validate(&self) -> Result<()> {
        self.stock.validate()?;
        if let Some(p) = self.second_panel
            && (p.group == self.group
                || p.source == self.source
                || p.quantity == 0
                || self.quantity() > LIMIT
                || !p.bleed_mm.is_finite()
                || p.bleed_mm < 0.)
        {
            return Err(issue("Choose distinct panels, valid bleed and between 1 and 1000 copies in total."));
        }
        Ok(())
    }
}

pub fn settings(doc: &Document) -> Result<Option<Sheet>> {
    let Some(value) = doc.extra.get(KEY) else { return Ok(None) };
    let sheet: Sheet =
        serde_json::from_value(value.clone()).map_err(|_| issue("Unrecognised nesting settings. Open the drawing in a compatible Vivid version."))?;
    if !matches!((sheet.version, sheet.second_panel), (1, None) | (2, Some(_)) | (3, _)) {
        return Err(issue("Unsupported nesting settings version."));
    }
    sheet.validate()?;
    Ok(Some(sheet))
}

/// Bind the mask once. Subsequent settings edits must never retarget a missing mask.
fn update_second(doc: &Document, existing: Option<SheetPanel>, args: &Value) -> Result<Option<SheetPanel>> {
    if args.is_null() {
        return Ok(None);
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Changes {
        group: Option<NodeId>,
        artboard: Option<usize>,
        quantity: Option<u32>,
        bleed_mm: Option<f64>,
        method: Option<cut::BleedMethod>,
    }
    let change: Changes = serde_json::from_value(args.clone()).map_err(|_| issue("Invalid second panel settings."))?;
    let mut panel = match existing {
        Some(panel) => {
            if change.group.is_some_and(|id| id != panel.group) || change.artboard.is_some() {
                return Err(issue("Remove the second panel before linking a different source."));
            }
            panel
        }
        None => {
            let group = change.group.ok_or_else(|| issue("Choose a second clipping group."))?;
            let source = cut::mask_id(doc, group)?;
            let board = cut::source_board(doc, source, Some(group), args)?;
            SheetPanel { group, source, artboard: board.id, quantity: 1, bleed_mm: 0., method: cut::BleedMethod::Reveal }
        }
    };
    panel.quantity = change.quantity.unwrap_or(panel.quantity);
    panel.bleed_mm = change.bleed_mm.unwrap_or(panel.bleed_mm);
    panel.method = change.method.unwrap_or(panel.method);
    Ok(Some(panel))
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    let doc = &s.doc()?.doc;
    if prepared::present(doc) {
        return Err(issue("Remove the prepared sheet before creating a repeat sheet."));
    }
    let existing = settings(doc)?;
    let mut sheet = match &existing {
        Some(sheet) => sheet.clone(),
        None => {
            let c = cut::resolve(doc)?;
            Sheet {
                version: 3,
                source: c.source.id,
                group: c.clip_group.ok_or_else(|| issue("Link a clipping boundary before nesting copies."))?,
                artboard: c.board.id,
                stock: Stock::default(),
                second_panel: None,
            }
        }
    };
    let mut stock = json!(sheet.stock);
    for (k, v) in p.as_object().ok_or_else(|| issue("Supply sheet settings as an object."))? {
        if k == "secondPanel" {
            sheet.second_panel = update_second(doc, sheet.second_panel, v)?;
            if !sheet.uses_contours() {
                sheet.version = if sheet.second_panel.is_some() { 2 } else { 1 };
            }
        } else if k == "packing" {
            if v.as_str() != Some("contour") {
                return Err(issue("Choose contour packing for this sheet."));
            }
            sheet.version = 3;
        } else {
            stock[k] = v.clone();
        }
    }
    sheet.stock = serde_json::from_value(stock).map_err(|_| issue("Invalid sheet settings. Use millimetres and a whole quantity."))?;
    sheet.validate()?;
    if existing.as_ref() != Some(&sheet) {
        s.edit("Set nested sheet", |doc, _| {
            doc.extra.insert(KEY.into(), json!(sheet));
            Ok(())
        })?;
    }
    Ok(json!(sheet))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub copy: u32,
    pub panel: usize,
    pub group: NodeId,
    pub source_copy: u32,
    pub bounds: Rect,
}

pub struct PanelArt {
    pub artwork: Arc<Document>,
    pub bounds: Rect,
    pub trim: PathData,
    outline: PathData,
    pub group: NodeId,
    bleed_mm: f64,
    quantity: u32,
}

pub struct Layout {
    pub panels: Vec<PanelArt>,
    pub source_bounds: Rect,
    pub copies: Vec<Placement>,
    pub sheet: Sheet,
}

impl Layout {
    pub fn missing(&self) -> Vec<(NodeId, u32)> {
        self.panels
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                let missing = p.quantity - self.copies.iter().filter(|c| c.panel == i).count() as u32;
                (missing > 0).then_some((p.group, missing))
            })
            .collect()
    }

    pub fn report(&self) -> Value {
        json!({"units":"pt","settings":self.sheet,"sourceBounds":self.source_bounds,"placements":self.copies,
               "placed":self.copies.len(),"unplaced":self.sheet.quantity() as usize-self.copies.len(),
               "missingByGroup":self.missing()})
    }
}

fn prepare(doc: &Document, panel: SheetPanel) -> Result<PanelArt> {
    let contour = cut::resolve_source(doc, panel.source, Some(panel.group), panel.artboard)?;
    let proof = bleed::prepare_source(doc, &contour, panel.bleed_mm, panel.method)?;
    if proof.uncovered.is_some() {
        return Err(issue("The panel artwork does not cover its bleed. Extend the artwork or reduce the bleed."));
    }
    let Some(vectorcraft_doc::NodeKind::Path { path, .. }) = proof.document.node(contour.source.id).map(|n| &n.kind) else {
        return Err(issue("The printable panel outline is missing."));
    };
    Ok(PanelArt {
        outline: path.clone(),
        artwork: bleed::isolated_panel(proof.document, panel.group)?,
        bounds: proof.bounds,
        trim: contour.path.clone(),
        group: panel.group,
        bleed_mm: panel.bleed_mm,
        quantity: panel.quantity,
    })
}

pub fn layout(doc: &Document) -> Result<Layout> {
    cancel::check()?;
    let sheet = settings(doc)?.ok_or_else(|| issue("Create a nested sheet first."))?;
    let c = cut::resolve(doc).map_err(|e| issue(&format!("Panel {}: {e}", sheet.group)))?;
    if (c.source.id, c.clip_group, c.board.id) != (sheet.source, Some(sheet.group), sheet.artboard) {
        return Err(issue(&format!("Panel {}: the original clipping boundary is no longer linked. Restore it or remove the sheet.", sheet.group)));
    }
    let first = SheetPanel {
        group: sheet.group,
        source: sheet.source,
        artboard: sheet.artboard,
        quantity: sheet.stock.quantity,
        bleed_mm: cut::bleed_mm(doc)?,
        method: cut::bleed_method(doc)?,
    };
    let mut panels = Vec::new();
    for panel in std::iter::once(first).chain(sheet.second_panel) {
        panels.push(prepare(doc, panel).map_err(|e| match e {
            EngineError::Other(reason) => issue(&format!("Panel {}: {reason}", panel.group)),
            other => other,
        })?);
    }
    let source_bounds = panels[0].bounds;
    if sheet.uses_contours() {
        let copies = contour_copies(&panels, &sheet)?;
        return Ok(Layout { panels, source_bounds, copies, sheet });
    }
    // Versions 1 and 2 reproduce the positions of previously saved and approved print sheets.
    let stock = sheet.stock;
    let pt = Unit::Millimeters.points();
    let margin = stock.margin_mm * pt;
    let gap = stock.spacing_mm * pt;
    let right = stock.width_mm * pt - margin;
    let bottom = stock.height_mm * pt - margin;
    let mut copies = Vec::new();
    let (mut x, mut y, mut row_height) = (margin, margin, 0.0_f64);
    // Native coordinates increase downwards. All panels in a row share its maximum height.
    for (index, panel) in panels.iter().enumerate() {
        let (w, h) = (panel.bounds.width(), panel.bounds.height());
        for source_copy in 1..=panel.quantity {
            cancel::check()?;
            if margin + w > right + 1e-9 || y + h > bottom + 1e-9 {
                break;
            }
            if x + w > right + 1e-9 {
                let next_y = y + row_height + gap;
                if next_y + h > bottom + 1e-9 {
                    break;
                }
                y = next_y;
                x = margin;
                row_height = 0.;
            }
            let copy = copies.len() as u32 + 1;
            copies.push(Placement { copy, panel: index, group: panel.group, source_copy, bounds: Rect::new(x, y, x + w, y + h) });
            x += w + gap;
            row_height = row_height.max(h);
            cancel::progress(u64::from(copy), u64::from(sheet.quantity()), "Nested copies");
        }
    }
    Ok(Layout { panels, source_bounds, copies, sheet })
}

fn contour_copies(panels: &[PanelArt], sheet: &Sheet) -> Result<Vec<Placement>> {
    let pt = Unit::Millimeters.points();
    let margin = sheet.stock.margin_mm * pt;
    let tolerance = 0.01 * pt;
    let mut strip = contours::Strip::new(
        sheet.stock.width_mm * pt - 2.0 * margin,
        sheet.stock.height_mm * pt - 2.0 * margin,
        sheet.stock.spacing_mm * pt,
        tolerance,
    );
    let mut copies = Vec::new();
    for (index, panel) in panels.iter().enumerate() {
        let b = panel.bounds;
        let mut edges = Vec::new();
        let mut start = Point::ZERO;
        let mut last = start;
        let local = |p: Point| [p.x - b.x0, p.y - b.y0];
        vectorcraft_geom::flatten(panel.outline.to_bezpath(), tolerance, |el| match el {
            PathEl::MoveTo(p) => {
                start = p;
                last = p;
            }
            PathEl::LineTo(p) => {
                edges.push((local(last), local(p)));
                last = p;
            }
            PathEl::ClosePath => {
                edges.push((local(last), local(start)));
                last = start;
            }
            _ => {}
        });
        let Some(profile) = strip.profile(edges, b.width(), b.height()) else { continue };
        for source_copy in 1..=panel.quantity {
            cancel::check()?;
            let Some((x, y)) = strip.place(&profile) else { break };
            let copy = copies.len() as u32 + 1;
            let bounds = Rect::new(margin + x, margin + y, margin + x + b.width(), margin + y + b.height());
            copies.push(Placement { copy, panel: index, group: panel.group, source_copy, bounds });
            cancel::progress(u64::from(copy), u64::from(sheet.quantity()), "Nested copies");
        }
    }
    Ok(copies)
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "output.pieces", "List Output pieces", [], None, "{} visible Design artwork and saved Output settings", has_doc, |s, _| {
            let doc = &s.doc()?.doc;
            let r = prepared::design::workspace(doc)?;
            Ok(json!({"pieces": r.pieces, "sheet":r.has_sheet()}))
        }),
        cmd!(
            "nest.set",
            "Set nested sheet",
            [],
            None,
            "{widthMm?,heightMm?,spacingMm?,marginMm?,quantity?,secondPanel?,packing?: contour} nest using the printable outline; packing: contour also migrates a saved row layout; secondPanel accepts group, artboard index, quantity, bleedMm and method, or null to remove",
            has_doc,
            set
        ),
        cmd!(
            "nest.setPlacements",
            "Set Output placements",
            [],
            None,
            "{version:1,artboard,widthMm,heightMm,pieces:[{group,frame,cuts:[id],at:[xPt,yPt]}]} place prepared pieces in Output; keep the editable source artboard in Design",
            has_doc,
            prepared::set
        ),
        cmd!(
            "cut.preparePieces",
            "Prepare selected pieces",
            [],
            None,
            "{groups?:[id]} use clipped groups with approved spot cut paths on the source artboard",
            has_doc,
            prepared::prepare_selection
        ),
        cmd!(
            "cut.setPieces",
            "Apply cut to pieces",
            [],
            None,
            "{groups:[id],enabled,holes,offsetMm,ink} configure prepared cut contours",
            has_doc,
            prepared::tools::set_cut
        ),
        cmd!(
            "bleed.setPieces",
            "Apply bleed to pieces",
            [],
            None,
            "{groups:[id],method,mm,color} set prepared piece bleed",
            has_doc,
            prepared::tools::set_bleed
        ),
        cmd!(query "output.colors", "Inspect piece colours", [], None,
            "{groups:[id], pixels?:bool} inspect artwork colours in selected source pieces, including embedded pixel colours on request",
            has_doc, |s,p| prepared::colors::inspect(&s.doc()?.doc,p)),
        cmd!(
            "output.replaceColor",
            "Replace piece colour",
            [],
            None,
            "{groups:[id], from:colour key, to:hex, pixels?:bool} change a vector or embedded pixel colour in the selected sources and all linked copies",
            has_doc,
            |s, p| prepared::colors::replacement(&s.doc()?.doc, p)?.commit(s)
        ),
        cmd!(
            "nest.repack",
            "Re-nest pieces",
            [],
            None,
            "{groups:[id],widthMm,marginMm,endMarginMm?,gapMm,quarterTurns,copies} nest by printable contours on roll stock",
            has_doc,
            prepared::tools::repack
        ),
        cmd!(query "nest.inspect","Inspect nested sheet",[],None,"{} get sheet settings, per-copy envelopes in points and unplaced count",has_doc,|s,_| {let doc=&s.doc()?.doc; if prepared::present(doc){prepared::inspect(doc)}else{Ok(layout(doc)?.report())}}),
        cmd!(query "nest.export","Export sheet PDF",[],None,"{path:PDF filename} export the complete nested sheet with printed bleed and the CutContour spot ink",has_doc,pdf::export),
        cmd!("nest.remove", "Remove nested sheet", [], None, "{} remove the stock settings and linked repeats", has_doc, |s, _| {
            if prepared::present(&s.doc()?.doc) || settings(&s.doc()?.doc)?.is_some() {
                s.edit("Remove nested sheet", |doc, _| {
                    doc.extra.remove(KEY);
                    if prepared::present(doc) {
                        let mut r = prepared::recipe(doc)?;
                        if r.version >= 2 {
                            r.roll = None;
                            r.pieces.retain(|p| !p.is_design() || p.cut.is_some() || p.bleed.is_some());
                            if r.pieces.is_empty() {
                                doc.extra.remove(prepared::KEY);
                            } else {
                                doc.extra.insert(prepared::KEY.into(), json!(r));
                            }
                        } else {
                            doc.extra.remove(prepared::KEY);
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(Value::Null)
        }),
    ]
}
