//! Output placements for already prepared, clipped print-and-cut groups.
//! Only identities and stock positions are saved. Artwork stays on its Design artboard.
use super::{LIMIT, Result, Session, cut, issue};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::Arc};
use vectorcraft_color::Paint;
use vectorcraft_doc::{Document, NodeId, NodeKind, Unit, cancel};
use vectorcraft_geom::{Affine, Rect};

pub(super) const KEY: &str = "vividOutputPlacements";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    #[default]
    Cut,
    Bleed,
    Nest,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Recipe {
    pub version: u32,
    pub artboard: u32,
    pub width_mm: f64,
    pub height_mm: f64,
    pub pieces: Vec<Piece>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub group: NodeId,
    pub frame: NodeId,
    pub cuts: Vec<NodeId>,
    /// Stock position of the upper-left corner of the group's clipping frame, in points.
    pub at: [f64; 2],
}

pub fn present(doc: &Document) -> bool {
    doc.extra.contains_key(KEY)
}

fn parse(value: &Value) -> Result<Recipe> {
    let r: Recipe = serde_json::from_value(value.clone()).map_err(|_| issue("Invalid saved Output placements."))?;
    if r.version != 1
        || r.pieces.is_empty()
        || r.pieces.len() > LIMIT as usize
        || [r.width_mm, r.height_mm].into_iter().any(|v| !(0.001..=100000.).contains(&v))
    {
        return Err(issue("Unsupported Output layout version, stock size or piece count."));
    }
    Ok(r)
}

pub fn recipe(doc: &Document) -> Result<Recipe> {
    parse(doc.extra.get(KEY).ok_or_else(|| issue("No prepared Output layout."))?)
}

fn stock(r: &Recipe) -> Rect {
    let pt = Unit::Millimeters.points();
    Rect::new(0., 0., r.width_mm * pt, r.height_mm * pt)
}

fn bounds(doc: &Document, p: &Piece) -> Result<Rect> {
    let node = doc.node(p.group).ok_or_else(|| issue("An Output piece has been deleted. Restore its source group."))?;
    let NodeKind::Group { children, clip: true } = &node.kind else {
        return Err(issue("An Output piece needs its original clipped group."));
    };
    let Some(frame) = children.first().filter(|f| f.id == p.frame) else {
        return Err(issue("The linked piece frame has been replaced."));
    };
    let NodeKind::Path { path, clipping: true, .. } = &frame.kind else {
        return Err(issue("The piece frame must be a clipping path."));
    };
    let cuts: BTreeSet<_> = p.cuts.iter().copied().collect();
    if cuts.is_empty()
        || cuts.len() != p.cuts.len()
        || !node.visible
        || !p.at.iter().all(|v| v.is_finite())
        || children
            .iter()
            .filter(|n| {
                cuts.contains(&n.id)
                    && n.visible
                    && matches!(n.kind, NodeKind::Path { .. })
                    && !n.appearance.has_visible_fill()
                    && n.appearance.stroke().is_some_and(|stroke| {
                        stroke.visible && stroke.width > 0. && matches!(&stroke.paint, Paint::Solid{swatch:Some(s),..} if s==cut::INK)
                    })
            })
            .count()
            != cuts.len()
    {
        return Err(issue("A prepared piece needs its visible named CutContour paths and a finite stock position."));
    }
    path.bounds().ok_or_else(|| issue("The piece frame is empty."))
}

fn validate(doc: &Document, r: &Recipe) -> Result<NodeId> {
    if !doc.artboards.iter().any(|b| b.id == r.artboard) {
        return Err(issue("The source artboard is missing."));
    }
    if !doc.swatches.iter().any(|s| s.name == cut::INK && s.spot) {
        return Err(issue("Restore the named CutContour spot ink before using this layout."));
    }
    let first = r.pieces.first().ok_or_else(|| issue("Choose at least one piece."))?;
    let layer = doc
        .parent_of(first.group)
        .filter(|id| {
            doc.layers
                .iter()
                .any(|l| l.id == *id && l.visible && matches!(l.kind, NodeKind::Layer { clip: false, printable: true, template: false, .. }))
        })
        .ok_or_else(|| issue("Prepared pieces must belong to a visible printable layer."))?;
    let mut seen = BTreeSet::new();
    for p in &r.pieces {
        cancel::check()?;
        if !seen.insert(p.group) || doc.parent_of(p.group) != Some(layer) {
            return Err(issue("Choose distinct piece groups from the same layer."));
        }
        let frame = bounds(doc, p)?;
        let placed = Rect::new(p.at[0], p.at[1], p.at[0] + frame.width(), p.at[1] + frame.height());
        if !stock(r).inflate(1e-6, 1e-6).contains_rect(placed) {
            return Err(issue("A piece frame extends beyond the stock."));
        }
    }
    Ok(layer)
}

pub(super) fn set(s: &mut Session, args: &Value) -> Result<Value> {
    let doc = &s.doc()?.doc;
    if super::settings(doc)?.is_some() {
        return Err(issue("Remove the existing repeat sheet before assigning prepared placements."));
    }
    if present(doc) {
        recipe(doc)?;
    }
    let r = parse(args)?;
    validate(doc, &r)?;
    s.edit("Set Output placements", |doc, _| {
        doc.extra.insert(KEY.into(), json!(r));
        Ok(())
    })?;
    Ok(json!({"placed":r.pieces.len()}))
}

pub fn inspect(doc: &Document) -> Result<Value> {
    let r = recipe(doc)?;
    validate(doc, &r)?;
    Ok(json!({"units":"pt","placed":r.pieces.len(),"unplaced":0,"settings":r}))
}

pub fn drawing(doc: &Document, stage: Stage) -> Result<Document> {
    let r = recipe(doc)?;
    let layer = validate(doc, &r)?;
    let mut out = doc.clone();
    out.artboards.retain(|b| b.id == r.artboard);
    if stage == Stage::Nest {
        out.artboards[0].rect = stock(&r);
        out.artboards[0].color = None;
    }
    let mut pieces = Vec::with_capacity(r.pieces.len());
    for p in &r.pieces {
        cancel::check()?;
        let mut node = doc.node(p.group).ok_or_else(|| issue("The source piece is missing."))?.clone();
        match stage {
            Stage::Nest => {
                let b = bounds(doc, p)?;
                node.transform(Affine::translate((p.at[0] - b.x0, p.at[1] - b.y0)), false);
            }
            Stage::Cut | Stage::Bleed => {
                let children = node.children_mut().ok_or_else(|| issue("The source piece must be a group."))?;
                children.retain(|n| n.id == p.frame || (stage == Stage::Cut) == p.cuts.contains(&n.id));
            }
        }
        pieces.push(Arc::new(node));
    }
    out.layers.retain(|l| l.id == layer);
    *Arc::make_mut(&mut out.layers[0]).children_mut().ok_or_else(|| issue("The piece layer is missing."))? = pieces;
    out.drop_lookup_cache();
    Ok(out)
}

pub fn pdf(doc: &Document, stage: Stage) -> Result<Vec<u8>> {
    let out = drawing(doc, stage)?;
    let options = super::bleed::print_options(
        doc,
        match stage {
            Stage::Cut => "Cut plate",
            Stage::Bleed => "Artwork with bleed",
            Stage::Nest => "Nested print and cut sheet",
        },
    );
    let report = vectorcraft_pdf::export_with_report(&out, &options).map_err(|e| issue(&e.to_string()))?;
    if !report.warnings.is_empty() || !report.setting_notes.is_empty() {
        return Err(issue(&report.warnings.into_iter().chain(report.setting_notes).collect::<Vec<_>>().join(". ")));
    }
    cancel::check()?;
    Ok(report.bytes)
}
