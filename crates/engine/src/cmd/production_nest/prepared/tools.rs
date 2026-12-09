//! Non-destructive print settings for groups with approved perimeter and hole paths.
use super::{Piece, Recipe, Stage, design, issue};
use crate::{Result, Session};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::Arc};
use vectorcraft_color::{Color, Paint};
use vectorcraft_doc::{Appearance, Document, Node, NodeId, NodeKind, Unit, cancel};
use vectorcraft_geom::{Affine, PathData, PathEl, Point, Rect};
use vectorcraft_pathops as ops;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cut {
    pub enabled: bool,
    pub holes: bool,
    pub offset_mm: f64,
    pub ink: String,
}
impl Default for Cut {
    fn default() -> Self {
        Self { enabled: true, holes: true, offset_mm: 0., ink: super::cut::INK.into() }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    Auto,
    Solid,
    Mirror,
    VectorContinuation,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Bleed {
    pub method: Method,
    pub mm: f64,
    pub color: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Roll {
    pub groups: Vec<NodeId>,
    pub width_mm: f64,
    pub margin_mm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_margin_mm: Option<f64>,
    pub gap_mm: f64,
    pub quarter_turns: bool,
    pub copies: u32,
}
fn mm() -> f64 {
    Unit::Millimeters.points()
}
fn selected(r: &Recipe, ids: &[NodeId]) -> Result<BTreeSet<NodeId>> {
    let set: BTreeSet<_> = ids.iter().copied().collect();
    if ids.is_empty() || ids.len() != set.len() || r.pieces.iter().filter(|p| set.contains(&p.group)).count() != ids.len() {
        return Err(issue("Select one or more distinct pieces from this kit."));
    }
    Ok(set)
}
pub(super) fn validate_settings(r: &Recipe) -> Result<()> {
    if let Some(v) = &r.roll {
        selected(r, &v.groups)?;
        if !(1.0..=100000.).contains(&v.width_mm)
            || !(0.0..v.width_mm / 2.).contains(&v.margin_mm)
            || v.end_margin_mm.is_some_and(|m| !(0.0..=10000.).contains(&m))
            || !(0.0..=1000.).contains(&v.gap_mm)
            || v.copies == 0
            || u64::from(v.copies) * v.groups.len() as u64 > u64::from(super::LIMIT)
        {
            return Err(issue("Check stock width, margins, gap and copy count."));
        }
    }
    for p in &r.pieces {
        if let Some(c) = &p.cut
            && (!(-100.0..=100.).contains(&c.offset_mm)
                || c.ink.trim() != c.ink
                || c.ink.is_empty()
                || c.ink.len() > 100
                || c.ink.chars().any(char::is_control))
        {
            return Err(issue("Choose a spot ink name and a cut offset between −100 and 100 mm."));
        }
        if let Some(b) = &p.bleed
            && (!(0.0..=100.).contains(&b.mm) || Color::from_hex(&b.color).is_none())
        {
            return Err(issue("Choose a bleed between 0 and 100 mm and a valid hex colour."));
        }
    }
    Ok(())
}
/// A worker's validated settings for one immutable document snapshot.
pub struct Change {
    source: Arc<Document>,
    recipe: Recipe,
    label: &'static str,
    report: Value,
}
impl Change {
    pub fn commit(&self, s: &mut Session) -> Result<Value> {
        if !Arc::ptr_eq(&s.doc()?.doc, &self.source) {
            return Err(issue("The drawing changed. Apply the Output settings again."));
        }
        cancel::check()?;
        s.edit(self.label, |doc, _| {
            doc.extra.insert(super::KEY.into(), json!(self.recipe));
            Ok(())
        })?;
        Ok(self.report.clone())
    }
}
pub fn plan(doc: &Arc<Document>, v: &Value, stage: Stage) -> Result<Change> {
    if super::super::settings(doc)?.is_some() || super::cut::linked(doc) {
        return Err(issue("Remove the previous single-panel setup before starting a multi-piece job."));
    }
    let mut r = design::workspace(doc)?;
    let ids: Vec<NodeId> = serde_json::from_value(v["groups"].clone()).map_err(|_| issue("Select pieces first."))?;
    let ids = selected(&r, &ids)?;
    let mut args = v.as_object().cloned().ok_or_else(|| issue("Expected piece settings."))?;
    args.remove("groups");
    let args = Value::Object(args);
    let mut report = json!({"pieces":ids.len()});
    let label = match stage {
        Stage::Cut => {
            let c: Cut = serde_json::from_value(args).map_err(|_| issue("Invalid cut settings."))?;
            for p in r.pieces.iter_mut().filter(|p| ids.contains(&p.group)) {
                p.cut = Some(c.clone())
            }
            "Set piece cuts"
        }
        Stage::Bleed => {
            let b: Bleed = serde_json::from_value(args).map_err(|_| issue("Invalid bleed settings."))?;
            for p in r.pieces.iter_mut().filter(|p| ids.contains(&p.group)) {
                p.bleed = Some(b.clone())
            }
            "Set piece bleed"
        }
        Stage::Nest => {
            r.roll = Some(serde_json::from_value(v.clone()).map_err(|_| issue("Invalid roll settings."))?);
            "Re-nest pieces"
        }
    };
    // Discovery is transient. Unused artwork must never become a required link.
    r.pieces.retain(|p| !p.is_design() || p.cut.is_some() || p.bleed.is_some() || r.roll.as_ref().is_some_and(|roll| roll.groups.contains(&p.group)));
    r.version = if r.pieces.iter().any(Piece::is_design) { 3 } else { 2 };
    if r.pieces.len() > super::LIMIT as usize {
        return Err(issue("Too many pieces for one production job."));
    }
    validate_settings(&r)?;
    super::validate(doc, &r)?;
    if stage != Stage::Nest {
        let mut proof = doc.as_ref().clone();
        for p in r.pieces.iter().filter(|p| ids.contains(&p.group)) {
            cancel::check()?;
            checked_piece(doc, &mut proof, p, stage, super::ProofLayers::ALL)?;
        }
    }
    if let Some(roll) = &r.roll {
        let packed = layout(doc, &r, roll)?;
        report = json!({"placed":packed.copies.len(),"widthMm":roll.width_mm,"heightMm":packed.height_mm});
    }
    Ok(Change { source: doc.clone(), recipe: r, label, report })
}
pub(crate) fn set_cut(s: &mut Session, v: &Value) -> Result<Value> {
    plan(&s.doc()?.doc, v, Stage::Cut)?.commit(s)
}
pub(crate) fn set_bleed(s: &mut Session, v: &Value) -> Result<Value> {
    plan(&s.doc()?.doc, v, Stage::Bleed)?.commit(s)
}
pub(crate) fn repack(s: &mut Session, v: &Value) -> Result<Value> {
    plan(&s.doc()?.doc, v, Stage::Nest)?.commit(s)
}
fn path(doc: &Document, id: NodeId) -> Result<&PathData> {
    doc.node(id).and_then(Node::path_data).filter(|p| p.is_closed()).ok_or_else(|| issue("Restore the closed source perimeter."))
}
fn trim<'a>(doc: &'a Document, p: &Piece) -> Result<&'a PathData> {
    path(doc, *p.cuts.first().ok_or_else(|| issue("Missing piece perimeter."))?)
}
fn prepared_mask<'a>(doc: &'a Document, p: &Piece) -> Result<&'a PathData> {
    // The first artwork group in a prepared piece carries its approved bleed clipping path.
    let group = doc.node(p.group).and_then(Node::children).and_then(|nodes| nodes.get(1));
    let mask = group
        .filter(|n| n.clips())
        .and_then(|n| n.children())
        .and_then(|c| c.first())
        .filter(|n| matches!(n.kind, NodeKind::Path { clipping: true, .. }));
    mask.and_then(|n| n.path_data()).ok_or_else(|| issue("The piece needs a prepared bleed boundary. Choose a bleed distance and method."))
}
fn offset(p: &PathData, amount: f64) -> Result<PathData> {
    if amount == 0. {
        return Ok(p.clone());
    }
    let out = ops::try_offset_path(p, amount * mm(), ops::Join::Round, 4.).map_err(|_| issue("The requested offset cannot be constructed."))?;
    if out.bounds().is_none() {
        return Err(issue("This offset removes the entire contour."));
    }
    Ok(out)
}
// Bleed and cut are independent distances from the same source perimeter.
fn piece_edge(doc: &Document, p: &Piece) -> Result<PathData> {
    if p.is_design() {
        return design::boundary(doc, p.group);
    }
    trim(doc, p).cloned()
}

pub(super) fn padding_mm(p: &Piece) -> f64 {
    let cut = p.cut.as_ref().filter(|c| c.enabled).map_or(0., |c| c.offset_mm);
    let bleed = p.bleed.as_ref().map_or(0., |b| b.mm);
    bleed.max(cut)
}

fn envelope(doc: &Document, p: &Piece) -> Result<PathData> {
    if p.is_design() {
        let mut outline = design::picking(doc, p.group)?;
        let extra = padding_mm(p);
        if extra > 0. {
            outline = offset(&outline, extra)?;
        }
        return Ok(outline);
    }
    let mut outline = match &p.bleed {
        Some(b) => offset(trim(doc, p)?, b.mm)?,
        None => prepared_mask(doc, p)?.clone(),
    };
    // Profiles use extrema of all edges. Reserve any cut that moves outside the
    // approved printable outline, including a hole edited after preparation.
    let c = p.cut.clone().unwrap_or_default();
    if c.enabled {
        for (i, id) in p.cuts.iter().enumerate() {
            if i > 0 && !c.holes {
                continue;
            }
            outline.subpaths.extend(offset(path(doc, *id)?, if i == 0 { c.offset_mm } else { -c.offset_mm })?.subpaths);
        }
    }
    Ok(outline)
}
fn edges(p: &PathData, tolerance: f64) -> Vec<(Point, Point)> {
    let mut edges = Vec::new();
    let mut start = Point::ZERO;
    let mut last = start;
    vectorcraft_geom::flatten(p.to_bezpath(), tolerance, |e| match e {
        PathEl::MoveTo(pt) => {
            start = pt;
            last = pt
        }
        PathEl::LineTo(pt) => {
            edges.push((last, pt));
            last = pt
        }
        PathEl::ClosePath => {
            edges.push((last, start));
            last = start
        }
        _ => {}
    });
    edges
}
#[derive(Serialize)]
pub struct Copy {
    pub group: NodeId,
    pub bounds: Rect,
    pub degrees: u16,
    pub copy: u32,
    #[serde(skip)]
    xf: Affine,
}
pub struct Layout {
    pub copies: Vec<Copy>,
    pub height_mm: f64,
}
pub(super) fn layout(doc: &Document, r: &Recipe, roll: &Roll) -> Result<Layout> {
    use super::super::contours::Strip;
    let margin = roll.margin_mm * mm();
    let end = roll.end_margin_mm.unwrap_or(roll.margin_mm) * mm();
    let tolerance = 0.01 * mm();
    let blank = Strip::new(roll.width_mm * mm() - 2. * margin, 100000. * mm() - 2. * end, roll.gap_mm * mm(), tolerance);
    let mut shapes = Vec::new();
    for p in r.pieces.iter().filter(|p| roll.groups.contains(&p.group)) {
        cancel::check()?;
        let outline = envelope(doc, p)?;
        let mut variants = Vec::new();
        for i in 0..if roll.quarter_turns { 4 } else { 1 } {
            let rot = Affine::rotate(f64::from(i) * std::f64::consts::FRAC_PI_2);
            let curve = outline.transformed(rot);
            let b = curve.bounds().ok_or_else(|| issue("Empty nesting outline."))?;
            let local = |pt: Point| [pt.x - b.x0, pt.y - b.y0];
            if let Some(profile) = blank.profile(edges(&curve, tolerance).into_iter().map(|(a, z)| (local(a), local(z))), b.width(), b.height()) {
                variants.push((profile, b, i, rot));
            }
        }
        if variants.is_empty() {
            return Err(issue(&format!("Piece {} does not fit the stock width and margins.", p.group)));
        }
        shapes.push((p.group, variants));
    }
    // A bounded deterministic search tries height, width, area and perturbed height
    // orderings. Upright-only trials compete when rotation is permitted.
    let mut seed = 73_u64;
    let trials = (1800 / (shapes.len() * roll.copies as usize)).clamp(1, 64);
    let mut best_bottom = f64::INFINITY;
    let mut answer = Vec::new();
    'trial: for t in 0..trials {
        let mut order = Vec::with_capacity(shapes.len());
        for (i, (_, variants)) in shapes.iter().enumerate() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let u = (seed >> 11) as f64 / (1_u64 << 53) as f64;
            let b = variants[0].1;
            let score = match t {
                0 | 1 => b.height(),
                2 => b.width(),
                3 => b.area(),
                _ => b.height() * (0.6 + 0.8 * u),
            };
            order.push((i, score));
        }
        order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let upright = t % 2 == 1;
        let mut strip = blank.clone();
        let mut copies = Vec::new();
        let mut bottom: f64 = 0.;
        for &(index, _) in &order {
            let (group, variants) = &shapes[index];
            for copy in 1..=roll.copies {
                cancel::check()?;
                let mut best = None;
                for (profile, b, i, rot) in variants {
                    if upright && *i != 0 && variants[0].2 == 0 {
                        continue;
                    }
                    let mut attempt = strip.clone();
                    if let Some((x, y)) = attempt.place(profile) {
                        let rect = Rect::new(margin + x, end + y, margin + x + b.width(), end + y + b.height());
                        if best.as_ref().is_none_or(|(_, prev): &(_, Copy)| rect.y1 < prev.bounds.y1) {
                            best = Some((
                                attempt,
                                Copy {
                                    group: *group,
                                    copy,
                                    bounds: rect,
                                    degrees: i * 90,
                                    xf: Affine::translate((rect.x0 - b.x0, rect.y0 - b.y0)) * *rot,
                                },
                            ));
                        }
                    }
                }
                let Some((next, placement)) = best else { continue 'trial };
                strip = next;
                bottom = bottom.max(placement.bounds.y1);
                copies.push(placement);
                if bottom >= best_bottom {
                    continue 'trial;
                }
            }
        }
        best_bottom = bottom;
        answer = copies;
    }
    if answer.is_empty() {
        return Err(issue("No pieces fit the roll."));
    }
    Ok(Layout { copies: answer, height_mm: ((best_bottom + end) / mm()).ceil() })
}
/// Source identities and physical silhouettes for pointer selection on the Output preview.
pub fn silhouettes(doc: &Document, r: &Recipe, stage: Stage) -> Result<Vec<(NodeId, vectorcraft_geom::BezPath)>> {
    let sheet = if stage == Stage::Nest { r.roll.as_ref().map(|roll| layout(doc, r, roll)).transpose()? } else { None };
    let mut hits = Vec::new();
    for p in &r.pieces {
        cancel::check()?;
        let outline = if p.is_design() { design::picking(doc, p.group)? } else { trim(doc, p)?.clone() };
        if let Some(sheet) = &sheet {
            for c in sheet.copies.iter().filter(|c| c.group == p.group) {
                hits.push((p.group, outline.transformed(c.xf).to_bezpath()));
            }
        } else {
            let xf = if stage == Stage::Nest && r.has_sheet() {
                let frame = super::bounds(doc, p)?;
                Affine::translate((p.at[0] - frame.x0, p.at[1] - frame.y0))
            } else {
                Affine::IDENTITY
            };
            hits.push((p.group, outline.transformed(xf).to_bezpath()));
        }
    }
    Ok(hits)
}
fn clip(out: &mut Document, outline: &PathData, mut content: Vec<Arc<Node>>) -> Node {
    let mut mask = Node::path(out.alloc_id(), outline.clone(), Appearance::default());
    if let NodeKind::Path { clipping, .. } = &mut mask.kind {
        *clipping = true;
    }
    content.insert(0, Arc::new(mask));
    let mut g = Node::group(out.alloc_id(), content);
    g.set_clips(true);
    g
}
fn mirror(out: &mut Document, face: &Node, trim: &PathData, distance: f64) -> Result<Vec<Arc<Node>>> {
    use vectorcraft_geom::{BezPath, Vec2};
    let mut name = format!("Bleed face {}", face.id);
    while out.symbols.iter().any(|s| s.name == name) {
        name.push('_');
    }
    let art = out.reid(face);
    out.symbols.push(vectorcraft_doc::Symbol { name: name.clone(), dynamic: false, art: Arc::new(art) });
    let mut patches = Vec::new();
    let segments = edges(trim, 0.05 * mm());
    if segments.len() > 4096 {
        return Err(issue("The mirror boundary is too detailed. Choose solid colour or prepared artwork."));
    }
    for (a, b) in segments {
        cancel::check()?;
        let dir = b - a;
        if dir.hypot() < 1e-8 {
            continue;
        }
        let u = dir.normalize();
        let n = Vec2::new(-u.y, u.x) * distance;
        // Reflect vector artwork at vertices to fill the outside of convex corners.
        let corner = vectorcraft_geom::shapes::rectangle(Rect::from_center_size(a, (2. * distance, 2. * distance)));
        let at = Affine::translate(a.to_vec2()) * Affine::scale(-1.) * Affine::translate(-a.to_vec2());
        let instance = Node::new(out.alloc_id(), NodeKind::SymbolInstance { symbol: name.clone(), xf: at });
        patches.push(Arc::new(clip(out, &corner, vec![Arc::new(instance)])));
        let mut strip = BezPath::new();
        strip.move_to(a + n);
        strip.line_to(b + n);
        strip.line_to(b - n);
        strip.line_to(a - n);
        strip.close_path();
        let reflect = Affine::new([2. * u.x * u.x - 1., 2. * u.x * u.y, 2. * u.x * u.y, 2. * u.y * u.y - 1., 0., 0.]);
        let xf = Affine::translate(a.to_vec2()) * reflect * Affine::translate(-a.to_vec2());
        let instance = Node::new(out.alloc_id(), NodeKind::SymbolInstance { symbol: name.clone(), xf });
        patches.push(Arc::new(clip(out, &PathData::from_bezpath(&strip), vec![Arc::new(instance)])));
    }
    Ok(patches)
}
/// An opaque backing is a positive coverage witness even when artwork above
/// contains compound paths or images. Reject other sources for manual review.
fn backing(children: &[Arc<Node>]) -> Result<&Node> {
    let group = children
        .first()
        .filter(|n| n.visible && n.opacity == 1. && n.clips() && n.extras().mask.is_none())
        .ok_or_else(|| issue("Review the bleed backing or choose solid colour."))?;
    group
        .children()
        .and_then(|c| c.get(1))
        .map(AsRef::as_ref)
        .filter(|n| {
            n.visible
                && n.opacity == 1.
                && n.path_data().is_some()
                && n.extras().mask.is_none()
                && n.appearance.effects.is_empty()
                && n.appearance.stroke_width() == 0.
                && n.appearance.fill().is_some_and(|f| f.visible && f.opacity == 1. && f.effects.is_empty() && matches!(f.paint, Paint::Solid { .. }))
        })
        .ok_or_else(|| issue("The prepared artwork needs an opaque backing. Choose solid colour or review its edges."))
}
fn artwork(doc: &Document, out: &mut Document, p: &Piece, children: &[Arc<Node>], b: &Bleed) -> Result<Node> {
    let boundary = piece_edge(doc, p)?;
    let trim = &boundary;
    let expanded = offset(trim, b.mm)?;
    let face = clip(out, trim, children.to_vec());
    if b.mm == 0. {
        return Ok(face);
    }
    let ring = ops::try_boolean(
        &expanded,
        vectorcraft_geom::FillRule::NonZero,
        trim,
        vectorcraft_geom::FillRule::NonZero,
        ops::BoolOp::Difference,
        ops::DEFAULT_PRECISION,
    )
    .map_err(|_| issue("Could not isolate the bleed band outside trim."))?;
    let band = match b.method {
        Method::Auto if p.is_design() => {
            let source = children.first().ok_or_else(|| issue("Missing artwork."))?;
            if source.path_data().is_some()
                && source.appearance.stroke_width() == 0.
                && source.appearance.fill().is_some_and(|f| f.visible && matches!(f.paint, Paint::Solid { .. }))
            {
                vec![Arc::new(Node::path(out.alloc_id(), expanded.clone(), (*source.appearance).clone()))]
            } else {
                mirror(out, &face, trim, b.mm * mm())?
            }
        }
        Method::Auto => {
            // The backing and clipping path may each be a ring with an unpainted
            // middle. Only the requested band outside the piece needs coverage.
            let field = backing(children)?.path_data().ok_or_else(|| issue("The opaque backing is missing."))?;
            for witness in [prepared_mask(doc, p)?, field] {
                let guard = offset(witness, 0.015)?;
                let missing = ops::try_boolean(
                    &ring,
                    vectorcraft_geom::FillRule::NonZero,
                    &guard,
                    vectorcraft_geom::FillRule::NonZero,
                    ops::BoolOp::Difference,
                    ops::DEFAULT_PRECISION,
                )
                .map_err(|_| issue("Could not check the approved bleed coverage."))?;
                if !missing.is_empty() {
                    return Err(issue("Artwork falls short of the requested bleed. Reduce the distance or choose an extension method."));
                }
            }
            return Ok(clip(out, &expanded, children.to_vec()));
        }
        Method::Solid => {
            let mut color = Color::from_hex(&b.color).ok_or_else(|| issue("Invalid bleed colour."))?;
            if doc.color_mode == vectorcraft_doc::ColorMode::Cmyk {
                let cms = vectorcraft_color::cms::for_document(doc.color_profiles.rgb.as_deref(), doc.color_profiles.cmyk.as_deref());
                let [c, m, y, k] = cms.srgb_to_cmyk(color.to_rgb_uncalibrated(), vectorcraft_color::cms::Intent::RelativeColorimetric);
                color = Color::cmyk(c, m, y, k);
            }
            vec![Arc::new(Node::path(out.alloc_id(), expanded.clone(), Appearance::basic(Paint::solid(color), Paint::None, 0.)))]
        }
        Method::VectorContinuation => {
            let mut art = children.to_vec();
            let bleed_group = art.first_mut().filter(|n| n.clips()).ok_or_else(|| issue("Vector continuation needs a clipped vector backing."))?;
            let fields = Arc::make_mut(bleed_group).children_mut().ok_or_else(|| issue("Missing bleed artwork."))?;
            let background = Node::path(out.alloc_id(), expanded.clone(), (*backing(children)?.appearance).clone());
            Arc::make_mut(&mut fields[0]).path_data_mut().ok_or_else(|| issue("Missing bleed mask."))?.clone_from(&expanded);
            fields.insert(1, Arc::new(background));
            // The original face stays above the extension. Only the bleed group is needed outside it.
            art.truncate(1);
            art
        }
        Method::Mirror => mirror(out, &face, trim, b.mm * mm())?,
    };
    let face = out.reid(&face);
    let band = clip(out, &ring, band);
    Ok(Node::group(out.alloc_id(), vec![Arc::new(band), Arc::new(face)]))
}
fn set_ink(out: &mut Document, line: &mut Node, c: &Cut) -> Result<()> {
    let (mut swatch, _) = super::cut::cut_ink();
    swatch.name = c.ink.clone();
    if let Some(sw) = out.swatches.iter().find(|s| s.name == c.ink) {
        if !sw.spot {
            return Err(issue("The selected ink is a process colour."));
        }
        swatch = sw.clone();
    } else {
        out.swatches.push(swatch.clone())
    }
    let Paint::Solid { color, .. } = swatch.paint else { return Err(issue("The spot swatch needs a solid alternate colour.")) };
    let stroke = line.appearance.stroke_mut().ok_or_else(|| issue("Missing cut stroke."))?;
    stroke.paint = Paint::Solid { color, swatch: Some(c.ink.clone()), tint: 1. };
    stroke.overprint = true;
    Ok(())
}

fn design_piece(doc: &Document, out: &mut Document, p: &Piece, original: &Node, stage: Stage, layers: super::ProofLayers) -> Result<Node> {
    if stage != Stage::Cut
        && layers.artwork
        && (!layers.bleed || p.bleed.as_ref().is_none_or(|b| b.mm == 0.))
        && (stage == Stage::Bleed || !layers.cuts || !p.cuts_enabled())
    {
        return Ok(original.clone());
    }
    let mut items = Vec::new();
    if stage != Stage::Cut && layers.artwork {
        let source = out.reid(original);
        let art =
            if let Some(b) = p.bleed.as_ref().filter(|b| layers.bleed && b.mm > 0.) { artwork(doc, out, p, &[Arc::new(source)], b)? } else { source };
        items.push(Arc::new(art));
    }
    if stage != Stage::Bleed
        && layers.cuts
        && let Some(c) = p.cut.as_ref().filter(|c| c.enabled)
    {
        let mut edge = offset(&design::boundary(doc, p.group)?, c.offset_mm)?;
        if !c.holes && edge.subpaths.len() > 1 {
            let parts: Vec<_> = edge.subpaths.into_iter().map(|part| PathData::new(vec![part])).collect();
            let paths: Vec<_> = parts.iter().map(|p| (p, vectorcraft_geom::FillRule::NonZero)).collect();
            edge = ops::try_unite_all(&paths).map_err(|_| issue("Could not isolate the outer paths."))?;
        }
        let mut line = Node::path(out.alloc_id(), edge, super::cut::cut_ink().1);
        set_ink(out, &mut line, c)?;
        items.push(Arc::new(line));
    }
    Ok(Node::group(p.group, items))
}

fn output_piece(doc: &Document, out: &mut Document, p: &Piece, stage: Stage, layers: super::ProofLayers) -> Result<Node> {
    let original = doc.node(p.group).ok_or_else(|| issue("Missing source piece."))?;
    if p.is_design() {
        return design_piece(doc, out, p, original, stage, layers);
    }
    let mut n = original.clone();
    let items = n.children_mut().ok_or_else(|| issue("Missing piece children."))?;
    let mut cuts = Vec::new();
    if stage != Stage::Bleed && layers.cuts {
        for (i, id) in p.cuts.iter().enumerate() {
            let mut line = doc.node(*id).ok_or_else(|| issue("Missing cut line."))?.clone();
            if let Some(c) = &p.cut {
                if !c.enabled || (i > 0 && !c.holes) {
                    continue;
                }
                let geom = offset(path(doc, *id)?, if i == 0 { c.offset_mm } else { -c.offset_mm })?;
                *line.path_data_mut().ok_or_else(|| issue("Missing cut path."))? = geom;
                set_ink(out, &mut line, c)?;
            }
            cuts.push(Arc::new(line));
        }
    }
    items.retain(|n| n.id != p.frame && !p.cuts.contains(&n.id));
    let mut art = Vec::new();
    if stage != Stage::Cut && layers.artwork {
        if let Some(b) = &p.bleed {
            let face = if layers.bleed { artwork(doc, out, p, items, b)? } else { clip(out, trim(doc, p)?, items.to_vec()) };
            art.push(Arc::new(face))
        } else {
            art.push(Arc::new(clip(out, path(doc, p.frame)?, std::mem::take(items))))
        }
    }
    art.extend(cuts);
    *items = art;
    n.set_clips(false);
    Ok(n)
}
fn checked_piece(doc: &Document, out: &mut Document, p: &Piece, stage: Stage, layers: super::ProofLayers) -> Result<Node> {
    output_piece(doc, out, p, stage, layers)
        .map_err(|e| issue(&format!("{}: {e}", doc.node(p.group).and_then(|n| n.name.as_deref()).unwrap_or("Piece"))))
}
pub(super) fn drawing(doc: &Document, mut out: Document, r: &Recipe, layer: NodeId, stage: Stage, layers: super::ProofLayers) -> Result<Document> {
    let mut nodes = Vec::new();
    let planned = if stage == Stage::Nest { r.roll.as_ref().map(|roll| layout(doc, r, roll)).transpose()? } else { None };
    if let (Some(layout), Some(roll)) = (&planned, &r.roll) {
        out.artboards[0].rect = Rect::new(0., 0., roll.width_mm * mm(), layout.height_mm * mm());
    }
    for p in &r.pieces {
        cancel::check()?;
        if planned.as_ref().is_some_and(|l| !l.copies.iter().any(|c| c.group == p.group)) {
            continue;
        }
        let n = checked_piece(doc, &mut out, p, stage, layers)?;
        if let Some(l) = &planned {
            for c in l.copies.iter().filter(|c| c.group == p.group) {
                let mut inst = out.reid(&n);
                inst.transform(c.xf, false);
                nodes.push(Arc::new(inst));
            }
        } else {
            nodes.push(Arc::new(n))
        }
    }
    if r.version == 3 {
        if planned.is_none() {
            design::replace_layers(&mut out, nodes);
        } else {
            let mut sheet = Node::layer(out.alloc_id(), "Output", vectorcraft_doc::LayerColor::Preset(0));
            *sheet.children_mut().ok_or_else(|| issue("Missing Output layer."))? = nodes;
            out.layers = vec![Arc::new(sheet)];
            out.drop_lookup_cache();
        }
        return Ok(out);
    }
    out.layers.retain(|n| n.id == layer);
    *Arc::make_mut(&mut out.layers[0]).children_mut().ok_or_else(|| issue("Missing source layer."))? = nodes;
    out.drop_lookup_cache();
    Ok(out)
}
