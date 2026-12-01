//! Reveal the original printed paths through an offset of the linked native mask.
//! The derived document is disposable; Cut and native save use the source document.
use super::{CommandSpec, Result, Session, cmd, has_doc, production_cut as cut};
use crate::EngineError;
use serde_json::{Value, json};
use std::sync::Arc;
use vectorcraft_color::{BlendMode, Paint, cms::GENERIC_CMYK};
use vectorcraft_doc::{AppearanceItem, Document, Node, NodeId, NodeKind, Unit, cancel};
use vectorcraft_geom::{FillRule, PathData, Rect};
use vectorcraft_pathops::{self as ops, BoolOp};
use vectorcraft_pdf::{ColorConversion, Overprint, PdfOptions, Standard};

fn issue(s: &str) -> EngineError {
    EngineError::Other(s.into())
}

pub struct Proof {
    method: cut::BleedMethod,
    pub document: Arc<Document>,
    pub bounds: Rect,
    pub uncovered: Option<Rect>,
    group: NodeId,
    board: usize,
}

impl Proof {
    pub fn report(&self, mm: f64) -> Value {
        json!({"mm":mm,"method":self.method,"enabled":true,"group":self.group,"bounds":self.bounds,"covered":self.uncovered.is_none(),"uncoveredBounds":self.uncovered})
    }
}

fn difference(a: &PathData, b: &PathData, rule: FillRule) -> Result<PathData> {
    ops::try_boolean(a, FillRule::NonZero, b, rule, BoolOp::Difference, ops::DEFAULT_PRECISION)
        .map_err(|_| issue("Bleed coverage could not be calculated for these paths."))
}

fn plain(n: &Node) -> bool {
    n.opacity == 1.0
        && n.blend == BlendMode::Normal
        && n.extras().mask.is_none()
        && n.appearance.effects.is_empty()
        && n.appearance.items.iter().all(|i| i.effects().is_empty())
}

fn covers(n: &Node) -> Result<bool> {
    let mut fill = false;
    if plain(n) {
        for item in &n.appearance.items {
            if !item.visible() || item.paint().is_none() || item.opacity() == 0.0 {
                continue;
            }
            match item {
                AppearanceItem::Fill(f) if matches!(f.paint, Paint::Solid { .. }) && f.opacity == 1.0 && f.blend == BlendMode::Normal => fill = true,
                AppearanceItem::Stroke(s) if s.width == 0.0 => (),
                _ => return Err(issue("Bleed currently requires opaque solid fills without strokes or effects.")),
            }
        }
        Ok(fill)
    } else {
        Err(issue("Bleed cannot verify transparent artwork, masks or effects."))
    }
}

/// A solid backmost field matching trim can be extended without inferring the
/// direction of an edge. The other vectors keep their actual exterior geometry.
fn continue_vectors(drawing: &mut Document, source: &Document, cut: &cut::Contour<'_>, group: NodeId) -> Result<()> {
    let panel = source.node(group).ok_or_else(|| issue("The linked clipping group is missing."))?;
    let children = panel.children().ok_or_else(|| issue("The linked group has no printed artwork."))?;
    let mut art = children.iter().skip(1).filter(|n| n.visible && n.opacity > 0.0);
    let field = art.next().ok_or_else(|| issue("Vector continuation needs a solid background matching the clipping boundary."))?;
    if !matches!(&field.kind, NodeKind::Path { path, guide:false, clipping:false, .. } if path == cut.path) || !covers(field)? {
        return Err(issue("Vector continuation needs a backmost solid-filled path matching the clipping boundary."));
    }
    let mut pending: Vec<&Node> = std::iter::once(field.as_ref()).chain(art.map(AsRef::as_ref)).collect();
    while let Some(n) = pending.pop() {
        cancel::check()?;
        if n.appearance
            .items
            .iter()
            .any(|item| item.overprint() || matches!(item.paint(), Paint::Solid { swatch: Some(name), .. } if name == cut::INK))
        {
            return Err(issue("Vector continuation needs print fills without overprint or CutContour ink."));
        }
        match &n.kind {
            NodeKind::Path { .. } => {
                covers(n)?;
            }
            NodeKind::Group { clip: false, children } if plain(n) && !n.is_compound_shape() && n.appearance.items.is_empty() => {
                pending.extend(children.iter().filter(|n| n.visible && n.opacity > 0.0).map(AsRef::as_ref));
            }
            NodeKind::Compound { children, .. } if covers(n)? && children.iter().all(|n| matches!(n.kind, NodeKind::Path { .. })) => (),
            _ => return Err(issue("Vector continuation supports solid vector paths, compound paths and unpainted groups.")),
        }
    }
    let background = Node::path(drawing.alloc_id(), vectorcraft_geom::shapes::rectangle(cut.board.rect), (*field.appearance).clone());
    drawing.insert(Some(group), 1, background)?;
    // Paint the approved face through its original mask above the derived band.
    let face = drawing.reid(panel);
    drawing.insert(Some(group), usize::MAX, face)?;
    Ok(())
}

fn reveal_coverage(doc: &Document, group: NodeId, boundary: &PathData, expanded: &PathData) -> Result<Option<Rect>> {
    let mut missing = difference(expanded, boundary, FillRule::NonZero)?;
    let children = doc.children(Some(group)).ok_or_else(|| issue("The linked group has no printed artwork."))?;
    for n in children.iter().skip(1).filter(|n| n.visible && n.opacity > 0.0) {
        cancel::check()?;
        let NodeKind::Path { path, rule, guide, .. } = &n.kind else {
            return Err(issue("Bleed currently supports filled vector paths directly inside the linked clipping group."));
        };
        if !guide && covers(n)? && !missing.is_empty() {
            missing = difference(&missing, path, *rule)?;
        }
    }
    Ok(missing.bounds())
}

pub fn prepare(doc: &Document) -> Result<Proof> {
    cancel::check()?;
    let mm = cut::bleed_mm(doc)?;
    if mm == 0.0 {
        return Err(issue("Set a positive bleed distance on the linked clipping boundary."));
    }
    prepare_panel(doc, mm)
}

pub(super) fn prepare_panel(doc: &Document, mm: f64) -> Result<Proof> {
    prepare_source(doc, &cut::resolve(doc)?, mm, cut::bleed_method(doc)?)
}

pub(super) fn prepare_source(doc: &Document, cut: &cut::Contour<'_>, mm: f64, method: cut::BleedMethod) -> Result<Proof> {
    let group = cut.clip_group.ok_or_else(|| issue("Bleed needs a linked clipping boundary."))?;
    let ancestry = doc.ancestry(group).ok_or_else(|| issue("The linked clipping group is missing."))?;
    for id in ancestry {
        let n = doc.node(id).ok_or_else(|| issue("A clipping group ancestor is missing."))?;
        if !plain(n)
            || (id != group && matches!(n.kind, NodeKind::Group { clip: true, .. }))
            || n.appearance.has_visible_fill()
            || n.appearance.stroke_width() > 0.0
        {
            return Err(issue("Bleed needs a clipping group outside other masks and painted containers."));
        }
    }
    let mask_paint = cut.source.clip_paint();
    if mask_paint.fill.is_some() || mask_paint.stroke.is_some() {
        return Err(issue("Bleed requires an unpainted clipping mask."));
    }
    let crossings = ops::addons::pathtools::crossings(&[cut.path], true).ok_or_else(|| issue("Bleed intersection check exceeded its budget."))?;
    if crossings.iter().any(|list| !list.is_empty()) {
        return Err(issue("Bleed requires a boundary without self-crossings."));
    }
    let expanded = if mm == 0.0 {
        cut.path.clone()
    } else {
        ops::try_offset_path(cut.path, mm * Unit::Millimeters.points(), ops::Join::Round, 4.0)
            .map_err(|_| issue("The bleed offset could not be calculated for this boundary."))?
    };
    let bounds = expanded.bounds().ok_or_else(|| issue("The bleed offset produced no printable area."))?;
    if !cut.board.rect.contains_rect(bounds) {
        return Err(issue("The requested bleed extends beyond the linked artboard."));
    }
    let mut drawing = doc.clone();
    let uncovered = if method == cut::BleedMethod::VectorContinuation && mm > 0.0 {
        continue_vectors(&mut drawing, doc, cut, group)?;
        None
    } else {
        reveal_coverage(doc, group, cut.path, &expanded)?
    };
    let mask = drawing.node_mut(cut.source.id).ok_or_else(|| issue("The linked mask is missing."))?;
    let NodeKind::Path { path, live, rule, .. } = &mut mask.kind else {
        return Err(issue("The linked mask must be a native path."));
    };
    *path = expanded;
    *live = None;
    *rule = FillRule::NonZero;
    let board = doc.artboards.iter().position(|a| a.id == cut.board.id).ok_or_else(|| issue("The linked artboard is missing."))?;
    cancel::check()?;
    Ok(Proof { method, document: Arc::new(drawing), bounds, uncovered, group, board })
}

pub(super) fn isolated_panel(mut drawing: Arc<Document>, group: NodeId) -> Result<Arc<Document>> {
    // Restrict this group export to its ancestors, retaining all native document resources.
    let doc = Arc::make_mut(&mut drawing);
    let path = doc.index_path(group).ok_or_else(|| issue("The linked group is missing."))?;
    let mut nodes = &mut doc.layers;
    for i in path {
        let only = nodes.get(i).cloned().ok_or_else(|| issue("The linked group is missing."))?;
        nodes.clear();
        nodes.push(only);
        nodes = Arc::make_mut(&mut nodes[0]).children_mut().ok_or_else(|| issue("The linked group is missing."))?;
    }
    Ok(drawing)
}

pub(super) fn print_options(doc: &Document, title: &str) -> PdfOptions {
    let mut opts = PdfOptions { title: Some(title.into()), ..Default::default() };
    opts.settings.standard = Standard::PdfX4;
    opts.settings.compatibility = Standard::PdfX4.version();
    opts.settings.advanced.overprint = Overprint::Preserve;
    let profile = doc.color_profiles.cmyk.as_deref().unwrap_or(GENERIC_CMYK);
    opts.settings.output.destination = profile.into();
    opts.settings.output.conversion = ColorConversion::PreserveNumbers;
    opts.settings.output.output_intent = profile.into();
    opts
}

pub fn pdf(doc: &Document) -> Result<Vec<u8>> {
    use crate::cmd::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::pdf(doc, prepared::Stage::Bleed);
    }
    let proof = prepare(doc)?;
    if proof.uncovered.is_some() {
        return Err(issue("The printed artwork does not cover the requested bleed. Extend the artwork or reduce the distance."));
    }
    let drawing = isolated_panel(proof.document, proof.group)?;
    let mut options =
        if proof.method == cut::BleedMethod::VectorContinuation { print_options(doc, "Artwork with vector bleed") } else { PdfOptions::default() };
    options.artboards = Some(vec![proof.board]);
    let report = vectorcraft_pdf::export_with_report(&drawing, &options).map_err(|e| EngineError::Other(e.to_string()))?;
    if proof.method == cut::BleedMethod::VectorContinuation && (!report.warnings.is_empty() || !report.setting_notes.is_empty()) {
        return Err(issue(&report.warnings.into_iter().chain(report.setting_notes).collect::<Vec<_>>().join(". ")));
    }
    cancel::check()?;
    Ok(report.bytes)
}

fn inspect(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = &s.doc()?.doc;
    use super::production_nest::prepared;
    if prepared::present(doc) {
        return prepared::piece_settings(doc, prepared::Stage::Bleed);
    }
    let mm = cut::bleed_mm(doc)?;
    if mm == 0.0 {
        return Ok(json!({"mm":mm,"method":cut::bleed_method(doc)?,"enabled":false}));
    }
    let p = prepare(doc)?;
    Ok(p.report(mm))
}

fn export(s: &mut Session, args: &Value) -> Result<Value> {
    let path = args["path"].as_str().ok_or_else(|| issue("Give a PDF destination path."))?;
    crate::file_access::check_write(path).map_err(EngineError::Other)?;
    let state = s.doc()?;
    cut::check_destination(path, state)?;
    let bytes = pdf(&state.doc)?;
    super::fileio::write_file(path, &bytes)?;
    Ok(json!({"path":path,"bytes":bytes.len()}))
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "bleed.set",
            "Set artwork bleed",
            [],
            None,
            "{mm:number, method?: \"reveal\"|\"vectorContinuation\"} set the outward distance in millimetres, or zero to turn bleed off",
            has_doc,
            cut::set_bleed
        ),
        cmd!(query "bleed.inspect","Inspect artwork bleed",[],None,"{} check coverage and bounds on the linked clipping group",has_doc,inspect),
        cmd!(query "bleed.export","Export bleed PDF",[],None,"{path:PDF filename} export the linked group's printable artwork with bleed",has_doc,export),
    ]
}
