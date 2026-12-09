//! Prepare immutable, full-scale device coordinates from a document snapshot. The same plan
//! feeds the CLI, agent queries and the operator's Output review. No motion is a command.
pub mod stock;
use super::{CommandSpec, Result, Session, cmd, has_doc, production_cut as cut, production_nest as nest};
use crate::EngineError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use vectorcraft_cad::hpgl::write::cutter::{centerlines, order};
use vectorcraft_cutter::{Job, UNITS_PER_MM};
use vectorcraft_doc::{Document, Node, NodeId, Unit, cancel};
use vectorcraft_geom::{Affine, Point, Rect};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    #[default]
    Output,
    SelectedPieces,
    SelectedArtwork,
    Layer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Settings {
    pub source: Source,
    pub nest_to_stock: bool,
    pub allow_rotation: bool,
    pub stock_sheet: usize,
    pub width_mm: f64,
    pub length_mm: f64,
    pub margin_mm: f64,
    pub x_mm: f64,
    pub y_mm: f64,
    pub rotation: i32,
    pub mirror: bool,
    pub mirror_vertical: bool,
    pub scale_percent: f64,
    pub copies: u32,
    pub spacing_mm: f64,
    pub passes: u32,
    pub tolerance_mm: f64,
    pub optimise: bool,
    pub layer: Option<NodeId>,
    pub colour: Option<[u8; 3]>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            source: Source::Output,
            nest_to_stock: false,
            allow_rotation: true,
            stock_sheet: 1,
            width_mm: 450.,
            length_mm: 300.,
            margin_mm: 0.,
            x_mm: 0.,
            y_mm: 0.,
            rotation: 0,
            mirror: false,
            mirror_vertical: false,
            scale_percent: 100.,
            copies: 1,
            spacing_mm: 5.,
            passes: 1,
            tolerance_mm: 0.05,
            optimise: true,
            layer: None,
            colour: None,
        }
    }
}

pub struct Plan {
    pub job: Job,
    pub stock: Option<stock::Report>,
    pub warnings: Vec<String>,
    pub removed: usize,
    pub dimensions: [f64; 2],
    pub colours: Vec<[u8; 3]>,
}

fn issue(s: impl Into<String>) -> EngineError {
    EngineError::Other(s.into())
}

fn selected_geometry(doc: &Document, ids: &[NodeId]) -> Result<(Document, bool)> {
    let mut plate = doc.clone();
    plate.layers = super::fileio::enclosed(doc, &ids.iter().copied().collect(), false);
    plate.drop_lookup_cache();
    if plate.layers.is_empty() {
        return Err(issue("Select visible cutting geometry."));
    }
    Ok((plate, false))
}

fn imported_contours(doc: &Document) -> Result<(Document, bool)> {
    use vectorcraft_color::Paint;
    if !doc.swatches.iter().any(|swatch| swatch.spot && swatch.name == cut::INK) {
        return Err(issue("Link a cut boundary, choose artwork, or supply named CutContour spot paths."));
    }
    let mut ids = Vec::new();
    doc.walk(|node| {
        if (node.path_data().is_some() || matches!(node.kind, vectorcraft_doc::NodeKind::Compound { .. }))
            && node.appearance.stroke().is_some_and(|stroke| {
                stroke.visible
                    && stroke.opacity > 0.
                    && stroke.width > 0.
                    && matches!(&stroke.paint, Paint::Solid {swatch:Some(name), ..} if name == cut::INK)
            })
        {
            ids.push(node.id);
        }
    });
    selected_geometry(doc, &ids)
}

fn source(doc: &Document, ids: &[NodeId], s: &Settings) -> Result<(Document, bool)> {
    let mm = Unit::Millimeters.points();
    match s.source {
        Source::SelectedArtwork | Source::Layer => {
            let target = if s.source == Source::Layer {
                vec![s.layer.filter(|id| doc.layers.iter().any(|l| l.id == *id)).ok_or_else(|| issue("Choose a document layer."))?]
            } else {
                ids.to_vec()
            };
            selected_geometry(doc, &target)
        }
        Source::Output | Source::SelectedPieces => {
            let selected = s.source == Source::SelectedPieces;
            if selected && ids.is_empty() {
                return Err(issue("Select Output pieces to cut."));
            }
            if nest::prepared::present(doc) {
                let r = nest::prepared::recipe(doc)?;
                if selected {
                    if ids.iter().any(|id| !r.pieces.iter().any(|p| p.group == *id)) {
                        return Err(issue("Choose pieces from the Output library."));
                    }
                    let plate = nest::prepared::drawing(doc, nest::prepared::Stage::Cut)?;
                    return selected_geometry(&plate, ids);
                }
                let drawing = nest::prepared::output_preview(doc, &r, nest::prepared::ProofLayers { artwork: false, cuts: true, bleed: false })?;
                return Ok((drawing, r.has_sheet()));
            }
            if let Some(sheet) = nest::settings(doc)? {
                let layout = nest::layout(doc)?;
                if !layout.missing().is_empty() {
                    return Err(issue("Some requested copies are missing from the sheet."));
                }
                let mut plate = Document::new_with_mode(sheet.stock.width_mm * mm, sheet.stock.height_mm * mm, doc.color_mode);
                let (_, stroke) = cut::cut_ink();
                let layer = plate.layers[0].id;
                for copy in &layout.copies {
                    if selected && !ids.contains(&copy.group) {
                        continue;
                    }
                    let panel = &layout.panels[copy.panel];
                    let mut path = panel.trim.clone();
                    path.transform(Affine::translate((copy.bounds.x0 - panel.bounds.x0, copy.bounds.y0 - panel.bounds.y0)));
                    let node = Node::path(plate.alloc_id(), path, stroke.clone());
                    plate.insert(Some(layer), usize::MAX, node)?;
                }
                return Ok((plate, !selected));
            }
            if !cut::linked(doc) {
                if selected {
                    return imported_contours(&selected_geometry(doc, ids)?.0);
                }
                return imported_contours(doc);
            }
            let c = cut::resolve(doc)?;
            if selected && !(ids.contains(&c.source.id) || c.clip_group.is_some_and(|g| ids.contains(&g))) {
                return Err(issue("Select the linked cut boundary."));
            }
            let mut plate = Document::new_with_mode(c.board.rect.width(), c.board.rect.height(), doc.color_mode);
            plate.artboards[0].rect = c.board.rect;
            let node = Node::path(plate.alloc_id(), c.path.clone(), cut::cut_ink().1);
            plate.insert(Some(plate.layers[0].id), 0, node)?;
            Ok((plate, false))
        }
    }
}

/// Smallest cyclic rotation in linear time, including rings that revisit a vertex.
fn canonical(mut points: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if points.first() != points.last() {
        let back: Vec<_> = points.iter().copied().rev().collect();
        return points.min(back);
    }
    points.pop();
    fn rotate(p: &mut [(i64, i64)]) {
        let n = p.len();
        let (mut a, mut b, mut k) = (0, 1, 0);
        while a < n && b < n && k < n {
            let x = p[(a + k) % n];
            let y = p[(b + k) % n];
            match x.cmp(&y) {
                std::cmp::Ordering::Equal => {
                    k += 1;
                    continue;
                }
                std::cmp::Ordering::Greater => {
                    a += k + 1;
                    if a == b {
                        a += 1
                    }
                }
                std::cmp::Ordering::Less => {
                    b += k + 1;
                    if a == b {
                        b += 1
                    }
                }
            }
            k = 0;
        }
        p.rotate_left(a.min(b) % n);
    }
    let mut back: Vec<_> = points.iter().copied().rev().collect();
    rotate(&mut points);
    rotate(&mut back);
    let mut ring = points.min(back);
    ring.push(ring[0]);
    ring
}

pub fn prepare(doc: &Document, ids: &[NodeId], s: &Settings) -> Result<Plan> {
    use vectorcraft_cutter::{MAX_LENGTH_MM, MAX_WIDTH_MM};
    let mm = Unit::Millimeters.points();
    let valid_material = s.width_mm > 0. && s.width_mm <= MAX_WIDTH_MM && s.length_mm > 0. && s.length_mm <= MAX_LENGTH_MM;
    let valid_offsets = [s.margin_mm, s.spacing_mm, s.x_mm, s.y_mm].iter().all(|n| (0.0..=MAX_LENGTH_MM).contains(n));
    if !valid_material
        || !(1.0..=1000.0).contains(&s.scale_percent)
        || !valid_offsets
        || !(1..=1000).contains(&s.copies)
        || !(1..=10).contains(&s.passes)
        || ![0, 90, 180, 270].contains(&s.rotation)
        || !(0.01..=1.).contains(&s.tolerance_mm)
    {
        return Err(issue("Check material dimensions, margins, position, copies, scale, rotation, passes and curve tolerance."));
    }
    if s.nest_to_stock {
        return stock::plan(doc, ids, s);
    }
    let (snapshot, sheet) = source(doc, ids, s)?;
    cancel::check()?;
    let scale = s.scale_percent / 100.;
    let geometry = centerlines(&snapshot, s.tolerance_mm * mm / scale).map_err(issue)?;
    let mut colours: Vec<_> = geometry.paths.iter().map(|p| p.0).collect();
    colours.sort_unstable();
    colours.dedup();
    let paths: Vec<_> = geometry.paths.into_iter().filter(|p| s.colour.is_none_or(|c| c == p.0)).map(|p| p.1).collect();
    let n = paths.iter().map(Vec::len).sum::<usize>();
    if n == 0 {
        return Err(issue("The selected scope contains no visible cutting paths."));
    }
    if n.saturating_mul(s.copies as usize).saturating_mul(s.passes as usize) > 2_000_000 {
        return Err(issue("This job exceeds the two-million-vertex cutter limit."));
    }
    let mut bounds = Rect::from_points(paths[0][0], paths[0][0]);
    for &p in paths.iter().flatten() {
        if !p.is_finite() {
            return Err(issue("A cutting coordinate is not finite."));
        }
        bounds = bounds.union_pt(p);
    }
    let frame = if sheet { snapshot.artboards.first().ok_or_else(|| issue("Missing sheet."))?.rect } else { bounds };
    let (w, h) = (frame.width() / mm * scale, frame.height() / mm * scale);
    let (width, height) = if s.rotation % 180 != 0 { (h, w) } else { (w, h) };
    let x0 = s.margin_mm + s.x_mm;
    let y0 = s.margin_mm + s.y_mm;
    let xmax = s.width_mm - s.margin_mm;
    let ymax = s.length_mm - s.margin_mm;
    if x0 + width > xmax + 1e-8 || y0 + height > ymax + 1e-8 {
        return Err(issue(format!(
            "The {:.2} × {:.2} mm job does not fit the usable material. Select fewer pieces or prepare a smaller sheet.",
            width, height
        )));
    }
    let columns =
        if width + s.spacing_mm > 0. { (((xmax - x0 + s.spacing_mm + 1e-8) / (width + s.spacing_mm)).floor() as u32).clamp(1, s.copies) } else { 1 };
    let mut placed = Vec::new();
    let mut seen = HashSet::new();
    let mut removed = 0;
    for copy in 0..s.copies {
        cancel::check()?;
        let dx = x0 + f64::from(copy % columns) * (width + s.spacing_mm);
        let dy = y0 + f64::from(copy / columns) * (height + s.spacing_mm);
        if dy + height > ymax + 1e-8 {
            return Err(issue("The requested copies exceed the available material length."));
        }
        for line in &paths {
            let mut q = Vec::with_capacity(line.len());
            for &Point { x, y } in line {
                let mut u = (x - frame.x0) / mm * scale;
                let mut v = (frame.y1 - y) / mm * scale;
                if s.mirror_vertical {
                    v = h - v;
                }
                if s.mirror {
                    u = w - u;
                }
                let (a, b) = match s.rotation {
                    90 => (h - v, u),
                    180 => (w - u, h - v),
                    270 => (v, w - u),
                    _ => (u, v),
                };
                let (x, y) = (a + dx, b + dy);
                if x < s.margin_mm - 1e-8 || x > xmax + 1e-8 || y < s.margin_mm - 1e-8 || y > ymax + 1e-8 {
                    return Err(issue("A cut path crosses the material margin."));
                }
                let point = ((x * UNITS_PER_MM).round() as i64, (y * UNITS_PER_MM).round() as i64);
                if q.last() != Some(&point) {
                    q.push(point)
                }
            }
            if q.len() < 2 || (line.first() == line.last() && q.len() < 4) {
                return Err(issue("A path is too small to cut at device resolution."));
            }
            if seen.insert(canonical(q.clone())) { placed.push(q) } else { removed += 1 }
        }
    }
    finish(placed, s, removed, geometry.warnings, colours)
}

fn finish(mut placed: Vec<Vec<(i64, i64)>>, s: &Settings, removed: usize, warnings: Vec<String>, colours: Vec<[u8; 3]>) -> Result<Plan> {
    order(&mut placed, s.optimise).map_err(issue)?;
    let mut result = Vec::new();
    let (mut lo, mut hi) = ((i32::MAX, i32::MAX), (i32::MIN, i32::MIN));
    for line in placed {
        let p: Vec<_> = line
            .into_iter()
            .map(|(x, y)| {
                let q = (x as i32, y as i32);
                lo = (lo.0.min(q.0), lo.1.min(q.1));
                hi = (hi.0.max(q.0), hi.1.max(q.1));
                q
            })
            .collect();
        result.extend(std::iter::repeat_n(p, s.passes as usize));
    }
    let job = Job::new(result, s.width_mm, s.length_mm).map_err(issue)?;
    Ok(Plan {
        job,
        removed,
        warnings,
        stock: None,
        dimensions: [f64::from(hi.0 - lo.0) / UNITS_PER_MM, f64::from(hi.1 - lo.1) / UNITS_PER_MM],
        colours,
    })
}

fn read_plan(s: &Session, p: &Value) -> Result<Plan> {
    let st = s.doc()?;
    let settings =
        serde_json::from_value(p.get("settings").cloned().unwrap_or(json!({}))).map_err(|e| issue(format!("Invalid cut settings: {e}")))?;
    prepare(&st.doc, &st.selection.objects, &settings)
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "cutter.prepare","Prepare cutter job",[],None,"{settings?: {source?, nestToStock?: bool (prepared Output pieces at 100%), stockSheet?: one-based sheet number, allowRotation?, widthMm?, lengthMm?, marginMm?, xMm?, yMm?, rotation?: degrees counter-clockwise (0|90|180|270), mirror?, mirrorVertical?, scalePercent?: 1..1000 (default 100), copies?, spacingMm?, passes?, toleranceMm?, optimise?, layer?, colour?}} review integer vertices, dimensions, and RGB preview colours",has_doc,|s:&mut Session,p:&Value|{
            let plan=read_plan(s,p)?;
            Ok(json!({"unitsPerMm":UNITS_PER_MM,"paths":plan.job.paths(),"stockNest":plan.stock,"dimensionsMm":plan.dimensions,"warnings":plan.warnings,"duplicatesRemoved":plan.removed,"colours":plan.colours,"bytes":plan.job.encode().len()}))
        }),
        cmd!(query "cutter.proof","Proof cutter job",[],None,"{settings?: {source?, nestToStock?: bool (prepared Output pieces at 100%), stockSheet?: one-based sheet number, allowRotation?, widthMm?, lengthMm?, marginMm?, xMm?, yMm?, rotation?: degrees counter-clockwise (0|90|180|270), mirror?, mirrorVertical?, scalePercent?: 1..1000 (default 100), copies?, spacingMm?, passes?, toleranceMm?, optimise?, layer?, colour?}} return a full-size SVG proof and matching CAMM command stream without device access",has_doc,|s:&mut Session,p:&Value|{
            let plan=read_plan(s,p)?;
            let commands = String::from_utf8(plan.job.encode()).map_err(|e| issue(e.to_string()))?;
            Ok(json!({"stockNest":plan.stock,"svg":plan.job.preview_svg(),"commands":commands,"warnings":plan.warnings}))
        }),
    ]
}
