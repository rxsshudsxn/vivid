//! Output placements for already prepared, clipped print-and-cut groups.
//! Only identities and stock positions are saved. Artwork stays on its Design artboard.
pub mod colors;
pub mod design;
pub mod tools;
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

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Recipe {
    pub version: u32,
    pub artboard: u32,
    pub width_mm: f64,
    pub height_mm: f64,
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<tools::Roll>,
}

impl Recipe {
    /// Version 1 records fixed placements. Version 2 has a sheet once a roll is configured.
    pub fn has_sheet(&self) -> bool {
        self.version == 1 || self.roll.is_some()
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub group: NodeId,
    pub frame: NodeId,
    pub cuts: Vec<NodeId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cut: Option<tools::Cut>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bleed: Option<tools::Bleed>,
    /// Stock position of the upper-left corner of the group's clipping frame, in points.
    pub at: [f64; 2],
}

pub fn present(doc: &Document) -> bool {
    doc.extra.contains_key(KEY)
}

fn parse(value: &Value) -> Result<Recipe> {
    let r: Recipe = serde_json::from_value(value.clone()).map_err(|_| issue("Invalid saved Output placements."))?;
    if !matches!(r.version, 1..=3)
        || (r.version < 3 && r.pieces.iter().any(Piece::is_design))
        || (r.version == 1 && (r.roll.is_some() || r.pieces.iter().any(|p| p.cut.is_some() || p.bleed.is_some())))
        || r.pieces.is_empty()
        || r.pieces.len() > LIMIT as usize
        || [r.width_mm, r.height_mm].into_iter().any(|v| !(0.001..=100000.).contains(&v))
    {
        return Err(issue("Unsupported Output layout version, stock size or piece count."));
    }
    tools::validate_settings(&r)?;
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
    if r.version == 3 {
        let available: BTreeSet<_> = design::sources(doc)?.into_iter().collect();
        let mut seen = BTreeSet::new();
        for p in &r.pieces {
            if !available.contains(&p.group) || !seen.insert(p.group) {
                return Err(issue("Restore the missing or hidden source, or remove it from the job."));
            }
            if !p.is_design() {
                bounds(doc, p)?;
            }
        }
        return doc.layers.first().map(|l| l.id).ok_or_else(|| issue("Add a layer to the drawing."));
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
        if r.version == 1 && !stock(r).inflate(1e-6, 1e-6).contains_rect(placed) {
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
    if let Some(roll) = &r.roll {
        return tools::layout(doc,&r,roll).map(|l|json!({"units":"pt","placed":l.copies.len(),"unplaced":0,"widthMm":roll.width_mm,"heightMm":l.height_mm,"placements":l.copies,"settings":r}));
    }
    if r.version >= 2 {
        return Ok(json!({"units":"pt","placed":0,"unplaced":r.pieces.len(),"settings":r}));
    }
    Ok(json!({"units":"pt","placed":r.pieces.len(),"unplaced":0,"settings":r}))
}

pub fn drawing(doc: &Document, stage: Stage) -> Result<Document> {
    let r = recipe(doc)?;
    let r = if stage == Stage::Bleed && r.version == 3 && !r.has_sheet() { design::workspace(doc)? } else { r };
    if stage == Stage::Nest && !r.has_sheet() {
        return Err(issue("Re-nest the pieces to check clearances after changing print settings."));
    }
    project(doc, &r, stage, ProofLayers::ALL)
}

/// The single Output canvas combines print and cut at the current production positions.
pub fn output_drawing(doc: &Document, r: &Recipe) -> Result<Document> {
    output_preview(doc, r, ProofLayers::ALL)
}

/// Display filters on a sheet proof. Stock and placements always use the saved recipe.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ProofLayers {
    pub artwork: bool,
    pub cuts: bool,
    pub bleed: bool,
}
impl ProofLayers {
    pub const ALL: Self = Self { artwork: true, cuts: true, bleed: true };
}

pub fn output_preview(doc: &Document, r: &Recipe, layers: ProofLayers) -> Result<Document> {
    project(doc, r, Stage::Nest, layers)
}

fn project(doc: &Document, r: &Recipe, stage: Stage, layers: ProofLayers) -> Result<Document> {
    let layer = validate(doc, r)?;
    let mut out = doc.clone();
    out.artboards.retain(|b| b.id == r.artboard);
    if r.version == 3 && (stage != Stage::Nest || !r.has_sheet()) {
        let mut area = out.artboards[0].rect;
        for p in &r.pieces {
            let pad = p.bleed.as_ref().map_or(0., |b| b.mm) + p.cut.as_ref().map_or(0., |c| c.offset_mm.max(0.));
            let pad = pad * Unit::Millimeters.points();
            let b = design::bounds(doc, p.group)?;
            let extent = doc.node(p.group).and_then(|n| n.visual_bounds()).map_or(b, |v| b.union(v));
            area = area.union(extent.inflate(pad, pad));
        }
        out.artboards[0].rect = area;
    }
    if stage == Stage::Nest && r.has_sheet() {
        out.artboards[0].rect = stock(r);
        out.artboards[0].color = None;
    }
    if r.version >= 2 {
        return tools::drawing(doc, out, r, layer, stage, layers);
    }
    let mut pieces = Vec::with_capacity(r.pieces.len());
    for p in &r.pieces {
        cancel::check()?;
        let mut node = doc.node(p.group).ok_or_else(|| issue("The source piece is missing."))?.clone();
        match stage {
            Stage::Nest => {
                let b = bounds(doc, p)?;
                if layers != ProofLayers::ALL {
                    let children = node.children_mut().ok_or_else(|| issue("The source piece must be a group."))?;
                    children.retain(|n| n.id == p.frame || if p.cuts.contains(&n.id) { layers.cuts } else { layers.artwork });
                }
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
    if stage == Stage::Cut && !recipe(doc)?.pieces.iter().any(Piece::cuts_enabled) {
        return Err(issue("Apply a cut to at least one piece before exporting a cut plate."));
    }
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

/// Register selected native piece groups on their source artboard. Their existing cut ink
/// identifies candidate paths, but the containing perimeter must be unambiguous.
pub(super) fn prepare_selection(s: &mut Session, args: &Value) -> Result<Value> {
    let st = s.doc()?;
    let doc = &st.doc;
    if present(doc) || super::settings(doc)?.is_some() {
        return Err(issue("This drawing already has Output settings."));
    }
    let ids: Vec<NodeId> = match args.get("groups") {
        Some(v) => serde_json::from_value(v.clone()).map_err(|_| issue("Invalid piece selection."))?,
        None => st.selection.objects.clone(),
    };
    let mut pieces = Vec::new();
    let board = st
        .active_artboard
        .and_then(|id| doc.artboards.iter().find(|b| b.id == id))
        .or_else(|| doc.artboards.first())
        .ok_or_else(|| issue("Choose a source artboard."))?;
    for group in ids {
        let children = doc
            .node(group)
            .filter(|n| n.clips())
            .and_then(|n| n.children())
            .ok_or_else(|| issue("Select clipped piece groups containing the artwork and its named cut paths."))?;
        let frame = children.first().ok_or_else(|| issue("The selected group has no frame."))?.id;
        let mut cuts: Vec<_> = children
            .iter()
            .skip(1)
            .filter_map(|n| {
                let stroke = n.appearance.stroke()?;
                if !matches!(&stroke.paint,Paint::Solid{swatch:Some(name),..} if name==cut::INK) {
                    return None;
                }
                Some((n.id, n.path_data()?.bounds()?))
            })
            .collect();
        let Some(outer) = cuts.iter().position(|(_, b)| cuts.iter().all(|(_, c)| b.contains_rect(*c))) else {
            return Err(issue("The selected piece needs one outer CutContour path enclosing its holes."));
        };
        if cuts.iter().filter(|(_, b)| *b == cuts[outer].1).count() != 1 {
            return Err(issue("The selected piece has ambiguous outer cut paths."));
        }
        cuts.swap(0, outer);
        if !board.rect.contains_rect(cuts[0].1) {
            return Err(issue("Select pieces inside the active artboard."));
        }
        pieces.push(Piece { group, frame, cuts: cuts.into_iter().map(|(id, _)| id).collect(), at: [0., 0.], cut: None, bleed: None });
    }
    let r = Recipe { version: 2, artboard: board.id, width_mm: 1230., height_mm: 1000., pieces, roll: None };
    let r = parse(&json!(r))?;
    validate(doc, &r)?;
    s.edit("Prepare selected pieces", |doc, _| {
        doc.extra.insert(KEY.into(), json!(r));
        Ok(())
    })?;
    Ok(json!({"pieces":r.pieces.len()}))
}

/// Report the spot plates actually requested by the exported piece selection.
pub fn export_inks(doc: &Document, nested: bool, report: &mut Value) -> Result<()> {
    let mut inks = BTreeSet::new();
    if present(doc) {
        let r = recipe(doc)?;
        for p in &r.pieces {
            if nested && r.roll.as_ref().is_some_and(|v| !v.groups.contains(&p.group)) {
                continue;
            }
            if p.cuts_enabled() {
                inks.insert(p.cut.as_ref().map_or(cut::INK, |c| c.ink.as_str()).to_owned());
            }
        }
    } else {
        inks.insert(cut::INK.to_owned());
    }
    if inks.len() == 1 {
        report["ink"] = json!(inks.first());
    }
    report["inks"] = json!(inks);
    Ok(())
}

pub fn piece_settings(doc: &Document, stage: Stage) -> Result<Value> {
    let r = recipe(doc)?;
    let rows = r
        .pieces
        .iter()
        .map(|p| match stage {
            Stage::Cut => {
                let mut settings = p.cut.clone().unwrap_or_default();
                settings.enabled = p.cuts_enabled();
                json!({"group":p.group,"paths":p.cuts,"settings":settings})
            }
            _ => json!({"group":p.group,"prepared":!p.is_design() && p.bleed.is_none(),"settings":p.bleed}),
        })
        .collect::<Vec<_>>();
    Ok(json!({"pieces":rows,"artboard":r.artboard}))
}
